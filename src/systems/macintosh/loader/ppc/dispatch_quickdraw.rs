use super::*;
use crate::trap::{pict, TrapDispatcher};

pub(super) struct PpcQuickDrawDispatchContext<'a> {
    pub(super) binding: &'a PpcImportBinding,
    pub(super) cpu: &'a mut PpcCpu,
    pub(super) memory: &'a mut PpcSectionMem,
    pub(super) process_memory_manager: &'a mut ProcessNativeMemoryManager,
    pub(super) heap_cursor: &'a mut u32,
    pub(super) last_mem_error: &'a mut i16,
    pub(super) handles: &'a mut Vec<PpcHandleRecord>,
    pub(super) gworlds: &'a [PpcGWorldRecord],
    pub(super) tick_count: u32,
    pub(super) current_gworld: u32,
    pub(super) current_gdevice: u32,
    pub(super) quickdraw_op_colors: &'a SharedProcessQuickDrawOpColors,
    pub(super) quickdraw_hilite_colors: &'a SharedProcessQuickDrawHiliteColors,
    pub(super) screen_clut: &'a [[u16; 3]; 256],
    pub(super) color_manager_clut: &'a [[u16; 3]; 256],
    pub(super) quickdraw_fore_color: &'a mut PpcRgbColor,
    pub(super) quickdraw_fore_indices: &'a mut HashMap<u32, u8>,
    pub(super) quickdraw_back_color: &'a mut PpcRgbColor,
    pub(super) quickdraw_pen_h: &'a mut i16,
    pub(super) quickdraw_pen_v: &'a mut i16,
    pub(super) toolbox_startup: &'a mut PpcToolboxStartupState,
}

pub(super) fn dispatch_quickdraw_import(
    context: PpcQuickDrawDispatchContext<'_>,
) -> Option<PpcImportAction> {
    let PpcQuickDrawDispatchContext {
        binding,
        cpu,
        memory,
        process_memory_manager,
        heap_cursor,
        last_mem_error,
        handles,
        gworlds,
        tick_count,
        current_gworld,
        current_gdevice,
        quickdraw_op_colors,
        quickdraw_hilite_colors,
        screen_clut,
        color_manager_clut,
        quickdraw_fore_color,
        quickdraw_fore_indices,
        quickdraw_back_color,
        quickdraw_pen_h,
        quickdraw_pen_v,
        toolbox_startup,
    } = context;

    match binding.dispatcher_target {
        PpcImportDispatcherTarget::InitGraf => {
            toolbox_startup.init_graf_count = toolbox_startup.init_graf_count.saturating_add(1);
            toolbox_startup.init_graf_global_ptr = cpu.gpr[3];
            let _ = ppc_init_graf(memory, gworlds, cpu.gpr[3]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetQDGlobalsScreenBits => {
            // QuickDraw Reference: copies the global BitMap and returns the
            // caller's pointer. Its record is 14 bytes, not a color PixMap.
            let destination = cpu.gpr[3];
            if destination == 0 || !ppc_memory_can_write_bytes(memory, destination, 14) {
                return Some(PpcImportAction::Return(0));
            }
            let source = ppc_screen_bits_addr(toolbox_startup.init_graf_global_ptr)
                .and_then(|address| ppc_memory_read_bytes(memory, address, 14));
            if let Some(bits) = source {
                let _ = memory.write_bytes(destination, &bits);
            } else {
                // Carbon applications may use this accessor before InitGraf.
                // Use the same live primary-screen record as InitGraf.
                let Some(front) = ppc_front_buffer_for_gworld(gworlds, PPC_MAIN_GWORLD) else {
                    return Some(PpcImportAction::Return(0));
                };
                let _ = memory.write_u32_be(destination, front.base_addr);
                let _ = memory.write_u16_be(destination + 4, front.row_bytes as u16 & 0x3fff);
                let _ = ppc_write_rect(
                    memory, destination + 6, 0, 0,
                    ppc_u32_to_i16_saturating(front.height),
                    ppc_u32_to_i16_saturating(front.width),
                );
            }
            Some(PpcImportAction::Return(destination))
        }
        PpcImportDispatcherTarget::GetQDGlobalsBlack => {
            // Quickdraw.h: Pattern *GetQDGlobalsBlack(Pattern *black).
            // QDGlobals.black is sixteen bytes before thePort.
            let destination = cpu.gpr[3];
            if destination == 0 || !ppc_memory_can_write_bytes(memory, destination, 8) {
                return Some(PpcImportAction::Return(0));
            }
            let black = toolbox_startup
                .init_graf_global_ptr
                .checked_sub(16)
                .and_then(|address| ppc_memory_read_bytes(memory, address, 8))
                // Before InitGraf, use its standard solid black pattern.
                .unwrap_or_else(|| vec![0xff; 8]);
            let _ = memory.write_bytes(destination, &black);
            Some(PpcImportAction::Return(destination))
        }
        PpcImportDispatcherTarget::GetQDGlobalsWhite => {
            // Quickdraw.h: Pattern *GetQDGlobalsWhite(Pattern *white).
            // QDGlobals.white is the eight bytes immediately before thePort.
            let destination = cpu.gpr[3];
            if destination == 0 || !ppc_memory_can_write_bytes(memory, destination, 8) {
                return Some(PpcImportAction::Return(0));
            }
            let white = toolbox_startup.init_graf_global_ptr.checked_sub(8)
                .and_then(|address| ppc_memory_read_bytes(memory, address, 8))
                // Before InitGraf, use its standard white pattern.
                .unwrap_or_else(|| vec![0; 8]);
            let _ = memory.write_bytes(destination, &white);
            Some(PpcImportAction::Return(destination))
        }
        PpcImportDispatcherTarget::GetQDGlobalsGray => {
            // Quickdraw.h: Pattern *GetQDGlobalsGray(Pattern *gray).
            // QDGlobals.gray precedes black and white, 24 bytes before
            // thePort.
            let destination = cpu.gpr[3];
            if destination == 0 || !ppc_memory_can_write_bytes(memory, destination, 8) {
                return Some(PpcImportAction::Return(0));
            }
            let gray = toolbox_startup
                .init_graf_global_ptr
                .checked_sub(24)
                .and_then(|address| ppc_memory_read_bytes(memory, address, 8))
                // Before InitGraf, use its standard 50% gray pattern.
                .unwrap_or_else(|| [0xaa, 0x55].repeat(4));
            let _ = memory.write_bytes(destination, &gray);
            Some(PpcImportAction::Return(destination))
        }
        PpcImportDispatcherTarget::GetQDGlobalsLightGray => {
            // Quickdraw.h: Pattern *GetQDGlobalsLightGray(Pattern *ltGray).
            // QDGlobals.ltGray precedes gray, 32 bytes before thePort.
            let destination = cpu.gpr[3];
            if destination == 0 || !ppc_memory_can_write_bytes(memory, destination, 8) {
                return Some(PpcImportAction::Return(0));
            }
            let lt_gray = toolbox_startup
                .init_graf_global_ptr
                .checked_sub(32)
                .and_then(|address| ppc_memory_read_bytes(memory, address, 8))
                // Before InitGraf, use its standard 25% light gray pattern.
                .unwrap_or_else(|| [0x88, 0x22].repeat(4));
            let _ = memory.write_bytes(destination, &lt_gray);
            Some(PpcImportAction::Return(destination))
        }
        PpcImportDispatcherTarget::GetQDGlobalsDarkGray => {
            // Quickdraw.h: Pattern *GetQDGlobalsDarkGray(Pattern *dkGray).
            // QDGlobals.dkGray precedes ltGray, 40 bytes before thePort.
            let destination = cpu.gpr[3];
            if destination == 0 || !ppc_memory_can_write_bytes(memory, destination, 8) {
                return Some(PpcImportAction::Return(0));
            }
            let dk_gray = toolbox_startup
                .init_graf_global_ptr
                .checked_sub(40)
                .and_then(|address| ppc_memory_read_bytes(memory, address, 8))
                // Before InitGraf, use its standard 75% dark gray pattern.
                .unwrap_or_else(|| [0x77, 0xdd].repeat(4));
            let _ = memory.write_bytes(destination, &dk_gray);
            Some(PpcImportAction::Return(destination))
        }
        PpcImportDispatcherTarget::ApplyThemeBackground => {
            // ApplyThemeBackground(inKind, inBounds, inState, inDepth,
            // inColorDev) sets the current port's background for a theme
            // background kind. The current theme draws every background
            // kind in its solid window background colour, and in white on
            // monochrome devices.
            let kind = cpu.gpr[3];
            let depth = cpu.gpr[6] as i16;
            let color_device = cpu.gpr[7] as u8 != 0;
            let palette = ppc_ui_theme(gworlds).provider().palette();
            let result = if !matches!(depth, 1 | 2 | 4 | 8 | 16 | 32) {
                -30567 // themeMonitorDepthNotSupportedErr
            } else if !(1..=5).contains(&kind) || current_gworld == 0 {
                // Appearance.h defines background kinds 1 (tab pane)
                // through 5 (secondary group box).
                PPC_PARAM_ERR
            } else {
                let color = if depth > 1 && color_device {
                    ppc_theme_rgb(palette.window_background)
                } else {
                    PPC_RGB_WHITE
                };
                *quickdraw_back_color = color;
                toolbox_startup
                    .quickdraw_back_indices
                    .remove(&current_gworld);
                let _ = ppc_write_port_rgb_color(
                    memory,
                    current_gworld,
                    PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET,
                    color,
                );
                PPC_NO_ERR
            };
            Some(PpcImportAction::Return(ppc_i16_result(result)))
        }
        PpcImportDispatcherTarget::DrawThemeEditTextFrame
        | PpcImportDispatcherTarget::DrawThemeFocusRect => {
            // DrawThemeEditTextFrame(inRect, inState) draws a one-pixel
            // frame just outside inRect, dark when active and light when
            // inactive. DrawThemeFocusRect(inRect, inHasFocus) draws the
            // two-pixel focus ring outside that frame in the theme accent,
            // or erases it to the port background when focus is removed.
            let Some((top, left, bottom, right)) = ppc_read_rect(memory, cpu.gpr[3]) else {
                return Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR)));
            };
            let palette = ppc_ui_theme(gworlds).provider().palette();
            let (color, insets) =
                if binding.dispatcher_target == PpcImportDispatcherTarget::DrawThemeEditTextFrame {
                    let active = cpu.gpr[4] != 0;
                    let color = if active {
                        palette.frame_dark
                    } else {
                        palette.frame_light
                    };
                    (ppc_theme_rgb(color), 1..=1)
                } else if cpu.gpr[4] as u8 != 0 {
                    (ppc_theme_rgb(palette.accent), 2..=3)
                } else {
                    (*quickdraw_back_color, 2..=3)
                };
            for inset in insets {
                let (t, l) = (top.saturating_sub(inset), left.saturating_sub(inset));
                let (b, r) = (bottom.saturating_add(inset), right.saturating_add(inset));
                for edge in [
                    (t, l, t.saturating_add(1), r),
                    (b.saturating_sub(1), l, b, r),
                    (t, l, b, l.saturating_add(1)),
                    (t, r.saturating_sub(1), b, r),
                ] {
                    let _ =
                        ppc_paint_rect_bounds(memory, gworlds, current_gworld, edge, color, None);
                }
            }
            Some(PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR)))
        }
        PpcImportDispatcherTarget::GetThemeDrawingState => {
            // GetThemeDrawingState(ThemeDrawingState *) returns an opaque
            // snapshot of the current port's colours, pen and text state:
            // a tag followed by the CGrafPort fields from rgbFgColor (+36)
            // through txSize (+74).
            let out = cpu.gpr[3];
            if out == 0 || current_gworld == 0 || !ppc_memory_can_write_bytes(memory, out, 4) {
                return Some(PpcImportAction::Return(ppc_i16_result(PPC_PARAM_ERR)));
            }
            let mut snapshot = b"tdst".to_vec();
            snapshot.extend(
                ppc_memory_read_bytes(memory, current_gworld.wrapping_add(36), 40)
                    .unwrap_or_else(|| vec![0; 40]),
            );
            let state = process_memory_manager.new_native_ptr(memory, snapshot.len() as u32, true);
            ppc_apply_process_native_allocator(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
            );
            let _ = memory.write_u32_be(out, state);
            if state == 0 {
                return Some(PpcImportAction::Return(ppc_i16_result(PPC_MEM_FULL_ERR)));
            }
            let _ = memory.write_bytes(state, &snapshot);
            Some(PpcImportAction::Return(ppc_i16_result(PPC_NO_ERR)))
        }
        // Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-74–4-75:
        // SaveFore/SaveBack and RestoreFore/RestoreBack keep the colour in a
        // ColorSpec, whose RGBColor follows the two-byte value field.
        PpcImportDispatcherTarget::GetForeColor | PpcImportDispatcherTarget::SaveFore => {
            let color_ptr = if binding.dispatcher_target == PpcImportDispatcherTarget::SaveFore {
                cpu.gpr[3].wrapping_add(2)
            } else {
                cpu.gpr[3]
            };
            if color_ptr != 0 && ppc_memory_can_write_bytes(memory, color_ptr, 6) {
                let color = ppc_port_rgb_colors(memory, current_gworld)
                    .map_or(*quickdraw_fore_color, |colors| colors.0);
                let _ = ppc_write_rgb_color(memory, color_ptr, color);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetBackColor | PpcImportDispatcherTarget::SaveBack => {
            let color_ptr = if binding.dispatcher_target == PpcImportDispatcherTarget::SaveBack {
                cpu.gpr[3].wrapping_add(2)
            } else {
                cpu.gpr[3]
            };
            if color_ptr != 0 && ppc_memory_can_write_bytes(memory, color_ptr, 6) {
                let color = ppc_port_rgb_colors(memory, current_gworld)
                    .map_or(*quickdraw_back_color, |colors| colors.1);
                let _ = ppc_write_rgb_color(memory, color_ptr, color);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetGray => {
            // GetGray(device, background, foreground) chooses a color between
            // the two supplied RGBColors that the device can display.
            let device = if cpu.gpr[3] == 0 {
                current_gdevice
            } else {
                cpu.gpr[3]
            };
            let result = ppc_read_rgb_color(memory, cpu.gpr[4]).and_then(|background| {
                let foreground = ppc_read_rgb_color(memory, cpu.gpr[5])?;
                let midpoint = PpcRgbColor {
                    red: ((u32::from(background.red) + u32::from(foreground.red)) / 2) as u16,
                    green: ((u32::from(background.green) + u32::from(foreground.green)) / 2) as u16,
                    blue: ((u32::from(background.blue) + u32::from(foreground.blue)) / 2) as u16,
                };
                let background_index =
                    ppc_color_to_index(memory, device, color_manager_clut, background);
                let foreground_index =
                    ppc_color_to_index(memory, device, color_manager_clut, foreground);
                let midpoint_index =
                    ppc_color_to_index(memory, device, color_manager_clut, midpoint);
                (midpoint_index != background_index && midpoint_index != foreground_index)
                    .then(|| {
                        ppc_index_to_color(memory, device, color_manager_clut, midpoint_index)
                    })
            });
            Some(PpcImportAction::Return(u32::from(
                result.is_some_and(|color| ppc_write_rgb_color(memory, cpu.gpr[5], color).is_some()),
            )))
        }
        PpcImportDispatcherTarget::ForeColor => {
            quickdraw_fore_indices.remove(&current_gworld);
            *quickdraw_fore_color = ppc_legacy_qd_color_to_rgb(cpu.gpr[3]);
            let _ = ppc_write_port_rgb_color(
                memory,
                current_gworld,
                PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET,
                *quickdraw_fore_color,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::BackColor => {
            *quickdraw_back_color = ppc_legacy_qd_color_to_rgb(cpu.gpr[3]);
            let _ = ppc_write_port_rgb_color(
                memory,
                current_gworld,
                PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET,
                *quickdraw_back_color,
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SetThemePen => {
            // Apple Appearance.h: ThemeBrush and depth are SInt16, and
            // Boolean occupies the low byte. Current providers use solid
            // background colors; unimplemented textured brushes return errors.
            let brush = cpu.gpr[3] as i16;
            let depth = cpu.gpr[4] as i16;
            let color_device = cpu.gpr[5] as u8 != 0;
            let palette = ppc_ui_theme(gworlds).provider().palette();
            let result = if !matches!(depth, 1 | 2 | 4 | 8 | 16 | 32) {
                Err(-30567i32) // themeMonitorDepthNotSupportedErr
            } else {
                match brush {
                    -1 => Ok(PPC_RGB_BLACK),
                    -2 => Ok(PPC_RGB_WHITE),
                    1..=8 | 15 | 16 if depth > 1 && color_device => {
                        Ok(ppc_theme_rgb(palette.window_background))
                    }
                    1..=48 => Err(-4), // unimpErr: other brushes/patterns
                    _ => Err(-30560), // themeInvalidBrushErr
                }
            };
            let result = match result {
                Err(error) => error,
                Ok(color) => {
                    if current_gworld == 0
                        || ppc_write_port_rgb_color(
                            memory,
                            current_gworld,
                            PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET,
                            color,
                        ).is_none()
                    {
                        i32::from(PPC_PARAM_ERR)
                    } else {
                        *quickdraw_fore_color = color;
                        quickdraw_fore_indices.remove(&current_gworld);
                        // Retire the selected PixPat without disposing a
                        // caller-owned handle; the solid foreground now paints.
                        let _ = memory.write_u32_be(current_gworld + 58, 0);
                        0
                    }
                }
            };
            Some(PpcImportAction::Return(result as u32))
        }
        PpcImportDispatcherTarget::RGBForeColor | PpcImportDispatcherTarget::RestoreFore => {
            let color_ptr = if binding.dispatcher_target == PpcImportDispatcherTarget::RestoreFore {
                cpu.gpr[3].wrapping_add(2)
            } else {
                cpu.gpr[3]
            };
            if let Some(color) = ppc_read_rgb_color(memory, color_ptr) {
                *quickdraw_fore_color = color;
                // The port's fgColor pixel (Imaging With QuickDraw (1994),
                // p. 4-70), matched through the port's own table when it's
                // offscreen, as on 68K.
                match ppc_port_color_index(memory, current_gworld, color_manager_clut, color) {
                    Some(index) => {
                        quickdraw_fore_indices.insert(current_gworld, index);
                    }
                    None => {
                        quickdraw_fore_indices.remove(&current_gworld);
                    }
                }
                let _ = ppc_write_port_rgb_color(
                    memory,
                    current_gworld,
                    PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET,
                    color,
                );
                if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                    pict::recording_push_word(commands, 0x001A);
                    for component in [color.red, color.green, color.blue] {
                        pict::recording_push_word(commands, component);
                    }
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::RGBBackColor | PpcImportDispatcherTarget::RestoreBack => {
            let color_ptr = if binding.dispatcher_target == PpcImportDispatcherTarget::RestoreBack {
                cpu.gpr[3].wrapping_add(2)
            } else {
                cpu.gpr[3]
            };
            if let Some(color) = ppc_read_rgb_color(memory, color_ptr) {
                *quickdraw_back_color = color;
                match ppc_port_color_index(memory, current_gworld, color_manager_clut, color) {
                    Some(index) => {
                        toolbox_startup
                            .quickdraw_back_indices
                            .insert(current_gworld, index);
                    }
                    None => {
                        toolbox_startup
                            .quickdraw_back_indices
                            .remove(&current_gworld);
                    }
                }
                let _ = ppc_write_port_rgb_color(
                    memory,
                    current_gworld,
                    PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET,
                    color,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::OpColor => {
            if let Some(color) = ppc_read_rgb_color(memory, cpu.gpr[3]) {
                // Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62
                // and 4-64: OpColor updates the current CGrafPort's
                // GrafVars.rgbOpColor. Static ports without a valid handle
                // use the process-owned per-port fallback.
                ppc_write_port_op_color(memory, current_gworld, color, quickdraw_op_colors);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::HiliteColor => {
            if let Some(color) = ppc_read_rgb_color(memory, cpu.gpr[3]) {
                // Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-62
                // and 4-64: HiliteColor updates the current CGrafPort's
                // GrafVars.rgbHiliteColor. Static ports without a valid
                // handle use the process-owned per-port fallback.
                ppc_write_port_hilite_color(memory, current_gworld, color, quickdraw_hilite_colors);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PmForeColor => {
            // Inside Macintosh Volume VI 1991, p. 20-21: courteous and
            // tolerant entries select their palette RGB, while explicit
            // entries select the corresponding device-table index.
            let entry = cpu.gpr[3] as u16 as i16;
            let assigned_palette =
                ppc_window_palette_handle(toolbox_startup, current_gworld);
            let palette_handle = if assigned_palette != 0 {
                assigned_palette
            } else {
                toolbox_startup.application_palette
            };
            if entry >= 0 {
                if let Some((color, explicit)) =
                    ppc_palette_entry_color(memory, palette_handle, entry as u16)
                {
                    // Inside Macintosh Volume VI (1991), p. 20-21:
                    // PmForeColor preserves the palette RGB in the color
                    // port while explicit entries select the corresponding
                    // raw device index for indexed drawing.
                    *quickdraw_fore_color = color;
                    if let Some(allocated_override) = ppc_palette_indexed_override(
                        toolbox_startup,
                        palette_handle,
                        current_gdevice,
                        entry as usize,
                    ) {
                        if let Some(index) = allocated_override {
                            quickdraw_fore_indices.insert(current_gworld, index);
                        } else {
                            quickdraw_fore_indices.remove(&current_gworld);
                        }
                    } else if explicit {
                        quickdraw_fore_indices.insert(current_gworld, entry as u8);
                    } else {
                        quickdraw_fore_indices.remove(&current_gworld);
                    }
                    let _ = ppc_write_port_rgb_color(
                        memory,
                        current_gworld,
                        PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET,
                        *quickdraw_fore_color,
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PmBackColor => {
            let entry = cpu.gpr[3] as u16 as i16;
            let assigned = ppc_window_palette_handle(toolbox_startup, current_gworld);
            let palette = if assigned != 0 {
                assigned
            } else {
                toolbox_startup.application_palette
            };
            if entry >= 0 {
                if let Some((color, explicit)) =
                    ppc_palette_entry_color(memory, palette, entry as u16)
                {
                    *quickdraw_back_color = color;
                    if let Some(allocated_override) = ppc_palette_indexed_override(
                        toolbox_startup,
                        palette,
                        current_gdevice,
                        entry as usize,
                    ) {
                        if let Some(index) = allocated_override {
                            toolbox_startup
                                .quickdraw_back_indices
                                .insert(current_gworld, index);
                        } else {
                            toolbox_startup
                                .quickdraw_back_indices
                                .remove(&current_gworld);
                        }
                    } else if explicit {
                        toolbox_startup
                            .quickdraw_back_indices
                            .insert(current_gworld, entry as u8);
                    } else {
                        toolbox_startup
                            .quickdraw_back_indices
                            .remove(&current_gworld);
                    }
                    let _ = ppc_write_port_rgb_color(
                        memory,
                        current_gworld,
                        PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET,
                        color,
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::Color2Index => {
            let pixel = ppc_read_rgb_color(memory, cpu.gpr[3])
                .map(|color| ppc_color_to_index(memory, current_gdevice, color_manager_clut, color))
                .unwrap_or(0);
            Some(PpcImportAction::Return(pixel))
        }
        PpcImportDispatcherTarget::Index2Color => {
            let color = ppc_index_to_color(memory, current_gdevice, screen_clut, cpu.gpr[3]);
            if cpu.gpr[4] != 0 {
                let _ = ppc_write_rgb_color(memory, cpu.gpr[4], color);
            }
            if ppc_hle_trace_enabled() && matches!(cpu.gpr[3], 0 | 42 | 128 | 245 | 255) {
                eprintln!(
                    "[PPC-TRACE] Index2Color tick={} index={} -> ({:04X},{:04X},{:04X}) out=${:08X}",
                    tick_count,
                    cpu.gpr[3],
                    color.red,
                    color.green,
                    color.blue,
                    cpu.gpr[4]
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::CMY2RGB | PpcImportDispatcherTarget::RGB2CMY => {
            // Color Picker (Inside Macintosh V-175). Both records contain three
            // unsigned 16-bit fractions. Read all channels before writing.
            let (src, dst) = (cpu.gpr[3], cpu.gpr[4]);
            if src != 0
                && src.checked_add(5).is_some()
                && dst != 0
                && ppc_memory_can_write_bytes(memory, dst, 6)
            {
                let Some(color) = ppc_read_rgb_color(memory, src) else {
                    return Some(PpcImportAction::ReturnPreserve);
                };
                let complement = PpcRgbColor {
                    red: !color.red,
                    green: !color.green,
                    blue: !color.blue,
                };
                let _ = ppc_write_rgb_color(memory, dst, complement);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::HSL2RGB => {
            ppc_hsl2rgb(memory, cpu.gpr[3], cpu.gpr[4]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::RGB2HSL => {
            ppc_rgb2hsl(memory, cpu.gpr[3], cpu.gpr[4]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::RGB2HSV => {
            ppc_rgb2hsv(memory, cpu.gpr[3], cpu.gpr[4]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::HSV2RGB => {
            ppc_hsv2rgb(memory, cpu.gpr[3], cpu.gpr[4]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SetRect => {
            let rect_ptr = cpu.gpr[3];
            let left = cpu.gpr[4] as u16 as i16;
            let top = cpu.gpr[5] as u16 as i16;
            let right = cpu.gpr[6] as u16 as i16;
            let bottom = cpu.gpr[7] as u16 as i16;
            if rect_ptr != 0 && ppc_memory_can_write_bytes(memory, rect_ptr, 8) {
                let _ = ppc_write_rect(memory, rect_ptr, top, left, bottom, right);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::Pt2Rect => {
            let v1 = (cpu.gpr[3] >> 16) as u16 as i16;
            let h1 = cpu.gpr[3] as u16 as i16;
            let v2 = (cpu.gpr[4] >> 16) as u16 as i16;
            let h2 = cpu.gpr[4] as u16 as i16;
            if cpu.gpr[5] != 0 && ppc_memory_can_write_bytes(memory, cpu.gpr[5], 8) {
                let _ = ppc_write_rect(
                    memory,
                    cpu.gpr[5],
                    v1.min(v2),
                    h1.min(h2),
                    v1.max(v2),
                    h1.max(h2),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SectRect => {
            // Imaging With QuickDraw (1994), 3-55: SectRect writes the
            // non-empty intersection, otherwise the canonical empty Rect.
            let intersection = ppc_read_rect(memory, cpu.gpr[3])
                .zip(ppc_read_rect(memory, cpu.gpr[4]))
                .map(|(left, right)| {
                    (
                        left.0.max(right.0),
                        left.1.max(right.1),
                        left.2.min(right.2),
                        left.3.min(right.3),
                    )
                });
            let intersects =
                intersection.is_some_and(|(top, left, bottom, right)| top < bottom && left < right);
            let output = intersection.filter(|_| intersects).unwrap_or((0, 0, 0, 0));
            if cpu.gpr[5] != 0 {
                let _ = ppc_write_rect(memory, cpu.gpr[5], output.0, output.1, output.2, output.3);
            }
            Some(PpcImportAction::Return(u32::from(intersects)))
        }
        PpcImportDispatcherTarget::UnionRect => {
            let union = ppc_read_rect(memory, cpu.gpr[3])
                .zip(ppc_read_rect(memory, cpu.gpr[4]))
                .map(|(first, second)| {
                    (
                        first.0.min(second.0),
                        first.1.min(second.1),
                        first.2.max(second.2),
                        first.3.max(second.3),
                    )
                });
            if let Some((top, left, bottom, right)) = union {
                // Imaging With QuickDraw (1994), p. 3-55: UnionRect writes
                // the smallest Rect enclosing both inputs and permits either
                // input to alias the destination.
                let _ = ppc_write_rect(memory, cpu.gpr[5], top, left, bottom, right);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::EqualRect => {
            let equal = ppc_read_rect(memory, cpu.gpr[3])
                .zip(ppc_read_rect(memory, cpu.gpr[4]))
                .is_some_and(|(first, second)| first == second);
            Some(PpcImportAction::Return(u32::from(equal)))
        }
        PpcImportDispatcherTarget::EmptyRect => {
            let empty = ppc_read_rect(memory, cpu.gpr[3])
                .is_some_and(|(top, left, bottom, right)| top >= bottom || left >= right);
            Some(PpcImportAction::Return(u32::from(empty)))
        }
        PpcImportDispatcherTarget::SetPt => {
            let point_ptr = cpu.gpr[3];
            let h = cpu.gpr[4] as u16;
            let v = cpu.gpr[5] as u16;
            if point_ptr != 0 && ppc_memory_can_write_bytes(memory, point_ptr, 4) {
                let _ = memory.write_u16_be(point_ptr, v);
                let _ = memory.write_u16_be(point_ptr + 2, h);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::EqualPt => {
            // Imaging With QuickDraw (1994), p. 2-53: EqualPt returns true
            // only when both the vertical and horizontal coordinates match.
            // A Point occupies one PowerPC parameter word.
            Some(PpcImportAction::Return(u32::from(cpu.gpr[3] == cpu.gpr[4])))
        }
        PpcImportDispatcherTarget::AddPt | PpcImportDispatcherTarget::SubPt => {
            let src_v = (cpu.gpr[3] >> 16) as u16 as i16;
            let src_h = cpu.gpr[3] as u16 as i16;
            let dst = cpu.gpr[4];
            if let Some((dst_v, dst_h)) = memory
                .read_u16_be(dst)
                .zip(memory.read_u16_be(dst.wrapping_add(2)))
                .map(|(v, h)| (v as i16, h as i16))
            {
                // Imaging With QuickDraw (1994), pp. 2-52--2-53: AddPt and
                // SubPt update the destination Point component-by-component.
                let subtract =
                    matches!(binding.dispatcher_target, PpcImportDispatcherTarget::SubPt);
                let new_v = if subtract {
                    dst_v.wrapping_sub(src_v)
                } else {
                    dst_v.wrapping_add(src_v)
                };
                let new_h = if subtract {
                    dst_h.wrapping_sub(src_h)
                } else {
                    dst_h.wrapping_add(src_h)
                };
                let _ = memory.write_u16_be(dst, new_v as u16);
                let _ = memory.write_u16_be(dst.wrapping_add(2), new_h as u16);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::DeltaPoint => {
            // long DeltaPoint(Point ptA, Point ptB): Inside Macintosh Volume I
            // (1985), p. I-475. The high word is ptA.v - ptB.v and the low
            // word is ptA.h - ptB.h, each a separate 16-bit difference.
            let v = ((cpu.gpr[3] >> 16) as u16).wrapping_sub((cpu.gpr[4] >> 16) as u16);
            let h = (cpu.gpr[3] as u16).wrapping_sub(cpu.gpr[4] as u16);
            Some(PpcImportAction::Return((u32::from(v) << 16) | u32::from(h)))
        }
        PpcImportDispatcherTarget::LocalToGlobal => {
            ppc_transform_port_point(memory, current_gworld, cpu.gpr[3], true);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GlobalToLocal => {
            ppc_transform_port_point(memory, current_gworld, cpu.gpr[3], false);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PtInRect => {
            let v = (cpu.gpr[3] >> 16) as u16 as i16;
            let h = cpu.gpr[3] as u16 as i16;
            let rect = ppc_read_rect(memory, cpu.gpr[4]);
            let inside = rect.is_some_and(|(top, left, bottom, right)| {
                v >= top && v < bottom && h >= left && h < right
            });
            if ppc_pt_in_rect_trace_enabled()
                && (120..=220).contains(&v)
                && (300..=390).contains(&h)
            {
                if let Some((top, left, bottom, right)) = rect {
                    eprintln!(
                        "[PPC-PTINRECT] point=({}, {}) rect_ptr=${:08X} rect=({}, {}, {}, {}) inside={}",
                        v, h, cpu.gpr[4], top, left, bottom, right, inside
                    );
                } else {
                    eprintln!(
                        "[PPC-PTINRECT] point=({}, {}) rect_ptr=${:08X} rect=<invalid> inside=false",
                        v, h, cpu.gpr[4]
                    );
                }
            }
            Some(PpcImportAction::Return(u32::from(inside)))
        }
        PpcImportDispatcherTarget::OffsetRect => {
            let rect_ptr = cpu.gpr[3];
            let dh = cpu.gpr[4] as u16 as i16;
            let dv = cpu.gpr[5] as u16 as i16;
            if rect_ptr != 0 && ppc_memory_can_write_bytes(memory, rect_ptr, 8) {
                let _ = ppc_offset_rect(memory, rect_ptr, dh, dv);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::MapRect => {
            ppc_map_rect(memory, cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::MapRgn => {
            ppc_map_rgn(memory, cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::MapPt => {
            ppc_map_pt(memory, cpu.gpr[3], cpu.gpr[4], cpu.gpr[5]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::InsetRect => {
            let rect_ptr = cpu.gpr[3];
            let dh = cpu.gpr[4] as u16 as i16;
            let dv = cpu.gpr[5] as u16 as i16;
            if rect_ptr != 0 && ppc_memory_can_write_bytes(memory, rect_ptr, 8) {
                if let Some((top, left, bottom, right)) = ppc_read_rect(memory, rect_ptr) {
                    let _ = ppc_write_rect(
                        memory,
                        rect_ptr,
                        top.wrapping_add(dv),
                        left.wrapping_add(dh),
                        bottom.wrapping_sub(dv),
                        right.wrapping_sub(dh),
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::MovePortTo => {
            // MovePortTo ($A877)
            // Changes the current port's position relative to its boundary rectangle.
            // PROCEDURE MovePortTo (leftGlobal,topGlobal: INTEGER);
            // Inside Macintosh: Imaging With QuickDraw (1994), pp. 2-46--2-47.
            let port_rect_ptr = current_gworld.wrapping_add(16);
            let Some((port_top, port_left, _, _)) = ppc_read_rect(memory, port_rect_ptr) else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let is_color = memory
                .read_u16_be(current_gworld.wrapping_add(6))
                .is_some_and(|version| version & 0xc000 != 0);
            let bits_rect_ptr = if is_color {
                let pixmap_handle = memory
                    .read_u32_be(current_gworld.wrapping_add(2))
                    .unwrap_or(0);
                if pixmap_handle == 0 {
                    return Some(PpcImportAction::ReturnPreserve);
                }
                let pixmap = memory.read_u32_be(pixmap_handle).unwrap_or(0);
                if pixmap == 0 {
                    return Some(PpcImportAction::ReturnPreserve);
                }
                pixmap.wrapping_add(6)
            } else {
                current_gworld.wrapping_add(8)
            };
            if let Some((bits_top, bits_left, bits_bottom, bits_right)) =
                ppc_read_rect(memory, bits_rect_ptr)
            {
                let new_top = port_top.wrapping_sub(cpu.gpr[4] as u16 as i16);
                let new_left = port_left.wrapping_sub(cpu.gpr[3] as u16 as i16);
                let _ = ppc_write_rect(
                    memory,
                    bits_rect_ptr,
                    new_top,
                    new_left,
                    new_top.wrapping_add(bits_bottom.wrapping_sub(bits_top)),
                    new_left.wrapping_add(bits_right.wrapping_sub(bits_left)),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PortSize => {
            // PortSize ($A876)
            // Resizes the current port rectangle without moving its upper-left corner.
            // PROCEDURE PortSize (width,height: INTEGER);
            // Inside Macintosh: Imaging With QuickDraw (1994), p. 2-46.
            let port_rect_ptr = current_gworld.wrapping_add(16);
            if let Some((top, left, _, _)) = ppc_read_rect(memory, port_rect_ptr) {
                let width = cpu.gpr[3] as u16 as i16;
                let height = cpu.gpr[4] as u16 as i16;
                let _ = ppc_write_rect(
                    memory,
                    port_rect_ptr,
                    top,
                    left,
                    top.wrapping_add(height),
                    left.wrapping_add(width),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::MoveTo => {
            *quickdraw_pen_h = cpu.gpr[3] as u16 as i16;
            *quickdraw_pen_v = cpu.gpr[4] as u16 as i16;
            if let Some(polygon) = ppc_open_polygon(memory, current_gworld) {
                let _ = ppc_record_polygon_point(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                    handles,
                    polygon,
                    *quickdraw_pen_h,
                    *quickdraw_pen_v,
                );
            }
            ppc_sync_gworld_pen(memory, current_gworld, *quickdraw_pen_h, *quickdraw_pen_v);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::Move => {
            *quickdraw_pen_h = quickdraw_pen_h.wrapping_add(cpu.gpr[3] as u16 as i16);
            *quickdraw_pen_v = quickdraw_pen_v.wrapping_add(cpu.gpr[4] as u16 as i16);
            if let Some(polygon) = ppc_open_polygon(memory, current_gworld) {
                let _ = ppc_record_polygon_point(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                    handles,
                    polygon,
                    *quickdraw_pen_h,
                    *quickdraw_pen_v,
                );
            }
            ppc_sync_gworld_pen(memory, current_gworld, *quickdraw_pen_h, *quickdraw_pen_v);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::LineTo
        | PpcImportDispatcherTarget::Line
        | PpcImportDispatcherTarget::StdLine => {
            let (new_h, new_v) = match binding.dispatcher_target {
                PpcImportDispatcherTarget::Line => (
                    quickdraw_pen_h.wrapping_add(cpu.gpr[3] as u16 as i16),
                    quickdraw_pen_v.wrapping_add(cpu.gpr[4] as u16 as i16),
                ),
                // StdLine(Point newPt): a Point is a four-byte record passed by
                // value in one GPR with v in the high half and h in the low half.
                // Imaging With QuickDraw (1994), p. 3-132; PowerPC runtime
                // conventions for composite parameters.
                PpcImportDispatcherTarget::StdLine => {
                    (cpu.gpr[3] as u16 as i16, (cpu.gpr[3] >> 16) as u16 as i16)
                }
                _ => (cpu.gpr[3] as u16 as i16, cpu.gpr[4] as u16 as i16),
            };
            if toolbox_startup.open_region_port == current_gworld {
                ppc_open_region_include_point(toolbox_startup, *quickdraw_pen_h, *quickdraw_pen_v);
                ppc_open_region_include_point(toolbox_startup, new_h, new_v);
            } else if let Some(polygon) = ppc_open_polygon(memory, current_gworld) {
                let _ = ppc_record_polygon_point(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                    handles,
                    polygon,
                    *quickdraw_pen_h,
                    *quickdraw_pen_v,
                );
                let _ = ppc_record_polygon_point(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                    handles,
                    polygon,
                    new_h,
                    new_v,
                );
            } else {
                let pen_mode = memory
                    .read_u16_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_MODE_OFFSET))
                    .unwrap_or(PPC_QD_PEN_MODE_PAT_COPY as u16);
                let _ = ppc_line_to_with_pen_pattern(
                    memory,
                    gworlds,
                    current_gworld,
                    (*quickdraw_pen_h, *quickdraw_pen_v),
                    (new_h, new_v),
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                    *quickdraw_back_color,
                    pen_mode,
                );
            }
            *quickdraw_pen_h = new_h;
            *quickdraw_pen_v = new_v;
            ppc_sync_gworld_pen(memory, current_gworld, new_h, new_v);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PaintRect => {
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] PaintRect tick={} port=${:08X} rect=${:08X} bounds={:?} fore=({:04X},{:04X},{:04X})",
                    tick_count,
                    current_gworld,
                    cpu.gpr[3],
                    ppc_read_rect(memory, cpu.gpr[3]),
                    quickdraw_fore_color.red,
                    quickdraw_fore_color.green,
                    quickdraw_fore_color.blue,
                );
            }
            // Each shape verb below records into an open picture or region
            // first; only its drawing waits on ppc_port_pen_hidden, since
            // OpenRgn hides the pen while it collects the outline.
            if let (Some(commands), Some(rect)) = (
                ppc_open_picture_commands(toolbox_startup, current_gworld),
                ppc_read_rect(memory, cpu.gpr[3]),
            ) {
                pict::recording_push_rect(commands, 0x0031, rect);
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let pattern = ppc_port_pen_pattern(memory, current_gworld);
                let _ = ppc_paint_rect(
                    cpu,
                    memory,
                    gworlds,
                    current_gworld,
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                    *quickdraw_back_color,
                    &pattern,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::EraseRect => {
            if ppc_hle_trace_enabled() {
                eprintln!(
                    "[PPC-TRACE] EraseRect tick={} port=${:08X} rect=${:08X} bounds={:?}",
                    tick_count,
                    current_gworld,
                    cpu.gpr[3],
                    ppc_read_rect(memory, cpu.gpr[3]),
                );
            }
            crate::quickdraw::routines::erase_rect(
                &mut PpcQuickDrawRoutines {
                    memory,
                    gworlds,
                    port: current_gworld,
                    toolbox_startup,
                    fore: (
                        *quickdraw_fore_color,
                        quickdraw_fore_indices.get(&current_gworld).copied(),
                    ),
                    back_color: *quickdraw_back_color,
                },
                cpu.gpr[3],
            );
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::InvertRect => {
            if !ppc_port_pen_hidden(memory, current_gworld) {
                let _ = ppc_invert_rect(cpu, memory, gworlds, current_gworld);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FrameRect => {
            if toolbox_startup.open_region_port == current_gworld {
                ppc_open_region_include_rect(toolbox_startup, memory, cpu.gpr[3]);
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let pen = PpcPatternPen::for_port(
                    memory,
                    gworlds,
                    current_gworld,
                    (
                        *quickdraw_fore_color,
                        quickdraw_fore_indices.get(&current_gworld).copied(),
                    ),
                    *quickdraw_back_color,
                );
                if let Some(pen) = pen {
                    if let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) {
                        let _ = ppc_frame_rect_with_pattern_pen(
                            memory,
                            gworlds,
                            current_gworld,
                            rect,
                            &pen,
                        );
                    }
                    return Some(PpcImportAction::ReturnPreserve);
                }
                let _ = ppc_frame_rect_with_pen_mode(
                    cpu,
                    memory,
                    gworlds,
                    current_gworld,
                    (
                        *quickdraw_fore_color,
                        quickdraw_fore_indices.get(&current_gworld).copied(),
                    ),
                    (
                        *quickdraw_back_color,
                        toolbox_startup
                            .quickdraw_back_indices
                            .get(&current_gworld)
                            .copied(),
                    ),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FillRect => {
            if let Some(rect) = ppc_read_rect(memory, cpu.gpr[3])
                .filter(|_| !ppc_port_pen_hidden(memory, current_gworld))
            {
                let fore = (
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                );
                let mut pattern = [0u8; 8];
                if memory.read_bytes_into(cpu.gpr[4], &mut pattern).is_some() {
                    let back = (
                        *quickdraw_back_color,
                        toolbox_startup
                            .quickdraw_back_indices
                            .get(&current_gworld)
                            .copied(),
                    );
                    let _ =
                        ppc_fill_rect(memory, gworlds, current_gworld, rect, pattern, fore, back);
                } else {
                    let _ = ppc_paint_rect_bounds(
                        memory,
                        gworlds,
                        current_gworld,
                        rect,
                        fore.0,
                        fore.1,
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FillCRect => {
            if let Some(rect) = ppc_read_rect(memory, cpu.gpr[3])
                .filter(|_| !ppc_port_pen_hidden(memory, current_gworld))
            {
                let pp_handle = cpu.gpr[4];
                let _ = ppc_fill_color_rect(
                    memory,
                    gworlds,
                    current_gworld,
                    rect,
                    pp_handle,
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                    *quickdraw_back_color,
                    None,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FrameOval
        | PpcImportDispatcherTarget::PaintOval
        | PpcImportDispatcherTarget::EraseOval => {
            if toolbox_startup.open_region_port == current_gworld {
                if binding.dispatcher_target == PpcImportDispatcherTarget::FrameOval {
                    if let Some((top, left, bottom, right)) = ppc_read_rect(memory, cpu.gpr[3]) {
                        let rows = TrapDispatcher::compute_oval_spans(
                            right.saturating_sub(left),
                            bottom.saturating_sub(top),
                        )
                        .into_iter()
                        .map(|(row_left, row_right)| {
                            vec![
                                left.saturating_add(row_left),
                                left.saturating_add(row_right),
                            ]
                        })
                        .collect();
                        ppc_open_region_include_rows(toolbox_startup, top, rows);
                    }
                } else {
                    ppc_open_region_include_rect(toolbox_startup, memory, cpu.gpr[3]);
                }
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let color = if matches!(
                    binding.dispatcher_target,
                    PpcImportDispatcherTarget::EraseOval
                ) {
                    *quickdraw_back_color
                } else {
                    *quickdraw_fore_color
                };
                let frame = binding.dispatcher_target == PpcImportDispatcherTarget::FrameOval;
                let pen = frame
                    .then(|| {
                        PpcPatternPen::for_port(
                            memory,
                            gworlds,
                            current_gworld,
                            (
                                *quickdraw_fore_color,
                                quickdraw_fore_indices.get(&current_gworld).copied(),
                            ),
                            *quickdraw_back_color,
                        )
                    })
                    .flatten();
                let _ = ppc_draw_oval(
                    memory,
                    gworlds,
                    current_gworld,
                    cpu.gpr[3],
                    color,
                    (!matches!(
                        binding.dispatcher_target,
                        PpcImportDispatcherTarget::EraseOval
                    ))
                    .then(|| quickdraw_fore_indices.get(&current_gworld).copied())
                    .flatten(),
                    frame,
                    pen.as_ref(),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QuickDrawShape(PpcQuickDrawShapeOperation::FillOval) => {
            // Inside Macintosh: Imaging With QuickDraw (FillOval): fills the
            // oval inscribed in the rectangle with a bit pattern, row by row
            // through the same pattern fill FillRect uses.
            let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let mut pattern = [0u8; 8];
            if memory.read_bytes_into(cpu.gpr[4], &mut pattern).is_none() {
                return Some(PpcImportAction::ReturnPreserve);
            }
            let (top, left, bottom, right) = rect;
            let rows = TrapDispatcher::compute_oval_spans(
                right.saturating_sub(left),
                bottom.saturating_sub(top),
            );
            if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                pict::recording_push_word(commands, 0x000A); // FillPat
                commands.extend_from_slice(&pattern);
                pict::recording_push_rect(commands, 0x0054, rect); // fillOval
            } else if toolbox_startup.open_region_port == current_gworld {
                let rows = rows
                    .into_iter()
                    .map(|(row_left, row_right)| {
                        vec![
                            left.saturating_add(row_left),
                            left.saturating_add(row_right),
                        ]
                    })
                    .collect();
                ppc_open_region_include_rows(toolbox_startup, top, rows);
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let fore = (
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                );
                let back = (
                    *quickdraw_back_color,
                    toolbox_startup
                        .quickdraw_back_indices
                        .get(&current_gworld)
                        .copied(),
                );
                for (row, (row_left, row_right)) in rows.into_iter().enumerate() {
                    let y = top.saturating_add(row as i16);
                    let _ = ppc_fill_rect(
                        memory,
                        gworlds,
                        current_gworld,
                        (
                            y,
                            left.saturating_add(row_left),
                            y.saturating_add(1),
                            left.saturating_add(row_right),
                        ),
                        pattern,
                        fore,
                        back,
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QuickDrawShape(PpcQuickDrawShapeOperation::InvertOval) => {
            // Imaging With QuickDraw (1994), p. 3-78: InvertOval complements
            // the pixels of the oval and ignores the pen. Pictures record it
            // as invertOval ($0053).
            if let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) {
                let rows = ppc_oval_rows(rect);
                if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                    pict::recording_push_rect(commands, 0x0053, rect);
                } else if toolbox_startup.open_region_port == current_gworld {
                    ppc_open_region_include_rows(toolbox_startup, rect.0, rows);
                } else {
                    let _ = ppc_invert_rows(memory, gworlds, current_gworld, rect.0, rows);
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QuickDrawShape(
            operation @ (PpcQuickDrawShapeOperation::FillCOval
            | PpcQuickDrawShapeOperation::FillCRoundRect),
        ) => {
            // Imaging With QuickDraw (1994), pp. 4-75--4-76: fill the shape
            // with the given pixel pattern in patCopy mode. Like FillCRect,
            // this does not record into an open picture.
            let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let (rows, pattern) = if operation == PpcQuickDrawShapeOperation::FillCOval {
                (ppc_oval_rows(rect), cpu.gpr[4])
            } else {
                (
                    ppc_round_rect_rows(rect, cpu.gpr[4] as u16 as i16, cpu.gpr[5] as u16 as i16),
                    cpu.gpr[6],
                )
            };
            if toolbox_startup.open_region_port == current_gworld {
                ppc_open_region_include_rows(toolbox_startup, rect.0, rows);
            } else if pattern != 0 {
                let _ = ppc_fill_color_rows(
                    memory,
                    gworlds,
                    current_gworld,
                    rect.0,
                    rows,
                    pattern,
                    (
                        *quickdraw_fore_color,
                        quickdraw_fore_indices.get(&current_gworld).copied(),
                    ),
                    (
                        *quickdraw_back_color,
                        toolbox_startup
                            .quickdraw_back_indices
                            .get(&current_gworld)
                            .copied(),
                    ),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QuickDrawShape(
            operation @ (PpcQuickDrawShapeOperation::EraseArc
            | PpcQuickDrawShapeOperation::InvertArc
            | PpcQuickDrawShapeOperation::FillArc
            | PpcQuickDrawShapeOperation::FillCArc),
        ) => {
            // Imaging With QuickDraw (1994), pp. 3-73--3-77: wedges of the
            // oval with 0 at 12 o'clock and positive angles clockwise. Arcs
            // never add to a region being recorded.
            if toolbox_startup.open_region_port == current_gworld {
                return Some(PpcImportAction::ReturnPreserve);
            }
            let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let angles = (cpu.gpr[4] as u16 as i16, cpu.gpr[5] as u16 as i16);
            let pattern = match operation {
                PpcQuickDrawShapeOperation::EraseArc => Some(ppc_quickdraw_background_pattern(
                    memory,
                    current_gworld,
                    toolbox_startup.port_back_pattern(current_gworld),
                )),
                PpcQuickDrawShapeOperation::FillArc => {
                    let mut pattern = [0u8; 8];
                    if memory.read_bytes_into(cpu.gpr[6], &mut pattern).is_none() {
                        return Some(PpcImportAction::ReturnPreserve);
                    }
                    Some(pattern)
                }
                _ => None,
            };
            let opcode = match operation {
                PpcQuickDrawShapeOperation::EraseArc => Some(0x0062),
                PpcQuickDrawShapeOperation::InvertArc => Some(0x0063),
                PpcQuickDrawShapeOperation::FillArc => Some(0x0064),
                _ => None,
            };
            if let (Some(opcode), Some(commands)) = (
                opcode,
                ppc_open_picture_commands(toolbox_startup, current_gworld),
            ) {
                if operation == PpcQuickDrawShapeOperation::FillArc {
                    pict::recording_push_word(commands, 0x000A); // FillPat
                    commands.extend_from_slice(&pattern.unwrap_or([0; 8]));
                }
                pict::recording_push_rect(commands, opcode, rect);
                pict::recording_push_word(commands, angles.0 as u16);
                pict::recording_push_word(commands, angles.1 as u16);
                return Some(PpcImportAction::ReturnPreserve);
            }
            let Some((top, rows)) =
                ppc_arc_rows(memory, gworlds, current_gworld, rect, angles)
            else {
                return Some(PpcImportAction::ReturnPreserve);
            };
            let fore = (
                *quickdraw_fore_color,
                quickdraw_fore_indices.get(&current_gworld).copied(),
            );
            let back = (
                *quickdraw_back_color,
                toolbox_startup
                    .quickdraw_back_indices
                    .get(&current_gworld)
                    .copied(),
            );
            match (operation, pattern) {
                (PpcQuickDrawShapeOperation::InvertArc, _) => {
                    let _ = ppc_invert_rows(memory, gworlds, current_gworld, top, rows);
                }
                (PpcQuickDrawShapeOperation::FillCArc, _) => {
                    if cpu.gpr[6] != 0 {
                        let _ = ppc_fill_color_rows(
                            memory,
                            gworlds,
                            current_gworld,
                            top,
                            rows,
                            cpu.gpr[6],
                            fore,
                            back,
                        );
                    }
                }
                (_, Some(pattern)) => {
                    let _ = ppc_fill_mono_rows(
                        memory,
                        gworlds,
                        current_gworld,
                        top,
                        rows,
                        pattern,
                        fore,
                        back,
                    );
                }
                _ => {}
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QuickDrawShape(PpcQuickDrawShapeOperation::FrameArc) => {
            // Inside Macintosh: Imaging With QuickDraw (FrameArc): draws the
            // arc of the oval's outline with the pen; arcs are not added to
            // a region being recorded.
            if toolbox_startup.open_region_port != current_gworld
                && !ppc_port_pen_hidden(memory, current_gworld)
            {
                let pen = PpcPatternPen::for_port(
                    memory,
                    gworlds,
                    current_gworld,
                    (
                        *quickdraw_fore_color,
                        quickdraw_fore_indices.get(&current_gworld).copied(),
                    ),
                    *quickdraw_back_color,
                );
                let _ = ppc_draw_arc(
                    memory,
                    gworlds,
                    current_gworld,
                    cpu.gpr[3],
                    (cpu.gpr[4] as u16 as i16, cpu.gpr[5] as u16 as i16),
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                    true,
                    pen.as_ref(),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::QuickDrawShape(
            operation @ (PpcQuickDrawShapeOperation::StdRect | PpcQuickDrawShapeOperation::StdRgn),
        ) => {
            // Inside Macintosh: Imaging With QuickDraw (StdRect, StdRgn): the
            // standard bottlenecks take a GrafVerb (frame, paint, erase,
            // invert, fill) and the shape, and do what the matching
            // FrameRect/PaintRect/... call does. fill uses the port's own
            // fill pattern: fillPixPat (+62) in a colour port, fillPat (+40)
            // in a basic GrafPort.
            let region = operation == PpcQuickDrawShapeOperation::StdRgn;
            let color_port = memory
                .read_u16_be(current_gworld.wrapping_add(6))
                .is_some_and(|version| version & 0xc000 == 0xc000);
            let fill_pixpat = if color_port {
                memory
                    .read_u32_be(current_gworld.wrapping_add(62))
                    .unwrap_or(0)
            } else {
                0
            };
            let target = match (cpu.gpr[3] as u8, region) {
                (0, false) => PpcImportDispatcherTarget::FrameRect,
                (1, false) => PpcImportDispatcherTarget::PaintRect,
                (2, false) => PpcImportDispatcherTarget::EraseRect,
                (3, false) => PpcImportDispatcherTarget::InvertRect,
                (4, false) if fill_pixpat != 0 => PpcImportDispatcherTarget::FillCRect,
                (4, false) if color_port => PpcImportDispatcherTarget::PaintRect,
                (4, false) => PpcImportDispatcherTarget::FillRect,
                (0, true) => PpcImportDispatcherTarget::FrameRgn,
                (1, true) => PpcImportDispatcherTarget::PaintRgn,
                (2, true) => PpcImportDispatcherTarget::EraseRgn,
                (3, true) => PpcImportDispatcherTarget::InvertRgn,
                (4, true) if fill_pixpat != 0 => PpcImportDispatcherTarget::FillCRgn,
                (4, true) if color_port => PpcImportDispatcherTarget::PaintRgn,
                (4, true) => PpcImportDispatcherTarget::FillRgn,
                _ => return Some(PpcImportAction::ReturnPreserve),
            };
            cpu.gpr[3] = cpu.gpr[4];
            cpu.gpr[4] = if color_port {
                fill_pixpat
            } else {
                current_gworld.wrapping_add(40)
            };
            let redirected = PpcImportBinding {
                dispatcher_target: target,
                ..binding.clone()
            };
            dispatch_quickdraw_import(PpcQuickDrawDispatchContext {
                binding: &redirected,
                cpu,
                memory,
                process_memory_manager,
                heap_cursor,
                last_mem_error,
                handles,
                gworlds,
                tick_count,
                current_gworld,
                current_gdevice,
                quickdraw_op_colors,
                quickdraw_hilite_colors,
                screen_clut,
                color_manager_clut,
                quickdraw_fore_color,
                quickdraw_fore_indices,
                quickdraw_back_color,
                quickdraw_pen_h,
                quickdraw_pen_v,
                toolbox_startup,
            })
        }
        PpcImportDispatcherTarget::PaintArc => {
            if toolbox_startup.open_region_port == current_gworld {
                ppc_open_region_include_rect(toolbox_startup, memory, cpu.gpr[3]);
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let _ = ppc_paint_arc(
                    memory,
                    gworlds,
                    current_gworld,
                    cpu.gpr[3],
                    cpu.gpr[4] as u16 as i16,
                    cpu.gpr[5] as u16 as i16,
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::InvertRoundRect => {
            // Inside Macintosh Volume I, I-178: InvertRoundRect complements the
            // pixels inside the rounded rectangle, like InvertRect does for
            // a plain rectangle. Pictures record it as invertRRect ($0043).
            if let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) {
                let oval_width = cpu.gpr[4] as u16 as i16;
                let oval_height = cpu.gpr[5] as u16 as i16;
                let shape = Rect {
                    top: rect.0,
                    left: rect.1,
                    bottom: rect.2,
                    right: rect.3,
                };
                if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                    pict::recording_push_round_rect(
                        commands,
                        0x0043,
                        rect,
                        oval_width,
                        oval_height,
                    );
                } else if toolbox_startup.open_region_port == current_gworld {
                    let rows = TrapDispatcher::compute_rrect_spans(&shape, oval_width, oval_height)
                        .into_iter()
                        .map(|(left, right)| vec![left, right])
                        .collect();
                    ppc_open_region_include_rows(toolbox_startup, rect.0, rows);
                } else if !ppc_port_pen_hidden(memory, current_gworld) {
                    for (row, (left, right)) in
                        TrapDispatcher::compute_rrect_spans(&shape, oval_width, oval_height)
                            .into_iter()
                            .enumerate()
                    {
                        let top = rect.0.saturating_add(row as i16);
                        let _ = ppc_invert_rect_bounds(
                            memory,
                            gworlds,
                            current_gworld,
                            (top, left, top.saturating_add(1), right),
                        );
                    }
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::EraseRoundRect => {
            if let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) {
                let oval_width = cpu.gpr[4] as u16 as i16;
                let oval_height = cpu.gpr[5] as u16 as i16;
                if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                    pict::recording_push_round_rect(
                        commands,
                        0x0042,
                        rect,
                        oval_width,
                        oval_height,
                    );
                } else if toolbox_startup.open_region_port == current_gworld {
                    let shape = Rect {
                        top: rect.0,
                        left: rect.1,
                        bottom: rect.2,
                        right: rect.3,
                    };
                    let rows = TrapDispatcher::compute_rrect_spans(&shape, oval_width, oval_height)
                        .into_iter()
                        .map(|(left, right)| vec![left, right])
                        .collect();
                    ppc_open_region_include_rows(toolbox_startup, rect.0, rows);
                } else if !ppc_port_pen_hidden(memory, current_gworld) {
                    ppc_erase_round_rect(
                        memory,
                        gworlds,
                        current_gworld,
                        rect,
                        oval_width,
                        oval_height,
                        *quickdraw_fore_color,
                        *quickdraw_back_color,
                        toolbox_startup,
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FillRoundRect => {
            if let Some(rect) = ppc_read_rect(memory, cpu.gpr[3]) {
                let oval_width = cpu.gpr[4] as u16 as i16;
                let oval_height = cpu.gpr[5] as u16 as i16;
                let mut pattern = [0u8; 8];
                if memory.read_bytes_into(cpu.gpr[6], &mut pattern).is_none() {
                    return Some(PpcImportAction::ReturnPreserve);
                }
                if let Some(commands) = ppc_open_picture_commands(toolbox_startup, current_gworld) {
                    pict::recording_push_word(commands, 0x000A); // FillPat
                    commands.extend_from_slice(&pattern);
                    pict::recording_push_round_rect(
                        commands,
                        0x0044,
                        rect,
                        oval_width,
                        oval_height,
                    );
                } else if toolbox_startup.open_region_port == current_gworld {
                    let shape = Rect {
                        top: rect.0,
                        left: rect.1,
                        bottom: rect.2,
                        right: rect.3,
                    };
                    let rows = TrapDispatcher::compute_rrect_spans(&shape, oval_width, oval_height)
                        .into_iter()
                        .map(|(left, right)| vec![left, right])
                        .collect();
                    ppc_open_region_include_rows(toolbox_startup, rect.0, rows);
                } else if !ppc_port_pen_hidden(memory, current_gworld) {
                    ppc_fill_round_rect(
                        memory,
                        gworlds,
                        current_gworld,
                        rect,
                        oval_width,
                        oval_height,
                        *quickdraw_fore_color,
                        *quickdraw_back_color,
                        pattern,
                        toolbox_startup
                            .quickdraw_back_indices
                            .get(&current_gworld)
                            .copied(),
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FrameRoundRect | PpcImportDispatcherTarget::PaintRoundRect => {
            let paint = matches!(
                binding.dispatcher_target,
                PpcImportDispatcherTarget::PaintRoundRect
            );
            if let (Some(commands), Some(rect)) = (
                ppc_open_picture_commands(toolbox_startup, current_gworld),
                ppc_read_rect(memory, cpu.gpr[3]),
            ) {
                pict::recording_push_round_rect(
                    commands,
                    if paint { 0x0041 } else { 0x0040 },
                    rect,
                    cpu.gpr[4] as u16 as i16,
                    cpu.gpr[5] as u16 as i16,
                );
            } else if toolbox_startup.open_region_port == current_gworld {
                if let Some((top, left, bottom, right)) = ppc_read_rect(memory, cpu.gpr[3]) {
                    let rect = Rect {
                        top,
                        left,
                        bottom,
                        right,
                    };
                    let rows = TrapDispatcher::compute_rrect_spans(
                        &rect,
                        cpu.gpr[4] as u16 as i16,
                        cpu.gpr[5] as u16 as i16,
                    )
                    .into_iter()
                    .map(|(row_left, row_right)| vec![row_left, row_right])
                    .collect();
                    ppc_open_region_include_rows(toolbox_startup, top, rows);
                }
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let explicit_index = quickdraw_fore_indices.get(&current_gworld).copied();
                if paint {
                    let _ = ppc_paint_round_rect(
                        cpu,
                        memory,
                        gworlds,
                        current_gworld,
                        *quickdraw_fore_color,
                        explicit_index,
                    );
                } else {
                    let pen = PpcPatternPen::for_port(
                        memory,
                        gworlds,
                        current_gworld,
                        (
                            *quickdraw_fore_color,
                            quickdraw_fore_indices.get(&current_gworld).copied(),
                        ),
                        *quickdraw_back_color,
                    );
                    let _ = ppc_frame_round_rect(
                        cpu,
                        memory,
                        gworlds,
                        current_gworld,
                        *quickdraw_fore_color,
                        explicit_index,
                        pen.as_ref(),
                    );
                }
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FrameRgn => {
            if toolbox_startup.open_region_port == current_gworld {
                ppc_open_region_include_region(toolbox_startup, memory, cpu.gpr[3]);
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let pen = PpcPatternPen::for_port(
                    memory,
                    gworlds,
                    current_gworld,
                    (
                        *quickdraw_fore_color,
                        quickdraw_fore_indices.get(&current_gworld).copied(),
                    ),
                    *quickdraw_back_color,
                );
                let _ = ppc_frame_region(
                    memory,
                    gworlds,
                    current_gworld,
                    cpu.gpr[3],
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                    pen.as_ref(),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::EraseRgn => {
            // EraseRgn fills the region with the port's background colour.
            if !ppc_port_pen_hidden(memory, current_gworld) {
                let _ = ppc_paint_region(
                    memory,
                    gworlds,
                    current_gworld,
                    cpu.gpr[3],
                    *quickdraw_back_color,
                    None,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PaintRgn => {
            if toolbox_startup.open_region_port == current_gworld {
                ppc_open_region_include_region(toolbox_startup, memory, cpu.gpr[3]);
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let _ = ppc_paint_region(
                    memory,
                    gworlds,
                    current_gworld,
                    cpu.gpr[3],
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FillRgn => {
            if toolbox_startup.open_region_port == current_gworld {
                ppc_open_region_include_region(toolbox_startup, memory, cpu.gpr[3]);
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let rgn_handle = cpu.gpr[3];
                let pat_ptr = cpu.gpr[4];
                let pat = if pat_ptr != 0 {
                    let mut p = [0u8; 8];
                    for (i, b) in p.iter_mut().enumerate() {
                        *b = memory.read_u8(pat_ptr + i as u32).unwrap_or(0xFF);
                    }
                    Some(p)
                } else {
                    None
                };
                let _ = ppc_fill_region_with_mono_pattern(
                    memory,
                    gworlds,
                    current_gworld,
                    rgn_handle,
                    pat,
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                    *quickdraw_back_color,
                    None,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::FillCRgn => {
            if toolbox_startup.open_region_port == current_gworld {
                ppc_open_region_include_region(toolbox_startup, memory, cpu.gpr[3]);
            } else if !ppc_port_pen_hidden(memory, current_gworld) {
                let rgn_handle = cpu.gpr[3];
                let pp_handle = cpu.gpr[4];
                let _ = ppc_fill_color_region(
                    memory,
                    gworlds,
                    current_gworld,
                    rgn_handle,
                    pp_handle,
                    *quickdraw_fore_color,
                    quickdraw_fore_indices.get(&current_gworld).copied(),
                    *quickdraw_back_color,
                    None,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::InvertRgn => {
            if !ppc_port_pen_hidden(memory, current_gworld) {
                let _ = ppc_invert_region(memory, gworlds, current_gworld, cpu.gpr[3]);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetPen => {
            if cpu.gpr[3] != 0 {
                // Inside Macintosh: Imaging With QuickDraw (1994), p. 3-44:
                // GetPen returns the current graphics port's pnLoc in local coordinates.
                let (h, v) = ppc_gworld_pen(memory, current_gworld)
                    .unwrap_or((*quickdraw_pen_h, *quickdraw_pen_v));
                let _ = memory.write_u16_be(cpu.gpr[3], v as u16);
                let _ = memory.write_u16_be(cpu.gpr[3] + 2, h as u16);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::HidePen | PpcImportDispatcherTarget::ShowPen => {
            let address = current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_VIS_OFFSET);
            if current_gworld != 0 && ppc_memory_can_write_bytes(memory, address, 2) {
                let visibility = memory.read_u16_be(address).unwrap_or(0) as i16;
                let visibility = if matches!(
                    binding.dispatcher_target,
                    PpcImportDispatcherTarget::HidePen
                ) {
                    visibility.wrapping_sub(1)
                } else {
                    visibility.wrapping_add(1)
                };
                let _ = memory.write_u16_be(address, visibility as u16);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PenSize => {
            ppc_set_pen_size(cpu, memory, current_gworld);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PenMode => {
            if ppc_memory_can_write_bytes(
                memory,
                current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_MODE_OFFSET),
                2,
            ) {
                let _ = memory.write_u16_be(
                    current_gworld.wrapping_add(PPC_CGRAF_PORT_PN_MODE_OFFSET),
                    cpu.gpr[3] as u16,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PenNormal => {
            ppc_set_pen_normal(memory, current_gworld);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::PenPixPat => {
            // Imaging With QuickDraw (1994), 4-67 through 4-68: the PixPat
            // handle is installed directly into the color port's pnPixPat.
            if cpu.gpr[3] != 0 && current_gworld != 0 {
                let _ = memory.write_u32_be(current_gworld.wrapping_add(58), cpu.gpr[3]);
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::GetPenState => {
            ppc_get_pen_state(memory, current_gworld, cpu.gpr[3]);
            Some(PpcImportAction::ReturnPreserve)
        }
        PpcImportDispatcherTarget::SetPenState => {
            if let Some(pen) = ppc_set_pen_state(memory, current_gworld, cpu.gpr[3]) {
                (*quickdraw_pen_h, *quickdraw_pen_v) = pen.location;
                ppc_install_port_pen_pattern(
                    memory,
                    process_memory_manager,
                    heap_cursor,
                    last_mem_error,
                    &mut toolbox_startup.quickdraw_pen_pixpats,
                    current_gworld,
                    pen.pattern,
                );
            }
            Some(PpcImportAction::ReturnPreserve)
        }
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpcQuickDrawShapeOperation {
    /// FillOval(const Rect *, const Pattern *)
    FillOval,
    /// InvertOval(const Rect *)
    InvertOval,
    /// FillCOval(const Rect *, PixPatHandle)
    FillCOval,
    /// FillCRoundRect(const Rect *, short ovalWidth, short ovalHeight, PixPatHandle)
    FillCRoundRect,
    /// EraseArc(const Rect *, short startAngle, short arcAngle)
    EraseArc,
    /// InvertArc(const Rect *, short startAngle, short arcAngle)
    InvertArc,
    /// FillArc(const Rect *, short startAngle, short arcAngle, const Pattern *)
    FillArc,
    /// FillCArc(const Rect *, short startAngle, short arcAngle, PixPatHandle)
    FillCArc,
    /// FrameArc(const Rect *, short startAngle, short arcAngle)
    FrameArc,
    /// StdRect(GrafVerb, const Rect *)
    StdRect,
    /// StdRgn(GrafVerb, RgnHandle)
    StdRgn,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PpcQuickDrawCompatibilityOperation {
    IsPortBuffered,
    IsPortBufferDirty,
    FlushPortBuffer,
    AnimateEntry,
    AnimatePalette,
    BackPat,
    BackPixPat,
    ClosePicture,
    CopyDeepMask,
    CopyMask,
    CopyPalette,
    CopyPixPat,
    Ctab2Palette,
    DisposeGDevice,
    DisposePalette,
    DisposePixPat,
    Exp1To3,
    Exp1To6,
    GetCPixel,
    GetPixel,
    SeedFill,
    CalcMask,
    GetEntryColor,
    GetEntryUsage,
    GetItemIcon,
    GetItemStyle,
    GetNewPalette,
    NewGDevice,
    MakeRGBPat,
    NewPalette,
    NewPixPat,
    OpenPicture,
    Palette2Ctab,
    PenPat,
    PlotIcon,
    ScrollRect,
    SetCPixel,
    SetEntryColor,
    SetEntryUsage,
    SetItemIcon,
    SetItemStyle,
    SetStdCProcs,
    SetStdProcs,
}

/// The part of `rect` that ScrollRect moves, in port coordinates: its
/// bounding box and the horizontal spans of each row.
fn ppc_scroll_source_region(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    port: u32,
    rect: (i16, i16, i16, i16),
) -> Option<((i16, i16, i16, i16), Vec<Vec<i16>>)> {
    let bound = |origin: i16, size: usize| {
        ppc_i32_to_i16_saturating(i32::from(origin) + i32::try_from(size).unwrap_or(i32::MAX / 2))
    };
    let front = surface.front_buffer;
    let clipped = [
        rect.0.max(surface.top),
        rect.1.max(surface.left),
        rect.2.min(bound(surface.top, front.height as usize)),
        rect.3.min(bound(surface.left, front.width as usize)),
    ];
    if clipped[0] >= clipped[2] || clipped[1] >= clipped[3] {
        return None;
    }
    let mut storage = vec![0, 10];
    for value in clipped {
        storage.extend_from_slice(&value.to_be_bytes());
    }
    for offset in [
        PPC_CGRAF_PORT_VIS_RGN_OFFSET,
        PPC_CGRAF_PORT_CLIP_RGN_OFFSET,
    ] {
        let region = memory
            .read_u32_be(port.wrapping_add(offset))
            .and_then(|handle| ppc_region_storage(memory, handle));
        if let Some(region) = region {
            storage =
                ppc_region_storage_boolean(&storage, &region, PpcRegionBooleanOp::Intersection)
                    .ok()?;
        }
    }
    let bbox = ppc_region_storage_bbox(&storage)?;
    let rows = ppc_region_rows_for_band(&storage, bbox.0, bbox.2)?;
    Some((bbox, rows))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_erase_round_rect(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect: (i16, i16, i16, i16),
    oval_width: i16,
    oval_height: i16,
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
    toolbox_startup: &PpcToolboxStartupState,
) {
    let pattern = ppc_quickdraw_background_pattern(
        memory,
        current_gworld,
        toolbox_startup.port_back_pattern(current_gworld),
    );
    ppc_fill_round_rect(
        memory,
        gworlds,
        current_gworld,
        rect,
        oval_width,
        oval_height,
        fore_color,
        back_color,
        pattern,
        toolbox_startup
            .quickdraw_back_indices
            .get(&current_gworld)
            .copied(),
    );
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_fill_round_rect(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    rect: (i16, i16, i16, i16),
    oval_width: i16,
    oval_height: i16,
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
    pattern: [u8; 8],
    explicit_back_index: Option<u8>,
) {
    // Fill and erase use patCopy without changing the pen. Compute the
    // original rounded shape before clipping it to the destination regions.
    let Some(surface) = ppc_live_quickdraw_surface(memory, gworlds, current_gworld) else {
        return;
    };
    let shape = Rect {
        top: rect.0,
        left: rect.1,
        bottom: rect.2,
        right: rect.3,
    };
    let rows = TrapDispatcher::compute_rrect_spans(&shape, oval_width, oval_height);
    let (fore_color, back_color) =
        ppc_port_rgb_colors(memory, current_gworld).unwrap_or((fore_color, back_color));
    let vis = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_VIS_RGN_OFFSET))
        .and_then(|handle| ppc_region_storage(memory, handle));
    let clip = memory
        .read_u32_be(current_gworld.wrapping_add(PPC_CGRAF_PORT_CLIP_RGN_OFFSET))
        .and_then(|handle| ppc_region_storage(memory, handle));
    for (row, (left, right)) in rows.into_iter().enumerate() {
        let (x0, y) = surface.local_point((i32::from(left), i32::from(rect.0) + row as i32));
        let (x1, _) = surface.local_point((i32::from(right), i32::from(rect.0) + row as i32));
        if y < 0 || y >= surface.front_buffer.height as i32 {
            continue;
        }
        for x in x0.max(0)..x1.min(surface.front_buffer.width as i32) {
            if !ppc_local_point_in_port_regions(surface, (x, y), vis.as_deref(), clip.as_deref()) {
                continue;
            }
            if let Some(pixel) = ppc_quickdraw_surface_background_pixel(
                memory,
                surface,
                (x, y),
                fore_color,
                back_color,
                explicit_back_index,
                pattern,
            ) {
                let _ = ppc_quickdraw_write_raw_pixel(memory, surface.front_buffer, (x, y), pixel);
            }
        }
    }
}

pub(super) fn ppc_quickdraw_background_pattern(
    memory: &mut PpcSectionMem,
    current_gworld: u32,
    fallback: [u8; 8],
) -> [u8; 8] {
    // A color port's bkPixPat field is at the same offset as documented by
    // Color QuickDraw. Its pat1Data member remains the required monochrome
    // fallback for one-bit patterns and for destinations without a usable
    // pixel map (Inside Macintosh: Imaging With QuickDraw, pp. 4-80--4-82).
    let Some(pattern_handle) = memory
        .read_u32_be(current_gworld.wrapping_add(32))
        .filter(|handle| *handle != 0)
    else {
        return fallback;
    };
    let Some(pattern_ptr) = memory.read_u32_be(pattern_handle).filter(|ptr| *ptr != 0) else {
        return fallback;
    };
    let mut pattern = [0u8; 8];
    memory
        .read_bytes_into(pattern_ptr.wrapping_add(20), &mut pattern)
        .is_some()
        .then_some(pattern)
        .unwrap_or(fallback)
}

pub(super) fn ppc_quickdraw_surface_background_pixel(
    memory: &mut PpcSectionMem,
    surface: PpcQuickDrawSurface,
    local_point: (i32, i32),
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
    explicit_back_index: Option<u8>,
    pattern: [u8; 8],
) -> Option<u16> {
    let (x, y) = local_point;
    let global_x = i32::from(surface.left).checked_add(x)?;
    let global_y = i32::from(surface.top).checked_add(y)?;
    let row = pattern[global_y.rem_euclid(8) as usize];
    let is_foreground = row & (0x80 >> (global_x.rem_euclid(8) as u8)) != 0;
    if is_foreground {
        ppc_quickdraw_surface_fore_pixel(memory, surface, fore_color, None)
    } else {
        ppc_quickdraw_surface_fore_pixel(memory, surface, back_color, explicit_back_index)
    }
}

/// The port's text attributes and colors as the first commands of a picture,
/// which replays from default attributes and not from those of its port
/// (Imaging With QuickDraw, 1994, Appendix A).
fn ppc_picture_opening_state(
    memory: &mut PpcSectionMem,
    port: u32,
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
) -> Vec<u8> {
    let mut word = |offset| memory.read_u16_be(port.wrapping_add(offset)).unwrap_or(0);
    let (mode, size) = (
        word(PPC_CGRAF_PORT_TX_MODE_OFFSET),
        word(PPC_CGRAF_PORT_TX_SIZE_OFFSET),
    );
    let mut commands = Vec::new();
    for (opcode, value) in [
        (0x0003, ppc_current_text_font(memory, port) as u16),
        (0x0004, u16::from(ppc_current_text_style(memory, port)) << 8),
        (0x0005, mode),
        (0x000D, size),
    ] {
        pict::recording_push_word(&mut commands, opcode);
        pict::recording_push_word(&mut commands, value);
    }
    let extra = PpcTextExtra::of_port(memory, port);
    if extra.space_extra != 0 {
        pict::recording_push_space_extra(&mut commands, extra.space_extra);
    }
    if extra.char_extra != 0 {
        pict::recording_push_char_extra(&mut commands, extra.char_extra);
    }
    for (opcode, color, default) in [
        (0x001A, fore_color, PPC_RGB_BLACK),
        (0x001B, back_color, PPC_RGB_WHITE),
    ] {
        if color != default {
            pict::recording_push_word(&mut commands, opcode);
            for component in [color.red, color.green, color.blue] {
                pict::recording_push_word(&mut commands, component);
            }
        }
    }
    commands
}

#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_dispatch_quickdraw_compatibility(
    operation: PpcQuickDrawCompatibilityOperation,
    cpu: &mut PpcCpu,
    process_memory_manager: &mut ProcessNativeMemoryManager,
    memory: &mut PpcSectionMem,
    heap_cursor: &mut u32,
    heap_limit: u32,
    last_mem_error: &mut i16,
    handles: &mut Vec<PpcHandleRecord>,
    vfs_resources: &[PpcVfsResourceRecord],
    current_resource_refnum: i16,
    gworlds: &[PpcGWorldRecord],
    current_gworld: u32,
    current_gdevice: u32,
    screen_clut: &mut [[u16; 3]; 256],
    color_manager_clut: &mut [[u16; 3]; 256],
    fore_color: PpcRgbColor,
    fore_index: Option<u8>,
    back_color: PpcRgbColor,
    toolbox_startup: &mut PpcToolboxStartupState,
) -> PpcImportAction {
    match operation {
        // Apple's Quickdraw.h (Mac OS X 10.1.5 SDK) explicitly says these
        // APIs do nothing on Mac OS 8/9 and the buffering query is false.
        // Systemless exposes the classic Mac OS 9 profile and draws directly
        // into port storage; an application's GWorld is not Quartz buffering.
        PpcQuickDrawCompatibilityOperation::IsPortBuffered
        | PpcQuickDrawCompatibilityOperation::IsPortBufferDirty => PpcImportAction::Return(0),
        PpcQuickDrawCompatibilityOperation::FlushPortBuffer => PpcImportAction::ReturnPreserve,
        PpcQuickDrawCompatibilityOperation::SetCPixel => {
            let color = ppc_read_rgb_color(memory, cpu.gpr[5]);
            let surface = ppc_live_quickdraw_surface(memory, gworlds, current_gworld);
            if let (Some(color), Some(surface)) = (color, surface) {
                let point = surface.local_point((
                    cpu.gpr[3] as u16 as i16 as i32,
                    cpu.gpr[4] as u16 as i16 as i32,
                ));
                if let Some(pixel) = ppc_quickdraw_surface_color_pixel(memory, surface, color) {
                    let _ =
                        ppc_quickdraw_write_raw_pixel(memory, surface.front_buffer, point, pixel);
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::GetCPixel
        | PpcQuickDrawCompatibilityOperation::GetPixel => {
            let color = ppc_live_quickdraw_surface(memory, gworlds, current_gworld)
                .and_then(|surface| {
                    let front = surface.front_buffer;
                    ppc_quickdraw_read_pixel(
                        memory,
                        front,
                        surface.local_point((
                            cpu.gpr[3] as u16 as i16 as i32,
                            cpu.gpr[4] as u16 as i16 as i32,
                        )),
                    )
                    .map(|pixel| match front.depth {
                        depth @ (1 | 2 | 4 | 8) => {
                            let fallback = TrapDispatcher::standard_mac_indexed_clut(depth as u16)
                                .map(|(clut, _)| clut)
                                .unwrap_or_else(TrapDispatcher::standard_mac_8bpp_clut);
                            let clut = surface
                                .ctable_handle
                                .and_then(|handle| ppc_read_ctable_clut(memory, handle, &fallback))
                                .unwrap_or(fallback);
                            let [red, green, blue] = clut[usize::from(pixel as u8)];
                            PpcRgbColor { red, green, blue }
                        }
                        16 => {
                            let [red, green, blue] = ppc_rgb555_to_rgb16(pixel);
                            PpcRgbColor { red, green, blue }
                        }
                        _ => PPC_RGB_BLACK,
                    })
                })
                .unwrap_or(PPC_RGB_BLACK);
            if operation == PpcQuickDrawCompatibilityOperation::GetPixel {
                // GetPixel(h, v) reports whether the pixel is set: black in a
                // basic port, and any colour other than white in a colour one.
                let white = PpcRgbColor {
                    red: 0xffff,
                    green: 0xffff,
                    blue: 0xffff,
                };
                return PpcImportAction::Return(u32::from(color != white));
            }
            let _ = ppc_write_rgb_color(memory, cpu.gpr[5], color);
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::GetItemIcon => {
            // GetItemIcon reads the one-byte icon number stored after the
            // item's Pascal text and writes it zero-extended into the caller's
            // big-endian 16-bit `short *iconIndex` output.
            // Macintosh Toolbox Essentials (1992), pp. 3-132--3-133; <Menus.h>.
            let icon_ptr = cpu.gpr[5];
            if icon_ptr != 0 && ppc_memory_can_write_bytes(memory, icon_ptr, 2) {
                let icon = ppc_menu_item_attribute_address(
                    memory,
                    cpu.gpr[3],
                    cpu.gpr[4] as u16 as i16,
                    0,
                )
                .and_then(|address| memory.read_u8(address))
                .unwrap_or(0);
                let _ = memory.write_u16_be(icon_ptr, u16::from(icon));
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::SetItemIcon => {
            // SetItemIcon stores only the icon-number byte; the standard
            // MDEF resolves resource ID icon+256 when it draws the item.
            // Macintosh Toolbox Essentials (1992), pp. 3-137--3-138.
            ppc_mutate_menu_items_in_place(memory, handles, cpu.gpr[3], |items| {
                items.set_icon(cpu.gpr[4] as u16 as i16, cpu.gpr[5] as u8)
            });
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::GetItemStyle => {
            // GetItemStyle returns the item's QuickDraw Style byte.
            // Macintosh Toolbox Essentials (1992), pp. 3-132--3-133.
            let style =
                ppc_menu_item_attribute_address(memory, cpu.gpr[3], cpu.gpr[4] as u16 as i16, 3)
                    .and_then(|address| memory.read_u8(address))
                    .unwrap_or(0);
            let _ = memory.write_u8(cpu.gpr[5], style);
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::SetItemStyle => {
            // SetItemStyle replaces the one-byte QuickDraw face bitset used
            // by the standard MDEF. Macintosh Toolbox Essentials (1992),
            // pp. 3-133--3-134.
            ppc_mutate_menu_items_in_place(memory, handles, cpu.gpr[3], |items| {
                items.set_style(cpu.gpr[4] as u16 as i16, cpu.gpr[5] as u8)
            });
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::OpenPicture => {
            let rect = ppc_read_rect(memory, cpu.gpr[3]).unwrap_or((0, 0, 1, 1));
            let mut bytes = Vec::from(minimal_pict_bytes());
            bytes[2..4].copy_from_slice(&rect.0.to_be_bytes());
            bytes[4..6].copy_from_slice(&rect.1.to_be_bytes());
            bytes[6..8].copy_from_slice(&rect.2.to_be_bytes());
            bytes[8..10].copy_from_slice(&rect.3.to_be_bytes());
            let handle = ppc_process_alloc_handle_with_bytes(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                &bytes,
            );
            *last_mem_error = if handle == 0 {
                PPC_MEM_FULL_ERR
            } else {
                let state =
                    ppc_picture_opening_state(memory, current_gworld, fore_color, back_color);
                toolbox_startup.open_picture = Some((handle, current_gworld, rect, state));
                PPC_NO_ERR
            };
            PpcImportAction::Return(handle)
        }
        PpcQuickDrawCompatibilityOperation::ClosePicture => {
            if let Some((handle, _, frame, commands)) = toolbox_startup.open_picture.take() {
                let picture = pict::finish_recording(frame, commands);
                let size = u32::try_from(picture.len()).unwrap_or(u32::MAX);
                let result = process_memory_manager.set_native_handle_size(memory, handle, size);
                ppc_apply_process_native_resource_handle(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                    handles,
                    handle,
                );
                if result == PPC_NO_ERR {
                    if let Some(ptr) = memory.read_u32_be(handle) {
                        *last_mem_error = if memory.write_bytes(ptr, &picture).is_some() {
                            PPC_NO_ERR
                        } else {
                            PPC_PARAM_ERR
                        };
                    }
                } else {
                    *last_mem_error = result;
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::PlotIcon => {
            let rect = ppc_read_rect(memory, cpu.gpr[3]);
            let icon = ppc_handle_bytes(memory, handles, cpu.gpr[4]);
            let surface = ppc_live_quickdraw_surface(memory, gworlds, current_gworld);
            if let (Some(rect), Some(icon), Some(surface)) = (rect, icon, surface) {
                let front = surface.front_buffer;
                let rect = surface.local_rect(rect);
                let width = (rect.3 - rect.1).max(0);
                let height = (rect.2 - rect.0).max(0);
                let fore_pixel =
                    ppc_quickdraw_surface_fore_pixel(memory, surface, fore_color, fore_index);
                if let (true, Some(fore_pixel)) =
                    (icon.len() >= 128 && width > 0 && height > 0, fore_pixel)
                {
                    for y in 0..height {
                        for x in 0..width {
                            let sx = (x * 32 / width).clamp(0, 31) as usize;
                            let sy = (y * 32 / height).clamp(0, 31) as usize;
                            let bit = icon[sy * 4 + sx / 8] & (0x80 >> (sx & 7)) != 0;
                            if bit {
                                let _ = ppc_quickdraw_write_raw_pixel(
                                    memory,
                                    front,
                                    (rect.1 + x, rect.0 + y),
                                    fore_pixel,
                                );
                            }
                        }
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::CopyPalette => {
            let src_palette = cpu.gpr[3];
            let dst_palette = cpu.gpr[4];
            let src_entry = cpu.gpr[5] as u16 as i16;
            let dst_entry = cpu.gpr[6] as u16 as i16;
            let dst_length = cpu.gpr[7] as u16 as i16;
            if src_palette == 0
                || dst_palette == 0
                || src_entry < 0
                || dst_entry < 0
                || dst_length <= 0
            {
                return PpcImportAction::ReturnPreserve;
            }

            let Some(src_ptr) = memory.read_u32_be(src_palette).filter(|ptr| *ptr != 0) else {
                return PpcImportAction::ReturnPreserve;
            };
            let src_count = u32::from(memory.read_u16_be(src_ptr).unwrap_or(0));
            let src_entry = u32::from(src_entry as u16);
            let dst_entry = u32::from(dst_entry as u16);
            let dst_length = u32::from(dst_length as u16);
            let mut entries = Vec::new();
            for offset in 0..dst_length {
                let source = src_entry.saturating_add(offset);
                if source >= src_count {
                    break;
                }
                let Some(info) = ppc_memory_read_bytes(memory, src_ptr + 16 + source * 16, 10)
                else {
                    break;
                };
                entries.push(info);
            }

            let required_entries = dst_entry.saturating_add(dst_length);
            let Some(mut dst_ptr) = memory.read_u32_be(dst_palette).filter(|ptr| *ptr != 0) else {
                return PpcImportAction::ReturnPreserve;
            };
            let dst_count = u32::from(memory.read_u16_be(dst_ptr).unwrap_or(0));
            if required_entries > dst_count && required_entries <= i16::MAX as u32 {
                let size = 16u32.saturating_add(required_entries.saturating_mul(16));
                let mut allocator = PpcProcessAllocatorView {
                    memory_manager: process_memory_manager,
                };
                let result = allocator.resize_handle(
                    memory,
                    heap_cursor,
                    last_mem_error,
                    handles,
                    dst_palette,
                    size,
                );
                *last_mem_error = result;
                if result != PPC_NO_ERR {
                    return PpcImportAction::ReturnPreserve;
                }
                let Some(resized_ptr) = memory.read_u32_be(dst_palette).filter(|ptr| *ptr != 0)
                else {
                    return PpcImportAction::ReturnPreserve;
                };
                dst_ptr = resized_ptr;
                let _ = memory.write_u16_be(dst_ptr, required_entries as u16);
            }

            let dst_count = u32::from(memory.read_u16_be(dst_ptr).unwrap_or(0));
            for (offset, info) in entries.into_iter().enumerate() {
                let destination = dst_entry.saturating_add(offset as u32);
                if destination >= dst_count {
                    break;
                }
                let _ = memory.write_bytes(dst_ptr + 16 + destination * 16, &info);
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::CopyPixPat => {
            let source = cpu.gpr[3];
            let destination = cpu.gpr[4];
            let mut allocated = Vec::new();
            let result = (|| -> Result<(), i16> {
                if source == 0 || destination == 0 {
                    return Err(PPC_PARAM_ERR);
                }
                let source_ptr = memory
                    .read_u32_be(source)
                    .filter(|ptr| *ptr != 0)
                    .ok_or(PPC_PARAM_ERR)?;
                let destination_ptr = memory
                    .read_u32_be(destination)
                    .filter(|ptr| *ptr != 0)
                    .ok_or(PPC_PARAM_ERR)?;
                for (handle, ptr) in [(source, source_ptr), (destination, destination_ptr)] {
                    let size = process_memory_manager
                        .process_handle_size_from_master_pointer(handle, ptr)
                        .or_else(|| {
                            ppc_system_handle_record(memory, handle).map(|record| record.size)
                        })
                        .ok_or(PPC_PARAM_ERR)?;
                    if size < 28 {
                        return Err(PPC_PARAM_ERR);
                    }
                }
                if !ppc_memory_can_write_bytes(memory, destination_ptr, 28) {
                    return Err(PPC_PARAM_ERR);
                }
                let mut parent = [0; 28];
                memory
                    .read_bytes_into(source_ptr, &mut parent)
                    .ok_or(PPC_PARAM_ERR)?;
                if source == destination {
                    return Ok(());
                }
                let field = |bytes: &[u8], offset: usize| {
                    u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap())
                };
                let mut source_handles = vec![
                    field(&parent, 2),
                    field(&parent, 6),
                    field(&parent, 10),
                    field(&parent, 16),
                ];
                let source_map = field(&parent, 2);
                let source_table = if source_map == 0 {
                    if u16::from_be_bytes(parent[..2].try_into().unwrap()) != 0 {
                        return Err(PPC_PARAM_ERR);
                    }
                    0
                } else {
                    let map_ptr = memory
                        .read_u32_be(source_map)
                        .filter(|ptr| *ptr != 0)
                        .ok_or(PPC_PARAM_ERR)?;
                    let map_size = process_memory_manager
                        .process_handle_size_from_master_pointer(source_map, map_ptr)
                        .or_else(|| {
                            ppc_system_handle_record(memory, source_map).map(|record| record.size)
                        })
                        .ok_or(PPC_PARAM_ERR)?;
                    if map_size < 50 {
                        return Err(PPC_PARAM_ERR);
                    }
                    memory
                        .read_u32_be(map_ptr.checked_add(42).ok_or(PPC_PARAM_ERR)?)
                        .ok_or(PPC_PARAM_ERR)?
                };
                source_handles.push(source_table);
                let mut old_parent = [0; 28];
                memory
                    .read_bytes_into(destination_ptr, &mut old_parent)
                    .ok_or(PPC_PARAM_ERR)?;
                let mut old_handles = vec![
                    field(&old_parent, 6),
                    field(&old_parent, 10),
                    field(&old_parent, 16),
                ];
                let old_map = field(&old_parent, 2);
                if old_map != 0 {
                    let old_map_ptr = memory
                        .read_u32_be(old_map)
                        .filter(|ptr| *ptr != 0)
                        .ok_or(PPC_PARAM_ERR)?;
                    let old_map_size = process_memory_manager
                        .process_handle_size_from_master_pointer(old_map, old_map_ptr)
                        .or_else(|| {
                            ppc_system_handle_record(memory, old_map).map(|record| record.size)
                        })
                        .ok_or(PPC_PARAM_ERR)?;
                    if old_map_size < 50 {
                        return Err(PPC_PARAM_ERR);
                    }
                    old_handles.push(
                        memory
                            .read_u32_be(old_map_ptr.checked_add(42).ok_or(PPC_PARAM_ERR)?)
                            .ok_or(PPC_PARAM_ERR)?,
                    );
                    old_handles.push(old_map);
                }
                source_handles.retain(|handle| *handle != 0);
                source_handles.sort_unstable();
                source_handles.dedup();
                if source_handles.contains(&source) || source_handles.contains(&destination) {
                    return Err(PPC_PARAM_ERR);
                }
                let mut snapshots = Vec::new();
                let mut total_size = 0u32;
                for handle in &source_handles {
                    let ptr = memory.read_u32_be(*handle).ok_or(PPC_PARAM_ERR)?;
                    let size = process_memory_manager
                        .process_handle_size_from_master_pointer(*handle, ptr)
                        .or_else(|| {
                            ppc_system_handle_record(memory, *handle).map(|record| record.size)
                        })
                        .ok_or(PPC_PARAM_ERR)?;
                    total_size = total_size.checked_add(size).ok_or(PPC_PARAM_ERR)?;
                    if total_size > 64 * 1024 * 1024 || (size != 0 && ptr == 0) {
                        return Err(PPC_PARAM_ERR);
                    }
                    let mut bytes = vec![0; size as usize];
                    memory
                        .read_bytes_into(ptr, &mut bytes)
                        .ok_or(PPC_PARAM_ERR)?;
                    if *handle == source_map && size < 50 {
                        return Err(PPC_PARAM_ERR);
                    }
                    snapshots.push((*handle, bytes));
                }
                let mut copies = HashMap::new();
                for (handle, bytes) in snapshots {
                    let copy = ppc_process_alloc_handle(
                        process_memory_manager,
                        memory,
                        heap_cursor,
                        last_mem_error,
                        handles,
                        bytes.len() as u32,
                        false,
                    );
                    if copy == 0 {
                        return Err(PPC_MEM_FULL_ERR);
                    }
                    allocated.push(copy);
                    let ptr = memory.read_u32_be(copy).ok_or(PPC_PARAM_ERR)?;
                    memory.write_bytes(ptr, &bytes).ok_or(PPC_PARAM_ERR)?;
                    copies.insert(handle, copy);
                }
                if source_map != 0 {
                    let copied_map = *copies.get(&source_map).ok_or(PPC_PARAM_ERR)?;
                    let copied_map_ptr = memory.read_u32_be(copied_map).ok_or(PPC_PARAM_ERR)?;
                    memory
                        .write_u32_be(
                            copied_map_ptr + 42,
                            copies.get(&source_table).copied().unwrap_or(0),
                        )
                        .ok_or(PPC_PARAM_ERR)?;
                }
                for offset in [2, 6, 10, 16] {
                    let original = field(&parent, offset);
                    parent[offset..offset + 4].copy_from_slice(
                        &copies.get(&original).copied().unwrap_or(0).to_be_bytes(),
                    );
                }
                // Publish only after the entire independent graph has been built.
                memory
                    .write_bytes(destination_ptr, &parent)
                    .ok_or(PPC_PARAM_ERR)?;
                allocated.clear();
                old_handles.retain(|handle| {
                    *handle != 0
                        && *handle != source
                        && *handle != destination
                        && !source_handles.contains(handle)
                });
                old_handles.sort_unstable();
                old_handles.dedup();
                for old in old_handles {
                    toolbox_startup.indexed_screen_ctables.remove(&old);
                    toolbox_startup
                        .indexed_screen_ctables
                        .retain(|_, table| *table != old);
                    let _ = ppc_dispose_process_native_handle(
                        process_memory_manager,
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        old,
                    );
                }
                Ok(())
            })();
            for handle in allocated {
                let _ = ppc_dispose_process_native_handle(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    handle,
                );
            }
            *last_mem_error = result.err().unwrap_or(PPC_NO_ERR);
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::DisposePixPat => {
            // DisposePixPat releases the PixPat's owned handles, including
            // the PixMap's color table. Imaging With QuickDraw (1994), p. 4-91.
            let pat = cpu.gpr[3];
            toolbox_startup.quickdraw_pen_pixpats.retain(|_, owned| *owned != pat);
            if let Some(record) = (pat != 0)
                .then(|| memory.read_u32_be(pat))
                .flatten()
                .filter(|ptr| *ptr != 0)
            {
                let pat_map = memory.read_u32_be(record + 2).unwrap_or(0);
                for offset in [6, 10, 16] {
                    let nested = memory.read_u32_be(record + offset).unwrap_or(0);
                    if nested != 0 {
                        let _ = ppc_dispose_process_native_handle(
                            process_memory_manager,
                            memory,
                            heap_cursor,
                            heap_limit,
                            last_mem_error,
                            handles,
                            nested,
                        );
                    }
                }
                ppc_dispose_pixmap(
                    pat_map,
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    &mut toolbox_startup.indexed_screen_ctables,
                );
                let _ = ppc_dispose_process_native_handle(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    pat,
                );
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::MakeRGBPat => {
            // Inside Macintosh Volume V, V-73: an RGB pattern has patType 2, an
            // 8-by-8 patMap with rowBytes 2, and only the last colorSpec filled
            // in. The other colours are computed at drawing time for the
            // destination depth, so ppc_decode_pixpat_sampler resolves the colour.
            let parts = (|| {
                let record = memory.read_u32_be(cpu.gpr[3]).filter(|ptr| *ptr != 0)?;
                let pat_map = memory.read_u32_be(record + 2).filter(|h| *h != 0)?;
                let pat_data = memory.read_u32_be(record + 6).filter(|h| *h != 0)?;
                let map = memory.read_u32_be(pat_map).filter(|ptr| *ptr != 0)?;
                let table = memory.read_u32_be(map + 42).filter(|h| *h != 0)?;
                let color = (cpu.gpr[4] != 0).then_some(cpu.gpr[4])?;
                let rgb = [
                    memory.read_u16_be(color)?,
                    memory.read_u16_be(color + 2)?,
                    memory.read_u16_be(color + 4)?,
                ];
                Some((record, map, pat_data, table, rgb))
            })();
            let Some((record, map, pat_data, table, rgb)) = parts else {
                *last_mem_error = PPC_PARAM_ERR;
                return PpcImportAction::ReturnPreserve;
            };
            for (handle, size) in [(pat_data, 16), (table, 24)] {
                *last_mem_error = process_memory_manager
                    .set_process_handle_size_from_native_import(memory, handle, size);
                ppc_apply_process_native_allocator(
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    last_mem_error,
                );
                if *last_mem_error != PPC_NO_ERR {
                    return PpcImportAction::ReturnPreserve;
                }
                if let Some(updated) = process_memory_manager.native_allocation(handle) {
                    if let Some(record) = handles.iter_mut().find(|r| r.handle == handle) {
                        *record = updated;
                    }
                }
            }
            let (Some(data), Some(table_ptr)) =
                (memory.read_u32_be(pat_data), memory.read_u32_be(table))
            else {
                *last_mem_error = PPC_PARAM_ERR;
                return PpcImportAction::ReturnPreserve;
            };
            for row in 0..8 {
                let _ = memory.write_bytes(data + row * 2, &[0xFF, 0x00]);
            }
            let _ = memory.write_bytes(map, &[0; 42]);
            let _ = memory.write_u32_be(map, data);
            let _ = memory.write_u16_be(map + 4, 0x8002);
            let _ = ppc_write_rect(memory, map + 6, 0, 0, 8, 8);
            let _ = memory.write_u32_be(map + 20, 72 << 16);
            let _ = memory.write_u32_be(map + 24, 72 << 16);
            let _ = memory.write_u16_be(map + 32, 1);
            let _ = memory.write_u16_be(map + 34, 1);
            let _ = memory.write_u16_be(map + 36, 1);
            let _ = memory.write_bytes(table_ptr, &[0; 24]);
            let _ = memory.write_u16_be(table_ptr + 4, 0x8000);
            let _ = memory.write_u16_be(table_ptr + 6, 1);
            for (offset, value) in [(10, 0xFFFF), (12, 0xFFFF), (14, 0xFFFF), (16, 1)] {
                let _ = memory.write_u16_be(table_ptr + offset, value);
            }
            for (index, value) in rgb.into_iter().enumerate() {
                let _ = memory.write_u16_be(table_ptr + 18 + index as u32 * 2, value);
            }
            let _ = memory.write_u16_be(record, 2);
            let _ = memory.write_u16_be(record + 14, 0);
            *last_mem_error = PPC_NO_ERR;
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::NewPixPat => {
            // NewPixPat creates a PixPat with a device-matched PixMap,
            // three initially empty data handles, and a gray pat1Data.
            // Imaging With QuickDraw (1994), pp. 4-88--4-89.
            let pat_map = ppc_new_pixmap(
                process_memory_manager,
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                current_gdevice,
            );
            if pat_map == 0 {
                return PpcImportAction::Return(0);
            }
            let pat_data = ppc_process_alloc_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                0,
                true,
            );
            let pat_xdata = ppc_process_alloc_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                0,
                true,
            );
            let pat_xmap = ppc_process_alloc_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                0,
                true,
            );
            let pat = ppc_process_alloc_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                28,
                true,
            );
            if [pat_data, pat_xdata, pat_xmap, pat].contains(&0) {
                for nested in [pat_data, pat_xdata, pat_xmap, pat] {
                    if nested != 0 {
                        let _ = ppc_dispose_process_native_handle(
                            process_memory_manager,
                            memory,
                            heap_cursor,
                            heap_limit,
                            last_mem_error,
                            handles,
                            nested,
                        );
                    }
                }
                ppc_dispose_pixmap(
                    pat_map,
                    process_memory_manager,
                    memory,
                    heap_cursor,
                    heap_limit,
                    last_mem_error,
                    handles,
                    &mut toolbox_startup.indexed_screen_ctables,
                );
                *last_mem_error = PPC_MEM_FULL_ERR;
                return PpcImportAction::Return(0);
            }
            let Some(record) = memory.read_u32_be(pat) else {
                *last_mem_error = PPC_PARAM_ERR;
                return PpcImportAction::Return(0);
            };
            let _ = memory.write_u16_be(record, 1);
            let _ = memory.write_u32_be(record + 2, pat_map);
            let _ = memory.write_u32_be(record + 6, pat_data);
            let _ = memory.write_u32_be(record + 10, pat_xdata);
            let _ = memory.write_u32_be(record + 16, pat_xmap);
            let _ = memory.write_bytes(
                record + 20,
                &[0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55],
            );
            *last_mem_error = PPC_NO_ERR;
            PpcImportAction::Return(pat)
        }
        PpcQuickDrawCompatibilityOperation::NewPalette => {
            let entry_count = u32::from(cpu.gpr[3] as u16);
            let byte_count = 16u32.saturating_add(entry_count.saturating_mul(16));
            let handle = ppc_process_alloc_handle(
                process_memory_manager,
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                byte_count,
                true,
            );
            *last_mem_error = if handle == 0 {
                PPC_MEM_FULL_ERR
            } else {
                PPC_NO_ERR
            };
            if let Some(palette_ptr) = (handle != 0)
                .then(|| memory.read_u32_be(handle))
                .flatten()
                .filter(|ptr| *ptr != 0)
            {
                let _ = memory.write_u16_be(palette_ptr, entry_count as u16);
                let src_ctab = memory.read_u32_be(cpu.gpr[4]).filter(|ptr| *ptr != 0);
                let src_entries = src_ctab
                    .and_then(|ptr| memory.read_u16_be(ptr + 6))
                    .map_or(0, |last| u32::from(last) + 1);
                for entry in 0..entry_count {
                    let info_ptr = palette_ptr + 16 + entry * 16;
                    if let Some(ctab_ptr) = src_ctab.filter(|_| entry < src_entries) {
                        let spec_ptr = ctab_ptr + 8 + entry * 8;
                        for offset in [0, 2, 4] {
                            if let Some(component) = memory.read_u16_be(spec_ptr + 2 + offset) {
                                let _ = memory.write_u16_be(info_ptr + offset, component);
                            }
                        }
                    }
                    let _ = memory.write_u16_be(info_ptr + 6, cpu.gpr[5] as u16);
                    let _ = memory.write_u16_be(info_ptr + 8, cpu.gpr[6] as u16);
                }
            }
            PpcImportAction::Return(handle)
        }
        PpcQuickDrawCompatibilityOperation::NewGDevice
        | PpcQuickDrawCompatibilityOperation::DisposeGDevice => {
            unreachable!("graphics-device imports return through dispatch_graphics_device_import")
        }
        PpcQuickDrawCompatibilityOperation::DisposePalette => {
            // Inside Macintosh Volume VI 1991, p. 20-24: DisposePalette
            // releases the relocatable Palette record and its master pointer.
            ppc_release_palette_allocations_and_restore(
                memory,
                toolbox_startup,
                cpu.gpr[3],
                current_gdevice,
                screen_clut,
                color_manager_clut,
            );
            toolbox_startup.palette_update_modes.remove(&cpu.gpr[3]);
            if toolbox_startup.application_palette == cpu.gpr[3] {
                toolbox_startup.application_palette = 0;
                toolbox_startup.application_palette_updates = 0;
            }
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let _ = allocator.dispose_handle(
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                cpu.gpr[3],
            );
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::Palette2Ctab => {
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            ppc_palette_to_ctab(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                toolbox_startup,
                cpu.gpr[3],
                cpu.gpr[4],
            );
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::Ctab2Palette => {
            let ctable_handle = cpu.gpr[3];
            let palette_handle = cpu.gpr[4];
            let usage = cpu.gpr[5] as u16;
            let tolerance = cpu.gpr[6] as u16;
            let Some(ctable_ptr) = memory.read_u32_be(ctable_handle).filter(|ptr| *ptr != 0) else {
                return PpcImportAction::ReturnPreserve;
            };
            if palette_handle == 0 || memory.read_u32_be(palette_handle).unwrap_or(0) == 0 {
                return PpcImportAction::ReturnPreserve;
            }
            // Inside Macintosh Volume VI (1991), p. 20-24: replacing a
            // palette from a color table first relinquishes every animated
            // device index allocated to that palette, leaving non-animated
            // device entries intact until the next ActivatePalette call.
            ppc_release_animated_palette_allocations_and_restore(
                memory,
                toolbox_startup,
                palette_handle,
                current_gdevice,
                screen_clut,
                color_manager_clut,
            );
            let entry_count = memory
                .read_u16_be(ctable_ptr + 6)
                .map_or(0, |last| u32::from(last) + 1)
                .min(256);
            let size = 16u32.saturating_add(entry_count.saturating_mul(16));
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let result = allocator.resize_handle(
                memory,
                heap_cursor,
                last_mem_error,
                handles,
                palette_handle,
                size,
            );
            *last_mem_error = result;
            if result != PPC_NO_ERR {
                return PpcImportAction::ReturnPreserve;
            }
            let Some(palette_ptr) = memory.read_u32_be(palette_handle).filter(|ptr| *ptr != 0)
            else {
                return PpcImportAction::ReturnPreserve;
            };
            let _ = memory.write_u16_be(palette_ptr, entry_count as u16);
            for entry in 0..entry_count {
                let spec_ptr = ctable_ptr + 8 + entry * 8;
                let info_ptr = palette_ptr + 16 + entry * 16;
                for offset in [0, 2, 4] {
                    if let Some(component) = memory.read_u16_be(spec_ptr + 2 + offset) {
                        let _ = memory.write_u16_be(info_ptr + offset, component);
                    }
                }
                let _ = memory.write_u16_be(info_ptr + 6, usage);
                let _ = memory.write_u16_be(info_ptr + 8, tolerance);
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::GetNewPalette => {
            let mut allocator = PpcProcessAllocatorView {
                memory_manager: process_memory_manager,
            };
            let palette = ppc_copy_palette_resource(
                Some(&mut allocator),
                memory,
                heap_cursor,
                heap_limit,
                last_mem_error,
                handles,
                vfs_resources,
                current_resource_refnum,
                cpu.gpr[3] as u16 as i16,
            );
            // GetNewPalette creates a palette; SetPalette/NSetPalette attach it.
            // Writing into the current port here would overwrite DialogRecord
            // items and textH at the same offsets used by ordinary windows.
            PpcImportAction::Return(palette)
        }
        PpcQuickDrawCompatibilityOperation::ScrollRect => {
            let rect = ppc_read_rect(memory, cpu.gpr[3]);
            let surface = ppc_live_quickdraw_surface(memory, gworlds, current_gworld);
            if let (Some(port_rect), Some(surface)) = (rect, surface) {
                let front = surface.front_buffer;
                if !matches!(front.depth, 1 | 2 | 4 | 8 | 16) {
                    return PpcImportAction::ReturnPreserve;
                }
                // ScrollRect moves only the bits inside the intersection of
                // the rectangle, the PixMap's bounds and the port's visRgn
                // and clipRgn, so windows lying over the port stay intact.
                // Every position in it that no bit moves to is filled with
                // the background pattern and reported in updateRgn,
                // including those whose source is covered. Imaging With
                // QuickDraw (1994), p. 3-112.
                let dh = i32::from(cpu.gpr[4] as u16 as i16);
                let dv = i32::from(cpu.gpr[5] as u16 as i16);
                let scrolled = ppc_scroll_source_region(memory, surface, current_gworld, port_rect)
                    .filter(|_| dh != 0 || dv != 0);
                let mut exposed_storage = vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0];
                if let Some(((top, left, _, right), rows)) = scrolled {
                    let width = (i32::from(right) - i32::from(left)) as usize;
                    let port_left = i32::from(surface.left);
                    let port_top = i32::from(surface.top);
                    let background_pattern = ppc_quickdraw_background_pattern(
                        memory,
                        current_gworld,
                        toolbox_startup.port_back_pattern(current_gworld),
                    );
                    let explicit_back_index = toolbox_startup
                        .quickdraw_back_indices
                        .get(&current_gworld)
                        .copied();
                    // Read all pixels before writing any destination pixel so
                    // overlapping scrolls use the original raster.
                    let mut pixels = vec![0; width * rows.len()];
                    for (row, intervals) in rows.iter().enumerate() {
                        let y = i32::from(top) + row as i32 - port_top;
                        for span in intervals.chunks_exact(2) {
                            for h in i32::from(span[0])..i32::from(span[1]) {
                                if let Some(pixel) =
                                    ppc_quickdraw_read_pixel(memory, front, (h - port_left, y))
                                {
                                    pixels[row * width + (h - i32::from(left)) as usize] = pixel;
                                }
                            }
                        }
                    }
                    let mut exposed_rows = Vec::with_capacity(rows.len());
                    for (row, intervals) in rows.iter().enumerate() {
                        let y = i32::from(top) + row as i32 - port_top;
                        let source_row = usize::try_from(row as i32 - dv).ok();
                        let shifted: Vec<i16> = source_row
                            .and_then(|source| rows.get(source))
                            .into_iter()
                            .flat_map(|source| source.chunks_exact(2))
                            .map(|span| {
                                [span[0], span[1]]
                                    .map(|h| ppc_i32_to_i16_saturating(i32::from(h) + dh))
                            })
                            .filter(|span| span[0] < span[1])
                            .flatten()
                            .collect();
                        let moved = ppc_region_combine_rows(
                            intervals,
                            &shifted,
                            PpcRegionBooleanOp::Intersection,
                        );
                        let exposed = ppc_region_combine_rows(
                            intervals,
                            &shifted,
                            PpcRegionBooleanOp::Difference,
                        );
                        for span in moved.chunks_exact(2) {
                            let source = source_row.unwrap_or_default() * width;
                            for h in i32::from(span[0])..i32::from(span[1]) {
                                let pixel = pixels[source + (h - dh - i32::from(left)) as usize];
                                let _ = ppc_quickdraw_write_raw_pixel(
                                    memory,
                                    front,
                                    (h - port_left, y),
                                    pixel,
                                );
                            }
                        }
                        for span in exposed.chunks_exact(2) {
                            for h in i32::from(span[0])..i32::from(span[1]) {
                                let point = (h - port_left, y);
                                let pixel = ppc_quickdraw_surface_background_pixel(
                                    memory,
                                    surface,
                                    point,
                                    fore_color,
                                    back_color,
                                    explicit_back_index,
                                    background_pattern,
                                )
                                .unwrap_or(0);
                                let _ = ppc_quickdraw_write_raw_pixel(memory, front, point, pixel);
                            }
                        }
                        exposed_rows.push(exposed);
                    }
                    if let Some(storage) = ppc_region_storage_from_rows(top, &exposed_rows) {
                        exposed_storage = storage;
                    }
                }
                if cpu.gpr[6] != 0 {
                    let mut allocator = PpcProcessAllocatorView {
                        memory_manager: process_memory_manager,
                    };
                    let _ = ppc_write_region_storage(
                        Some(&mut allocator),
                        memory,
                        heap_cursor,
                        heap_limit,
                        last_mem_error,
                        handles,
                        cpu.gpr[6],
                        &exposed_storage,
                    );
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::CopyMask
        | PpcQuickDrawCompatibilityOperation::CopyDeepMask => {
            unreachable!("bit-transfer imports return through dispatch_bit_transfer_import")
        }
        PpcQuickDrawCompatibilityOperation::GetEntryColor => {
            // GetEntryColor copies the palette entry's RGB components to the
            // caller's RGBColor. Inside Macintosh Volume VI (1991), p. 20-25.
            let palette_handle = cpu.gpr[3];
            let entry = cpu.gpr[4] as u16 as i16;
            let rgb_ptr = cpu.gpr[5];
            if entry >= 0 && ppc_memory_can_write_bytes(memory, rgb_ptr, 6) {
                if let Some(palette_ptr) = memory
                    .read_u32_be(palette_handle)
                    .filter(|palette_ptr| *palette_ptr != 0)
                {
                    let entry = entry as u32;
                    if memory
                        .read_u16_be(palette_ptr)
                        .is_some_and(|count| entry < u32::from(count))
                    {
                        let info_ptr = palette_ptr + 16 + entry * 16;
                        if let (Some(red), Some(green), Some(blue)) = (
                            memory.read_u16_be(info_ptr),
                            memory.read_u16_be(info_ptr + 2),
                            memory.read_u16_be(info_ptr + 4),
                        ) {
                            let _ = memory.write_u16_be(rgb_ptr, red);
                            let _ = memory.write_u16_be(rgb_ptr + 2, green);
                            let _ = memory.write_u16_be(rgb_ptr + 4, blue);
                        }
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::SetEntryColor => {
            // PaletteHandle, entry index, and RGBColor pointer. Inside Macintosh
            // Volume VI 1991, p. 20-25.
            let palette_handle = cpu.gpr[3];
            let entry = cpu.gpr[4] as u16 as i16;
            let rgb_ptr = cpu.gpr[5];
            if entry >= 0 {
                if let Some(palette_ptr) = memory
                    .read_u32_be(palette_handle)
                    .filter(|palette_ptr| *palette_ptr != 0)
                {
                    let entry = entry as u32;
                    if memory
                        .read_u16_be(palette_ptr)
                        .is_some_and(|count| entry < u32::from(count))
                    {
                        let info_ptr = palette_ptr + 16 + entry * 16;
                        if let (Some(red), Some(green), Some(blue)) = (
                            memory.read_u16_be(rgb_ptr),
                            memory.read_u16_be(rgb_ptr + 2),
                            memory.read_u16_be(rgb_ptr + 4),
                        ) {
                            let _ = memory.write_u16_be(info_ptr, red);
                            let _ = memory.write_u16_be(info_ptr + 2, green);
                            let _ = memory.write_u16_be(info_ptr + 4, blue);
                        }
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::GetEntryUsage => {
            let palette_handle = cpu.gpr[3];
            let entry = cpu.gpr[4] as u16 as i16;
            if entry >= 0 {
                if let Some(palette_ptr) = memory
                    .read_u32_be(palette_handle)
                    .filter(|palette_ptr| *palette_ptr != 0)
                {
                    let entry = entry as u32;
                    if memory
                        .read_u16_be(palette_ptr)
                        .is_some_and(|count| entry < u32::from(count))
                    {
                        let info_ptr = palette_ptr + 16 + entry * 16;
                        if let Some(usage) = memory.read_u16_be(info_ptr + 6) {
                            let _ = memory.write_u16_be(cpu.gpr[5], usage);
                        }
                        if let Some(tolerance) = memory.read_u16_be(info_ptr + 8) {
                            let _ = memory.write_u16_be(cpu.gpr[6], tolerance);
                        }
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::SetEntryUsage => {
            // Inside Macintosh Volume VI 1991, pp. 20-24--20-25.
            let palette_handle = cpu.gpr[3];
            let entry = cpu.gpr[4] as u16 as i16;
            if entry >= 0 {
                if let Some(palette_ptr) = memory
                    .read_u32_be(palette_handle)
                    .filter(|palette_ptr| *palette_ptr != 0)
                {
                    let entry = entry as u32;
                    if memory
                        .read_u16_be(palette_ptr)
                        .is_some_and(|count| entry < u32::from(count))
                    {
                        let info_ptr = palette_ptr + 16 + entry * 16;
                        // Inside Macintosh Volume VI (1991), p. 20-25:
                        // $FFFF independently preserves the corresponding
                        // usage or tolerance field.
                        if cpu.gpr[5] as u16 != u16::MAX {
                            let _ = memory.write_u16_be(info_ptr + 6, cpu.gpr[5] as u16);
                        }
                        if cpu.gpr[6] as u16 != u16::MAX {
                            let _ = memory.write_u16_be(info_ptr + 8, cpu.gpr[6] as u16);
                        }
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::AnimateEntry => {
            let window = cpu.gpr[3];
            let entry = usize::from(cpu.gpr[4] as u16);
            let assigned_palette = ppc_window_palette_handle(toolbox_startup, window);
            let palette = if assigned_palette != 0 {
                assigned_palette
            } else {
                toolbox_startup.application_palette
            };
            let palette_ptr = memory.read_u32_be(palette).unwrap_or(0);
            let info = palette_ptr.wrapping_add(16 + entry as u32 * 16);
            let usage = memory.read_u16_be(info + 6).unwrap_or(0);
            if usage & 0x0004 != 0 {
                let allocations = toolbox_startup
                    .palette_allocations
                    .iter()
                    .filter(|allocation| allocation.palette == palette)
                    .filter_map(|allocation| {
                        allocation
                            .entry_mappings
                            .get(entry)
                            .copied()
                            .and_then(PpcPaletteEntryMapping::animated_index)
                            .map(|index| (allocation.gdevice, index))
                    })
                    .collect::<Vec<_>>();
                if let Some(color) =
                    ppc_read_rgb_color(memory, cpu.gpr[5]).filter(|_| !allocations.is_empty())
                {
                    let _ = ppc_write_rgb_color(memory, info, color);
                    for (gdevice, index) in allocations {
                        let slot = usize::from(index);
                        if gdevice == current_gdevice {
                            screen_clut[slot] = [color.red, color.green, color.blue];
                            color_manager_clut[slot] = [color.red, color.green, color.blue];
                        }
                        if let Some(table) = ppc_gdevice_ctable_handle(memory, gdevice)
                            .and_then(|handle| memory.read_u32_be(handle))
                            .filter(|ptr| *ptr != 0)
                        {
                            let _ = ppc_write_rgb_color(
                                memory,
                                table + 10 + u32::from(index) * 8,
                                color,
                            );
                        }
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::AnimatePalette => {
            // Inside Macintosh Volume VI (1991), pp. 20-22--20-23:
            // copy a source ColorTable range into animated destination
            // palette entries and immediately update their device indexes.
            let window = cpu.gpr[3];
            let ctable_handle = cpu.gpr[4];
            let src_index = u32::from(cpu.gpr[5] as u16);
            let dst_entry = u32::from(cpu.gpr[6] as u16);
            let dst_length = u32::from(cpu.gpr[7] as u16);
            let assigned_palette = ppc_window_palette_handle(toolbox_startup, window);
            let palette_handle = if assigned_palette != 0 {
                assigned_palette
            } else {
                toolbox_startup.application_palette
            };
            let palette_ptr = memory.read_u32_be(palette_handle).unwrap_or(0);
            let ctable_ptr = memory.read_u32_be(ctable_handle).unwrap_or(0);
            let palette_count = u32::from(memory.read_u16_be(palette_ptr).unwrap_or(0));
            let source_count = memory
                .read_u16_be(ctable_ptr + 6)
                .map_or(0, |last| u32::from(last) + 1);
            for offset in 0..dst_length {
                let source = src_index + offset;
                let destination = dst_entry + offset;
                if source >= source_count || destination >= palette_count {
                    break;
                }
                let spec_ptr = ctable_ptr + 8 + source * 8;
                let info_ptr = palette_ptr + 16 + destination * 16;
                let usage = memory.read_u16_be(info_ptr + 6).unwrap_or(0);
                if usage & 0x0004 == 0 {
                    continue;
                }
                let Some(color) = ppc_read_rgb_color(memory, spec_ptr + 2) else {
                    break;
                };
                // Inside Macintosh Volume VI (1991), p. 20-22: the palette's
                // animated entries take the new colours even before the
                // palette has reserved device indexes, so a later
                // ActivatePalette reserves them with these colours.
                let _ = ppc_write_rgb_color(memory, info_ptr, color);
                let destination = destination as usize;
                let allocations = toolbox_startup
                    .palette_allocations
                    .iter()
                    .filter(|allocation| allocation.palette == palette_handle)
                    .filter_map(|allocation| {
                        allocation
                            .entry_mappings
                            .get(destination)
                            .copied()
                            .and_then(PpcPaletteEntryMapping::animated_index)
                            .map(|index| (allocation.gdevice, index))
                    })
                    .collect::<Vec<_>>();
                if allocations.is_empty() {
                    continue;
                }
                let rgb = [color.red, color.green, color.blue];
                // Inside Macintosh Volume VI (1991), pp. 20-22--20-23:
                // animation changes only the RGB at the reserved device
                // index. It is not a color-environment change, so preserve
                // the table seed, ColorSpec.value metadata, and all other
                // entries.
                for (gdevice, index) in allocations {
                    if let Some(device_ctable) = ppc_gdevice_ctable_handle(memory, gdevice)
                        .and_then(|handle| memory.read_u32_be(handle))
                        .filter(|ptr| *ptr != 0)
                    {
                        let device_spec = device_ctable + 8 + u32::from(index) * 8;
                        let _ = ppc_write_rgb_color(memory, device_spec + 2, color);
                    }
                    if gdevice == current_gdevice {
                        screen_clut[usize::from(index)] = rgb;
                        color_manager_clut[usize::from(index)] = rgb;
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::SeedFill
        | PpcQuickDrawCompatibilityOperation::CalcMask => {
            // Inside Macintosh Volume IV (1986), p. IV-22: raw bit images, not
            // clipped to the port and not stored in pictures.
            let image = PpcMaskImages {
                source: cpu.gpr[3],
                destination: cpu.gpr[4],
                source_row: cpu.gpr[5] as u16 as i16,
                destination_row: cpu.gpr[6] as u16 as i16,
                height: cpu.gpr[7] as u16 as i16,
                words: cpu.gpr[8] as u16 as i16,
            };
            let seed = matches!(operation, PpcQuickDrawCompatibilityOperation::SeedFill)
                .then_some((cpu.gpr[9] as u16 as i16, cpu.gpr[10] as u16 as i16));
            let _ = ppc_compute_bit_mask(memory, image, seed);
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::PenPat => {
            let mut pattern = [0; 8];
            if memory.read_bytes_into(cpu.gpr[3], &mut pattern).is_some() {
                // Imaging With QuickDraw (1994), pp. 3-38--3-40: PenPat
                // installs the 8-by-8 bit pattern used by Paint and Frame
                // shape operations. A set bit selects the foreground color;
                // a clear bit selects the background color. The pattern
                // belongs to the current port.
                ppc_install_port_pen_pattern(
                    memory,
                    process_memory_manager,
                    heap_cursor,
                    last_mem_error,
                    &mut toolbox_startup.quickdraw_pen_pixpats,
                    current_gworld,
                    pattern,
                );
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::BackPat => {
            let mut pattern = [0u8; 8];
            if memory.read_bytes_into(cpu.gpr[3], &mut pattern).is_some() {
                // BackPat changes the legacy pattern used to fill exposed
                // ScrollRect pixels. A prior PixPat must not continue to
                // shadow the newly installed Pattern (IM:V V-72).
                toolbox_startup.set_port_back_pattern(current_gworld, pattern);
                if memory
                    .read_u16_be(current_gworld.wrapping_add(6))
                    .is_some_and(|v| v & 0xc000 == 0xc000)
                {
                    let _ = memory.write_u32_be(
                        current_gworld.wrapping_add(PPC_CGRAF_PORT_BK_PIXPAT_OFFSET),
                        0,
                    );
                } else if current_gworld != 0 {
                    // Imaging With QuickDraw (1994), p. 3-48: on a basic
                    // GrafPort the pattern "is stored in the bkPat field",
                    // the 8 bytes at +32 that EraseRect reads.
                    let _ = memory.write_bytes(current_gworld.wrapping_add(32), &pattern);
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::BackPixPat => {
            let pattern_handle = cpu.gpr[3];
            if pattern_handle != 0 {
                // Keep the handle in the live CGrafPort so subsequent
                // ScrollRect calls see exactly the PixPat selected by the
                // application. Its pat1Data shadow is used by the common
                // monochrome fallback path.
                let _ = memory.write_u32_be(
                    current_gworld.wrapping_add(PPC_CGRAF_PORT_BK_PIXPAT_OFFSET),
                    pattern_handle,
                );
                if let Some(pattern_ptr) =
                    memory.read_u32_be(pattern_handle).filter(|ptr| *ptr != 0)
                {
                    let mut pattern = [0u8; 8];
                    if memory
                        .read_bytes_into(pattern_ptr.wrapping_add(20), &mut pattern)
                        .is_some()
                    {
                        toolbox_startup.set_port_back_pattern(current_gworld, pattern);
                    }
                }
            }
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::SetStdCProcs => {
            ppc_set_std_procs(memory, cpu.gpr[3], true);
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::SetStdProcs => {
            ppc_set_std_procs(memory, cpu.gpr[3], false);
            PpcImportAction::ReturnPreserve
        }
        PpcQuickDrawCompatibilityOperation::Exp1To3
        | PpcQuickDrawCompatibilityOperation::Exp1To6 => PpcImportAction::ReturnPreserve,
    }
}

/// Bottleneck traps in QDProcs order (IM:I I-197): textProc, lineProc,
/// rectProc, rRectProc, ovalProc, arcProc, polyProc, rgnProc, bitsProc,
/// commentProc, txMeasProc, getPicProc and putPicProc. CQDProcs appends
/// opcodeProc (StdOpcodeProc) after them (IM:V V-91; IWQD 4-60..4-61).
const PPC_STD_QD_PROC_TRAPS: [u16; 14] = [
    0xA882, 0xA890, 0xA8A0, 0xA8AF, 0xA8B6, 0xA8BD, 0xA8C5, 0xA8D1, 0xA8EB, 0xA8F1, 0xA8ED,
    0xA8EE, 0xA8F0, 0xABF8,
];
/// StdGetPic, the getPicProc default that DrawPicture reads through itself.
pub(super) const PPC_STD_GET_PIC_TRAP: u16 = 0xA8EE;

/// SetStdProcs / SetStdCProcs fill every bottleneck slot of the caller's
/// QDProcs / CQDProcs with the standard routines (IM:I I-197; IM:V V-77).
/// Callers pass uninitialised stack records and replace only the slots they
/// customise, so leaving the rest untouched lets DrawPicture jump through a
/// garbage getPicProc. Match the 68K trap: the live trap-table entries for
/// the 14 named bottlenecks, `_Unimplemented` for newProc1 (StdPix has no
/// A-line identity) and NIL for the five reserved slots.
pub(super) fn ppc_set_std_procs(memory: &mut PpcSectionMem, procs: u32, color: bool) {
    if procs == 0 {
        return;
    }
    let named = if color { 14 } else { 13 };
    for (index, trap) in PPC_STD_QD_PROC_TRAPS[..named].iter().enumerate() {
        let address = ppc_logical_trap_address(memory, *trap, true).unwrap_or(0);
        let _ = memory.write_u32_be(procs + index as u32 * 4, address);
    }
    if color {
        let std_pix = ppc_logical_trap_address(memory, 0xA89F, true).unwrap_or(0);
        let _ = memory.write_u32_be(procs + 14 * 4, std_pix);
        for index in 15..20u32 {
            let _ = memory.write_u32_be(procs + index * 4, 0);
        }
    }
}

/// The PowerPC import dispatcher's side of the shared QuickDraw routines
/// (`crate::quickdraw::routines`), over the current port.
struct PpcQuickDrawRoutines<'a> {
    memory: &'a mut PpcSectionMem,
    gworlds: &'a [PpcGWorldRecord],
    port: u32,
    toolbox_startup: &'a mut PpcToolboxStartupState,
    fore: (PpcRgbColor, Option<u8>),
    back_color: PpcRgbColor,
}

impl crate::quickdraw::routines::QuickDrawRoutineContext for PpcQuickDrawRoutines<'_> {
    fn read_rect(&mut self, ptr: u32) -> Option<crate::trap::types::Rect> {
        let (top, left, bottom, right) = ppc_read_rect(self.memory, ptr)?;
        Some(crate::trap::types::Rect {
            top,
            left,
            bottom,
            right,
        })
    }

    fn record_picture_rect(&mut self, opcode: u16, rect: crate::trap::types::Rect) -> bool {
        let Some(commands) = ppc_open_picture_commands(self.toolbox_startup, self.port) else {
            return false;
        };
        pict::recording_push_rect(
            commands,
            opcode,
            (rect.top, rect.left, rect.bottom, rect.right),
        );
        true
    }

    fn pen_hidden(&mut self) -> bool {
        ppc_port_pen_hidden(self.memory, self.port)
    }

    fn fill_rect_with_background(&mut self, rect: crate::trap::types::Rect) {
        let port = self.port;
        let is_color = self
            .memory
            .read_u16_be(port.wrapping_add(6))
            .is_some_and(|version| version & 0xc000 == 0xc000);
        let pixpat = if is_color {
            self.memory
                .read_u32_be(port.wrapping_add(PPC_CGRAF_PORT_BK_PIXPAT_OFFSET))
                .unwrap_or(0)
        } else {
            0
        };
        let mut pattern = self.toolbox_startup.port_back_pattern(port);
        if !is_color {
            let _ = self
                .memory
                .read_bytes_into(port.wrapping_add(32), &mut pattern);
        }
        let back_index = self
            .toolbox_startup
            .quickdraw_back_indices
            .get(&port)
            .copied();
        let _ = ppc_erase_rect(
            self.memory,
            self.gworlds,
            port,
            (rect.top, rect.left, rect.bottom, rect.right),
            pixpat,
            pattern,
            self.fore,
            (self.back_color, back_index),
        );
    }
}

/// Fills `rect` (local to `port`) with `port`'s background, as EraseRect does
/// there: a colour port's own foreground and background colours, or the
/// given colours for a basic port, with the port's background pattern.
#[allow(clippy::too_many_arguments)]
pub(super) fn ppc_fill_port_background(
    memory: &mut PpcSectionMem,
    gworlds: &[PpcGWorldRecord],
    toolbox_startup: &mut PpcToolboxStartupState,
    fore_indices: &HashMap<u32, u8>,
    port: u32,
    rect: (i16, i16, i16, i16),
    fore_color: PpcRgbColor,
    back_color: PpcRgbColor,
) {
    use crate::quickdraw::routines::QuickDrawRoutineContext;
    let color_port = memory
        .read_u16_be(port.wrapping_add(6))
        .is_some_and(|version| version & 0xc000 == 0xc000);
    let (fore_color, back_color) = if color_port {
        (
            ppc_read_rgb_color(memory, port + PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET)
                .unwrap_or(fore_color),
            ppc_read_rgb_color(memory, port + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET)
                .unwrap_or(back_color),
        )
    } else {
        (fore_color, back_color)
    };
    PpcQuickDrawRoutines {
        memory,
        gworlds,
        port,
        toolbox_startup,
        fore: (fore_color, fore_indices.get(&port).copied()),
        back_color,
    }
    .fill_rect_with_background(crate::trap::types::Rect {
        top: rect.0,
        left: rect.1,
        bottom: rect.2,
        right: rect.3,
    });
}
