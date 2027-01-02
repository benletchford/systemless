//! Window Manager trap handlers.

use super::quickdraw::RegionBooleanOp;
use crate::cpu::{CpuOps, Register};
use crate::mac_roman::{decode_mac_roman, encode_mac_roman_lossy};
use crate::memory::SavedPixels;
use crate::memory::{MacMemoryBus, MemoryBus};
use crate::systems::macintosh::ui_theme::Rgb8;
use crate::systems::macintosh::window_definition::{self, WindowDefinitionEvent};
use crate::trap::dispatch::{DrawOldState, PortDrawState, QueuedEvent};
use crate::trap::types::{Rect, ShapeOp};
use crate::Result;
use std::sync::OnceLock;

static TRACE_INVAL: OnceLock<bool> = OnceLock::new();
static TRACE_DRAGWINDOW: OnceLock<bool> = OnceLock::new();

type WindowRect = (i16, i16, i16, i16);

/// One step of FindWindow's search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FindWindowStep {
    /// The part code and window (inDesk and NIL when no window is hit).
    Found(i16, u32),
    /// The point is in this window's structure region, and its application
    /// definition must say which part with wHit.
    Ask(u32),
}

struct PreservedWindowSpan {
    address: u32,
    pixels: Vec<u8>,
    first_mask: u8,
    last_mask: u8,
}

struct WindTemplate {
    bounds: WindowRect,
    proc_id: i16,
    visible: bool,
    go_away: bool,
    ref_con: u32,
    title: String,
    position: u16,
}

fn trace_inval_enabled() -> bool {
    *TRACE_INVAL.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some())
}

fn trace_dragwindow_enabled() -> bool {
    *TRACE_DRAGWINDOW.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_DRAGWINDOW").is_some())
}

impl super::TrapDispatcher {
    const DRAG_NO_DRAG_SENTINEL: u32 = 0x8000_8000;
    const DRAG_NO_CONSTRAINT: i16 = 0;
    const DRAG_H_AXIS_ONLY: i16 = 1;
    const DRAG_V_AXIS_ONLY: i16 = 2;
    const USER_WINDOW_KIND: u16 = 8;
    const WINDOW_KIND_OFFSET: u32 = 108;
    const WINDOW_VISIBLE_OFFSET: u32 = 110;
    /// Pascal TRUE as the Window Manager stores it in wVisible. ShowWindow
    /// pushes #1 for ShowHide ("set boolean WVISIBLE to $01, not $FF",
    /// WindowMgr.a, 28-Oct-85), and apps such as Moria compare it with 1.
    const WINDOW_VISIBLE_TRUE: u8 = 0x01;
    pub(super) const WINDOW_HILITED_OFFSET: u32 = 111;
    const WINDOW_GO_AWAY_FLAG_OFFSET: u32 = 112;
    const WINDOW_SPARE_FLAG_OFFSET: u32 = 113;
    const WINDOW_STRUC_RGN_OFFSET: u32 = 114;
    const WINDOW_CONT_RGN_OFFSET: u32 = 118;
    const WINDOW_UPDATE_RGN_OFFSET: u32 = 122;
    const WINDOW_DEF_PROC_OFFSET: u32 = 126;
    const WINDOW_DATA_HANDLE_OFFSET: u32 = 130;
    const WINDOW_TITLE_HANDLE_OFFSET: u32 = 134;
    const WINDOW_TITLE_WIDTH_OFFSET: u32 = 138;
    const WINDOW_CONTROL_LIST_OFFSET: u32 = 140;
    const WINDOW_NEXT_WINDOW_OFFSET: u32 = 144;
    const WINDOW_PIC_OFFSET: u32 = 148;
    const WINDOW_REFCON_OFFSET: u32 = 152;
    const LOWMEM_WINDOW_LIST: u32 = 0x09D6;
    const LOWMEM_CUR_ACTIVATE: u32 = 0x0A64;
    const LOWMEM_CUR_DEACTIVATE: u32 = 0x0A68;
    const LOWMEM_WMGR_PORT: u32 = 0x09DE;
    const LOWMEM_GRAY_RGN: u32 = 0x09EE;
    const LOWMEM_DRAG_PATTERN: u32 = 0x0A34;
    const LOWMEM_DRAG_HOOK: u32 = 0x09F6;
    const LOWMEM_TICKS: u32 = 0x016A;
    /// DragTheRgn's loop waits at least two ticks between iterations.
    const DRAG_REGION_CALLBACK_TICKS: u32 = 2;
    const DRAG_REGION_STUB_BYTES: u32 = 22;
    pub(super) const GRAY_DRAG_PATTERN: [u8; 8] = [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55];
    const WDEF_TRAMPOLINE_SIZE: u32 = 76;
    /// The wHit trampoline, followed by the four-byte answer slot.
    const WDEF_HIT_TRAMPOLINE_SIZE: u32 = 80;
    const WDEF_HIT_ANSWER_OFFSET: u32 = 76;
    const AUX_WIN_NEXT_OFFSET: u32 = 0;
    const AUX_WIN_OWNER_OFFSET: u32 = 4;
    pub(crate) const AUX_WIN_CTABLE_OFFSET: u32 = 8;
    const AUX_WIN_DIALOG_CITEM_OFFSET: u32 = 12;
    const AUX_WIN_FLAGS_OFFSET: u32 = 16;
    const AUX_WIN_RESERVED_OFFSET: u32 = 20;
    const AUX_WIN_REFCON_OFFSET: u32 = 24;
    const AUX_WIN_RECORD_SIZE: u32 = 28;

    fn parse_wind_template(bus: &MacMemoryBus, ptr: u32, data_len: u32) -> Option<WindTemplate> {
        // A classic WIND ends after its Pascal title. System 7 optionally
        // appends a word-aligned positioning specification after that title.
        if data_len < 19 {
            return None;
        }
        let title_len = bus.read_byte(ptr + 18) as u32;
        let title_end = 19u32.checked_add(title_len)?;
        if title_end > data_len {
            return None;
        }
        let padded_title_end = title_end.checked_add(1)? & !1;
        let position = if padded_title_end
            .checked_add(2)
            .is_some_and(|end| end <= data_len)
        {
            bus.read_word(ptr + padded_title_end)
        } else {
            0
        };
        let title = decode_mac_roman(&bus.read_bytes(ptr + 19, title_len as usize));
        Some(WindTemplate {
            bounds: Self::read_rect(bus, ptr),
            proc_id: bus.read_word(ptr + 8) as i16,
            visible: bus.read_byte(ptr + 10) != 0,
            go_away: bus.read_byte(ptr + 12) != 0,
            ref_con: bus.read_long(ptr + 14),
            title,
            position,
        })
    }

    pub(crate) fn finish_drag_result<C: CpuOps>(
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        sp: u32,
        result: u32,
    ) {
        // DragGrayRgn and DragTheRgn share the same 22-byte frame and LONGINT
        // return semantics; the latter selects DragPattern for its outline.
        bus.write_long(sp + 22, result);
        cpu.write_reg(Register::A7, sp + 22);
    }

    pub(crate) fn drag_region_result(&self, bus: &MacMemoryBus, sp: u32) -> u32 {
        let axis = bus.read_word(sp + 4) as i16;
        let slop_rect_ptr = bus.read_long(sp + 6);
        let limit_rect_ptr = bus.read_long(sp + 10);
        let start_v = bus.read_word(sp + 14) as i16;
        let start_h = bus.read_word(sp + 16) as i16;

        if slop_rect_ptr == 0 {
            return Self::DRAG_NO_DRAG_SENTINEL;
        }
        let slop_rect = Self::read_rect(bus, slop_rect_ptr);
        let (release_v, release_h) = self.current_mouse_local_point(bus);
        if !Self::point_in_rect(release_v, release_h, slop_rect) {
            return Self::DRAG_NO_DRAG_SENTINEL;
        }

        let (mut offset_v, mut offset_h) = if limit_rect_ptr != 0 {
            let limit_rect = Self::read_rect(bus, limit_rect_ptr);
            if Self::rect_is_empty(limit_rect) {
                (release_v, release_h)
            } else {
                Self::clamp_point_to_rect(release_v, release_h, limit_rect)
            }
        } else {
            (release_v, release_h)
        };

        match axis {
            Self::DRAG_H_AXIS_ONLY => offset_v = start_v,
            Self::DRAG_V_AXIS_ONLY => offset_h = start_h,
            Self::DRAG_NO_CONSTRAINT => {}
            _ => {}
        }

        let dv = offset_v.wrapping_sub(start_v) as u16 as u32;
        let dh = offset_h.wrapping_sub(start_h) as u16 as u32;
        (dv << 16) | dh
    }

    fn drag_region_local_mouse(
        (global_v, global_h): (i16, i16),
        port_bounds_origin: (i16, i16),
    ) -> (i16, i16) {
        (
            global_v.wrapping_add(port_bounds_origin.0),
            global_h.wrapping_add(port_bounds_origin.1),
        )
    }

    fn drag_region_offset(
        mouse: (i16, i16),
        start: (i16, i16),
        limit_rect: Option<(i16, i16, i16, i16)>,
        axis: i16,
    ) -> (i16, i16) {
        let (mut pinned_v, mut pinned_h) = limit_rect
            .filter(|rect| !Self::rect_is_empty(*rect))
            .map(|rect| Self::clamp_point_to_rect(mouse.0, mouse.1, rect))
            .unwrap_or(mouse);
        match axis {
            Self::DRAG_H_AXIS_ONLY => pinned_v = start.0,
            Self::DRAG_V_AXIS_ONLY => pinned_h = start.1,
            _ => {}
        }
        (
            pinned_v.wrapping_sub(start.0),
            pinned_h.wrapping_sub(start.1),
        )
    }

    fn offset_dragged_region(
        bus: &mut MacMemoryBus,
        tracking: &mut super::dispatch::RegionTrackingState,
        mouse: (i16, i16),
    ) -> (i16, i16) {
        let offset = Self::drag_region_offset(
            mouse,
            tracking.start_mouse,
            tracking.limit_rect,
            tracking.axis,
        );
        if Self::point_in_rect(mouse.0, mouse.1, tracking.slop_rect) {
            // Move the caller's complete region, not only our feedback bbox.
            // Apply the incremental change so stationary polls and slop
            // reentry cannot add the original drag delta a second time.
            let dv = offset.0.wrapping_sub(tracking.applied_offset.0);
            let dh = offset.1.wrapping_sub(tracking.applied_offset.1);
            if dv != 0 || dh != 0 {
                Self::offset_region(bus, tracking.region_handle, dh, dv);
            }
            tracking.applied_offset = offset;
        }
        offset
    }

    /// Run DragTheRgn's per-iteration callbacks from retained tracking.
    ///
    /// While the button stays down the ROM loop (WindowMgr.a DragTheRgn,
    /// NoMotion) calls the non-NIL actionProc, then the DragHook low-memory
    /// procedure, and waits at least two ticks before polling WaitMouseUp
    /// again. Both are parameterless procedures (Inside Macintosh Volume I,
    /// I-324). Execution enters a guest stub that makes those calls and jumps
    /// back to the trap, which re-fires with the tracking state intact.
    fn enter_drag_region_callbacks<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        tracking: &mut super::dispatch::RegionTrackingState,
    ) {
        let ram_limit = bus.ram_size().saturating_sub(2);
        let valid = |proc_ptr: u32| proc_ptr != 0 && proc_ptr <= ram_limit;
        let action_proc = tracking.action_proc;
        if !valid(action_proc) && !valid(bus.read_long(Self::LOWMEM_DRAG_HOOK)) {
            return;
        }
        let tick = bus.read_long(Self::LOWMEM_TICKS);
        if tracking
            .last_callback_tick
            .is_some_and(|last| tick.wrapping_sub(last) < Self::DRAG_REGION_CALLBACK_TICKS)
        {
            return;
        }
        if tracking.callback_stub == 0 {
            let stub = bus.alloc(Self::DRAG_REGION_STUB_BYTES);
            if stub == 0 {
                return;
            }
            if valid(action_proc) {
                bus.write_word(stub, 0x4EB9); // JSR actionProc
                bus.write_long(stub + 2, action_proc);
            } else {
                for offset in [0, 2, 4] {
                    bus.write_word(stub + offset, 0x4E71); // NOP
                }
            }
            bus.write_word(stub + 6, 0x2038); // MOVE.L DragHook,D0
            bus.write_word(stub + 8, Self::LOWMEM_DRAG_HOOK as u16);
            bus.write_word(stub + 10, 0x6704); // BEQ.S over the call
            bus.write_word(stub + 12, 0x2040); // MOVEA.L D0,A0
            bus.write_word(stub + 14, 0x4E90); // JSR (A0)
            bus.write_word(stub + 16, 0x4EF9); // JMP trap
            bus.write_long(stub + 18, cpu.read_reg(Register::PC).wrapping_sub(2));
            tracking.callback_stub = stub;
        }
        tracking.last_callback_tick = Some(tick);
        cpu.write_reg(Register::PC, tracking.callback_stub);
    }

    fn refresh_region_drag_outline(
        &self,
        bus: &mut MacMemoryBus,
        tracking: &mut super::dispatch::RegionTrackingState,
        mouse: (i16, i16),
    ) {
        let (delta_v, delta_h) = Self::offset_dragged_region(bus, tracking, mouse);
        let (top, left, bottom, right) = tracking.original_outline_rect;
        let local_rect = (
            top.wrapping_add(delta_v),
            left.wrapping_add(delta_h),
            bottom.wrapping_add(delta_v),
            right.wrapping_add(delta_h),
        );
        let global_rect = (
            local_rect.0.wrapping_sub(tracking.port_bounds_origin.0),
            local_rect.1.wrapping_sub(tracking.port_bounds_origin.1),
            local_rect.2.wrapping_sub(tracking.port_bounds_origin.0),
            local_rect.3.wrapping_sub(tracking.port_bounds_origin.1),
        );
        let next_outline =
            Self::point_in_rect(mouse.0, mouse.1, tracking.slop_rect).then_some(global_rect);
        if tracking.outline_rect == next_outline {
            return;
        }
        self.restore_window_drag_outline_pixels(bus, &tracking.outline_saved_pixels);
        tracking.outline_saved_pixels.clear();
        tracking.outline_rect = next_outline;
        if next_outline.is_some() {
            // System 7 WindowMgr.a DrawDraggedRgn uses PaintRgn in the
            // caller's port. Clip the finished frame, not its bounding box.
            let (_, _, width, height, _) = self.get_screen_params();
            let (top, left) = tracking.port_bounds_origin;
            let clip = Self::drawpicture_current_port_pixel_clip(
                bus,
                *self.current_port,
                top,
                left,
                width as u16,
                height as u16,
            );
            for (t, l, b, r) in Self::region_drag_outline_strips(tracking) {
                for y in t.max(0)..b.min(height) {
                    for (start, end) in
                        super::pict::dst_clip_row_spans(clip.as_ref(), y.into(), l.into(), r.into())
                    {
                        let span = (y, start as i16, y + 1, end as i16);
                        if let Some(saved) = self.save_screen_rect_pixels(bus, span) {
                            tracking.outline_saved_pixels.push(saved);
                        }
                    }
                }
            }
            self.draw_region_drag_outline(bus, tracking);
        }
    }

    /// The screen strips covering the region's outline at its current
    /// position: the frame of the region itself when it is not a rectangle.
    fn region_drag_outline_strips(
        tracking: &super::dispatch::RegionTrackingState,
    ) -> Vec<(i16, i16, i16, i16)> {
        let Some(rect) = tracking.outline_rect else {
            return Vec::new();
        };
        let Some(runs) = tracking.outline_runs.as_ref() else {
            return Self::window_drag_outline_strips(rect);
        };
        let delta_v = rect.0.wrapping_sub(tracking.original_outline_rect.0);
        let delta_h = rect.1.wrapping_sub(tracking.original_outline_rect.1);
        runs.iter()
            .map(|&(v, left, right)| {
                let top = v.wrapping_add(delta_v);
                (
                    top,
                    left.wrapping_add(delta_h),
                    top.wrapping_add(1),
                    right.wrapping_add(delta_h),
                )
            })
            .collect()
    }

    pub(crate) fn draw_region_drag_outline(
        &self,
        bus: &mut MacMemoryBus,
        tracking: &super::dispatch::RegionTrackingState,
    ) {
        self.invert_drag_strips(
            bus,
            tracking
                .outline_saved_pixels
                .iter()
                .map(|&(y, x, w, h, _)| (y, x, y + h, x + w))
                .collect(),
            tracking.outline_pattern,
        );
    }

    /// The frame DragTheRgn drags for a non-rectangular region.
    ///
    /// The ROM (WindowMgr.a DragTheRgn) copies the region, insets the copy by
    /// (1,1) and subtracts it, then paints that frame at each position. A
    /// pixel is in the frame when it is in the region and one of its eight
    /// neighbours is not. Returns `None` for rectangular or oversized
    /// regions, whose outline is the bounding rectangle's frame.
    fn region_frame_runs(
        bus: &MacMemoryBus,
        region_handle: u32,
        bbox: (i16, i16, i16, i16),
    ) -> Option<Vec<(i16, i16, i16)>> {
        const MAX_FRAME_AREA: usize = 1 << 20;
        let rgn_ptr = bus.read_long(region_handle);
        if rgn_ptr == 0 || bus.read_word(rgn_ptr) <= 10 || Self::rect_is_empty(bbox) {
            return None;
        }
        let (top, left, bottom, right) = bbox;
        let width = (i32::from(right) - i32::from(left)) as usize;
        let height = (i32::from(bottom) - i32::from(top)) as usize;
        if width.checked_mul(height)? > MAX_FRAME_AREA {
            return None;
        }
        let cache = Self::build_region_membership_cache(bus, region_handle, top, bottom)?;
        let mut inside = vec![false; width * height];
        for (row, endpoints) in cache.rows.iter().enumerate().take(height) {
            for (col, cell) in inside[row * width..(row + 1) * width].iter_mut().enumerate() {
                *cell = Self::endpoints_contain_point(endpoints, left.wrapping_add(col as i16));
            }
        }
        let is_inside = |row: isize, col: isize| {
            row >= 0
                && col >= 0
                && (row as usize) < height
                && (col as usize) < width
                && inside[row as usize * width + col as usize]
        };
        let mut runs = Vec::new();
        for row in 0..height {
            let mut run_start = None;
            for col in 0..=width {
                let framed = col < width && inside[row * width + col] && {
                    let (r, c) = (row as isize, col as isize);
                    (-1..=1).any(|dr| (-1..=1).any(|dc| !is_inside(r + dr, c + dc)))
                };
                match (framed, run_start) {
                    (true, None) => run_start = Some(col),
                    (false, Some(start)) => {
                        let v = top.wrapping_add(row as i16);
                        runs.push((
                            v,
                            left.wrapping_add(start as i16),
                            left.wrapping_add(col as i16),
                        ));
                        run_start = None;
                    }
                    _ => {}
                }
            }
        }
        Some(runs)
    }

    pub(crate) fn handle_drag_region_trap<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        use_drag_pattern: bool,
    ) -> Result<()> {
        if let Some(mut tracking) = self.region_tracking.take() {
            let (down, global) = self.poll_window_tracking(bus);
            let mouse = Self::drag_region_local_mouse(global, tracking.port_bounds_origin);
            if down {
                self.refresh_region_drag_outline(bus, &mut tracking, mouse);
                cpu.write_reg(Register::A7, tracking.stack_ptr);
                self.enter_drag_region_callbacks(cpu, bus, &mut tracking);
                self.region_tracking = Some(tracking);
                return Ok(());
            }

            if tracking.callback_stub != 0 {
                bus.free(tracking.callback_stub);
            }
            Self::offset_dragged_region(bus, &mut tracking, mouse);
            self.restore_window_drag_outline_pixels(bus, &tracking.outline_saved_pixels);
            let result = if Self::point_in_rect(mouse.0, mouse.1, tracking.slop_rect) {
                let (delta_v, delta_h) = Self::drag_region_offset(
                    mouse,
                    tracking.start_mouse,
                    tracking.limit_rect,
                    tracking.axis,
                );
                ((delta_v as u16 as u32) << 16) | u32::from(delta_h as u16)
            } else {
                Self::DRAG_NO_DRAG_SENTINEL
            };
            Self::finish_drag_result(cpu, bus, tracking.stack_ptr, result);
            return Ok(());
        }

        let sp = cpu.read_reg(Register::A7);
        if !self.window_tracking_button_down(bus) {
            let result = self.drag_region_result(bus, sp);
            Self::finish_drag_result(cpu, bus, sp, result);
            return Ok(());
        }
        let region_handle = bus.read_long(sp + 18);
        let slop_rect_ptr = bus.read_long(sp + 6);
        if region_handle == 0 || slop_rect_ptr == 0 {
            Self::finish_drag_result(cpu, bus, sp, Self::DRAG_NO_DRAG_SENTINEL);
            return Ok(());
        }
        let Some(original_outline_rect) = Self::region_handle_rect(bus, region_handle) else {
            Self::finish_drag_result(cpu, bus, sp, Self::DRAG_NO_DRAG_SENTINEL);
            return Ok(());
        };

        let start_mouse = (bus.read_word(sp + 14) as i16, bus.read_word(sp + 16) as i16);
        let limit_rect_ptr = bus.read_long(sp + 10);
        let raw_bounds = self.port_bounds_top_left(bus, *self.current_port);
        let (global_v, global_h) = self.window_tracking_mouse_pos(bus);
        let local_v = global_v.wrapping_add(raw_bounds.0);
        let local_h = global_h.wrapping_add(raw_bounds.1);
        let port_bounds_origin = if (start_mouse.0.wrapping_sub(global_v)).abs() <= 5
            && (start_mouse.1.wrapping_sub(global_h)).abs() <= 5
            && ((start_mouse.0.wrapping_sub(local_v)).abs() > 5
                || (start_mouse.1.wrapping_sub(local_h)).abs() > 5)
        {
            (0, 0)
        } else {
            raw_bounds
        };
        let outline_pattern = if use_drag_pattern {
            let mut pattern = [0u8; 8];
            for (offset, byte) in pattern.iter_mut().enumerate() {
                *byte = bus.read_byte(Self::LOWMEM_DRAG_PATTERN + offset as u32);
            }
            pattern
        } else {
            Self::GRAY_DRAG_PATTERN
        };
        let mut tracking = super::dispatch::RegionTrackingState {
            stack_ptr: sp,
            region_handle,
            applied_offset: (0, 0),
            start_mouse,
            port_bounds_origin,
            limit_rect: (limit_rect_ptr != 0).then(|| Self::read_rect(bus, limit_rect_ptr)),
            slop_rect: Self::read_rect(bus, slop_rect_ptr),
            axis: bus.read_word(sp + 4) as i16,
            original_outline_rect,
            outline_rect: None,
            outline_saved_pixels: Vec::new(),
            outline_pattern,
            action_proc: bus.read_long(sp),
            callback_stub: 0,
            last_callback_tick: None,
            outline_runs: Self::region_frame_runs(bus, region_handle, original_outline_rect),
        };
        let mouse = Self::drag_region_local_mouse((global_v, global_h), port_bounds_origin);
        self.refresh_region_drag_outline(bus, &mut tracking, mouse);
        self.region_tracking = Some(tracking);
        cpu.write_reg(Register::A7, sp);
        Ok(())
    }

    fn rect_is_empty(rect: (i16, i16, i16, i16)) -> bool {
        rect.2 <= rect.0 || rect.3 <= rect.1
    }

    fn read_rect(bus: &MacMemoryBus, rect_ptr: u32) -> (i16, i16, i16, i16) {
        (
            bus.read_word(rect_ptr) as i16,
            bus.read_word(rect_ptr + 2) as i16,
            bus.read_word(rect_ptr + 4) as i16,
            bus.read_word(rect_ptr + 6) as i16,
        )
    }

    pub(super) fn point_in_rect(v: i16, h: i16, rect: (i16, i16, i16, i16)) -> bool {
        v >= rect.0 && v < rect.2 && h >= rect.1 && h < rect.3
    }

    fn clamp_point_to_rect(v: i16, h: i16, rect: (i16, i16, i16, i16)) -> (i16, i16) {
        (
            v.clamp(rect.0, rect.2.wrapping_sub(1)),
            h.clamp(rect.1, rect.3.wrapping_sub(1)),
        )
    }

    fn current_mouse_local_point(&self, bus: &MacMemoryBus) -> (i16, i16) {
        let (v, h) = self.input_state.mouse_position();
        if *self.current_port == 0 {
            return (v, h);
        }
        let (bounds_top, bounds_left) = self.port_bounds_top_left(bus, *self.current_port);
        (v.wrapping_add(bounds_top), h.wrapping_add(bounds_left))
    }

    fn copy_color_table_resource(
        &mut self,
        bus: &mut MacMemoryBus,
        resource_type: [u8; 4],
        table_id: i16,
    ) -> Option<u32> {
        let resource_ptr = self
            .find_or_load_resource_any(bus, resource_type, table_id)
            .map(|(_, ptr)| ptr)
            .or_else(|| match (&resource_type, table_id) {
                (b"wctb", 0) => self.synthesize_system_wctb(bus, 0),
                _ => None,
            })?;

        if bus.get_alloc_size(resource_ptr).unwrap_or(0) < 8 {
            return None;
        }

        let table_size = bus.read_word(resource_ptr + 6);
        if table_size == 0xFFFF {
            return Some(self.default_window_color_table_handle(bus));
        }

        let entry_count = u32::from(table_size) + 1;
        let byte_size = 8 + entry_count * 8;
        if bus.get_alloc_size(resource_ptr).unwrap_or(0) < byte_size {
            return None;
        }
        let ctab_ptr = bus.alloc(byte_size);
        for offset in 0..byte_size {
            bus.write_byte(ctab_ptr + offset, bus.read_byte(resource_ptr + offset));
        }
        let seed = self.next_color_table_seed();
        bus.write_long(ctab_ptr, seed);
        let ctab_handle = bus.alloc_master_pointer();
        bus.write_long(ctab_handle, ctab_ptr);
        Some(ctab_handle)
    }

    fn copy_window_color_table_resource(&mut self, bus: &mut MacMemoryBus, table_id: i16) -> u32 {
        self.copy_color_table_resource(bus, *b"wctb", table_id)
            .unwrap_or(0)
    }

    pub(crate) fn copy_dialog_color_table_resource(
        &mut self,
        bus: &mut MacMemoryBus,
        table_id: i16,
    ) -> Option<u32> {
        self.copy_color_table_resource(bus, *b"dctb", table_id)
    }

    fn window_content_color(bus: &MacMemoryBus, ctab_handle: u32) -> Option<(u16, u16, u16)> {
        if ctab_handle == 0 {
            return None;
        }
        let ctab_ptr = bus.read_long(ctab_handle);
        if ctab_ptr == 0 {
            return None;
        }

        // WCTab/DCTab resources contain the semantic Window Manager
        // roles. A device ColorTable instead contains indexed palette entries
        // and must not be interpreted as window-part identifiers.
        let table_size = bus.read_word(ctab_ptr + 6);
        if table_size == 0xFFFF || table_size > 12 {
            return None;
        }

        let entry_count = u32::from(table_size) + 1;
        for index in 0..entry_count {
            let entry = ctab_ptr + 8 + index * 8;
            if bus.read_word(entry) == 0 {
                return Some((
                    bus.read_word(entry + 2),
                    bus.read_word(entry + 4),
                    bus.read_word(entry + 6),
                ));
            }
        }

        None
    }

    pub(crate) fn window_semantic_color(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
        part: u16,
    ) -> Option<(u16, u16, u16)> {
        let aux_handle = *self.window_aux_records.get(&window_ptr)?;
        let aux_ptr = bus.read_long(aux_handle);
        let ctab_handle = bus.read_long(aux_ptr + Self::AUX_WIN_CTABLE_OFFSET);
        let ctab_ptr = bus.read_long(ctab_handle);
        if ctab_ptr == 0 {
            return None;
        }

        // WCTab/DCTab resources contain the five semantic Window Manager
        // roles. A device ColorTable instead contains indexed palette entries
        // and must not be interpreted as window-part identifiers.
        let table_size = bus.read_word(ctab_ptr + 6);
        if table_size == 0xFFFF || table_size > 4 {
            return None;
        }
        for index in 0..=u32::from(table_size) {
            let entry = ctab_ptr + 8 + index * 8;
            if bus.read_word(entry) == part {
                return Some((
                    bus.read_word(entry + 2),
                    bus.read_word(entry + 4),
                    bus.read_word(entry + 6),
                ));
            }
        }
        None
    }

    pub(crate) fn apply_window_color_table(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        ctab_handle: u32,
    ) {
        let Some((r, g, b)) = Self::window_content_color(bus, ctab_handle) else {
            return;
        };

        let is_cgrafport = (bus.read_word(window_ptr + 6) & 0xC000) == 0xC000;
        let mut state = self
            .port_draw_states
            .get(&window_ptr)
            .copied()
            .unwrap_or_else(PortDrawState::default);
        state.bg_color = (r, g, b);
        state.pm_bg_color = None;
        self.port_draw_states.insert(window_ptr, state);

        if is_cgrafport {
            bus.write_word(window_ptr + 42, r);
            bus.write_word(window_ptr + 44, g);
            bus.write_word(window_ptr + 46, b);
            self.resolve_port_color_pixels(
                bus,
                window_ptr,
                state.fg_color,
                (r, g, b),
                false,
                true,
                false,
            );
        } else {
            let legacy_color = if (r, g, b) == (0, 0, 0) {
                0x00000021
            } else if (r, g, b) == (0xFFFF, 0xFFFF, 0xFFFF) {
                0x0000001E
            } else {
                0
            };
            bus.write_long(window_ptr + 84, legacy_color);
        }

        if *self.current_port == window_ptr {
            self.bg_color = (r, g, b);
            self.pm_bg_color = None;
            self.sync_current_port_draw_state(bus);
        }
    }

    fn default_window_color_table_handle(&mut self, bus: &mut MacMemoryBus) -> u32 {
        if let Some(ptr) = self.synthesize_system_wctb(bus, 0) {
            return self.get_or_create_resource_handle(bus, *b"wctb", 0, ptr);
        }
        0
    }

    /// A PowerPC process builds its dialogs in its own heap, so the 68K
    /// Window Manager has no AuxWin record for them. When a mixed-mode 68K
    /// definition procedure (Blizzard's tab CDEF) asks GetAuxWin about such a
    /// dialog, expose the dctb GetNewDialog attached to it, as SetWinColor
    /// would have installed it on a real Mac (DialogMgr.a setUpCDialog).
    fn native_dialog_aux_record(&mut self, bus: &mut MacMemoryBus, window_ptr: u32) -> u32 {
        // WindowRecord plus the DialogRecord fields through aDefItem.
        const DIALOG_RECORD_SIZE: u32 = 170;
        if window_ptr == 0 || !Self::guest_range_in_ram(bus, window_ptr, DIALOG_RECORD_SIZE) {
            return 0;
        }
        let native = self
            .process_memory_manager()
            .borrow()
            .native_heap_contains(window_ptr, DIALOG_RECORD_SIZE);
        let Some(color_table) = self.window_list.dialog_color_table(window_ptr) else {
            return 0;
        };
        if !native || !Self::guest_range_in_ram(bus, color_table, 4) {
            return 0;
        }
        self.ensure_window_aux_record(bus, window_ptr, color_table)
    }

    pub(crate) fn ensure_window_aux_record(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        ctab_handle: u32,
    ) -> u32 {
        if window_ptr == 0 {
            return 0;
        }

        let ctab_handle = if ctab_handle != 0 {
            ctab_handle
        } else {
            self.default_window_color_table_handle(bus)
        };

        if let Some(&aux_handle) = self.window_aux_records.get(&window_ptr) {
            let aux_ptr = bus.read_long(aux_handle);
            if aux_ptr != 0 {
                bus.write_long(aux_ptr + Self::AUX_WIN_OWNER_OFFSET, window_ptr);
                bus.write_long(aux_ptr + Self::AUX_WIN_CTABLE_OFFSET, ctab_handle);
            }
            return aux_handle;
        }

        let aux_ptr = bus.alloc(Self::AUX_WIN_RECORD_SIZE);
        let aux_handle = bus.alloc_master_pointer();
        bus.write_long(aux_handle, aux_ptr);
        bus.write_long(aux_ptr + Self::AUX_WIN_NEXT_OFFSET, 0);
        bus.write_long(aux_ptr + Self::AUX_WIN_OWNER_OFFSET, window_ptr);
        bus.write_long(aux_ptr + Self::AUX_WIN_CTABLE_OFFSET, ctab_handle);
        bus.write_long(aux_ptr + Self::AUX_WIN_DIALOG_CITEM_OFFSET, 0);
        bus.write_long(aux_ptr + Self::AUX_WIN_FLAGS_OFFSET, 0);
        bus.write_long(aux_ptr + Self::AUX_WIN_RESERVED_OFFSET, 0);
        bus.write_long(aux_ptr + Self::AUX_WIN_REFCON_OFFSET, 0);
        self.window_aux_records.insert(window_ptr, aux_handle);
        aux_handle
    }

    pub(crate) fn set_window_dialog_item_color_table(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        item_color_table: u32,
    ) {
        let aux_handle = self
            .window_aux_records
            .get(&window_ptr)
            .copied()
            .unwrap_or_else(|| self.ensure_window_aux_record(bus, window_ptr, 0));
        let aux_ptr = bus.read_long(aux_handle);
        if aux_ptr != 0 {
            bus.write_long(
                aux_ptr + Self::AUX_WIN_DIALOG_CITEM_OFFSET,
                item_color_table,
            );
        }
    }

    pub(crate) fn window_dialog_item_color_table(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> u32 {
        self.window_aux_records
            .get(&window_ptr)
            .map(|handle| bus.read_long(*handle))
            .filter(|ptr| *ptr != 0)
            .map(|ptr| bus.read_long(ptr + Self::AUX_WIN_DIALOG_CITEM_OFFSET))
            .unwrap_or(0)
    }

    pub(crate) fn rect_intersection(
        a: (i16, i16, i16, i16),
        b: (i16, i16, i16, i16),
    ) -> Option<(i16, i16, i16, i16)> {
        crate::window_manager::rect_intersection(a, b)
    }

    fn region_handle_rect_with_min_size(
        bus: &MacMemoryBus,
        handle: u32,
        min_size: u16,
    ) -> Option<(i16, i16, i16, i16)> {
        if handle == 0 {
            return None;
        }
        let ptr = bus.read_long(handle);
        if ptr == 0 || bus.read_word(ptr) < min_size {
            return None;
        }
        Self::region_handle_rect(bus, handle)
    }

    pub(super) fn rect_union(
        a: Option<(i16, i16, i16, i16)>,
        b: Option<(i16, i16, i16, i16)>,
    ) -> Option<(i16, i16, i16, i16)> {
        match (a, b) {
            (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    fn rect_union_all(rects: [Option<(i16, i16, i16, i16)>; 4]) -> Option<(i16, i16, i16, i16)> {
        rects
            .into_iter()
            .fold(None, |acc, rect| Self::rect_union(acc, rect))
    }

    fn merge_window_update_region(
        &self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        rect: (i16, i16, i16, i16),
    ) {
        let update_handle = bus.read_long(window_ptr + Self::WINDOW_UPDATE_RGN_OFFSET);
        let merged = Self::rect_union(Self::region_handle_rect(bus, update_handle), Some(rect));
        Self::write_region_handle_rect(bus, update_handle, merged);
    }

    pub(super) fn rect_difference_parts(src: WindowRect, cut: WindowRect) -> Vec<WindowRect> {
        crate::window_manager::rect_difference_parts(src, cut)
    }

    fn repaint_resize_exposure(
        &mut self,
        bus: &mut MacMemoryBus,
        window: u32,
        previous: WindowRect,
        next: WindowRect,
    ) {
        if previous == next {
            return;
        }
        // SizeWindow preserves the window's position and redraws its frame;
        // the Window Manager also updates windows uncovered by geometry changes.
        // Inside Macintosh Volume I (1985), I-278 and I-287--I-293.
        let behind = self.visible_windows_behind(bus, window);
        let structures: Vec<_> = self.window_list.windows().into_iter()
            .filter(|&window| self.window_visible(bus, window))
            .filter_map(|window| self.window_structure_rect(bus, window))
            .collect();
        for exposed in Self::rect_difference_parts(previous, next) {
            self.invalidate_exposed_windows(bus, &behind, Some(exposed));
            let mut desktop = vec![exposed];
            for &structure in &structures {
                desktop = desktop.into_iter()
                    .flat_map(|rect| Self::rect_difference_parts(rect, structure))
                    .collect();
            }
            for (top, left, bottom, right) in desktop {
                self.erase_exposed_desktop_rect(bus, top, left, bottom, right);
            }
        }
        for behind in behind {
            self.draw_single_window_chrome_inline(bus, behind, behind == self.front_window);
        }
        self.draw_single_window_chrome_inline(bus, window, window == self.front_window);
    }

    /// Grow a Dialog Manager window after AppendDITL adds items beyond its
    /// current portRect. Keep the window regions in step with the port so
    /// drawing, hit testing, and ModalDialog all see the new area.
    pub(super) fn grow_dialog_window(
        &mut self,
        bus: &mut MacMemoryBus,
        window: u32,
        height: i16,
        width: i16,
    ) {
        let old_structure = self
            .window_visible(bus, window)
            .then(|| self.window_structure_rect(bus, window))
            .flatten();
        let old_content = self.window_content_rect(bus, window);
        bus.write_word(window + 20, height as u16);
        bus.write_word(window + 22, width as u16);

        let content_top = old_content.map(|rect| rect.0).unwrap_or(0);
        let local_content = (content_top, 0, height, width);
        let global_content = self.window_local_rect_to_global(bus, window, local_content);
        let global_structure =
            self.window_structure_global_rect_for_window(bus, window, global_content);
        Self::write_region_handle_rect(
            bus,
            bus.read_long(window + Self::WINDOW_CONT_RGN_OFFSET),
            Some(global_content),
        );
        Self::write_region_handle_rect(
            bus,
            bus.read_long(window + Self::WINDOW_STRUC_RGN_OFFSET),
            Some(global_structure),
        );
        for offset in [24, 28] {
            let handle = bus.read_long(window + offset);
            if handle != 0 {
                let region = bus.read_long(handle);
                if region != 0 {
                    bus.write_word(region + 6, height as u16);
                    bus.write_word(region + 8, width as u16);
                }
            }
        }
        self.recalculate_window_vis_regions(bus);
        if window == self.front_window {
            self.window_bounds = Self::dialog_screen_bounds(bus, window);
        }
        if let Some(previous) = old_structure {
            self.repaint_resize_exposure(bus, window, previous, global_structure);
        }
    }

    fn rect_difference_bbox(
        src: (i16, i16, i16, i16),
        cut: (i16, i16, i16, i16),
    ) -> Option<(i16, i16, i16, i16)> {
        let Some(intersection) = Self::rect_intersection(src, cut) else {
            return Some(src);
        };

        let mut remaining = None;
        for rect in [
            (src.0, src.1, intersection.0, src.3),
            (intersection.2, src.1, src.2, src.3),
            (intersection.0, src.1, intersection.2, intersection.1),
            (intersection.0, intersection.3, intersection.2, src.3),
        ] {
            if !Self::rect_is_empty(rect) {
                remaining = Self::rect_union(remaining, Some(rect));
            }
        }
        remaining
    }

    fn alloc_rect_region_handle(bus: &mut MacMemoryBus, rect: Option<(i16, i16, i16, i16)>) -> u32 {
        let ptr = bus.alloc(10);
        let handle = bus.alloc_master_pointer();
        bus.write_long(handle, ptr);
        Self::write_region_handle_rect(bus, handle, rect);
        handle
    }

    pub(crate) fn window_uses_custom_def_proc(&self, bus: &MacMemoryBus, window_ptr: u32) -> bool {
        if window_ptr == 0 {
            return false;
        }
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        window_definition::is_application_definition(proc_id)
            && bus.read_long(window_ptr + Self::WINDOW_DEF_PROC_OFFSET) != 0
    }

    fn window_def_proc_handle(&mut self, bus: &mut MacMemoryBus, proc_id: i16) -> u32 {
        let wdef_id = window_definition::resource_id(proc_id);
        if window_definition::is_application_definition(proc_id) {
            return self
                .find_or_load_resource_any(bus, *b"WDEF", wdef_id)
                .map(|(_, ptr)| ptr)
                .map(|ptr| self.get_or_create_resource_handle(bus, *b"WDEF", wdef_id, ptr))
                .unwrap_or(0);
        }

        // WindowRecord.windowDefProc is guest-visible state, including for
        // the standard ROM-backed definitions. Macintosh Toolbox Essentials
        // (1992), pp. 4-66 and 4-145, says the Window Manager resolves the
        // WDEF and stores its handle in this field when creating a window.
        self.synthesize_system_wdef(bus, wdef_id)
            .map(|ptr| self.get_or_create_resource_handle_in_file(bus, *b"WDEF", wdef_id, ptr, 0))
            .unwrap_or(0)
    }

    fn window_def_proc_addr(bus: &MacMemoryBus, def_handle: u32) -> u32 {
        if def_handle == 0 {
            return 0;
        }
        let def_ptr = bus.read_long(def_handle);
        if def_ptr != 0 {
            def_ptr
        } else {
            def_handle
        }
    }

    fn get_or_create_window_def_trampoline(&mut self, bus: &mut MacMemoryBus) -> u32 {
        if self.window_def_trampoline != 0 {
            return self.window_def_trampoline;
        }

        let tramp = bus.alloc(Self::WDEF_TRAMPOLINE_SIZE);
        bus.write_word(tramp, 0x48E7); // MOVEM.L D0-D3/A0-A3,-(SP)
        bus.write_word(tramp + 2, 0xF0F0);
        bus.write_word(tramp + 4, 0x2F3C); // MOVE.L #result,-(SP)
        bus.write_word(tramp + 10, 0x3F3C); // MOVE.W #varCode,-(SP)
        bus.write_word(tramp + 14, 0x2F3C); // MOVE.L #theWindow,-(SP)
        bus.write_word(tramp + 20, 0x3F3C); // MOVE.W #message,-(SP)
        bus.write_word(tramp + 24, 0x2F3C); // MOVE.L #param,-(SP)
        bus.write_word(tramp + 30, 0x4EB9); // JSR abs.L
        bus.write_word(tramp + 36, 0x2E7C); // MOVEA.L #savedRegsSP,A7
        bus.write_word(tramp + 42, 0x4CDF); // MOVEM.L (SP)+,D0-D3/A0-A3
        bus.write_word(tramp + 44, 0x0F0F);
        bus.write_word(tramp + 46, 0x4E75); // RTS (patched to JMP for chains)
        self.window_def_trampoline = tramp;
        tramp
    }

    fn write_window_def_trampoline(
        bus: &mut MacMemoryBus,
        tramp: u32,
        variant: i16,
        window_ptr: u32,
        message: i16,
        param: u32,
        proc_addr: u32,
        return_slot: u32,
        next_trampoline: Option<u32>,
        restore_cgraf_fields: Option<(u32, u32)>,
        restore_port: Option<u32>,
    ) {
        bus.write_word(tramp, 0x48E7);
        bus.write_word(tramp + 2, 0xF0F0);
        bus.write_word(tramp + 4, 0x2F3C);
        bus.write_long(tramp + 6, 0);
        bus.write_word(tramp + 10, 0x3F3C);
        bus.write_word(tramp + 12, variant as u16);
        bus.write_word(tramp + 14, 0x2F3C);
        bus.write_long(tramp + 16, window_ptr);
        bus.write_word(tramp + 20, 0x3F3C);
        bus.write_word(tramp + 22, message as u16);
        bus.write_word(tramp + 24, 0x2F3C);
        bus.write_long(tramp + 26, param);
        bus.write_word(tramp + 30, 0x4EB9);
        bus.write_long(tramp + 32, proc_addr);
        bus.write_word(tramp + 36, 0x2E7C);
        bus.write_long(tramp + 38, return_slot.wrapping_sub(32));
        bus.write_word(tramp + 42, 0x4CDF);
        bus.write_word(tramp + 44, 0x0F0F);
        match next_trampoline {
            Some(next) => {
                bus.write_word(tramp + 46, 0x4EF9); // JMP abs.L
                bus.write_long(tramp + 48, next);
            }
            None => {
                let mut at = tramp + 46;
                if let Some((graf_vars, color_fields)) = restore_cgraf_fields {
                    // MOVE.L #grafVars,window+8
                    bus.write_word(at, 0x23FC);
                    bus.write_long(at + 2, graf_vars);
                    bus.write_long(at + 6, window_ptr + 8);
                    // MOVE.L #chExtra/pnLocHFrac,window+12
                    bus.write_word(at + 10, 0x23FC);
                    bus.write_long(at + 12, color_fields);
                    bus.write_long(at + 16, window_ptr + 12);
                    at += 20;
                }
                if let Some(port) = restore_port {
                    // The Window Manager returns to the caller's port after
                    // the definition (WindowMgr.a SetWPort/RestorePort).
                    bus.write_word(at, 0x2F3C); // MOVE.L #port,-(SP)
                    bus.write_long(at + 2, port);
                    bus.write_word(at + 6, 0xA873); // _SetPort
                    at += 8;
                }
                bus.write_word(at, 0x4E75); // RTS
            }
        }
    }

    /// DrawGrowIcon on a window with an application definition: the
    /// definition draws the size box with wDrawGIcon. False for any other
    /// window, which gets the standard size box.
    pub(super) fn arm_window_def_grow_icon<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
    ) -> bool {
        if window_ptr == 0 || !self.window_uses_custom_def_proc(bus, window_ptr) {
            return false;
        }
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        self.arm_window_def_messages(
            cpu,
            bus,
            window_ptr,
            proc_id,
            window_definition::messages(WindowDefinitionEvent::DrawGrowIcon),
        )
    }

    fn arm_window_def_messages<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        proc_id: i16,
        messages: &[(i16, u32)],
    ) -> bool {
        let armed =
            self.arm_window_def_messages_from(cpu, bus, window_ptr, proc_id, messages, None);
        // A trap called through its saved address has had its caller's
        // return address popped by the dispatcher, which would jump there
        // straight after this handler. The definition chain returns there
        // instead, once it has run.
        if armed {
            if let Some(caller) = self.current_trap_caller {
                bus.write_long(cpu.read_reg(Register::A7), caller);
                self.preserve_auto_pop_pc_once = true;
            }
        }
        armed
    }

    /// As `arm_window_def_messages`, with the first message's trampoline
    /// supplied by a caller that arms several definitions at once; otherwise
    /// they would all share the one reusable trampoline.
    fn arm_window_def_messages_from<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        proc_id: i16,
        messages: &[(i16, u32)],
        first_trampoline: Option<u32>,
    ) -> bool {
        if messages.is_empty() || !window_definition::is_application_definition(proc_id) {
            return false;
        }

        let def_handle = bus.read_long(window_ptr + Self::WINDOW_DEF_PROC_OFFSET);
        let proc_addr = Self::window_def_proc_addr(bus, def_handle);
        if proc_addr == 0
            || !crate::guest_procedure::m68k_definition_entry_is_callable(bus.read_word(proc_addr))
        {
            return false;
        }

        // Window definition functions are Pascal functions:
        // FUNCTION MyWindow(varCode: Integer; theWindow: WindowPtr;
        //                   message: Integer; param: LongInt): LongInt;
        // They live in 'WDEF' resources, receive the variation code from the
        // low four bits of the window definition ID, and draw wDraw in the
        // Window Manager port. Macintosh Toolbox Essentials 1992, pp. 4-120
        // through 4-127; Inside Macintosh Volume I 1985, pp. I-282, I-304.
        let caller_port = *self.current_port;
        let wmgr_port = self.ensure_color_window_manager_port(bus);
        self.set_current_port_state(bus, cpu, wmgr_port, None);

        // A color window lends its pixel map's bounds to the definition for
        // the whole callback chain; the final trampoline writes the color
        // fields back before guest execution resumes.
        let restore_cgraf_fields =
            window_definition::legacy_port_bounds(bus, window_ptr).map(|bounds| {
                bus.write_long(window_ptr + 8, bounds.lent[0]);
                bus.write_long(window_ptr + 12, bounds.lent[1]);
                (bounds.saved[0], bounds.saved[1])
            });

        let final_sp = cpu.read_reg(Register::A7);
        let return_pc = cpu.read_reg(Register::PC);
        let return_slot = final_sp.wrapping_sub(4);
        let variant = window_definition::variation(proc_id);
        let trampolines: Vec<u32> = (0..messages.len())
            .map(|idx| {
                if idx == 0 {
                    first_trampoline
                        .unwrap_or_else(|| self.get_or_create_window_def_trampoline(bus))
                } else {
                    bus.alloc(Self::WDEF_TRAMPOLINE_SIZE)
                }
            })
            .collect();

        for (idx, &(message, param)) in messages.iter().enumerate() {
            let next = trampolines.get(idx + 1).copied();
            let final_restore = if next.is_none() {
                restore_cgraf_fields
            } else {
                None
            };
            Self::write_window_def_trampoline(
                bus,
                trampolines[idx],
                variant,
                window_ptr,
                message,
                param,
                proc_addr,
                return_slot,
                next,
                final_restore,
                next.is_none().then_some(caller_port),
            );
        }

        bus.write_long(return_slot, return_pc);
        cpu.write_reg(Register::A7, return_slot);
        cpu.write_reg(Register::PC, trampolines[0]);
        true
    }

    /// Call `window_ptr`'s application definition with wHit for a global
    /// point. The definition returns to the PC and stack pointer the caller
    /// arranged and stores its answer at the returned address. It runs in
    /// the Window Manager port; the caller restores its own port afterwards.
    fn arm_window_def_hit<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        point: (i16, i16),
    ) -> Option<u32> {
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        if !window_definition::is_application_definition(proc_id) {
            return None;
        }
        let def_handle = bus.read_long(window_ptr + Self::WINDOW_DEF_PROC_OFFSET);
        let proc_addr = Self::window_def_proc_addr(bus, def_handle);
        if proc_addr == 0
            || !crate::guest_procedure::m68k_definition_entry_is_callable(bus.read_word(proc_addr))
        {
            return None;
        }
        let wmgr_port = self.ensure_color_window_manager_port(bus);
        self.set_current_port_state(bus, cpu, wmgr_port, None);
        let restore_cgraf_fields =
            window_definition::legacy_port_bounds(bus, window_ptr).map(|bounds| {
                bus.write_long(window_ptr + 8, bounds.lent[0]);
                bus.write_long(window_ptr + 12, bounds.lent[1]);
                (bounds.saved[0], bounds.saved[1])
            });
        let tramp = self
            .window_def_hit_free
            .pop()
            .unwrap_or_else(|| bus.alloc(Self::WDEF_HIT_TRAMPOLINE_SIZE));
        let answer = tramp + Self::WDEF_HIT_ANSWER_OFFSET;
        let return_slot = cpu.read_reg(Register::A7).wrapping_sub(4);
        bus.write_word(tramp, 0x48E7); // MOVEM.L D0-D3/A0-A3,-(SP)
        bus.write_word(tramp + 2, 0xF0F0);
        bus.write_word(tramp + 4, 0x2F3C); // MOVE.L #0,-(SP): the result
        bus.write_long(tramp + 6, 0);
        bus.write_word(tramp + 10, 0x3F3C); // MOVE.W #varCode,-(SP)
        bus.write_word(tramp + 12, window_definition::variation(proc_id) as u16);
        bus.write_word(tramp + 14, 0x2F3C); // MOVE.L #theWindow,-(SP)
        bus.write_long(tramp + 16, window_ptr);
        bus.write_word(tramp + 20, 0x3F3C); // MOVE.W #wHit,-(SP)
        bus.write_word(tramp + 22, window_definition::WHIT as u16);
        bus.write_word(tramp + 24, 0x2F3C); // MOVE.L #point,-(SP)
        bus.write_long(
            tramp + 26,
            window_definition::hit_parameter(point.0, point.1),
        );
        bus.write_word(tramp + 30, 0x4EB9); // JSR abs.L
        bus.write_long(tramp + 32, proc_addr);
        bus.write_word(tramp + 36, 0x23D7); // MOVE.L (SP),abs.L: keep the result
        bus.write_long(tramp + 38, answer);
        bus.write_word(tramp + 42, 0x2E7C); // MOVEA.L #savedRegsSP,A7
        bus.write_long(tramp + 44, return_slot.wrapping_sub(32));
        bus.write_word(tramp + 48, 0x4CDF); // MOVEM.L (SP)+,D0-D3/A0-A3
        bus.write_word(tramp + 50, 0x0F0F);
        if let Some((graf_vars, color_fields)) = restore_cgraf_fields {
            bus.write_word(tramp + 52, 0x23FC); // MOVE.L #grafVars,window+8
            bus.write_long(tramp + 54, graf_vars);
            bus.write_long(tramp + 58, window_ptr + 8);
            bus.write_word(tramp + 62, 0x23FC); // MOVE.L #colorFields,window+12
            bus.write_long(tramp + 64, color_fields);
            bus.write_long(tramp + 68, window_ptr + 12);
            bus.write_word(tramp + 72, 0x4E75); // RTS
        } else {
            bus.write_word(tramp + 52, 0x4E75); // RTS
        }
        bus.write_long(answer, 0);
        bus.write_long(return_slot, cpu.read_reg(Register::PC));
        cpu.write_reg(Register::A7, return_slot);
        cpu.write_reg(Register::PC, tramp);
        Some(answer)
    }

    /// TrackGoAway for an application definition's close box, which the
    /// caller's FindWindow reported through wHit. The definition highlights
    /// it (wDraw with wInGoAway, Macintosh Toolbox Essentials (1992),
    /// p. 4-121), and each definition call returns to the TrackGoAway trap,
    /// whose frame stays on the stack until mouse-up (p. 4-103).
    fn start_definition_go_away<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        point: (i16, i16),
    ) -> Result<()> {
        let sp = cpu.read_reg(Register::A7);
        let return_pc = cpu.read_reg(Register::PC);
        let definition = super::dispatch::DefinitionGoAway {
            tested: point,
            answer: None,
            finished: None,
            port: *self.current_port,
            device: *self.current_gdevice,
        };
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        cpu.write_reg(Register::PC, return_pc.wrapping_sub(2));
        if self.arm_window_def_messages(
            cpu,
            bus,
            window_ptr,
            proc_id,
            &[(window_definition::WDRAW, window_definition::W_IN_GO_AWAY)],
        ) {
            self.go_away_tracking = Some(super::dispatch::GoAwayTrackingState {
                window_ptr,
                stack_ptr: sp,
                hit_rect: (0, 0, 0, 0),
                highlight_rect: (0, 0, 0, 0),
                highlighted: true,
                definition: Some(definition),
            });
            return Ok(());
        }
        cpu.write_reg(Register::PC, return_pc);
        bus.write_word(sp + 8, 0);
        cpu.write_reg(Register::A7, sp + 8);
        Ok(())
    }

    /// One pass of TrackGoAway for an application definition's close box:
    /// read a pending wHit answer, toggle the highlighting when the pointer
    /// has crossed the close box, test a moved pointer, or finish at
    /// mouse-up after removing the highlighting.
    fn continue_definition_go_away<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        mut tracking: super::dispatch::GoAwayTrackingState,
    ) -> Result<()> {
        let mut definition = tracking.definition.take().expect("definition tracking");
        let window_ptr = tracking.window_ptr;
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        let trap_pc = cpu.read_reg(Register::PC).wrapping_sub(2);
        // Each definition call ran in the Window Manager port.
        self.set_current_port_state(bus, cpu, definition.port, Some(definition.device));
        cpu.write_reg(Register::A7, tracking.stack_ptr);

        if let Some(inside) = definition.finished {
            // Mac Pascal BOOLEAN occupies the high byte of its two-byte
            // result slot (TRUE = $0100).
            bus.write_word(tracking.stack_ptr + 8, if inside { 0x0100 } else { 0 });
            cpu.write_reg(Register::A7, tracking.stack_ptr + 8);
            return Ok(());
        }

        let mut toggle = false;
        if let Some(answer) = definition.answer.take() {
            let answer = self.take_window_def_hit_answer(bus, answer);
            let inside = window_definition::hit_is_go_away(answer);
            toggle = inside != tracking.highlighted;
            tracking.highlighted = inside;
        }
        let window_valid =
            self.window_list.contains(&window_ptr) && self.window_visible(bus, window_ptr);
        let (down, mouse) = self.go_away_tracking_state(bus);
        let down = down && window_valid;
        let ask = window_valid && !toggle && mouse != definition.tested;
        if !down && !toggle && !ask {
            // Mouse-up belongs to TrackGoAway's private loop rather than the
            // application's next Event Manager call.
            if let Some(index) = self.event_queue.iter().position(|event| event.what == 2) {
                self.event_queue.remove(index);
            }
            definition.finished = Some(tracking.highlighted && window_valid);
            toggle = tracking.highlighted && window_valid;
            tracking.highlighted = false;
        }

        cpu.write_reg(Register::PC, trap_pc);
        let armed = if toggle {
            self.arm_window_def_messages(
                cpu,
                bus,
                window_ptr,
                proc_id,
                &[(window_definition::WDRAW, window_definition::W_IN_GO_AWAY)],
            )
        } else if ask {
            definition.tested = mouse;
            definition.answer = self.arm_window_def_hit(cpu, bus, window_ptr, mouse);
            definition.answer.is_some()
        } else {
            false
        };
        if !armed {
            cpu.write_reg(Register::PC, trap_pc.wrapping_add(2));
            if definition.finished.is_some() || !down {
                let inside = definition.finished.unwrap_or(false);
                bus.write_word(tracking.stack_ptr + 8, if inside { 0x0100 } else { 0 });
                cpu.write_reg(Register::A7, tracking.stack_ptr + 8);
                return Ok(());
            }
        }
        tracking.definition = Some(definition);
        self.go_away_tracking = Some(tracking);
        Ok(())
    }

    /// Chained stubs that store `value` at each of `addresses` and then jump
    /// to `continuation`, first stub first.
    fn frame_redraw_stubs(
        &mut self,
        bus: &mut MacMemoryBus,
        addresses: &[u32],
        value: u32,
        continuation: u32,
    ) -> Vec<u32> {
        let mut stubs = Vec::with_capacity(addresses.len());
        let mut next = continuation;
        for &address in addresses.iter().rev() {
            next = self.frame_redraw_stub(bus, address, value, next);
            stubs.push(next);
        }
        stubs.reverse();
        stubs
    }

    /// A 16-byte stub that stores `value` at `address` and jumps to
    /// `continuation`: MOVE.L #value,address; JMP continuation.
    fn frame_redraw_stub(
        &mut self,
        bus: &mut MacMemoryBus,
        address: u32,
        value: u32,
        continuation: u32,
    ) -> u32 {
        let stub = self
            .frame_redraw_stub_free
            .pop()
            .unwrap_or_else(|| bus.alloc(16));
        bus.write_word(stub, 0x23FC);
        bus.write_long(stub + 2, value);
        bus.write_long(stub + 6, address);
        bus.write_word(stub + 10, 0x4EF9);
        bus.write_long(stub + 12, continuation);
        stub
    }

    /// ClipAbove for `window` as a region: the desktop less the structure
    /// regions of the visible windows in front of it (Inside Macintosh
    /// Volume I, p. I-296).
    fn clip_above_region(&mut self, bus: &mut MacMemoryBus, window: u32) -> u32 {
        let clip = self
            .frame_redraw_clip_free
            .pop()
            .unwrap_or_else(|| Self::alloc_rect_region_handle(bus, None));
        let gray = self.ensure_gray_region(bus);
        self.write_region_boolean_op(bus, clip, gray, gray, RegionBooleanOp::Intersection);
        let in_front: Vec<u32> = self.window_list.with_ref(|windows| {
            windows
                .iter()
                .copied()
                .take_while(|&front| front != window)
                .collect()
        });
        for front in in_front {
            if self.window_visible(bus, front) {
                let structure = bus.read_long(front + Self::WINDOW_STRUC_RGN_OFFSET);
                if structure != 0 {
                    self.write_region_boolean_op(
                        bus,
                        clip,
                        clip,
                        structure,
                        RegionBooleanOp::Difference,
                    );
                }
            }
        }
        clip
    }

    /// After SelectWindow or BringToFront, have application definitions draw
    /// the frames `window_definition::frames_redrawn_bringing_forward` names,
    /// each through ClipAbove: the Window Manager port gets that clip for
    /// the definition's wDraw and its own clip back afterwards. The
    /// definitions return to the trap, with `stack_ptr` holding its
    /// arguments again, and `finish_frame_redraws` completes the call.
    fn arm_frames_redrawn_bringing_forward<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        how: window_definition::BringForward,
        window: u32,
        previous_front: Option<u32>,
        stack_ptr: u32,
    ) -> bool {
        let frames: Vec<(u32, WindowDefinitionEvent)> =
            window_definition::frames_redrawn_bringing_forward(how, window, previous_front)
                .into_iter()
                .map(|redrawn| (redrawn, WindowDefinitionEvent::Redraw))
                .collect();
        self.arm_window_frame_redraws(cpu, bus, &frames, window, stack_ptr)
    }

    /// Invoke application WDEFs for each visible custom-WDEF window in
    /// `frames`, each clipped through `ClipAbove` in the Window Manager port,
    /// then return to the trap so `finish_frame_redraws` restores the caller's
    /// port and releases the temporary stubs and clip regions.
    fn arm_window_frame_redraws<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        frames: &[(u32, WindowDefinitionEvent)],
        key_window: u32,
        stack_ptr: u32,
    ) -> bool {
        // A call through the routine's saved trap address runs the auto-pop
        // form of the trap, whose return address the dispatcher has already
        // popped. The trap runs again after the definitions, so that address
        // goes back into its slot above the parameters for it to pop then.
        let auto_pop_return = self.current_trap_caller;
        let redrawn: Vec<(u32, WindowDefinitionEvent)> = frames
            .iter()
            .copied()
            .filter(|&(w, _)| {
                w != 0 && self.window_visible(bus, w) && self.window_uses_custom_def_proc(bus, w)
            })
            .collect();
        if redrawn.is_empty() {
            return false;
        }
        let port = *self.current_port;
        let device = *self.current_gdevice;
        let wmgr_port = self.ensure_color_window_manager_port(bus);
        let clip_field = wmgr_port + 28;
        let own_clip = bus.read_long(clip_field);
        // A basic Window Manager port that shares the color port's clipRgn
        // borrows and returns the same clip.
        let basic_port = self.ensure_window_manager_port(bus);
        let mut clip_fields = vec![clip_field];
        if basic_port != wmgr_port && bus.read_long(basic_port + 28) == own_clip {
            clip_fields.push(basic_port + 28);
        }
        let return_pc = cpu.read_reg(Register::PC);
        let saved_sp = cpu.read_reg(Register::A7);
        let entry_sp = match auto_pop_return {
            Some(caller) => {
                let slot = stack_ptr.wrapping_sub(4);
                bus.write_long(slot, caller);
                slot
            }
            None => stack_ptr,
        };
        cpu.write_reg(Register::A7, entry_sp);
        cpu.write_reg(Register::PC, return_pc.wrapping_sub(2));
        let (mut stubs, mut clips, mut trampolines) = (Vec::new(), Vec::new(), Vec::new());
        // Arm the last draw first: each draw continues with the one armed
        // before it, and the first armed returns to the trap.
        for &(frame_window, event) in redrawn.iter().rev() {
            let continuation = cpu.read_reg(Register::PC);
            let restores = self.frame_redraw_stubs(bus, &clip_fields, own_clip, continuation);
            cpu.write_reg(Register::PC, restores[0]);
            let proc_id = self.window_list.window_proc_id(frame_window).unwrap_or(0);
            let trampoline = self
                .frame_redraw_trampoline_free
                .pop()
                .unwrap_or_else(|| bus.alloc(Self::WDEF_TRAMPOLINE_SIZE));
            if !self.arm_window_def_messages_from(
                cpu,
                bus,
                frame_window,
                proc_id,
                window_definition::messages(event),
                Some(trampoline),
            ) {
                cpu.write_reg(Register::PC, continuation);
                self.frame_redraw_stub_free.extend(restores);
                self.frame_redraw_trampoline_free.push(trampoline);
                continue;
            }
            trampolines.push(trampoline);
            let clip = self.clip_above_region(bus, frame_window);
            let definition = cpu.read_reg(Register::PC);
            let lends = self.frame_redraw_stubs(bus, &clip_fields, clip, definition);
            cpu.write_reg(Register::PC, lends[0]);
            stubs.extend(restores);
            stubs.extend(lends);
            clips.push(clip);
        }
        if stubs.is_empty() {
            cpu.write_reg(Register::PC, return_pc);
            cpu.write_reg(Register::A7, saved_sp);
            self.set_current_port_state(bus, cpu, port, Some(device));
            return false;
        }
        // The definitions run first; the auto-pop return comes when the
        // trap runs again.
        if auto_pop_return.is_some() {
            self.preserve_auto_pop_pc_once = true;
        }
        self.frame_redraws.push(super::dispatch::FrameRedraws {
            stack_ptr,
            window_ptr: key_window,
            stubs,
            trampolines,
            clips,
            port,
            device,
        });
        true
    }

    /// The trap running again after `arm_frames_redrawn_bringing_forward`'s
    /// definitions returned: release its stubs and clips and restore the
    /// caller's port. False when this call armed nothing.
    fn finish_frame_redraws<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        stack_ptr: u32,
        window: u32,
    ) -> bool {
        let Some(index) = self
            .frame_redraws
            .iter()
            .rposition(|redraws| redraws.stack_ptr == stack_ptr && redraws.window_ptr == window)
        else {
            return false;
        };
        let redraws = self.frame_redraws.remove(index);
        self.frame_redraw_stub_free.extend(redraws.stubs);
        self.frame_redraw_trampoline_free
            .extend(redraws.trampolines);
        self.frame_redraw_clip_free.extend(redraws.clips);
        self.set_current_port_state(bus, cpu, redraws.port, Some(redraws.device));
        true
    }

    /// Read a wHit answer and return its trampoline for reuse.
    fn take_window_def_hit_answer(&mut self, bus: &MacMemoryBus, answer: u32) -> u32 {
        self.window_def_hit_free
            .push(answer - Self::WDEF_HIT_ANSWER_OFFSET);
        bus.read_long(answer)
    }

    fn arm_window_defs_on_create<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        proc_id: i16,
        visible: bool,
        behind: u32,
        old_front: u32,
        stack_ptr: u32,
    ) -> bool {
        let deactivated_custom_front = visible
            && behind == 0xFFFF_FFFF
            && old_front != 0
            && old_front != window_ptr
            && self.window_visible(bus, old_front)
            && self.window_uses_custom_def_proc(bus, old_front);
        if deactivated_custom_front {
            let mut frames = vec![(old_front, WindowDefinitionEvent::Redraw)];
            if self.window_uses_custom_def_proc(bus, window_ptr) {
                frames.push((
                    window_ptr,
                    WindowDefinitionEvent::Create { draws_frame: true },
                ));
            }
            self.arm_window_frame_redraws(cpu, bus, &frames, window_ptr, stack_ptr)
        } else {
            self.arm_window_def_on_create(cpu, bus, window_ptr, proc_id, true, visible)
        }
    }

    fn arm_window_def_on_create<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        proc_id: i16,
        draw_initial_frame: bool,
        visible: bool,
    ) -> bool {
        let messages = window_definition::messages(WindowDefinitionEvent::Create {
            draws_frame: draw_initial_frame && visible,
        });
        self.arm_window_def_messages(cpu, bus, window_ptr, proc_id, messages)
    }

    fn arm_window_def_draw<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
    ) -> bool {
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        self.arm_window_def_messages(
            cpu,
            bus,
            window_ptr,
            proc_id,
            window_definition::messages(WindowDefinitionEvent::Reveal),
        )
    }

    /// CloseWindow or DisposeWindow on a window with an application
    /// definition: before anything is removed, the definition receives
    /// wDispose, and the trap then runs again with its parameter still on
    /// the stack (System 7 WindowMgr.a CloseWindow sends WDisposeMsg before
    /// freeing the window's data). True when the definition was armed and
    /// the trap must return now; false when the trap should close the window,
    /// including on the run after the definition returned.
    fn arm_window_def_dispose<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        stack_ptr: u32,
    ) -> bool {
        if let Some(index) = self
            .pending_window_disposals
            .iter()
            .rposition(|&pending| pending == (stack_ptr, window_ptr))
        {
            self.pending_window_disposals.remove(index);
            return false;
        }
        if window_ptr == 0 || !self.window_uses_custom_def_proc(bus, window_ptr) {
            return false;
        }
        let proc_id = self.window_proc_id(window_ptr);
        let return_pc = cpu.read_reg(Register::PC);
        let saved_sp = cpu.read_reg(Register::A7);
        // A call through the routine's saved trap address runs the auto-pop
        // form, whose return address the dispatcher has already popped; it
        // goes back above the parameter for the second run to pop.
        let entry_sp = match self.current_trap_caller {
            Some(caller) => {
                let slot = stack_ptr.wrapping_sub(4);
                bus.write_long(slot, caller);
                slot
            }
            None => stack_ptr,
        };
        cpu.write_reg(Register::A7, entry_sp);
        cpu.write_reg(Register::PC, return_pc.wrapping_sub(2));
        // The definition returns to the trap instruction for the second run,
        // not to the saved caller, so this arms the chain directly rather
        // than through `arm_window_def_messages`, which would send a
        // saved-address call straight back to its caller.
        if !self.arm_window_def_messages_from(
            cpu,
            bus,
            window_ptr,
            proc_id,
            &[(window_definition::WDISPOSE, 0)],
            None,
        ) {
            cpu.write_reg(Register::PC, return_pc);
            cpu.write_reg(Register::A7, saved_sp);
            return false;
        }
        if self.current_trap_caller.is_some() {
            self.preserve_auto_pop_pc_once = true;
        }
        self.pending_window_disposals.push((stack_ptr, window_ptr));
        true
    }

    /// After MoveWindow or DragWindow moves a visible window, its application
    /// definition recalculates its regions and draws its frame at the new
    /// position, as on PowerPC.
    fn arm_window_def_move<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
    ) -> bool {
        self.arm_window_def_geometry(cpu, bus, window_ptr, WindowDefinitionEvent::Move)
    }

    /// After a geometry change (`Move` or `Resize`) to a visible window, its
    /// application definition recalculates its regions and draws its frame.
    fn arm_window_def_geometry<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        event: WindowDefinitionEvent,
    ) -> bool {
        if !self.window_visible(bus, window_ptr)
            || !self.window_uses_custom_def_proc(bus, window_ptr)
        {
            return false;
        }
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        self.arm_window_def_messages(
            cpu,
            bus,
            window_ptr,
            proc_id,
            window_definition::messages(event),
        )
    }

    fn desktop_gray_region_rect(&self, bus: &MacMemoryBus) -> (i16, i16, i16, i16) {
        let (_, _, width, height, _) = self.screen_mode;
        let screen_w = width.min(i16::MAX as u16) as i16;
        let screen_h = height.min(i16::MAX as u16) as i16;
        let mbar_h = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
        let top = if mbar_h > 0 && mbar_h < screen_h {
            mbar_h
        } else {
            0
        };
        (top, 0, screen_h, screen_w)
    }

    fn ensure_gray_region(&self, bus: &mut MacMemoryBus) -> u32 {
        // InitWindows creates GrayRgn as the desktop region: the active
        // screen area minus the menu bar. GetGrayRgn is a Universal Headers
        // macro that reads this handle directly from low memory at $09EE.
        // Inside Macintosh Volume I, p. I-282; Volume V, p. V-121;
        // Macintosh Toolbox Essentials 1992, pp. 4-113..4-114.
        let rect = self.desktop_gray_region_rect(bus);
        let handle = bus.read_long(Self::LOWMEM_GRAY_RGN);
        if handle != 0 && bus.read_long(handle) != 0 {
            Self::write_region_handle_rect(bus, handle, Some(rect));
            return handle;
        }

        let handle = Self::alloc_rect_region_handle(bus, Some(rect));
        bus.write_long(Self::LOWMEM_GRAY_RGN, handle);
        handle
    }

    fn ensure_root_layer(&mut self, bus: &mut MacMemoryBus) -> u32 {
        const WINDOW_RECORD_SIZE: u32 = 156;
        if self.root_layer == 0 {
            let layer = bus.alloc(WINDOW_RECORD_SIZE);
            if layer == 0 {
                return 0;
            }
            for offset in (0..WINDOW_RECORD_SIZE).step_by(4) {
                bus.write_long(layer + offset, 0);
            }
            self.root_layer = layer;
        }
        self.root_layer
    }

    pub(crate) fn ensure_window_manager_port(&mut self, bus: &mut MacMemoryBus) -> u32 {
        if self.window_manager_port != 0 {
            bus.write_long(Self::LOWMEM_WMGR_PORT, self.window_manager_port);
            self.sync_basic_window_manager_port(bus, self.window_manager_port);
            let _ = self.ensure_gray_region(bus);
            return self.window_manager_port;
        }

        let lowmem_port = bus.read_long(Self::LOWMEM_WMGR_PORT);
        if lowmem_port != 0 {
            self.window_manager_port = lowmem_port;
            self.window_manager_port_geometry = None;
            self.sync_basic_window_manager_port(bus, lowmem_port);
            let _ = self.ensure_gray_region(bus);
            return lowmem_port;
        }

        let (screen_base, row_bytes, width, height, _) = self.screen_mode;
        let bounds = (0i16, 0i16, height as i16, width as i16);
        let port_ptr = bus.alloc(256);

        let effective_screen_base = if screen_base != 0 {
            screen_base
        } else {
            bus.read_long(0x0824)
        };
        // GetWMgrPort returns a GrafPtr, not a CGrafPtr. Publish the classic
        // GrafPort layout with its 14-byte inline BitMap so legacy callers can
        // inspect portBits exactly as documented. In particular, the bytes at
        // +8..+15 must be screenBits.bounds, not the grafVars/chExtra/
        // pnLocHFrac fields that occupy the same offsets in a CGrafPort.
        //
        // Inside Macintosh Volume I (1985), p. I-282;
        // Imaging With QuickDraw (1994), pp. 2-30, 2-38, 4-8 to 4-9.
        bus.write_word(port_ptr, 0); // device
        bus.write_long(port_ptr + 2, effective_screen_base); // portBits.baseAddr
        bus.write_word(port_ptr + 6, (row_bytes as u16) & 0x3FFF); // portBits.rowBytes
        bus.write_word(port_ptr + 8, bounds.0 as u16); // portBits.bounds.top
        bus.write_word(port_ptr + 10, bounds.1 as u16); // portBits.bounds.left
        bus.write_word(port_ptr + 12, bounds.2 as u16); // portBits.bounds.bottom
        bus.write_word(port_ptr + 14, bounds.3 as u16); // portBits.bounds.right
        bus.write_word(port_ptr + 16, bounds.0 as u16); // portRect.top
        bus.write_word(port_ptr + 18, bounds.1 as u16); // portRect.left
        bus.write_word(port_ptr + 20, bounds.2 as u16); // portRect.bottom
        bus.write_word(port_ptr + 22, bounds.3 as u16); // portRect.right

        // A color Window Manager port that already exists, such as a
        // PowerPC process's main screen GWorld, lends the basic port its
        // clipRgn, so drawing through either port is clipped the same way.
        // Each keeps its own visRgn, which SetOrigin moves with its origin.
        let vis_rgn = Self::alloc_rect_region_handle(bus, Some(bounds));
        let color_port = self.window_manager_cport;
        let clip_rgn = if color_port != 0 {
            bus.read_long(color_port + 28)
        } else {
            Self::alloc_rect_region_handle(bus, Some((i16::MIN, i16::MIN, i16::MAX, i16::MAX)))
        };
        bus.write_long(port_ptr + 24, vis_rgn);
        bus.write_long(port_ptr + 28, clip_rgn);

        // OpenPort defaults for the remainder of the basic GrafPort.
        // Imaging With QuickDraw (1994), Table 2-2, p. 2-38.
        for offset in 32..40 {
            bus.write_byte(port_ptr + offset, 0); // bkPat = white
        }
        for offset in 40..48 {
            bus.write_byte(port_ptr + offset, 0xFF); // fillPat = black
        }
        bus.write_word(port_ptr + 48, 0); // pnLoc.v
        bus.write_word(port_ptr + 50, 0); // pnLoc.h
        bus.write_word(port_ptr + 52, 1); // pnSize.v
        bus.write_word(port_ptr + 54, 1); // pnSize.h
        bus.write_word(port_ptr + 56, 8); // pnMode = patCopy
        for offset in 58..66 {
            bus.write_byte(port_ptr + offset, 0xFF); // pnPat = black
        }
        bus.write_word(port_ptr + 66, 0); // pnVis
        bus.write_word(port_ptr + 68, 0); // txFont
        bus.write_word(port_ptr + 70, 0); // txFace
        bus.write_word(port_ptr + 72, 1); // txMode = srcOr
        bus.write_word(port_ptr + 74, 0); // txSize
        bus.write_long(port_ptr + 76, 0); // spExtra
        bus.write_long(port_ptr + 80, 0x0000_0021); // fgColor = blackColor
        bus.write_long(port_ptr + 84, 0x0000_001E); // bkColor = whiteColor
        bus.write_word(port_ptr + 88, 0); // colrBit
        bus.write_word(port_ptr + 90, 0); // patStretch
        bus.write_long(port_ptr + 92, 0); // picSave
        bus.write_long(port_ptr + 96, 0); // rgnSave
        bus.write_long(port_ptr + 100, 0); // polySave
        bus.write_long(port_ptr + 104, 0); // grafProcs
        self.port_draw_states
            .insert(port_ptr, PortDrawState::default());
        self.note_port_pen_pattern_written(bus, port_ptr);

        self.window_manager_port = port_ptr;
        bus.write_long(Self::LOWMEM_WMGR_PORT, port_ptr);
        self.window_manager_port_geometry = None;
        self.sync_basic_window_manager_port(bus, port_ptr);
        let _ = self.ensure_gray_region(bus);
        port_ptr
    }

    /// A basic Window Manager port that shares the color port's clipRgn
    /// draws where the color port does: its portBits, portRect and visRgn
    /// take the color port's pixMap geometry when the port is set up and
    /// whenever that geometry changes, such as through a PowerPC process's
    /// screen mode change. In between, the port keeps the origin its owner
    /// sets.
    fn sync_basic_window_manager_port(&mut self, bus: &mut MacMemoryBus, port: u32) {
        let color_port = self.window_manager_cport;
        if port == 0
            || color_port == 0
            || port == color_port
            || (bus.read_word(port + 6) & 0xC000) == 0xC000
            || bus.read_long(port + 28) != bus.read_long(color_port + 28)
        {
            return;
        }
        let pixmap = bus.read_long(bus.read_long(color_port + 2));
        if pixmap == 0 {
            return;
        }
        let bounds = [0, 2, 4, 6].map(|offset| bus.read_word(pixmap + 6 + offset));
        let geometry = (
            Self::offscreen_pixmap_base_ptr(bus, pixmap),
            bus.read_word(pixmap + 4) & 0x3FFF,
            bounds,
        );
        if self.window_manager_port_geometry == Some(geometry) {
            return;
        }
        self.window_manager_port_geometry = Some(geometry);
        bus.write_long(port + 2, geometry.0); // portBits.baseAddr
        bus.write_word(port + 6, geometry.1); // portBits.rowBytes
        let size = |rect: [u16; 4]| (rect[2].wrapping_sub(rect[0]), rect[3].wrapping_sub(rect[1]));
        let current = [0, 2, 4, 6].map(|offset| bus.read_word(port + 8 + offset));
        // A change of depth alone leaves the screen's size, and so the
        // port's bounds and an origin its owner set, as they are.
        if size(current) == size(bounds) {
            return;
        }
        for offset in [8, 16] {
            // portBits.bounds, then portRect.
            for (index, value) in bounds.iter().enumerate() {
                bus.write_word(port + offset + index as u32 * 2, *value);
            }
        }
        let vis_rect = bounds.map(|value| value as i16);
        let vis_rgn = bus.read_long(port + 24);
        Self::write_region_handle_rect(
            bus,
            vis_rgn,
            Some((vis_rect[0], vis_rect[1], vis_rect[2], vis_rect[3])),
        );
    }

    /// Brings a basic Window Manager port that shares the color port's
    /// clipRgn to the color port's current pixMap after a screen change, for
    /// callers that keep the port GetWMgrPort returned.
    pub(crate) fn sync_basic_window_manager_port_with_screen(&mut self, bus: &mut MacMemoryBus) {
        let port = self.window_manager_port;
        self.sync_basic_window_manager_port(bus, port);
    }

    pub(crate) fn ensure_color_window_manager_port(&mut self, bus: &mut MacMemoryBus) -> u32 {
        if self.window_manager_cport != 0 {
            return self.window_manager_cport;
        }

        let _ = self.ensure_window_manager_port(bus);
        let (_, _, width, height, _) = self.screen_mode;
        let bounds = (0i16, 0i16, height as i16, width as i16);
        let gd_handle = self.ensure_main_gdevice(bus);
        let gd_ptr = bus.read_long(gd_handle);
        let gd_pmap_handle = bus.read_long(gd_ptr + 22);
        let gd_pmap = bus.read_long(gd_pmap_handle);
        let pixmap = bus.alloc(50);
        for offset in 0..50u32 {
            bus.write_byte(pixmap + offset, bus.read_byte(gd_pmap + offset));
        }
        let pixmap_handle = bus.alloc_master_pointer();
        bus.write_long(pixmap_handle, pixmap);

        let color_port = bus.alloc(256);
        bus.write_word(color_port, 0); // device
        bus.write_long(color_port + 2, pixmap_handle); // portPixMap
        bus.write_word(color_port + 6, 0xC000); // portVersion
        bus.write_long(color_port + 8, 0); // grafVars
        bus.write_word(color_port + 12, 0); // chExtra
        bus.write_word(color_port + 14, 0x8000); // pnLocHFrac
        bus.write_word(color_port + 16, bounds.0 as u16);
        bus.write_word(color_port + 18, bounds.1 as u16);
        bus.write_word(color_port + 20, bounds.2 as u16);
        bus.write_word(color_port + 22, bounds.3 as u16);
        let vis_rgn = Self::alloc_rect_region_handle(bus, Some(bounds));
        let clip_rgn =
            Self::alloc_rect_region_handle(bus, Some((i16::MIN, i16::MIN, i16::MAX, i16::MAX)));
        bus.write_long(color_port + 24, vis_rgn);
        bus.write_long(color_port + 28, clip_rgn);
        self.init_cgraf_port_defaults(color_port, bus);

        self.window_manager_cport = color_port;
        color_port
    }

    pub(crate) fn region_handle_rect(
        bus: &MacMemoryBus,
        handle: u32,
    ) -> Option<(i16, i16, i16, i16)> {
        if handle == 0 {
            return None;
        }
        let ptr = bus.read_long(handle);
        if ptr == 0 {
            return None;
        }
        let rect = (
            bus.read_word(ptr + 2) as i16,
            bus.read_word(ptr + 4) as i16,
            bus.read_word(ptr + 6) as i16,
            bus.read_word(ptr + 8) as i16,
        );
        (!Self::rect_is_empty(rect)).then_some(rect)
    }

    fn write_region_handle_rect(
        bus: &mut MacMemoryBus,
        handle: u32,
        rect: Option<(i16, i16, i16, i16)>,
    ) {
        if handle == 0 {
            return;
        }
        let ptr = bus.read_long(handle);
        if ptr == 0 {
            return;
        }
        bus.write_word(ptr, 10);
        if let Some((top, left, bottom, right)) = rect.filter(|r| !Self::rect_is_empty(*r)) {
            bus.write_word(ptr + 2, top as u16);
            bus.write_word(ptr + 4, left as u16);
            bus.write_word(ptr + 6, bottom as u16);
            bus.write_word(ptr + 8, right as u16);
        } else {
            bus.write_long(ptr + 2, 0);
            bus.write_long(ptr + 6, 0);
        }
    }

    pub(super) fn window_content_global_rect(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> Option<(i16, i16, i16, i16)> {
        Self::region_handle_rect(
            bus,
            bus.read_long(window_ptr + Self::WINDOW_CONT_RGN_OFFSET),
        )
    }

    fn window_content_rect(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> Option<(i16, i16, i16, i16)> {
        self.window_content_global_rect(bus, window_ptr)
            .map(|rect| self.global_rect_to_window_local(bus, window_ptr, rect))
    }

    pub(super) fn window_port_rect(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> (i16, i16, i16, i16) {
        (
            bus.read_word(window_ptr + 16) as i16,
            bus.read_word(window_ptr + 18) as i16,
            bus.read_word(window_ptr + 20) as i16,
            bus.read_word(window_ptr + 22) as i16,
        )
    }

    pub(crate) fn window_global_port_rect(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> (i16, i16, i16, i16) {
        let (top, left, bottom, right) = self.window_port_rect(bus, window_ptr);
        let (bounds_top, bounds_left) = self.port_bounds_top_left(bus, window_ptr);
        (
            top.wrapping_sub(bounds_top),
            left.wrapping_sub(bounds_left),
            bottom.wrapping_sub(bounds_top),
            right.wrapping_sub(bounds_left),
        )
    }

    fn global_rect_to_window_local(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
        rect: (i16, i16, i16, i16),
    ) -> (i16, i16, i16, i16) {
        let (bounds_top, bounds_left) = self.port_bounds_top_left(bus, window_ptr);
        (
            rect.0.wrapping_add(bounds_top),
            rect.1.wrapping_add(bounds_left),
            rect.2.wrapping_add(bounds_top),
            rect.3.wrapping_add(bounds_left),
        )
    }

    fn window_local_rect_to_global(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
        rect: (i16, i16, i16, i16),
    ) -> (i16, i16, i16, i16) {
        let (bounds_top, bounds_left) = self.port_bounds_top_left(bus, window_ptr);
        (
            rect.0.wrapping_sub(bounds_top),
            rect.1.wrapping_sub(bounds_left),
            rect.2.wrapping_sub(bounds_top),
            rect.3.wrapping_sub(bounds_left),
        )
    }

    fn window_structure_global_rect_for_content(
        &self,
        bus: &MacMemoryBus,
        content_rect: (i16, i16, i16, i16),
    ) -> (i16, i16, i16, i16) {
        let mbar_h = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
        let title_top = if self.menu_bar_hidden {
            content_rect.0.saturating_sub(19).max(0)
        } else {
            content_rect.0.saturating_sub(19).max(mbar_h)
        };
        let mut structure = crate::window_manager::standard_window_structure_bounds(content_rect);
        structure.0 = title_top;
        structure
    }

    pub(super) fn window_structure_global_rect_for_proc(
        &self,
        bus: &MacMemoryBus,
        content_rect: (i16, i16, i16, i16),
        proc_id: i16,
    ) -> (i16, i16, i16, i16) {
        // Mac OS procID encodes (wdef_id << 4) | (variant & 0x0F).
        // Inside Macintosh Volume I, I-275.
        match proc_id & 0x0F {
            // Match the standard WDEF chrome drawn by the HLE paths. A
            // dBoxProc must not transiently inherit the 19-pixel title area
            // of a document window while a frontend is sizing its viewport.
            1 => (
                content_rect.0.saturating_sub(8),
                content_rect.1.saturating_sub(8),
                content_rect.2.saturating_add(8),
                content_rect.3.saturating_add(8),
            ),
            2 => (
                content_rect.0.saturating_sub(1),
                content_rect.1.saturating_sub(1),
                content_rect.2.saturating_add(1),
                content_rect.3.saturating_add(1),
            ),
            3 => (
                content_rect.0.saturating_sub(1),
                content_rect.1.saturating_sub(1),
                content_rect.2.saturating_add(3),
                content_rect.3.saturating_add(3),
            ),
            // strucRgn describes the complete window, including the part
            // behind the menu bar (IM:I, I-278). Applications can translate
            // this region directly with DragGrayRgn before calling MoveWindow.
            0 | 4 | 5 | 8 | 12 => crate::window_manager::standard_window_structure_bounds(content_rect),
            _ => self.window_structure_global_rect_for_content(bus, content_rect),
        }
    }

    fn window_structure_global_rect_for_window(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
        content_rect: (i16, i16, i16, i16),
    ) -> (i16, i16, i16, i16) {
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        self.window_structure_global_rect_for_proc(bus, content_rect, proc_id)
    }

    /// Content edge implied by the strucRgn of a frame-only dialog window
    /// (`dBoxProc`, `plainDBox`, `altDBoxProc`).
    ///
    /// The standard WDEF frames the window from `StrucRgn.rgnBBox`
    /// (`StructInTemp` in StandardWDEF.a `WDefDrawWindow`) inside a
    /// `DeviceLoop` over the strucRgn, so an application that grows its
    /// contRgn after `ShowWindow` (Triazzle insets it by -5 to paint its own
    /// bevel) does not move the frame. Returns `None` for other procIDs or
    /// when the window has no structure region yet.
    pub(super) fn frame_window_content_from_structure(
        bus: &MacMemoryBus,
        window_ptr: u32,
        proc_id: i16,
    ) -> Option<(i16, i16, i16, i16)> {
        let (top_inset, left_inset, bottom_inset, right_inset) = match proc_id {
            1 => (8, 8, 8, 8),
            2 => (1, 1, 1, 1),
            3 => (1, 1, 3, 3),
            _ => return None,
        };
        let (top, left, bottom, right) = Self::region_handle_rect(
            bus,
            bus.read_long(window_ptr + Self::WINDOW_STRUC_RGN_OFFSET),
        )?;
        let content = (
            top.saturating_add(top_inset),
            left.saturating_add(left_inset),
            bottom.saturating_sub(bottom_inset),
            right.saturating_sub(right_inset),
        );
        (content.0 < content.2 && content.1 < content.3).then_some(content)
    }

    pub(super) fn window_structure_rect(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> Option<(i16, i16, i16, i16)> {
        if window_ptr == 0 {
            return None;
        }
        if let Some(rect) = Self::region_handle_rect(
            bus,
            bus.read_long(window_ptr + Self::WINDOW_STRUC_RGN_OFFSET),
        ) {
            return Some(rect);
        }
        self.window_content_global_rect(bus, window_ptr)
            .map(|content| self.window_structure_global_rect_for_window(bus, window_ptr, content))
    }

    fn erase_exposed_desktop_rect(
        &self,
        bus: &mut MacMemoryBus,
        top: i16,
        left: i16,
        bottom: i16,
        right: i16,
    ) {
        // GrayRgn and the desktop pattern are guest Window Manager state;
        // hiding the guest menu bar is only a host presentation choice and
        // does not turn a windowed application's desktop black. A genuine
        // kiosk aperture is reapplied later by the dedicated stage compositor.
        // Inside Macintosh Volume I (1985), pp. I-282 and I-289;
        // Macintosh Toolbox Essentials (1992), pp. 4-113--4-119.
        self.fill_theme_desktop_rect(bus, top, left, bottom, right);
    }

    fn erase_window_content_rect(
        &self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        rect: (i16, i16, i16, i16),
    ) {
        let Some(local_rect) = self
            .window_content_rect(bus, window_ptr)
            .and_then(|content| Self::rect_intersection(content, rect))
        else {
            return;
        };
        let (global_top, global_left, _, _) = self.window_global_port_rect(bus, window_ptr);
        if let Some(&brush) = self.window_theme_brushes.get(&window_ptr) {
            let color = match brush {
                -1 => Rgb8 { r: 0, g: 0, b: 0 },
                -2 => Rgb8 {
                    r: 255,
                    g: 255,
                    b: 255,
                },
                _ => self.ui_theme().palette().window_background,
            };
            self.fill_theme_rect(
                bus,
                (
                    global_top.saturating_add(local_rect.0),
                    global_left.saturating_add(local_rect.1),
                    global_top.saturating_add(local_rect.2),
                    global_left.saturating_add(local_rect.3),
                ),
                color,
            );
            return;
        }
        let (screen_base, row_bytes, screen_width, screen_height, pixel_size) =
            self.get_screen_params();
        Self::fb_fill_rect(
            bus,
            screen_base,
            row_bytes,
            pixel_size,
            screen_width,
            screen_height,
            global_top.saturating_add(local_rect.0),
            global_left.saturating_add(local_rect.1),
            global_top.saturating_add(local_rect.2),
            global_left.saturating_add(local_rect.3),
            false,
        );
    }

    pub(super) fn save_screen_rect_pixels(
        &self,
        bus: &MacMemoryBus,
        rect: (i16, i16, i16, i16),
    ) -> Option<(i16, i16, i16, i16, SavedPixels)> {
        let (screen_base, row_bytes, screen_width, screen_height, pixel_size) =
            self.get_screen_params();
        let top = rect.0.max(0).min(screen_height);
        let left = rect.1.max(0).min(screen_width);
        let bottom = rect.2.max(0).min(screen_height);
        let right = rect.3.max(0).min(screen_width);
        if top >= bottom || left >= right {
            return None;
        }

        let width = right - left;
        let height = bottom - top;
        let width_u = width as usize;
        let mut pixels = vec![0u8; width_u * height as usize];
        match pixel_size {
            8 => {
                // One bulk read per row instead of one bus call per
                // pixel; `pixels` is already row-major over the rect.
                for (row, y) in (top..bottom).enumerate() {
                    let start = screen_base + y as u32 * row_bytes + left as u32;
                    bus.read_bytes_into(start, &mut pixels[row * width_u..(row + 1) * width_u]);
                }
            }
            bits @ (2 | 4) => {
                let pixels_per_byte = 8 / u32::from(bits);
                let mut idx = 0usize;
                for y in top..bottom {
                    for x in left..right {
                        let byte_offset = y as u32 * row_bytes + x as u32 / pixels_per_byte;
                        let shift =
                            8 - u32::from(bits) - (x as u32 % pixels_per_byte) * u32::from(bits);
                        pixels[idx] = (bus.read_byte(screen_base + byte_offset) >> shift)
                            & ((1u8 << bits) - 1);
                        idx += 1;
                    }
                }
            }
            _ => {
                let mut idx = 0usize;
                for y in top..bottom {
                    for x in left..right {
                        let byte_offset = y as u32 * row_bytes + x as u32 / 8;
                        let bit = 7 - (x as u32 % 8);
                        pixels[idx] = (bus.read_byte(screen_base + byte_offset) >> bit) & 1;
                        idx += 1;
                    }
                }
            }
        }

        let mut pixels: SavedPixels = pixels.into();
        if pixel_size == 8 {
            for (row, y) in (top..bottom).enumerate() {
                bus.capture_pixel_detail(
                    &mut pixels,
                    row * width_u,
                    screen_base + y as u32 * row_bytes + left as u32,
                    width_u,
                );
            }
        }
        Some((top, left, width, height, pixels))
    }

    pub(super) fn restore_screen_rect_pixels(
        &self,
        bus: &mut MacMemoryBus,
        dst_top: i16,
        dst_left: i16,
        width: i16,
        height: i16,
        pixels: &SavedPixels,
    ) {
        let (screen_base, row_bytes, screen_width, screen_height, pixel_size) =
            self.get_screen_params();
        if pixel_size == 8 && width > 0 && height > 0 {
            // One bulk write per on-screen row instead of one bus call
            // per pixel. `pixels` is row-major over the rect; off-screen
            // columns are clipped while the index still advances, and a
            // truncated buffer stops the writes exactly where the
            // per-pixel loop below would.
            let x0 = dst_left.max(0).min(screen_width);
            let x1 = dst_left.saturating_add(width).min(screen_width);
            if x1 <= x0 {
                return;
            }
            let width_u = width as usize;
            for dy in 0..height {
                let y = dst_top + dy;
                if y < 0 || y >= screen_height {
                    continue;
                }
                let row_base = dy as usize * width_u;
                if row_base >= pixels.len() {
                    return;
                }
                let s = row_base + (x0 - dst_left) as usize;
                let e = (row_base + (x1 - dst_left) as usize).min(pixels.len());
                if s < e {
                    let addr = screen_base + y as u32 * row_bytes + x0 as u32;
                    bus.restore_saved_pixels(addr, pixels, s, e - s);
                }
            }
            return;
        }
        let mut idx = 0usize;
        for dy in 0..height {
            let y = dst_top + dy;
            for dx in 0..width {
                let x = dst_left + dx;
                if idx >= pixels.len() {
                    return;
                }
                let pixel = pixels[idx];
                idx += 1;
                if x < 0 || y < 0 || x >= screen_width || y >= screen_height {
                    continue;
                }
                if pixel_size == 8 {
                    bus.write_byte(screen_base + y as u32 * row_bytes + x as u32, pixel);
                } else if matches!(pixel_size, 2 | 4) {
                    Self::fb_set_pixel_index(
                        bus,
                        screen_base,
                        row_bytes,
                        pixel_size,
                        screen_width,
                        screen_height,
                        x,
                        y,
                        pixel,
                    );
                } else {
                    Self::fb_set_pixel(
                        bus,
                        screen_base,
                        row_bytes,
                        pixel_size,
                        screen_width,
                        screen_height,
                        x,
                        y,
                        pixel != 0,
                    );
                }
            }
        }
    }

    pub(super) fn window_tracking_button_down(&self, bus: &MacMemoryBus) -> bool {
        // DragWindow owns the mouse until release. MBState is the classic
        // low-memory hardware mirror (0=down, $80=up). Host input is
        // authoritative; a low-memory down state corroborates it only while
        // the initiating mouseDown remains queued, avoiding a zero-initialized
        // MBState falsely retaining synthetic/test calls forever.
        // Inside Macintosh Volume II (1985), p. II-371.
        self.input_state.mouse_button_pressed()
            || (bus.read_byte(crate::memory::globals::addr::MB_STATE) == 0x00
                && self.has_unmatched_queued_mouse_down())
    }

    // A custom WDEF may need several callbacks to test and unhighlight
    // the close box. Keep mouseUp queued until TrackGoAway finishes.
    fn go_away_tracking_state(&self, bus: &MacMemoryBus) -> (bool, (i16, i16)) {
        // A second press can restore MBState before the tracker resumes.
        // Use the same first mouseUp that completion will consume, even
        // when the initiating mouseDown is still queued.
        if let Some(event) = self.event_queue.iter().find(|event| event.what == 2) {
            return (false, (event.where_v, event.where_h));
        }
        (
            self.window_tracking_button_down(bus),
            self.window_tracking_mouse_pos(bus),
        )
    }

    // A second press may already have restored MBState before the trap
    // resumes. Finish the retained gesture at its first release and leave
    // subsequent input queued for the application.
    pub(super) fn poll_window_tracking(&mut self, bus: &MacMemoryBus) -> (bool, (i16, i16)) {
        if let Some(event) = self
            .event_queue
            .iter()
            .position(|event| event.what == 2)
            .and_then(|index| self.event_queue.remove(index))
        {
            return (false, (event.where_v, event.where_h));
        }
        (
            self.window_tracking_button_down(bus),
            self.window_tracking_mouse_pos(bus),
        )
    }

    pub(super) fn window_tracking_mouse_pos(&self, bus: &MacMemoryBus) -> (i16, i16) {
        let v = bus.read_word(crate::memory::globals::addr::MOUSE_LOC2) as i16;
        let h = bus.read_word(crate::memory::globals::addr::MOUSE_LOC2 + 2) as i16;
        if (v, h) != (0, 0) {
            (v, h)
        } else {
            self.input_state.mouse_position()
        }
    }

    fn window_drag_outline_strips(rect: (i16, i16, i16, i16)) -> Vec<(i16, i16, i16, i16)> {
        let (top, left, bottom, right) = rect;
        if bottom <= top || right <= left {
            return Vec::new();
        }
        let mut strips = vec![(top, left, top.saturating_add(1), right)];
        if bottom - top > 1 {
            strips.push((bottom - 1, left, bottom, right));
        }
        if bottom - top > 2 {
            strips.push((top + 1, left, bottom - 1, left.saturating_add(1)));
            if right - left > 1 {
                strips.push((top + 1, right - 1, bottom - 1, right));
            }
        }
        strips
    }

    pub(super) fn save_window_drag_outline_pixels(
        &self,
        bus: &MacMemoryBus,
        rect: (i16, i16, i16, i16),
    ) -> Vec<(i16, i16, i16, i16, SavedPixels)> {
        Self::window_drag_outline_strips(rect)
            .into_iter()
            .filter_map(|strip| self.save_screen_rect_pixels(bus, strip))
            .collect()
    }

    pub(super) fn restore_window_drag_outline_pixels(
        &self,
        bus: &mut MacMemoryBus,
        pixels: &[(i16, i16, i16, i16, SavedPixels)],
    ) {
        for (top, left, width, height, saved) in pixels {
            self.restore_screen_rect_pixels(bus, *top, *left, *width, *height, saved);
        }
    }

    // Clip the frame strips to the desktop after computing the outline.
    // Clamping the rectangle first would invent an edge below the menu bar.
    fn desktop_drag_strips(
        &self,
        bus: &MacMemoryBus,
        rect: (i16, i16, i16, i16),
    ) -> Vec<(i16, i16, i16, i16)> {
        let mut strips = Self::window_drag_outline_strips(rect);
        if !self.menu_bar_hidden {
            let desktop_top = self.desktop_gray_region_rect(bus).0;
            strips.retain_mut(|strip| {
                strip.0 = strip.0.max(desktop_top);
                strip.0 < strip.2
            });
        }
        strips
    }

    fn save_and_draw_window_outline(
        &self,
        bus: &mut MacMemoryBus,
        rect: (i16, i16, i16, i16),
    ) -> Vec<(i16, i16, i16, i16, SavedPixels)> {
        let strips = self.desktop_drag_strips(bus, rect);
        let saved = strips
            .iter()
            .filter_map(|&strip| self.save_screen_rect_pixels(bus, strip))
            .collect();
        self.invert_drag_strips(bus, strips, Self::GRAY_DRAG_PATTERN);
        saved
    }

    // System 7 WindowMgr.a, DragTheRgn: notPatXor inverts the destination
    // only at clear pattern bits. DragGrayRgn supplies gray before falling
    // through to the same code. Keep the pattern anchored to the screen.
    fn invert_drag_strips(
        &self,
        bus: &mut MacMemoryBus,
        strips: Vec<(i16, i16, i16, i16)>,
        pattern: [u8; 8],
    ) {
        for (top, left, bottom, right) in strips {
            for y in top..bottom {
                for x in left..right {
                    if pattern[y.rem_euclid(8) as usize] & (0x80 >> x.rem_euclid(8)) == 0 {
                        self.invert_rect_exact(bus, y, x, y + 1, x + 1);
                    }
                }
            }
        }
    }

    pub(crate) fn draw_window_drag_outline(
        &self,
        bus: &mut MacMemoryBus,
        rect: (i16, i16, i16, i16),
    ) {
        let strips = self.desktop_drag_strips(bus, rect);
        self.invert_drag_strips(bus, strips, Self::GRAY_DRAG_PATTERN);
    }

    pub(crate) fn draw_drag_outline_pattern(
        &self,
        bus: &mut MacMemoryBus,
        rect: (i16, i16, i16, i16),
        pattern: [u8; 8],
    ) {
        let (screen_base, row_bytes, screen_width, screen_height, pixel_size) =
            self.get_screen_params();
        let (top, left, bottom, right) = rect;
        if bottom <= top || right <= left {
            return;
        }
        for x in left..right {
            for y in [top, bottom - 1] {
                Self::fb_set_pixel(
                    bus,
                    screen_base,
                    row_bytes,
                    pixel_size,
                    screen_width,
                    screen_height,
                    x,
                    y,
                    (pattern[(y as i32).rem_euclid(8) as usize]
                        & (0x80 >> (x as i32).rem_euclid(8)))
                        != 0,
                );
            }
        }
        for y in top.saturating_add(1)..bottom.saturating_sub(1) {
            for x in [left, right - 1] {
                Self::fb_set_pixel(
                    bus,
                    screen_base,
                    row_bytes,
                    pixel_size,
                    screen_width,
                    screen_height,
                    x,
                    y,
                    (pattern[(y as i32).rem_euclid(8) as usize]
                        & (0x80 >> (x as i32).rem_euclid(8)))
                        != 0,
                );
            }
        }
    }

    fn refresh_window_drag_outline(
        &self,
        bus: &mut MacMemoryBus,
        tracking: &mut super::dispatch::WindowTrackingState,
        mouse: (i16, i16),
    ) {
        // Only preview a move where mouse-up would commit it. Clearing the
        // saved strips also forces a redraw on return to the same position.
        if !Self::point_in_rect(mouse.0, mouse.1, tracking.bounds_rect) {
            self.restore_window_drag_outline_pixels(bus, &tracking.outline_saved_pixels);
            tracking.outline_saved_pixels.clear();
            return;
        }
        let delta_v = mouse.0.wrapping_sub(tracking.start_mouse.0);
        let delta_h = mouse.1.wrapping_sub(tracking.start_mouse.1);
        let (top, left, bottom, right) = tracking.original_outline_rect;
        let outline_rect = (
            top.saturating_add(delta_v),
            left.saturating_add(delta_h),
            bottom.saturating_add(delta_v),
            right.saturating_add(delta_h),
        );
        // DragWindow re-fires its retained trap while the button remains
        // down.  A stationary mouse must leave the existing outline alone;
        // repeatedly saving and repainting the same screen strips is both
        // wasteful and, on indexed displays, needlessly walks the guest
        // colour table for every outline pixel.
        if !tracking.outline_saved_pixels.is_empty() && tracking.outline_rect == outline_rect {
            return;
        }
        self.restore_window_drag_outline_pixels(bus, &tracking.outline_saved_pixels);
        tracking.outline_rect = outline_rect;
        tracking.outline_saved_pixels = self.save_and_draw_window_outline(bus, outline_rect);
    }

    fn refresh_window_grow_outline(
        &self,
        bus: &mut MacMemoryBus,
        tracking: &mut super::dispatch::GrowWindowTrackingState,
        mouse: (i16, i16),
    ) {
        let (height, width) = crate::window_manager::grow_dimensions_from_drag(
            tracking.original_content_rect,
            tracking.size_rect,
            tracking.start_point,
            mouse,
        );
        let old_height = tracking
            .original_content_rect
            .2
            .saturating_sub(tracking.original_content_rect.0);
        let old_width = tracking
            .original_content_rect
            .3
            .saturating_sub(tracking.original_content_rect.1);
        let outline_rect = (
            tracking.original_outline_rect.0,
            tracking.original_outline_rect.1,
            tracking
                .original_outline_rect
                .2
                .saturating_add(height.saturating_sub(old_height)),
            tracking
                .original_outline_rect
                .3
                .saturating_add(width.saturating_sub(old_width)),
        );
        if !tracking.outline_saved_pixels.is_empty() && tracking.outline_rect == outline_rect {
            return;
        }
        self.restore_window_drag_outline_pixels(bus, &tracking.outline_saved_pixels);
        tracking.outline_rect = outline_rect;
        tracking.outline_saved_pixels = self.save_and_draw_window_outline(bus, outline_rect);
    }

    pub(crate) fn window_is_document_proc(proc_id: i16) -> bool {
        matches!(proc_id, 0 | 4 | 8 | 12 | 16)
    }

    // The 11-pixel close box begins eight pixels into the 18-pixel
    // hit cell. Include its last column without extending the drag
    // boundary above or below the visible glyph.
    fn in_standard_go_away(
        point: (i16, i16),
        hit_rect: (i16, i16, i16, i16),
        highlight_rect: (i16, i16, i16, i16),
    ) -> bool {
        Self::point_in_rect(point.0, point.1, hit_rect)
            || Self::point_in_rect(point.0, point.1, highlight_rect)
    }

    /// Standard document WDEF close-box regions in global coordinates.
    ///
    /// The hit region is the 18-by-18 upper-left title-bar cell used by the
    /// Window Manager. The visible System 7 close-box glyph is the inset
    /// 11-by-11 shape drawn by `draw_window_chrome`.
    fn standard_go_away_rects(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> Option<((i16, i16, i16, i16), (i16, i16, i16, i16))> {
        if window_ptr == 0
            || !self.window_is_active_for_standard_go_away(bus, window_ptr)
            || bus.read_byte(window_ptr + Self::WINDOW_HILITED_OFFSET) == 0
            || bus.read_byte(window_ptr + Self::WINDOW_GO_AWAY_FLAG_OFFSET) == 0
        {
            return None;
        }
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        if !Self::window_is_document_proc(proc_id) {
            return None;
        }

        let (top, left, _, _) = self.window_global_port_rect(bus, window_ptr);
        let menu_bar_height = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
        let title_top = top.saturating_sub(18).max(menu_bar_height);
        let hit_rect = (title_top, left, top, left.saturating_add(18));

        let (glyph_top, glyph_left, interior_top, chrome_bottom) =
            Self::title_box_geometry(top, left, menu_bar_height);
        // With only frame rows left below the menu, the entire visible
        // title is draggable. There is no control to draw or highlight.
        if interior_top >= chrome_bottom {
            return None;
        }
        // Dragging under the menu bar can leave less than a full glyph.
        // Keep the hit cell intact but invert only the visible title interior.
        let highlight_rect = (
            glyph_top.max(interior_top),
            glyph_left,
            glyph_top.saturating_add(11).min(chrome_bottom),
            glyph_left.saturating_add(11),
        );
        Some((hit_rect, highlight_rect))
    }

    // Both 68k themes and TrackGoAway centre the box in the visible title.
    pub(super) fn title_box_geometry(
        top: i16,
        left: i16,
        menu_bar_height: i16,
    ) -> (i16, i16, i16, i16) {
        // Inset the actual frame before clipping. When its top border is
        // behind the menu, the first exposed row belongs to the controls.
        let interior_top = top.saturating_sub(18).max(menu_bar_height);
        let chrome_bottom = top.saturating_sub(1);
        let interior_height = chrome_bottom.saturating_sub(interior_top);
        let glyph_top = interior_top.saturating_add((interior_height - 11) / 2);
        let glyph_left = left.saturating_add(8);
        (glyph_top, glyph_left, interior_top, chrome_bottom)
    }

    fn standard_grow_rect(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> Option<(i16, i16, i16, i16)> {
        if window_ptr == 0
            || !self.window_is_active_for_standard_go_away(bus, window_ptr)
            || bus.read_byte(window_ptr + Self::WINDOW_HILITED_OFFSET) == 0
        {
            return None;
        }
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        if !matches!(proc_id, 0 | 8) {
            return None;
        }

        let (_, _, bottom, right) = self.window_global_port_rect(bus, window_ptr);
        Some((
            bottom.saturating_sub(15),
            right.saturating_sub(15),
            bottom,
            right,
        ))
    }

    fn standard_zoom_rect(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> Option<(i16, i16, i16, i16)> {
        if window_ptr == 0
            || !self.window_is_active_for_standard_go_away(bus, window_ptr)
            || bus.read_byte(window_ptr + Self::WINDOW_HILITED_OFFSET) == 0
        {
            return None;
        }
        let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
        if !matches!(proc_id, 8 | 12) {
            return None;
        }

        let (top, left, _, right) = self.window_global_port_rect(bus, window_ptr);
        let menu_bar_height = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
        let (_, _, start, end) = Self::title_box_geometry(top, left, menu_bar_height);
        if start >= end {
            return None;
        }
        let title_top = top.saturating_sub(18).max(menu_bar_height);
        // The zoom box occupies the same rightmost 15-pixel control column as
        // the vertical scroll bar and grow box. Macintosh Toolbox Essentials
        // (1992), Figure 4-2 and Listing 5-17.
        Some((title_top, right.saturating_sub(15), top, right))
    }

    fn window_is_active_for_standard_go_away(&self, bus: &MacMemoryBus, window_ptr: u32) -> bool {
        let ghost_window = bus.read_long(crate::memory::globals::addr::GHOST_WINDOW);
        for candidate in self.window_list.windows() {
            if candidate == ghost_window || !self.window_visible(bus, candidate) {
                continue;
            }
            if candidate == window_ptr {
                return true;
            }
            if !self.window_is_custom_utility_layer_candidate(bus, candidate) {
                return false;
            }
        }
        false
    }

    pub(super) fn toggle_title_box_highlight(
        &self,
        bus: &mut MacMemoryBus,
        rect: (i16, i16, i16, i16),
    ) {
        self.invert_rect_exact(bus, rect.0, rect.1, rect.2, rect.3);
    }

    fn window_uses_save_under(&self, proc_id: i16) -> bool {
        !Self::window_is_document_proc(proc_id)
    }

    fn save_window_under_pixels_for_proc(
        &mut self,
        bus: &MacMemoryBus,
        window_ptr: u32,
        proc_id: i16,
    ) {
        if window_ptr == 0
            || !self.window_uses_save_under(proc_id)
            || self.window_saved_under_pixels.contains_key(&window_ptr)
        {
            return;
        }

        let Some(rect) = self.window_structure_rect(bus, window_ptr) else {
            return;
        };
        if let Some(saved) = self.save_screen_rect_pixels(bus, rect) {
            self.window_saved_under_pixels.insert(window_ptr, saved);
        }
    }

    fn save_window_under_pixels(&mut self, bus: &MacMemoryBus, window_ptr: u32) {
        let proc_id = self
            .window_list
            .window_proc_id(window_ptr)
            .unwrap_or(self.window_proc_id);
        self.save_window_under_pixels_for_proc(bus, window_ptr, proc_id);
    }

    /// Preserve actual structure-region spans of visible windows above a
    /// window being hidden. Raw bytes retain direct colours, while edge masks
    /// avoid retaining adjacent background pixels in packed indexed modes.
    fn save_pixels_above_window(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> Vec<PreservedWindowSpan> {
        let above = self.window_list.with_ref(|windows| {
            windows
                .iter()
                .position(|&window| window == window_ptr)
                .map(|index| windows[..index].to_vec())
                .unwrap_or_default()
        });
        let (base, stride, width, height, depth) = self.screen_mode;
        let mut saved = Vec::new();
        for window in above {
            if !self.window_visible(bus, window) {
                continue;
            }
            let Some((top, left, bottom, right)) = self.window_structure_rect(bus, window) else {
                continue;
            };
            let top = top.max(0);
            let bottom = bottom.min(height as i16);
            if top >= bottom {
                continue;
            }
            let region = bus.read_long(window + Self::WINDOW_STRUC_RGN_OFFSET);
            let rows = Self::build_region_membership_cache(bus, region, top, bottom)
                .map(|cache| cache.rows)
                .unwrap_or_else(|| vec![vec![left, right]; (bottom - top) as usize]);
            for (dy, edges) in rows.iter().enumerate() {
                let y = top as u32 + dy as u32;
                for span in edges.chunks_exact(2) {
                    let left = span[0].max(0);
                    let right = span[1].min(width as i16);
                    if left >= right {
                        continue;
                    }
                    let first_bit = left as u32 * u32::from(depth);
                    let end_bit = right as u32 * u32::from(depth);
                    let first_byte = first_bit / 8;
                    let end_byte = end_bit.div_ceil(8);
                    if first_byte >= end_byte {
                        continue;
                    }
                    let address = base + y * stride + first_byte;
                    saved.push(PreservedWindowSpan {
                        address,
                        pixels: bus
                            .read_bytes(address, (end_byte - first_byte) as usize)
                            .to_vec(),
                        first_mask: 0xFF >> (first_bit % 8),
                        last_mask: 0xFF << ((8 - end_bit % 8) % 8),
                    });
                }
            }
        }
        saved
    }

    fn restore_pixels_above_window(bus: &mut MacMemoryBus, spans: Vec<PreservedWindowSpan>) {
        for span in spans {
            for (offset, &pixel) in span.pixels.iter().enumerate() {
                let mask = if offset == 0 { span.first_mask } else { 0xFF }
                    & if offset + 1 == span.pixels.len() {
                        span.last_mask
                    } else {
                        0xFF
                    };
                let address = span.address + offset as u32;
                let preserved = if mask == 0xFF {
                    pixel
                } else {
                    (bus.read_byte(address) & !mask) | (pixel & mask)
                };
                bus.write_byte(address, preserved);
            }
        }
    }

    fn restore_window_under_pixels(&mut self, bus: &mut MacMemoryBus, window_ptr: u32) -> bool {
        let Some((top, left, width, height, pixels)) =
            self.window_saved_under_pixels.remove(&window_ptr)
        else {
            return false;
        };
        self.restore_screen_rect_pixels(bus, top, left, width, height, &pixels);
        true
    }

    pub(super) fn fill_kiosk_stage_for_centered_game_surface(
        &self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
    ) {
        let valid_front_window = window_ptr != 0
            && window_ptr == self.front_window
            && self.window_visible(bus, window_ptr);
        if valid_front_window {
            let front_proc_id = self.window_proc_id(window_ptr);
            let front_rect = self.window_global_port_rect(bus, window_ptr);
            if front_proc_id == 2 && self.fill_kiosk_stage_around_rect(bus, front_rect) {
                return;
            }

            let (_, _, screen_width, screen_height, _) = self.get_screen_params();
            let menu_bar_height = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
            let fullscreen_plain_owner = front_proc_id == 2
                && self.fullscreen_locked
                && menu_bar_height == 0
                && *self.current_port == window_ptr
                && self.window_list.with_ref(|windows| {
                    windows
                        .iter()
                        .filter(|&&window| self.window_visible(bus, window))
                        .count() == 1
                })
                && front_rect.0 <= 0
                && front_rect.1 <= 0
                && front_rect.2 >= screen_height
                && front_rect.3 >= screen_width
                && self.resolve_copy_bitmap(bus, window_ptr + 2).base == self.screen_mode.0;
            if fullscreen_plain_owner {
                if let Some(rect) = self.last_screen_copybits_rect {
                    let src_width = rect.src_right.saturating_sub(rect.src_left);
                    let src_height = rect.src_bottom.saturating_sub(rect.src_top);
                    let dst_width = rect.dst_right.saturating_sub(rect.dst_left);
                    let dst_height = rect.dst_bottom.saturating_sub(rect.dst_top);
                    let destination =
                        (rect.dst_top, rect.dst_left, rect.dst_bottom, rect.dst_right);
                    let unscaled = src_width == dst_width && src_height == dst_height;
                    let safe_margins = self.kiosk_stage_margins_are_uniform(bus, destination)
                        || self.kiosk_stage_margins_are_black_or_standard_desktop(bus, destination);
                    if unscaled
                        && safe_margins
                        && self
                            .fill_kiosk_stage_around_rect_for_hidden_game_surface(bus, destination)
                    {
                        return;
                    }
                }
            }

            if !Self::window_is_document_proc(front_proc_id) {
                if let (Some(rect), Some(front_structure)) = (
                    self.last_screen_copybits_rect,
                    self.window_structure_rect(bus, window_ptr),
                ) {
                    let destination =
                        (rect.dst_top, rect.dst_left, rect.dst_bottom, rect.dst_right);
                    // The structure region includes the frame and content. Checking only the
                    // content port could let the kiosk fill overwrite a dialog border or shadow.
                    // Inside Macintosh: Macintosh Toolbox Essentials (1992), p. 4-12
                    let contains_front = destination.0 <= front_structure.0
                        && destination.1 <= front_structure.1
                        && destination.2 >= front_structure.2
                        && destination.3 >= front_structure.3;
                    if contains_front
                        && self.kiosk_stage_margins_are_uniform(bus, destination)
                        && self.fill_kiosk_stage_around_rect(bus, destination)
                    {
                        return;
                    }
                }
            }
            return;
        }

        // A game may replace or dispose its WindowRecord after presenting a
        // centered surface with CopyBits. Keep that explicit guest destination
        // as the aperture when its exposed bands remain one uniform index.
        if let Some(rect) = self.last_screen_copybits_rect {
            let destination = (rect.dst_top, rect.dst_left, rect.dst_bottom, rect.dst_right);
            if self.kiosk_stage_margins_are_uniform(bus, destination) {
                self.fill_kiosk_stage_around_rect(bus, destination);
            }
        }
    }

    /// Track whether a window's rectangle lies wholly off the screen. Such a
    /// window has no visible frame to draw and occludes nothing; the mark
    /// must follow MoveWindow, SizeWindow and ZoomWindow, because
    /// applications commonly create a window far off-screen (for example at
    /// h=16384) or with an empty rectangle, and move or size it into place
    /// before showing it (Inside Macintosh Volume I, I-289).
    fn refresh_window_offscreen_placement(&mut self, window_ptr: u32, rect: (i16, i16, i16, i16)) {
        let (_, _, screen_w, screen_h, _) = self.screen_mode;
        let (top, left, bottom, right) = rect;
        if top >= screen_h as i16 || left >= screen_w as i16 || bottom <= 0 || right <= 0 {
            self.windows_placed_offscreen.insert(window_ptr);
        } else {
            self.windows_placed_offscreen.remove(&window_ptr);
        }
    }

    /// Finish DragWindow through an application-installed MoveWindow patch.
    ///
    /// ROM DragWindow ends by pushing the window, the new global position
    /// and `front` and calling `_MoveWindow` through the trap table
    /// (WindowMgr.a, DragWindow). Applications that draw straight to the
    /// screen (Deliverance) patch MoveWindow to follow their window, so the
    /// HLE move must not bypass that patch. The 12-byte DragWindow frame at
    /// `frame_sp` becomes a 10-byte MoveWindow frame followed by the caller's
    /// return address; a `_MoveWindow; RTS` stub then runs the patch and
    /// returns to the caller with the DragWindow frame popped.
    ///
    /// Returns false, leaving the CPU untouched, when MoveWindow is not
    /// patched.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn enter_patched_move_window_from_drag<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        frame_sp: u32,
        window_ptr: u32,
        h_global: i16,
        v_global: i16,
        front: bool,
    ) -> bool {
        const MOVE_WINDOW: u16 = 0xA91B;
        let patched = self
            .trap_table_address(bus, MOVE_WINDOW)
            .zip(self.default_trap_gateway(bus, MOVE_WINDOW))
            .is_some_and(|(head, default)| head != default);
        if !patched {
            return false;
        }
        if self.drag_window_move_stub == 0 {
            let stub = bus.alloc(4);
            if stub == 0 {
                return false;
            }
            bus.write_word(stub, MOVE_WINDOW);
            bus.write_word(stub + 2, 0x4E75); // RTS
            self.drag_window_move_stub = stub;
        }
        let return_pc = self
            .current_trap_caller
            .unwrap_or_else(|| cpu.read_reg(Register::PC));
        let move_sp = frame_sp.wrapping_sub(2);
        // PROCEDURE MoveWindow(theWindow: WindowPtr; hGlobal, vGlobal: INTEGER;
        //                      front: BOOLEAN), Inside Macintosh Volume I, I-289.
        bus.write_word(move_sp, if front { 0x0100 } else { 0 });
        bus.write_word(move_sp + 2, v_global as u16);
        bus.write_word(move_sp + 4, h_global as u16);
        bus.write_long(move_sp + 6, window_ptr);
        bus.write_long(move_sp + 10, return_pc);
        cpu.write_reg(Register::A7, move_sp);
        cpu.write_reg(Register::PC, self.drag_window_move_stub);
        if self.current_trap_caller.is_some() {
            self.preserve_auto_pop_pc_once = true;
        }
        if trace_dragwindow_enabled() {
            eprintln!(
                "[DRAGWINDOW] patched MoveWindow window=${:08X} to=({}, {}) front={}",
                window_ptr, v_global, h_global, front
            );
        }
        true
    }

    /// Desktop `--fit-game-window`: move a hidden window that ShowWindow or
    /// ShowHide is about to reveal, and that would stick out of the game's
    /// main window, to the centre of that window. Games often centre their
    /// messages on the screen while their main window sits elsewhere, so the
    /// message would otherwise widen the host view. A window larger than the
    /// main window is left where it is; the view still widens to keep it
    /// reachable.
    fn centre_over_main_window_before_show<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        window: u32,
    ) {
        if !self.fit_game_window || window == 0 || self.window_visible(bus, window) {
            return;
        }
        let Some(main) = self.main_document_window_structure_bounds(bus) else {
            return;
        };
        let Some(structure) = self.window_structure_rect(bus, window) else {
            return;
        };
        // Class libraries such as THINK's show and hide a new window wholly
        // off screen to set it up before moving it into view; leave that.
        let (_, _, screen_width, screen_height, _) = self.screen_mode;
        let (top, left, bottom, right) = structure;
        if bottom <= 0 || right <= 0 || top >= screen_height as i16 || left >= screen_width as i16 {
            return;
        }
        let Some((dv, dh)) = centring_offset(structure, main) else {
            return;
        };
        let (top, left, _, _) = self.window_global_port_rect(bus, window);
        let (Some(h_global), Some(v_global)) = (left.checked_add(dh), top.checked_add(dv)) else {
            return;
        };
        eprintln!(
            "[WINDOW] fit-game-window: centring window ${window:08X} {structure:?} over main window {main:?}"
        );
        self.move_window_to_global(bus, cpu, window, h_global, v_global, false);
    }

    /// StandardWDEF.a IsItSmall/ChkPoint: whether the window's global
    /// portRect lies within 7 pixels of the stdState in the WStateData
    /// record at `state`. Inside Macintosh Volume IV (1986), IV-50.
    fn zoom_window_in_standard_state(&self, bus: &MacMemoryBus, window: u32, state: u32) -> bool {
        let standard = (
            bus.read_word(state + 8) as i16,
            bus.read_word(state + 10) as i16,
            bus.read_word(state + 12) as i16,
            bus.read_word(state + 14) as i16,
        );
        crate::window_manager::zoom_content_is_standard_state(
            self.window_global_port_rect(bus, window),
            standard,
        )
    }

    /// IsItSmall's side effect: a window away from its stdState has its
    /// global portRect recorded as the userState. The standard WDEF does
    /// this on each region calculation, so ZoomWindow(inZoomIn) returns a
    /// moved or resized window to where the user left it.
    fn record_zoom_user_state(&self, bus: &mut MacMemoryBus, window: u32, state: u32) {
        if self.zoom_window_in_standard_state(bus, window, state) {
            return;
        }
        let (top, left, bottom, right) = self.window_global_port_rect(bus, window);
        for (offset, value) in [(0, top), (2, left), (4, bottom), (6, right)] {
            bus.write_word(state + offset, value as u16);
        }
    }

    /// SizeWindow's work, shared with ZoomWindow (WindowMgr.a SizeGuts):
    /// set the new portRect, recalculate the window regions and every
    /// visRgn, repaint what the old structure exposed and, when
    /// `f_update` is set, invalidate newly uncovered content.
    /// Inside Macintosh Volume I (1985), I-290 and I-296--I-297.
    fn size_window_to<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        the_window: u32,
        w: i16,
        h: i16,
        f_update: bool,
    ) {
        if the_window == 0 {
            return;
        }
        // Capture the old content rect before we resize so
        // the fUpdate branch can invalidate the diff.
        let old_content_rect = self.window_content_rect(bus, the_window);
        let old_visible = self.window_visible(bus, the_window)
            .then(|| self.snapshot_window_visibility(bus, the_window));
        let old_structure = self.window_visible(bus, the_window)
            .then(|| self.window_structure_rect(bus, the_window))
            .flatten();

        // portRect in local coords: (0, 0, h, w)
        bus.write_word(the_window + 16, 0u16);
        bus.write_word(the_window + 18, 0u16);
        bus.write_word(the_window + 20, h as u16);
        bus.write_word(the_window + 22, w as u16);
        let content_top = old_content_rect.map(|rect| rect.0).unwrap_or(0);
        let content_rect = (content_top, 0, h, w);
        let global_content =
            self.window_local_rect_to_global(bus, the_window, content_rect);
        let global_structure = self.window_structure_global_rect_for_window(
            bus,
            the_window,
            global_content,
        );
        Self::write_region_handle_rect(
            bus,
            bus.read_long(the_window + Self::WINDOW_CONT_RGN_OFFSET),
            Some(global_content),
        );
        Self::write_region_handle_rect(
            bus,
            bus.read_long(the_window + Self::WINDOW_STRUC_RGN_OFFSET),
            Some(global_structure),
        );
        // A window created with an empty rectangle on the screen
        // edge (MaciGame: NewCWindow at (40,0,40,0), then
        // ShowWindow and SizeWindow to 640x400) was marked as
        // parked off-screen. Its new size puts it on the screen,
        // so it must draw its frame and occlude what is behind.
        // Inside Macintosh Volume I (1985), I-289 and I-290.
        self.refresh_window_offscreen_placement(the_window, global_content);

        // Update visRgn in local coords. A hidden window's visRgn
        // stays empty: the Window Manager only gives visible
        // windows a visRgn (CalcVis skips hidden ones), so
        // writing the new size into an empty region would let a
        // hidden window paint over the screen. SimEarth resizes
        // its hidden GAIA World window and then CopyBits its
        // terrain into it every frame. Inside Macintosh Volume I,
        // I-283 and I-297.
        let vis_rgn_handle = bus.read_long(the_window + 24);
        if vis_rgn_handle != 0 && self.window_visible(bus, the_window) {
            let vis_rgn = bus.read_long(vis_rgn_handle);
            if vis_rgn != 0 {
                // Keep existing top (may clip menu bar)
                bus.write_word(vis_rgn + 4, 0u16);
                bus.write_word(vis_rgn + 6, h as u16);
                bus.write_word(vis_rgn + 8, w as u16);
            }
        }

        // clipRgn belongs to the application. SizeWindow
        // changes portRect and the window regions only, so a
        // port that later calls SetOrigin can still draw at
        // negative local coordinates. Inside Macintosh
        // Volume I (1985), pp. I-166 and I-290.

        // Resizing changes the content and structure regions that
        // determine occlusion for this window and every window
        // behind it. Rebuild visRgn data instead of editing only
        // its bounding words, which leaves stale complex runs.
        // Inside Macintosh Volume I, I-287 and I-297.
        self.recalculate_window_vis_regions(bus);

        // Derive screen origin from pixmap bounds to update hit-test bounds.
        if the_window == self.front_window {
            let port_version = bus.read_word(the_window + 6);
            let is_cgraf = (port_version & 0xC000) == 0xC000;
            let (screen_top, screen_left) = if is_cgraf {
                let pm_h = bus.read_long(the_window + 2);
                let pm = bus.read_long(pm_h);
                let bt = bus.read_word(pm + 6) as i16;
                let bl = bus.read_word(pm + 8) as i16;
                (-bt, -bl)
            } else {
                let bt = bus.read_word(the_window + 8) as i16;
                let bl = bus.read_word(the_window + 10) as i16;
                (-bt, -bl)
            };
            self.window_bounds =
                (screen_top, screen_left, screen_top + h, screen_left + w);
        }

        if let Some(previous) = old_structure {
            self.repaint_resize_exposure(bus, the_window, previous, global_structure);
        }

        // Paint newly exposed content through QuickDraw so the
        // port's background pattern and palette are respected.
        // fUpdate controls update-region accumulation, not erasing.
        // Inside Macintosh Volume I, I-290, I-296.
        if let Some(old_visible) = old_visible {
            self.paint_newly_exposed_window(bus, cpu, the_window, old_visible, f_update, true);
        }

        // fUpdate=TRUE invalidates the newly-exposed area.
        // Only invalidate if the new content grew past the old
        // (shrinking doesn't expose new area).
        if f_update {
            let old_h = old_content_rect.map(|(t, _, b, _)| b - t).unwrap_or(0);
            let old_w = old_content_rect.map(|(_, l, _, r)| r - l).unwrap_or(0);
            if h > old_h || w > old_w {
                self.invalidate_window_rect(bus, the_window, content_rect);
            }
        }
    }

    pub(crate) fn move_window_to_global<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        the_window: u32,
        h_global: i16,
        v_global: i16,
        front_flag: bool,
    ) {
        if the_window == 0 {
            return;
        }

        let old_port_rect = self.window_global_port_rect(bus, the_window);
        let old_visible = self.window_visible(bus, the_window)
            .then(|| self.snapshot_window_visibility(bus, the_window));
        let old_structure = if self.window_visible(bus, the_window) {
            self.window_structure_rect(bus, the_window)
        } else {
            None
        };
        // Moving a visible window runs PaintBehind on the area it leaves:
        // every other window whose visible part grows has the newly exposed
        // content erased (when PaintWhite is set) and added to its update
        // region. Record what each could see before the move.
        // Inside Macintosh Volume I, I-289 and I-296--I-297.
        let mut others_visibility_before_move: Vec<(u32, u32)> = Vec::new();
        if old_structure.is_some() {
            for window in self.window_list.to_vec() {
                if window != the_window && self.window_visible(bus, window) {
                    let visible = self.snapshot_window_visibility(bus, window);
                    others_visibility_before_move.push((window, visible));
                }
            }
        }
        let local_content_rect = self
            .window_content_rect(bus, the_window)
            .unwrap_or_else(|| self.window_port_rect(bus, the_window));
        let old_update_rect = self.window_update_rect(bus, the_window);
        let delta_v = v_global.wrapping_sub(old_port_rect.0);
        // The structure region includes title rows behind the menu bar.
        // Clip both the vacated area and the copy to the desktop without
        // changing the guest region used for the next drag.
        let desktop_top = if self.menu_bar_hidden {
            0
        } else {
            self.desktop_gray_region_rect(bus).0
        };
        let moved_pixels = old_structure.and_then(|mut rect| {
            // On upward moves also skip rows whose destination is covered.
            rect.0 = rect.0.max(desktop_top).max(desktop_top.saturating_sub(delta_v));
            self.save_screen_rect_pixels(bus, rect)
        });
        // A dialog's saved background belongs to screen coordinates, not
        // to its movable contents. Expose a visible front dialog's old
        // background before capturing its destination. A hidden dialog
        // has not covered anything, so only recapture its destination.
        // MoveWindow: Inside Macintosh Volume I, I-287..I-289;
        // CloseDialog: Macintosh Toolbox Essentials 1992, pp. 6-119..6-120.
        let moved_dialog_background = if old_structure.is_none() || self.front_window == the_window
        {
            self.dialog_saved_pixel_bounds.remove(&the_window);
            self.dialog_saved_pixels.remove(&the_window)
        } else {
            None
        };
        if old_structure.is_some() {
            if let Some(background) = moved_dialog_background.as_ref() {
                self.restore_dialog_pixels(bus, old_port_rect, background);
            }
        }
        let delta_h = h_global.wrapping_sub(old_port_rect.1);
        if delta_v != 0 || delta_h != 0 {
            // The save-under snapshot holds the screen beneath the window's
            // former structure region. MoveWindow repaints that area itself
            // (PaintBehind), so restoring the snapshot when the window later
            // closes would paste stale pixels at the old position.
            // Inside Macintosh Volume I (1985), pp. I-289 and I-296--I-297.
            self.window_saved_under_pixels.remove(&the_window);
        }

        // MoveWindow changes the global position without changing the local
        // coordinate system, including a nonzero SetOrigin. Translate all
        // bitmap bounds by the movement delta rather than assuming (0,0).
        // Inside Macintosh Volume I, I-287..I-289; SetOrigin, I-166.
        let port_version = bus.read_word(the_window + 6);
        let is_cgraf = (port_version & 0xC000) == 0xC000;
        let bitmap_bounds = if is_cgraf {
            bus.read_long(bus.read_long(the_window + 2)) + 6
        } else {
            the_window + 8
        };
        for (offset, delta) in [(0, delta_v), (2, delta_h), (4, delta_v), (6, delta_h)] {
            let coordinate = bus.read_word(bitmap_bounds + offset) as i16;
            bus.write_word(
                bitmap_bounds + offset,
                coordinate.wrapping_sub(delta) as u16,
            );
        }

        // portRect, visRgn, clipRgn stay in local coords — no update needed.
        let global_content = self.window_local_rect_to_global(bus, the_window, local_content_rect);
        let global_structure =
            self.window_structure_global_rect_for_window(bus, the_window, global_content);
        Self::write_region_handle_rect(
            bus,
            bus.read_long(the_window + Self::WINDOW_CONT_RGN_OFFSET),
            Some(global_content),
        );
        Self::write_region_handle_rect(
            bus,
            bus.read_long(the_window + Self::WINDOW_STRUC_RGN_OFFSET),
            Some(global_structure),
        );
        self.refresh_window_offscreen_placement(the_window, global_content);
        if let Some(update_rect) = old_update_rect {
            Self::write_region_handle_rect(
                bus,
                bus.read_long(the_window + Self::WINDOW_UPDATE_RGN_OFFSET),
                Some((
                    update_rect.0.wrapping_add(delta_v),
                    update_rect.1.wrapping_add(delta_h),
                    update_rect.2.wrapping_add(delta_v),
                    update_rect.3.wrapping_add(delta_h),
                )),
            );
        }

        // If front=TRUE, bring theWindow to the front
        // (equivalent to SelectWindow per IM:I I-287).
        if front_flag {
            self.activate_as_front_window(bus, the_window);
        }

        // Moving a structure changes the visibility of every window behind
        // it. Rebuild their visible regions before invalidating the old
        // structure area; otherwise BeginUpdate keeps the stale hole at the
        // window's former position and the application can never repaint the
        // newly exposed content. Inside Macintosh Volume I, I-289, I-293,
        // I-297.
        self.recalculate_window_vis_regions(bus);
        if let Some(old_structure) = old_structure {
            let windows = self.window_list.to_vec();
            if let Some(moved_index) = windows.iter().position(|&window| window == the_window) {
                for &window in windows.iter().skip(moved_index + 1) {
                    if self.window_visible(bus, window) {
                        self.invalidate_window_global_rect(bus, window, old_structure);
                    }
                }
            }
        }

        // MoveGuts preserves the copied content. paint_newly_exposed_window
        // below adds the visibility difference to the translated update region
        // (Inside Macintosh I, I-289, I-296). Only request a full repaint
        // when there was no screen copy to preserve.
        if moved_pixels.is_none() && self.window_visible(bus, the_window) {
            if let Some(content_rect) = self.window_content_rect(bus, the_window) {
                self.invalidate_window_rect(bus, the_window, content_rect);
            }
        }

        // Keep FindWindow hit-test bounds in sync (screen coords).
        let port_h = bus.read_word(the_window + 20) as i16;
        let port_w = bus.read_word(the_window + 22) as i16;
        if the_window == self.front_window {
            self.window_bounds = (v_global, h_global, v_global + port_h, h_global + port_w);
        }

        if moved_dialog_background.is_none() {
            if let Some(old_structure) = old_structure {
                // PaintBehind paints the desktop only where no window's
                // structure covers the vacated area; painting the entire old
                // structure would overwrite a background window with the
                // desktop pattern. The windows behind are repainted below.
                // Inside Macintosh Volume I (1985), I-296--I-297.
                let mut exposed = old_structure;
                exposed.0 = exposed.0.max(desktop_top);
                let mut desktop = vec![exposed];
                for window in self.window_list.windows() {
                    if !self.window_visible(bus, window) {
                        continue;
                    }
                    if let Some(structure) = self.window_structure_rect(bus, window) {
                        desktop = desktop
                            .into_iter()
                            .flat_map(|rect| Self::rect_difference_parts(rect, structure))
                            .collect();
                    }
                }
                for (top, left, bottom, right) in desktop {
                    self.erase_exposed_desktop_rect(bus, top, left, bottom, right);
                }
            }
        }
        if moved_dialog_background.is_some() {
            let background = self.save_dialog_pixels(bus, global_content);
            self.record_dialog_saved_pixels(the_window, global_content, background.clone());
            if let Some(tracking) = self.dialog_tracking.as_mut() {
                if tracking.dialog_ptr == the_window {
                    tracking.bounds = global_content;
                    tracking.saved_pixels = background;
                }
            }
        }
        // Content the move uncovers in the windows behind is erased when
        // PaintWhite is set (its boot value) and added to their update
        // regions. Macintosh Toolbox Essentials (1992), p. 4-118, describes
        // PaintBehind clearing PaintWhite around PaintOne; on a genuine
        // Quadra 650 ROM with Mac OS 7.5.3, though, dragging a Message dialog
        // off Fluffy's Adventure 1.2's status bar leaves the health bar's
        // interior white with only its outline repainted, which the game's
        // own update does not paint on that path.
        let erase_exposed_content = bus.read_word(crate::memory::globals::addr::PAINT_WHITE) != 0;
        for (window, visible_before) in others_visibility_before_move {
            self.paint_newly_exposed_window(
                bus,
                cpu,
                window,
                visible_before,
                true,
                erase_exposed_content,
            );
        }
        if let Some((top, left, width, height, pixels)) = moved_pixels {
            let destination = (
                top.wrapping_add(delta_v),
                left.wrapping_add(delta_h),
                top.wrapping_add(delta_v).wrapping_add(height),
                left.wrapping_add(delta_h).wrapping_add(width),
            );
            // MoveGuts copies the window's image under ClipAbove: windows in
            // front of the moved one keep their pixels. A window moved or
            // zoomed behind a floating palette (Gryphon Bricks) must not
            // paste its old image over the palette.
            // Inside Macintosh Volume I (1985), I-289 and I-296.
            let mut above = Vec::new();
            for window in self.window_list.windows() {
                if window == the_window {
                    break;
                }
                if !self.window_visible(bus, window) {
                    continue;
                }
                if let Some(covered) = self
                    .window_structure_rect(bus, window)
                    .and_then(|structure| Self::rect_intersection(structure, destination))
                {
                    if let Some(saved) = self.save_screen_rect_pixels(bus, covered) {
                        above.push(saved);
                    }
                }
            }
            self.restore_screen_rect_pixels(
                bus,
                destination.0,
                destination.1,
                width,
                height,
                &pixels,
            );
            for (top, left, width, height, saved) in above {
                self.restore_screen_rect_pixels(bus, top, left, width, height, &saved);
            }
        }

        // Pixels entering from offscreen or previously obscured have no valid
        // source in the screen copy. Paint their port background before the
        // update event unless the caller suppressed PaintOne's content erase.
        // Newly visible content still needs an update when PaintWhite is clear.
        // Inside Macintosh Volume I, I-289, I-296--I-297.
        if let Some(old_visible) = old_visible {
            let erase_content = bus.read_word(crate::memory::globals::addr::PAINT_WHITE) != 0;
            self.paint_newly_exposed_window(bus, cpu, the_window, old_visible, true, erase_content);
        }
        if moved_dialog_background.is_some() && old_structure.is_some() {
            let pixels = self.save_dialog_pixels(bus, global_content);
            if let Some(snapshot) = self.dialog_visible_snapshots.get_mut(&the_window) {
                snapshot.bounds = global_content;
                snapshot.pixels = pixels.clone();
            }
            if let Some(tracking) = self.dialog_tracking.as_mut() {
                if tracking.dialog_ptr == the_window {
                    tracking.rendered_pixels = pixels;
                }
            }
        }
    }

    /// Align a window's selected local rectangle to the standard four-pixel
    /// horizontal grid used by the Image Compression Manager on 8-bit screens.
    ///
    /// `alignment_rect` is in window coordinates; NIL selects the port bounds.
    /// QuickTime (1993), pp. 3-142--3-143.
    pub(crate) fn align_window_to_eight_bit_grid<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        the_window: u32,
        front: bool,
        alignment_rect: u32,
    ) {
        if the_window == 0 {
            return;
        }
        let global_port = self.window_global_port_rect(bus, the_window);
        let local_port = self.window_port_rect(bus, the_window);
        let local_left = if alignment_rect == 0 {
            local_port.1
        } else {
            bus.read_word(alignment_rect + 2) as i16
        };
        let alignment_left = global_port.1 as i32 + (local_left as i32 - local_port.1 as i32);
        let aligned_left = (alignment_left + 2) & !3;
        let delta = aligned_left - alignment_left;
        self.move_window_to_global(
            bus,
            cpu,
            the_window,
            (global_port.1 as i32 + delta) as i16,
            global_port.0,
            front,
        );
    }

    /// FindWindow's search, front to back, starting after `after` when the
    /// window definition asked about it answered wNoHit. A visible window
    /// with an application definition and a calculated structure region is
    /// asked through wHit when the point is in that region; other windows
    /// use the standard definitions' geometry.
    fn find_window_at_point(
        &self,
        bus: &MacMemoryBus,
        pt_v: i16,
        pt_h: i16,
        mbar_h: i16,
        after: Option<u32>,
    ) -> FindWindowStep {
        let windows = self.window_list.windows();
        let start = after
            .and_then(|asked| windows.iter().position(|&window| window == asked))
            .map_or(0, |index| index + 1);
        for &window_ptr in &windows[start..] {
            if !self.window_visible(bus, window_ptr) {
                continue;
            }
            if self.window_uses_custom_def_proc(bus, window_ptr) {
                let structure = bus.read_long(window_ptr + Self::WINDOW_STRUC_RGN_OFFSET);
                if Self::region_handle_rect(bus, structure).is_some() {
                    if Self::region_contains_point(bus, structure, pt_v, pt_h) {
                        return FindWindowStep::Ask(window_ptr);
                    }
                    continue;
                }
            }
            if let Some(part) = self.standard_window_part(bus, window_ptr, pt_v, pt_h, mbar_h) {
                return FindWindowStep::Found(part, window_ptr);
            }
        }
        FindWindowStep::Found(0, 0)
    }

    /// The part of `window_ptr` a standard definition reports for a global
    /// point, or `None` when the point is outside the window.
    fn standard_window_part(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
        pt_v: i16,
        pt_h: i16,
        mbar_h: i16,
    ) -> Option<i16> {
        if self
            .standard_grow_rect(bus, window_ptr)
            .is_some_and(|hit_rect| Self::point_in_rect(pt_v, pt_h, hit_rect))
        {
            return Some(5);
        }

        let content = self.window_global_port_rect(bus, window_ptr);
        if Self::point_in_rect(pt_v, pt_h, content) {
            return Some(3);
        }

        // Only the active window exposes an operable go-away region.
        // FindWindow returns inGoAway (6) for that region; applications
        // then call TrackGoAway to own the click through mouse-up.
        // Inside Macintosh Volume I (1985), pp. I-287 to I-288;
        // Macintosh Toolbox Essentials (1992), pp. 4-43 to 4-46.
        if self
            .standard_go_away_rects(bus, window_ptr)
            .is_some_and(|(hit_rect, highlight_rect)| {
                Self::in_standard_go_away((pt_v, pt_h), hit_rect, highlight_rect)
            })
        {
            return Some(6);
        }

        if self
            .standard_zoom_rect(bus, window_ptr)
            .is_some_and(|hit_rect| Self::point_in_rect(pt_v, pt_h, hit_rect))
        {
            // StandardWDEF.a HitDoc asks IsItSmall: a window within 7
            // pixels of its stdState answers inZoomIn, otherwise inZoomOut.
            // ZoomWindow records the userState itself (its CallWCalc).
            let data_handle = bus.read_long(window_ptr + Self::WINDOW_DATA_HANDLE_OFFSET);
            let data_ptr = if data_handle != 0 { bus.read_long(data_handle) } else { 0 };
            let is_zoomed_out =
                data_ptr != 0 && self.zoom_window_in_standard_state(bus, window_ptr, data_ptr);
            return Some(if is_zoomed_out { 7 } else { 8 });
        }

        // The title/drag region sits above the content rect for ordinary
        // titled windows. FindWindow receives a global point and reports
        // a WindowPtr without activating it. Inside Macintosh Volume I,
        // I-287; MTE 1992 p. 4-91.
        let (top, _, _, _) = content;
        let (title_top, title_left, _, title_right) =
            crate::window_manager::standard_window_structure_bounds(content);
        let title_top = title_top.max(mbar_h);
        if Self::point_in_rect(pt_v, pt_h, (title_top, title_left, top, title_right)) {
            return Some(4);
        }
        None
    }

    fn window_update_rect(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> Option<(i16, i16, i16, i16)> {
        Self::region_handle_rect(
            bus,
            bus.read_long(window_ptr + Self::WINDOW_UPDATE_RGN_OFFSET),
        )
    }

    pub(super) fn window_has_pending_update(&self, bus: &MacMemoryBus, window_ptr: u32) -> bool {
        self.window_update_rect(bus, window_ptr).is_some()
    }

    /// Redraw dirty visible windows that have a picture installed through
    /// SetWindowPic, then leave ordinary dirty windows for update-event
    /// delivery. Picture redraws are internal to the Window Manager, so
    /// they also run when the application masks ordinary update events.
    ///
    /// CheckUpdate ($A911)
    /// Scans windows from front to back; it redraws a dirty window whose
    /// windowPic field is non-NIL and continues scanning instead of returning
    /// an update event for that window.
    /// FUNCTION CheckUpdate (VAR theEvent: EventRecord): BOOLEAN;
    /// Macintosh Toolbox Essentials (1992), p. 4-116
    pub(crate) fn service_window_picture_updates<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        stops_at_ordinary_update: bool,
    ) -> Option<u32> {
        let windows = self.window_list.to_vec();
        for window in windows {
            if !self.window_visible(bus, window) || !self.window_has_pending_update(bus, window) {
                continue;
            }
            let picture = bus.read_long(window + Self::WINDOW_PIC_OFFSET);
            if picture == 0 || bus.read_long(picture) == 0 {
                if stops_at_ordinary_update {
                    return Some(window);
                }
                continue;
            }

            let old_port = *self.current_port;
            let old_gdevice = *self.current_gdevice;
            let old_sp = cpu.read_reg(Register::A7);
            self.event_poll_requires_yield = true;
            self.set_current_port_state(bus, cpu, window, None);
            self.begin_update_window(bus, window);

            // DrawPicture(myPicture, &theWindow->portRect). Use temporary
            // guest-stack storage so the normal DrawPicture implementation
            // supplies PICT parsing, palette handling, and region clipping.
            let draw_sp = old_sp.wrapping_sub(16);
            let dst_rect = draw_sp + 8;
            let (top, left, bottom, right) = self.window_port_rect(bus, window);
            bus.write_word(dst_rect, top as u16);
            bus.write_word(dst_rect + 2, left as u16);
            bus.write_word(dst_rect + 4, bottom as u16);
            bus.write_word(dst_rect + 6, right as u16);
            bus.write_long(draw_sp, dst_rect);
            bus.write_long(draw_sp + 4, picture);
            cpu.write_reg(Register::A7, draw_sp);
            let _ = self.dispatch_quickdraw(true, 0x0F6, cpu, bus);

            self.end_update_window(bus, window);
            cpu.write_reg(Register::A7, old_sp);
            self.set_current_port_state(bus, cpu, old_port, Some(old_gdevice));
        }
        None
    }

    pub(crate) fn begin_update_window(&mut self, bus: &mut MacMemoryBus, window: u32) {
        if window == 0 {
            return;
        }
        if trace_inval_enabled() {
            let update_handle = bus.read_long(window + Self::WINDOW_UPDATE_RGN_OFFSET);
            let rect = Self::region_handle_rect(bus, update_handle);
            eprintln!(
                "[INVAL] BeginUpdate window=${:08X} update_handle=${:08X} update_rect_before={:?} tick={}",
                window, update_handle, rect, self.current_tick()
            );
        }
        let Some(update_rect) = self.window_update_rect(bus, window) else {
            self.clear_queued_update_events(window);
            return;
        };
        if let Some(saved_vis) = Self::region_handle_rect(bus, bus.read_long(window + 24)) {
            self.saved_vis_regions.insert(window, saved_vis);
        }
        let vis_handle = bus.read_long(window + 24);
        let update_handle = bus.read_long(window + Self::WINDOW_UPDATE_RGN_OFFSET);
        // BeginUpdate sets visRgn to the intersection of visRgn and updateRgn,
        // so drawing during the update is confined to the parts that actually
        // need repainting.
        // BeginUpdate ($A922)
        // PROCEDURE BeginUpdate (theWindow: WindowPtr);
        // Inside Macintosh Volume I, I-292
        //
        // This has to be a true region intersection, not a bounding-box one:
        // visRgn already excludes any window sitting in front (CalcVis), and a
        // bounding-box intersection would hand those pixels back to the window
        // underneath, letting it paint over a modal dialog.
        if vis_handle != 0 && update_handle != 0 {
            // updateRgn is kept in global coordinates, visRgn in the window's
            // local ones. IM:I I-278. Shift the update region into local space
            // for the intersection; BeginUpdate empties it immediately after,
            // so the in-place offset is not observable.
            let (bounds_top, bounds_left) = self.port_bounds_top_left(bus, window);
            if bounds_top != 0 || bounds_left != 0 {
                Self::offset_region(bus, update_handle, bounds_left, bounds_top);
            }
            self.write_region_boolean_op(
                bus,
                vis_handle,
                vis_handle,
                update_handle,
                RegionBooleanOp::Intersection,
            );
        } else {
            let update_rect = self.global_rect_to_window_local(bus, window, update_rect);
            let new_vis = Self::rect_intersection(
                Self::region_handle_rect(bus, vis_handle).unwrap_or((0, 0, 0, 0)),
                update_rect,
            );
            Self::write_region_handle_rect(bus, vis_handle, new_vis);
        }
        Self::write_region_handle_rect(
            bus,
            bus.read_long(window + Self::WINDOW_UPDATE_RGN_OFFSET),
            None,
        );
        self.clear_queued_update_events(window);
    }

    pub(crate) fn end_update_window(&mut self, bus: &mut MacMemoryBus, window: u32) {
        if let Some(saved_vis) = self.saved_vis_regions.remove(&window) {
            // EndUpdate restores the window's normal visRgn.
            // EndUpdate ($A923)
            // PROCEDURE EndUpdate (theWindow: WindowPtr);
            // Inside Macintosh Volume I, I-292
            //
            // Recompute it from the window list rather than replaying the
            // bounding box saved at BeginUpdate — the real visRgn can have
            // holes where other windows overlap, which a rect cannot carry.
            if !self.calc_window_vis_region(bus, window) {
                Self::write_region_handle_rect(bus, bus.read_long(window + 24), Some(saved_vis));
            }
        }
    }

    fn set_window_vis_from_content(&self, bus: &mut MacMemoryBus, window_ptr: u32, visible: bool) {
        let rect = if visible {
            self.window_content_rect(bus, window_ptr)
        } else {
            None
        };
        Self::write_region_handle_rect(bus, bus.read_long(window_ptr + 24), rect);
        self.recalculate_window_vis_regions(bus);
    }

    /// Recompute one window's visRgn: its content region minus the structure
    /// regions of every visible window in front of it.
    ///
    /// CalcVis ($A909)
    /// Calculates the visRgn of theWindow by subtracting the structure regions
    /// of all windows in front of it from its content region.
    /// PROCEDURE CalcVis (theWindow: WindowPeek);
    /// Inside Macintosh Volume I, I-297
    ///
    /// Without this, a background window's drawing is clipped only to its own
    /// content rect, so a full-window PaintRect from behind erases whatever a
    /// modal dialog (or any front window) has already painted on top of it.
    /// Returns `false` when the window carries no usable content region, so
    /// callers that need a definite visRgn can fall back.
    fn calc_window_vis_region(&self, bus: &mut MacMemoryBus, window_ptr: u32) -> bool {
        let vis_handle = bus.read_long(window_ptr + 24);
        if vis_handle == 0 {
            return false;
        }
        // CalcVis only ever runs on visible windows; ShowWindow/HideWindow own
        // the empty-visRgn case for hidden ones. IM:I I-283.
        if !self.window_visible(bus, window_ptr) {
            return false;
        }
        let cont_handle = bus.read_long(window_ptr + Self::WINDOW_CONT_RGN_OFFSET);
        if cont_handle == 0 || Self::region_handle_rect(bus, cont_handle).is_none() {
            return false;
        }

        // Start from a copy of the content region in global coordinates.
        self.write_region_boolean_op(
            bus,
            vis_handle,
            cont_handle,
            cont_handle,
            RegionBooleanOp::Union,
        );

        let ghost_window = bus.read_long(crate::memory::globals::addr::GHOST_WINDOW);
        let occluders = crate::window_manager::window_occluders(
            self.window_list.windows().into_iter(),
            window_ptr,
            |front| {
                front != ghost_window
                    && self.window_visible(bus, front)
                    // Windows parked wholly off-screen never occlude anything
                    // on the real screen.
                    && !self.windows_placed_offscreen.contains(&front)
            },
        );
        for front in occluders {
            let struc_handle = bus.read_long(front + Self::WINDOW_STRUC_RGN_OFFSET);
            if struc_handle == 0 || Self::region_handle_rect(bus, struc_handle).is_none() {
                continue;
            }
            self.write_region_boolean_op(
                bus,
                vis_handle,
                vis_handle,
                struc_handle,
                RegionBooleanOp::Difference,
            );
        }

        // The Window Manager keeps the menu bar out of every window's visRgn.
        // Inside Macintosh Volume V, V-245. Apply it in global coordinates so
        // it tracks the window rather than following it around as a fixed
        // local inset.
        let mbar_h = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
        let (window_top, window_left, window_bottom, window_right) =
            self.window_global_port_rect(bus, window_ptr);
        let (_, _, screen_width, screen_height, _) = self.screen_mode;
        let exact_fullscreen_plain = self.window_proc_id(window_ptr) == 2
            && window_top <= 0
            && window_left <= 0
            && window_bottom >= screen_height as i16
            && window_right >= screen_width as i16;
        if mbar_h > 0 && !self.menu_bar_hidden && !exact_fullscreen_plain {
            if let Some((top, left, bottom, right)) = Self::region_handle_rect(bus, vis_handle) {
                if top < mbar_h {
                    let clipped = (top.max(mbar_h), left, bottom, right);
                    let menu_bar_rgn = Self::alloc_rect_region_handle(bus, Some(clipped));
                    self.write_region_boolean_op(
                        bus,
                        vis_handle,
                        vis_handle,
                        menu_bar_rgn,
                        RegionBooleanOp::Intersection,
                    );
                }
            }
        }

        // visRgn is kept in the window's local coordinates.
        let (bounds_top, bounds_left) = self.port_bounds_top_left(bus, window_ptr);
        if bounds_top != 0 || bounds_left != 0 {
            Self::offset_region(bus, vis_handle, bounds_left, bounds_top);
        }
        true
    }

    /// Apply [`Self::calc_window_vis_region`] to every tracked window.
    ///
    /// CalcVisBehind ($A90A)
    /// Recalculates the visible regions of startWindow and the windows behind
    /// it.
    /// PROCEDURE CalcVisBehind (startWindow: WindowPeek; clobberedRgn: RgnHandle);
    /// Inside Macintosh Volume I, I-297
    pub(crate) fn recalculate_window_vis_regions(&self, bus: &mut MacMemoryBus) {
        for window_ptr in self.window_list.windows() {
            // A window inside BeginUpdate/EndUpdate has a temporarily narrowed
            // visRgn that EndUpdate restores; recomputing it here would drop
            // the update clip. IM:I I-292.
            if self.saved_vis_regions.contains_key(&window_ptr) {
                continue;
            }
            let _ = self.calc_window_vis_region(bus, window_ptr);
        }
    }

    fn init_window_manager_fields(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        content_rect: (i16, i16, i16, i16),
        proc_id: i16,
        visible: bool,
        go_away_flag: bool,
        ref_con: u32,
    ) {
        bus.write_word(
            window_ptr + Self::WINDOW_KIND_OFFSET,
            Self::USER_WINDOW_KIND,
        );
        bus.write_byte(
            window_ptr + Self::WINDOW_VISIBLE_OFFSET,
            if visible { Self::WINDOW_VISIBLE_TRUE } else { 0x00 },
        );
        bus.write_byte(window_ptr + Self::WINDOW_HILITED_OFFSET, 0);
        bus.write_byte(
            window_ptr + Self::WINDOW_GO_AWAY_FLAG_OFFSET,
            if go_away_flag { 0xFF } else { 0x00 },
        );
        let standard_zoom_window = matches!(proc_id, 8 | 12);
        bus.write_byte(
            window_ptr + Self::WINDOW_SPARE_FLAG_OFFSET,
            if standard_zoom_window { 0xFF } else { 0 },
        );
        // WindowRecord strucRgn, contRgn, and updateRgn are maintained in
        // global coordinates. Inside Macintosh Volume I, p. I-278.
        let global_content = self.window_local_rect_to_global(bus, window_ptr, content_rect);
        let global_structure =
            self.window_structure_global_rect_for_proc(bus, global_content, proc_id);
        let struc_rgn = Self::alloc_rect_region_handle(bus, Some(global_structure));
        let cont_rgn = Self::alloc_rect_region_handle(bus, Some(global_content));
        let update_rgn = Self::alloc_rect_region_handle(bus, visible.then_some(global_content));
        bus.write_long(window_ptr + Self::WINDOW_STRUC_RGN_OFFSET, struc_rgn);
        bus.write_long(window_ptr + Self::WINDOW_CONT_RGN_OFFSET, cont_rgn);
        bus.write_long(window_ptr + Self::WINDOW_UPDATE_RGN_OFFSET, update_rgn);
        bus.write_long(window_ptr + Self::WINDOW_DEF_PROC_OFFSET, 0);
        if standard_zoom_window {
            // The standard WDEF owns a WStateData handle for zoomDocProc and
            // zoomNoGrow windows. Applications are expressly allowed to
            // replace either rectangle before calling ZoomWindow, so the
            // handle must exist as soon as NewWindow/GetNewWindow returns.
            // Macintosh Toolbox Essentials (1992), pp. 4-53 through 4-54.
            let state = bus.alloc(16);
            let state_handle = bus.alloc_master_pointer();
            bus.write_long(state_handle, state);

            // userState begins at the window's requested global content
            // bounds. The default standard state is the main device's gray
            // region inset by three pixels; applications commonly replace it
            // with their own ideal bounds before zooming.
            for (offset, value) in [
                (0u32, global_content.0),
                (2, global_content.1),
                (4, global_content.2),
                (6, global_content.3),
            ] {
                bus.write_word(state + offset, value as u16);
            }
            let (_, _, screen_width, screen_height, _) = self.screen_mode;
            let menu_bar_height = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
            let standard = (
                menu_bar_height.saturating_add(3),
                3i16,
                (screen_height as i16).saturating_sub(3),
                (screen_width as i16).saturating_sub(3),
            );
            for (offset, value) in [
                (8u32, standard.0),
                (10, standard.1),
                (12, standard.2),
                (14, standard.3),
            ] {
                bus.write_word(state + offset, value as u16);
            }
            bus.write_long(window_ptr + Self::WINDOW_DATA_HANDLE_OFFSET, state_handle);
        } else {
            bus.write_long(window_ptr + Self::WINDOW_DATA_HANDLE_OFFSET, 0);
        }
        bus.write_long(window_ptr + Self::WINDOW_TITLE_HANDLE_OFFSET, 0);
        bus.write_word(window_ptr + Self::WINDOW_TITLE_WIDTH_OFFSET, 0);
        bus.write_long(window_ptr + Self::WINDOW_CONTROL_LIST_OFFSET, 0);
        bus.write_long(window_ptr + Self::WINDOW_PIC_OFFSET, 0);
        bus.write_long(window_ptr + Self::WINDOW_REFCON_OFFSET, ref_con);
        self.set_window_vis_from_content(bus, window_ptr, visible);
        self.track_window_front(bus, window_ptr);
        self.window_list.set_window_class(
            window_ptr,
            crate::window_manager::window_class_for_legacy_proc(proc_id),
        );
    }

    pub(crate) fn window_visible(&self, bus: &MacMemoryBus, window_ptr: u32) -> bool {
        window_ptr != 0 && bus.read_byte(window_ptr + Self::WINDOW_VISIBLE_OFFSET) != 0
    }

    fn frontmost_visible_window_in_list(&self, bus: &MacMemoryBus) -> u32 {
        let ghost_window = bus.read_long(crate::memory::globals::addr::GHOST_WINDOW);
        self.window_list.with_ref(|windows| {
            windows
                .iter()
                .copied()
                .find(|&w| w != ghost_window && self.window_visible(bus, w))
                .unwrap_or(0)
        })
    }

    fn front_window_for_internal_state(&self, bus: &MacMemoryBus) -> u32 {
        let visible_window = self.frontmost_visible_window_in_list(bus);
        if visible_window != 0 {
            visible_window
        } else {
            self.window_list.first().unwrap_or(0)
        }
    }

    pub(super) fn front_window_for_trap(&self, bus: &MacMemoryBus) -> u32 {
        self.frontmost_visible_window_in_list(bus)
    }

    fn frontmost_tracked_window(&self, bus: &MacMemoryBus) -> u32 {
        let ghost_window = bus.read_long(crate::memory::globals::addr::GHOST_WINDOW);
        self.window_list.with_ref(|windows| {
            windows
                .iter()
                .copied()
                .find(|&w| w != ghost_window)
                .unwrap_or(0)
        })
    }

    fn window_proc_id(&self, window_ptr: u32) -> i16 {
        self.window_list.window_proc_id(window_ptr).unwrap_or(0)
    }

    fn window_is_custom_utility_layer_candidate(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
    ) -> bool {
        let proc_id = self.window_proc_id(window_ptr);
        self.window_visible(bus, window_ptr)
            && !Self::window_is_document_proc(proc_id)
            && self.window_uses_custom_def_proc(bus, window_ptr)
    }

    fn document_should_remain_active_behind_custom_utility(
        &self,
        bus: &MacMemoryBus,
        window_ptr: u32,
        behind: u32,
    ) -> bool {
        behind != 0
            && behind != 0xFFFF_FFFF
            && Self::window_is_document_proc(self.window_proc_id(window_ptr))
            && self.window_is_custom_utility_layer_candidate(bus, behind)
    }

    /// Allocate (or replace) the title StringHandle for a window and write
    /// the given bytes as a Pascal string into it.
    /// Inside Macintosh Volume I, I-276: titleHandle is a StringHandle.
    fn set_title_handle(bus: &mut MacMemoryBus, window_ptr: u32, title: &[u8]) {
        let len = title.len().min(255) as u8;
        let str_block = bus.alloc((1 + len as u32).max(2));
        bus.write_byte(str_block, len);
        for (i, &b) in title.iter().take(len as usize).enumerate() {
            bus.write_byte(str_block + 1 + i as u32, b);
        }
        let handle = bus.alloc_master_pointer();
        bus.write_long(handle, str_block);
        bus.write_long(window_ptr + Self::WINDOW_TITLE_HANDLE_OFFSET, handle);
    }

    fn sync_window_list_links(&self, bus: &mut MacMemoryBus) {
        self.window_list.with_ref(|windows| {
            for (index, &window_ptr) in windows.iter().enumerate() {
                let next = windows.get(index + 1).copied().unwrap_or(0);
                bus.write_long(window_ptr + Self::WINDOW_NEXT_WINDOW_OFFSET, next);
            }
            bus.write_long(
                Self::LOWMEM_WINDOW_LIST,
                windows.first().copied().unwrap_or(0),
            );
        });
        // Reordering the window list changes who occludes whom, so every
        // tracked window's visRgn has to be recalculated. IM:I I-297.
        self.recalculate_window_vis_regions(bus);
    }

    pub(crate) fn track_window_front(&mut self, bus: &mut MacMemoryBus, window_ptr: u32) {
        self.window_list.bring_to_front(window_ptr);
        self.sync_window_list_links(bus);
    }

    /// Shared activation sequence for SelectWindow ($A91F) and
    /// MoveWindow(front=TRUE) ($A91B). Per IM:I I-286/I-287:
    ///   1. Unhilite the currently-active window + queue a deactivate
    ///      event (what=8, modifiers.activeFlag=0).
    ///   2. track_window_front(the_window) + update self.front_window.
    ///   3. Hilite the_window + queue an activate event
    ///      (modifiers.activeFlag=1).
    ///   4. Activate the palette for the new front.
    ///
    /// Idempotent when `the_window` is already the front or NIL.
    pub(crate) fn activate_as_front_window(&mut self, bus: &mut MacMemoryBus, the_window: u32) {
        if the_window == 0 {
            return;
        }
        let old_front = self.front_window;
        if the_window == old_front {
            // BringToFront can place another window visually ahead without
            // changing activation. Selecting the already-active window still
            // has to restore it to the head of WindowList.
            self.track_window_front(bus, the_window);
            if let Some(content) = self.window_content_rect(bus, the_window) {
                self.invalidate_window_rect(bus, the_window, content);
            }
            return;
        }
        if old_front != 0 {
            bus.write_byte(old_front + Self::WINDOW_HILITED_OFFSET, 0x00);
            self.queue_window_activation_event(bus, old_front, false);
            self.draw_single_window_chrome_inline(bus, old_front, false);
        }
        self.track_window_front(bus, the_window);
        self.front_window = the_window;
        self.sync_cached_front_window_render_state(bus);
        bus.write_byte(the_window + Self::WINDOW_HILITED_OFFSET, 0xFF);
        self.queue_window_activation_event(bus, the_window, true);
        self.activate_palette_for_window(bus, the_window);
        // SelectWindow/MoveWindow front a window that may have been fully
        // occluded. The Window Manager's PaintOne erases the newly exposed
        // content before the application draws, so the dialog must not keep
        // the pixels of the window that was in front of it. BringToFront
        // already does this; activation is the equivalent path for
        // SelectWindow and MoveWindow(front=TRUE).
        // Inside Macintosh Volume I, I-284, I-286, I-296.
        if self.dialog_items.contains_key(&the_window) {
            self.redraw_dialog_window_contents(bus, the_window);
        }
        if let Some(content) = self.window_content_rect(bus, the_window) {
            self.invalidate_window_rect(bus, the_window, content);
        }
    }

    fn activate_created_front_window(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        old_front: u32,
    ) {
        if window_ptr == 0 {
            return;
        }
        if window_ptr == old_front {
            self.activate_palette_for_window(bus, window_ptr);
            return;
        }
        if old_front != 0 {
            bus.write_byte(old_front + Self::WINDOW_HILITED_OFFSET, 0x00);
            self.queue_window_activation_event(bus, old_front, false);
            self.draw_single_window_chrome_inline(bus, old_front, false);
        }
        self.front_window = window_ptr;
        self.sync_cached_front_window_render_state(bus);
        bus.write_byte(window_ptr + Self::WINDOW_HILITED_OFFSET, 0xFF);
        self.queue_window_activation_event(bus, window_ptr, true);
        self.activate_palette_for_window(bus, window_ptr);
    }

    pub(super) fn activate_frontmost_created_window_if_needed(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        visible: bool,
        behind: u32,
        old_front: u32,
    ) {
        if behind == 0xFFFF_FFFF || (visible && old_front == 0 && self.front_window == window_ptr) {
            // Native Mac OS 8.1 leaves activation unchanged for invisible
            // creations, despite the broader wording in Macintosh Toolbox
            // Essentials (1992), pp. 4-81 and 4-84. ShowWindow activates a
            // hidden frontmost window when it becomes visible (IM:I, I-285).
            if visible {
                self.activate_created_front_window(bus, window_ptr, old_front);
            } else {
                self.front_window = old_front;
                self.sync_cached_front_window_render_state(bus);
            }
        }
    }

    /// ShowWindow of a hidden window that becomes frontmost selects it: ROM
    /// ShowWindow calls SelectWindow, which unhighlights the previously
    /// active window and posts its deactivate event before activating the
    /// new one (boot3 WindowMgr.a ShowWindow/SelectWindow; IM:I I-285).
    fn activate_shown_front_window(
        &mut self,
        bus: &mut MacMemoryBus,
        the_window: u32,
        old_front: u32,
    ) {
        if old_front != 0 && old_front != the_window {
            bus.write_byte(old_front + Self::WINDOW_HILITED_OFFSET, 0x00);
            self.queue_window_activation_event(bus, old_front, false);
            let old_proc_id = self.window_proc_id(old_front);
            if Self::window_is_document_proc(old_proc_id) || old_proc_id == 5 {
                self.draw_single_window_chrome_inline(bus, old_front, false);
            }
        }
        self.front_window = the_window;
        self.sync_cached_front_window_render_state(bus);
        bus.write_byte(the_window + Self::WINDOW_HILITED_OFFSET, 0xFF);
        self.queue_window_activation_event(bus, the_window, true);
        self.activate_palette_for_window(bus, the_window);
    }

    /// Record one of the Window Manager's two pending activation events.
    ///
    /// Activate events bypass the Operating System event queue. The classic
    /// Window Manager instead exposes one pending activation and one pending
    /// deactivation through the `CurActivate` and `CurDeactive` low-memory
    /// globals ($0A64/$0A68). Replacing an occupied slot is important when an
    /// application changes front windows repeatedly before polling events: an
    /// unbounded FIFO can later name a window whose application-owned refCon
    /// storage has already been released.
    ///
    /// Inside Macintosh: Macintosh Toolbox Essentials (1992), pp. 2-51 and
    /// 4-51; A/UX Toolbox: Macintosh ROM Interface (1990), Appendix D.
    pub(crate) fn queue_window_activation_event(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        activating: bool,
    ) {
        if window_ptr == 0 {
            return;
        }
        let active_flag = u16::from(activating);
        self.event_queue
            .retain(|event| event.what != 8 || (event.modifiers & 1) != active_flag);
        bus.write_long(
            if activating {
                Self::LOWMEM_CUR_ACTIVATE
            } else {
                Self::LOWMEM_CUR_DEACTIVATE
            },
            window_ptr,
        );
        let tick = self.current_tick();
        let (where_v, where_h) = self.input_state.mouse_position();
        self.event_queue.push_back(QueuedEvent {
            what: 8,
            message: window_ptr,
            when: tick,
            where_v,
            where_h,
            modifiers: (self.current_event_modifiers() & !1) | active_flag,
        });
    }

    pub(crate) fn acknowledge_window_activation_event(
        &self,
        bus: &mut MacMemoryBus,
        event: &QueuedEvent,
    ) {
        if event.what != 8 {
            return;
        }
        let global = if (event.modifiers & 1) != 0 {
            Self::LOWMEM_CUR_ACTIVATE
        } else {
            Self::LOWMEM_CUR_DEACTIVATE
        };
        if bus.read_long(global) == event.message {
            bus.write_long(global, 0);
        }
    }

    /// Apply the Pascal `behind` parameter from NewWindow / NewCWindow /
    /// GetNewWindow / GetNewCWindow to reposition `window_ptr` in
    /// `window_list` per IM:I I-299:
    ///   behind == (WindowPtr)-1 (0xFFFFFFFF) → frontmost (default)
    ///   behind == NIL (0)                    → backmost
    ///   behind == specific ptr               → immediately behind it
    /// Unknown pointers fall back to backmost. Re-derives `front_window`
    /// via the visible-aware walk so the reshuffle can't land an
    /// invisible pointer in front.
    pub(crate) fn apply_behind_parameter(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        behind: u32,
    ) {
        if behind == 0xFFFFFFFF {
            // Default: stay at the front where init_cgraf_window
            // already placed us.
            return;
        }
        let covered_rect = Self::region_handle_rect(
            bus,
            bus.read_long(window_ptr + Self::WINDOW_STRUC_RGN_OFFSET),
        );
        self.window_list.send_behind(window_ptr, behind);
        self.sync_window_list_links(bus);
        if self.document_should_remain_active_behind_custom_utility(bus, window_ptr, behind) {
            // Floating utility windows/palettes remain visually above document
            // windows, but the active window is still the document the user is
            // working in. Overview 1992 p. 125 notes this active/frontmost
            // exception for apps that support floating windows; HIG 1992
            // pp. 137, 144 describes utility windows and palettes as floating
            // above document windows.
            self.front_window = window_ptr;
            bus.write_byte(behind + Self::WINDOW_HILITED_OFFSET, 0x00);
            bus.write_byte(window_ptr + Self::WINDOW_HILITED_OFFSET, 0xFF);
            self.sync_cached_front_window_render_state(bus);
            self.activate_palette_for_window(bus, window_ptr);
        } else {
            self.front_window = self.front_window_for_internal_state(bus);
        }
        if self.front_window != window_ptr {
            self.sync_cached_front_window_render_state(bus);
        }
        // Creation draws a visible window before the Pascal `behind`
        // parameter is applied. If that parameter moves it behind existing
        // windows, its freshly drawn pixels have clobbered the windows that
        // remain in front. Add the overlap to each affected window's update
        // region so its application can repaint the exposed content. A window
        // created hidden drew nothing, so it clobbered nothing.
        if let Some(rect) = covered_rect.filter(|_| self.window_visible(bus, window_ptr)) {
            let windows = self.window_list.to_vec();
            for &window in &windows {
                if window == window_ptr {
                    break;
                }
                if self.window_visible(bus, window) {
                    self.invalidate_window_global_rect(bus, window, rect);
                }
            }
        }
    }

    /// Rebuild a tracked window's regions when its `portRect` was edited directly.
    /// No-op when its content region already covers the same global rectangle.
    ///
    /// `PortChanged` ($AB1D selector 9) is how an application tells QuickDraw
    /// that it edited a port's fields behind its back (Imaging With QuickDraw
    /// 1994, 4-103). HyperCard resizes its card window exactly that way — it
    /// writes `portRect` directly and calls `PortChanged` instead of
    /// `SizeWindow` — and the visRgn QuickDraw clips against has to follow, or
    /// the card is cut down to whatever rect `NewWindow` was given. Myst
    /// Preview's 544x332 card was being clipped to 512x342 that way.
    ///
    /// The content and structure regions are re-derived from the port as well,
    /// so compositing, hit-testing and the cached front-window bounds all agree
    /// with the rect the application is actually drawing into.
    pub(crate) fn resync_window_geometry_from_port_rect(
        &mut self,
        bus: &mut MacMemoryBus,
        the_window: u32,
    ) {
        if the_window == 0 || !self.window_list.contains(&the_window) {
            return;
        }
        let (top, left, bottom, right) = self.window_port_rect(bus, the_window);
        if top >= bottom || left >= right {
            return;
        }
        let global_content = self.window_global_port_rect(bus, the_window);
        if self.window_content_global_rect(bus, the_window) == Some(global_content) {
            return;
        }
        let global_structure =
            self.window_structure_global_rect_for_window(bus, the_window, global_content);
        Self::write_region_handle_rect(
            bus,
            bus.read_long(the_window + Self::WINDOW_CONT_RGN_OFFSET),
            Some(global_content),
        );
        Self::write_region_handle_rect(
            bus,
            bus.read_long(the_window + Self::WINDOW_STRUC_RGN_OFFSET),
            Some(global_structure),
        );
        if the_window == self.front_window {
            self.window_bounds = global_content;
        }
        self.recapture_hidden_dialog_background_if_moved(bus, the_window, global_content);
        if self.window_visible(bus, the_window)
            && !self.saved_vis_regions.contains_key(&the_window)
        {
            let _ = self.calc_window_vis_region(bus, the_window);
        }
    }

    pub(crate) fn untrack_window<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        window_ptr: u32,
    ) {
        // A removed WindowRecord can be disposed or reused before the next
        // GetNextEvent. Pending activation events must no longer name it.
        // Inside Macintosh Volume I, p. I-279: disposing the active window
        // does not generate a deactivation event for the destroyed window.
        if window_ptr != 0 {
            self.event_queue
                .retain(|event| event.what != 8 || event.message != window_ptr);
            for global in [Self::LOWMEM_CUR_ACTIVATE, Self::LOWMEM_CUR_DEACTIVATE] {
                if bus.read_long(global) == window_ptr {
                    bus.write_long(global, 0);
                }
            }
        }
        self.drag_manager.with_mut(|manager| manager.remove_window(window_ptr));
        self.window_list.remove_window(window_ptr);
        self.sync_window_list_links(bus);
        self.dialog_visible_snapshots.remove(&window_ptr);
        self.saved_vis_regions.remove(&window_ptr);
        self.window_list.forget_window_proc_id(window_ptr);
        self.m68k_framed_windows.remove(&window_ptr);
        self.window_theme_brushes.remove(&window_ptr);
        self.windows_placed_offscreen.remove(&window_ptr);
        self.hidden_fullscreen_windows.remove(&window_ptr);
        self.window_aux_records.remove(&window_ptr);
        self.window_original_pixmaps.remove(&window_ptr);
        self.window_saved_under_pixels.remove(&window_ptr);
        self.clear_queued_update_events(window_ptr);
        self.suspended_modal_dialogs
            .retain(|tracking| tracking.dialog_ptr != window_ptr);
        if self
            .dialog_tracking
            .as_ref()
            .is_some_and(|tracking| tracking.dialog_ptr == window_ptr)
        {
            self.dialog_tracking = None;
        }
        if self
            .go_away_tracking
            .as_ref()
            .is_some_and(|tracking| tracking.window_ptr == window_ptr)
        {
            self.go_away_tracking = None;
        }
        if self.front_window == window_ptr {
            // Promote the first VISIBLE window remaining in the list.
            // CloseWindow and DisposeWindow both route through
            // untrack_window; IM:I I-286 requires the next front to be
            // visible.
            let list = self.window_list.to_vec();
            self.front_window = list
                .into_iter()
                .find(|&w| self.window_visible(bus, w))
                .unwrap_or_else(|| self.window_list.first().unwrap_or(0));
            self.sync_cached_front_window_render_state(bus);
        }
        if *self.current_port == window_ptr {
            // Keep the existing front-port promotion coherent with GetPort's
            // A5 QuickDraw global and low-memory ThePort alias. When no
            // process windows remain, fall back to the Color Window Manager
            // port rather than leaving qd.thePort NIL (Classic Mac OS
            // CloseWindow/DisposeWindow leaves thePort at WMgrCPort instead
            // of NULL, matching PPC's PPC_MAIN_GWORLD fallback). Preserve the
            // selected device, as with an ordinary SetPort operation.
            let next_port = if self.front_window != 0 {
                self.front_window
            } else {
                self.ensure_color_window_manager_port(bus)
            };
            let device = *self.current_gdevice;
            self.set_current_port_state(bus, cpu, next_port, Some(device));
        }
        self.saved_draw_old_regions.remove(&window_ptr);
    }

    pub(crate) fn sync_cached_front_window_render_state(&mut self, bus: &MacMemoryBus) {
        let front_window = self.front_window;
        if front_window == 0 || !self.window_visible(bus, front_window) {
            self.window_bounds = (0, 0, 0, 0);
            self.window_title.clear();
            self.window_proc_id = -1;
            self.go_away_flag = false;
            return;
        }

        self.window_bounds = self.window_global_port_rect(bus, front_window);
        self.window_proc_id = self.window_list.window_proc_id(front_window).unwrap_or(0);
        self.go_away_flag = bus.read_byte(front_window + Self::WINDOW_GO_AWAY_FLAG_OFFSET) != 0;

        let title_handle = bus.read_long(front_window + Self::WINDOW_TITLE_HANDLE_OFFSET);
        self.window_title = if title_handle != 0 {
            let title_ptr = bus.read_long(title_handle);
            if title_ptr != 0 {
                decode_mac_roman(&bus.read_pstring(title_ptr))
            } else {
                String::new()
            }
        } else {
            String::new()
        };
    }

    fn erase_window_for_removal(&mut self, bus: &mut MacMemoryBus, window_ptr: u32) {
        if window_ptr == 0 || !self.window_visible(bus, window_ptr) {
            return;
        }

        // CloseWindow exposes only the part of the structure region that no
        // window in front still covers; PaintBehind starts with the window
        // immediately behind it. Inside Macintosh Volume I (1985), pp. I-283
        // and I-296--I-297.
        let foreground = self.save_pixels_above_window(bus, window_ptr);
        if !self.restore_window_under_pixels(bus, window_ptr) {
            if let Some((top, left, bottom, right)) = self.window_structure_rect(bus, window_ptr) {
                self.erase_exposed_desktop_rect(bus, top, left, bottom, right);
            }
        }
        Self::restore_pixels_above_window(bus, foreground);
        bus.write_byte(window_ptr + Self::WINDOW_VISIBLE_OFFSET, 0x00);
        self.set_window_vis_from_content(bus, window_ptr, false);
    }

    pub(super) fn visible_windows_behind(&self, bus: &MacMemoryBus, window_ptr: u32) -> Vec<u32> {
        self.window_list.with_ref(|windows| {
            let Some(index) = windows.iter().position(|&window| window == window_ptr) else {
                return Vec::new();
            };
            windows[index + 1..]
                .iter()
                .copied()
                .filter(|&window| self.window_visible(bus, window))
                .collect()
        })
    }

    pub(super) fn invalidate_exposed_windows(
        &mut self,
        bus: &mut MacMemoryBus,
        windows: &[u32],
        exposed_rect: Option<(i16, i16, i16, i16)>,
    ) {
        let Some(exposed_rect) = exposed_rect else {
            return;
        };
        for &window in windows {
            if let Some(intersection) = self
                .window_content_global_rect(bus, window)
                .and_then(|content| Self::rect_intersection(content, exposed_rect))
            {
                self.invalidate_window_global_rect(bus, window, intersection);
            }
        }
    }

    fn apply_closewindow_front_promotion_side_effects(
        &mut self,
        bus: &mut MacMemoryBus,
        closed_window: u32,
        was_front: bool,
    ) {
        if !was_front {
            return;
        }

        if closed_window != 0 {
            bus.write_byte(closed_window + Self::WINDOW_HILITED_OFFSET, 0x00);
        }

        // Only a visible window can become the active window. When every
        // remaining window is hidden (for example a THINK Class Library
        // clipboard window), nothing is highlighted or activated
        // (Inside Macintosh Volume I, I-283 and I-286).
        let new_front = self.front_window;
        if self.window_visible(bus, new_front) {
            bus.write_byte(new_front + Self::WINDOW_HILITED_OFFSET, 0xFF);
            self.queue_window_activation_event(bus, new_front, true);
            self.draw_single_window_chrome_inline(bus, new_front, true);
        }
    }

    pub(crate) fn queue_window_update_event(&mut self, window_ptr: u32) {
        if window_ptr == 0 {
            return;
        }
        if self
            .event_queue
            .iter()
            .any(|event| event.what == 6 && event.message == window_ptr)
        {
            return;
        }
        if self
            .flushed_update_events
            .iter()
            .any(|event| event.what == 6 && event.message == window_ptr)
        {
            return;
        }
        if std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some() {
            eprintln!(
                "[INVAL] queue_window_update_event window=${:08X} tick={}",
                window_ptr, self.current_tick()
            );
        }
        let tick = self.current_tick();
        let (where_v, where_h) = self.input_state.mouse_position();
        self.event_queue.push_back(QueuedEvent {
            what: 6,
            message: window_ptr,
            when: tick,
            where_v,
            where_h,
            modifiers: self.current_event_modifiers(),
        });
    }

    fn clear_queued_update_events(&mut self, window_ptr: u32) {
        self.event_queue
            .retain(|event| !(event.what == 6 && event.message == window_ptr));
        self.flushed_update_events
            .retain(|event| !(event.what == 6 && event.message == window_ptr));
    }

    fn current_window_port(&self) -> u32 {
        *self.current_port
    }

    pub(super) fn invalidate_window_rect(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        rect: (i16, i16, i16, i16),
    ) {
        let Some(clipped_rect) = self
            .window_content_rect(bus, window_ptr)
            .and_then(|content| Self::rect_intersection(content, rect))
        else {
            return;
        };
        let update_handle = bus.read_long(window_ptr + Self::WINDOW_UPDATE_RGN_OFFSET);
        let clipped_global = self.window_local_rect_to_global(bus, window_ptr, clipped_rect);
        let merged = Self::rect_union(
            Self::region_handle_rect(bus, update_handle),
            Some(clipped_global),
        );
        Self::write_region_handle_rect(bus, update_handle, merged);
        if std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some() {
            eprintln!(
                "[INVAL] invalidate_window_rect window=${:08X} rect=({},{},{},{}) tick={}",
                window_ptr,
                clipped_global.0,
                clipped_global.1,
                clipped_global.2,
                clipped_global.3,
                self.current_tick()
            );
        }
        self.queue_window_update_event(window_ptr);
    }

    pub(super) fn invalidate_entire_visible_window(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
    ) {
        if !self.window_visible(bus, window_ptr) {
            return;
        }
        if let Some(content) = self.window_content_rect(bus, window_ptr) {
            self.invalidate_window_rect(bus, window_ptr, content);
        }
    }

    fn invalidate_window_global_rect(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        rect: (i16, i16, i16, i16),
    ) {
        let local_rect = self.global_rect_to_window_local(bus, window_ptr, rect);
        self.invalidate_window_rect(bus, window_ptr, local_rect);
    }

    pub(crate) fn validate_window_rect(
        &mut self,
        bus: &mut MacMemoryBus,
        window_ptr: u32,
        rect: (i16, i16, i16, i16),
    ) {
        let update_handle = bus.read_long(window_ptr + Self::WINDOW_UPDATE_RGN_OFFSET);
        let global_rect = self.window_local_rect_to_global(bus, window_ptr, rect);
        let new_rect = self
            .window_update_rect(bus, window_ptr)
            .map(|update| Self::rect_difference_bbox(update, global_rect))
            .unwrap_or(None);
        Self::write_region_handle_rect(bus, update_handle, new_rect);
        if new_rect.is_none() {
            self.clear_queued_update_events(window_ptr);
        }
    }

    pub(crate) fn pending_update_event(
        &self,
        bus: &MacMemoryBus,
        event_mask: u16,
    ) -> Option<QueuedEvent> {
        let update_mask = 1u16 << 6;
        if (event_mask & update_mask) == 0 {
            return None;
        }

        // Iterate the window list in place. This runs on the event-polling
        // path, which a Mac event loop hits constantly, so cloning the list
        // just to walk it dominated allocation in whole-application
        // profiles. The front window is a fallback only when the list is
        // empty, which `chain` expresses without a temporary.
        let fallback = if self.window_list.is_empty() && self.front_window != 0 {
            Some(self.front_window)
        } else {
            None
        };

        self.window_list
            .windows()
            .into_iter()
            .chain(fallback)
            .find(|&window_ptr| {
                self.window_visible(bus, window_ptr)
                    && self.window_update_rect(bus, window_ptr).is_some()
            })
            .map(|window_ptr| {
                let (where_v, where_h) = self.input_state.mouse_position();
                QueuedEvent {
                    what: 6,
                    message: window_ptr,
                    when: self.current_tick(),
                    where_v,
                    where_h,
                    modifiers: self.current_event_modifiers(),
                }
            })
    }

    /// Initialise a CGrafPort-based window record at `window_ptr`.
    /// Shared by NewCWindow (0x245) and GetNewCWindow (0x246).
    pub(crate) fn init_cgraf_window<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        window_ptr: u32,
        screen_base: u32,
        wind_top: i16,
        wind_left: i16,
        wind_bottom: i16,
        wind_right: i16,
        wind_title: &str,
        wind_proc_id: i16,
        visible: bool,
        draw_initial_frame: bool,
        go_away_flag: bool,
        ref_con: u32,
    ) {
        let (_, pm_row_bytes, screen_w, screen_h, pixel_depth) = self.screen_mode;
        // Per Executor windInit.cpp lines 370-373, the Window Manager offsets
        // portBits.bounds by (-left, -top) so that local coordinate (0,0)
        // maps to the window's top-left screen pixel.
        // Reference: Inside Macintosh Volume I, I-289 (SetOrigin)
        let bounds_top = wind_top.saturating_neg();
        let bounds_left = wind_left.saturating_neg();
        let bounds_bottom = (screen_h as i16).saturating_sub(wind_top);
        let bounds_right = (screen_w as i16).saturating_sub(wind_left);

        let pixmap = bus.alloc(50);
        // Some CRTs (Centaurian 1.2.1) zero out low-mem globals
        // including ScrnBase ($0824) during their init pass — if our
        // caller passed screen_base=0 (read from $0824), fall back to
        // the runner's authoritative screen_mode so the pixmap's
        // baseAddr isn't NIL.
        let effective_screen_base = if screen_base != 0 {
            screen_base
        } else {
            self.screen_mode.0
        };
        bus.write_long(pixmap, effective_screen_base); // baseAddr
        bus.write_word(pixmap + 4, (pm_row_bytes as u16) | 0x8000); // rowBytes with PixMap flag
        bus.write_word(pixmap + 6, bounds_top as u16); // bounds.top
        bus.write_word(pixmap + 8, bounds_left as u16); // bounds.left
        bus.write_word(pixmap + 10, bounds_bottom as u16); // bounds.bottom
        bus.write_word(pixmap + 12, bounds_right as u16); // bounds.right
        bus.write_word(pixmap + 30, 0); // pixelType (chunky)
        bus.write_word(pixmap + 32, pixel_depth); // pixelSize
        bus.write_word(pixmap + 34, 1); // cmpCount
        bus.write_word(pixmap + 36, pixel_depth); // cmpSize
                                                  // Share the main GDevice's color table so DrawPicture remaps
                                                  // against the screen's palette when drawing into a window.
        let gd_handle = self.ensure_main_gdevice(bus);
        let gd_ptr = bus.read_long(gd_handle);
        let gd_pmap_handle = bus.read_long(gd_ptr + 22);
        let gd_pmap = bus.read_long(gd_pmap_handle);
        let gd_ctab_handle = bus.read_long(gd_pmap + 42);
        bus.write_long(pixmap + 42, gd_ctab_handle); // pmTable
        let pixmap_handle = bus.alloc_master_pointer();
        bus.write_long(pixmap_handle, pixmap);
        self.window_original_pixmaps
            .insert(window_ptr, pixmap_handle);

        bus.write_word(window_ptr, 0); // device
        bus.write_long(window_ptr + 2, pixmap_handle); // portPixMap
        bus.write_word(window_ptr + 6, 0xC000); // portVersion (CGrafPort flag)

        // portRect — in local coordinates (origin at window top-left)
        let port_height = wind_bottom.saturating_sub(wind_top);
        let port_width = wind_right.saturating_sub(wind_left);
        bus.write_word(window_ptr + 16, 0u16); // top = 0
        bus.write_word(window_ptr + 18, 0u16); // left = 0
        bus.write_word(window_ptr + 20, port_height as u16); // bottom = height
        bus.write_word(window_ptr + 22, port_width as u16); // right = width

        // The Window Manager clips visRgn to exclude the menu bar.
        // Inside Macintosh Volume V, V-245
        // In local coordinates, the menu bar is at y = mbar_h - wind_top.
        let mbar_h = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
        let vis_top_local = mbar_h.saturating_sub(wind_top).max(0);
        let mut content_rect = (vis_top_local, 0, port_height, port_width);
        // The menu-bar exclusion is a property of visRgn, not of the window's
        // content region, so the Window-Manager regions start from the whole
        // content area. CalcVis re-applies the exclusion in global
        // coordinates every time the window list changes, which keeps it
        // correct after the window moves.
        let mut region_content_rect = (0, 0, port_height, port_width);
        let exact_fullscreen = wind_top <= 0
            && wind_left <= 0
            && wind_bottom >= screen_h as i16
            && wind_right >= screen_w as i16;
        let host_hidden_near_fullscreen = self.menu_bar_hidden
            && wind_top <= mbar_h.saturating_add(2)
            && wind_left <= 2
            && wind_bottom >= screen_h as i16 - 2
            && wind_right >= screen_w as i16 - 2;
        // Only a near-screen-sized window can borrow the full screen-backed
        // PixMap as its content. An oversized window may temporarily cover
        // the screen while retaining a much larger portRect; replacing its
        // contRgn with the PixMap bounds would shrink it before MoveWindow.
        // Inside Macintosh Volume I, I-278, I-287, I-289 (WindowRecord
        // regions and moving windows); Volume V, V-245 (visRgn/menu bar).
        let near_screen_sized = port_height <= (screen_h as i16).saturating_add(2)
            && port_width <= (screen_w as i16).saturating_add(2);
        if matches!(wind_proc_id, 1 | 2 | 3 | 5)
            && near_screen_sized
            && (exact_fullscreen || host_hidden_near_fullscreen)
        {
            // Kiosk-mode expansion genuinely enlarges the content area to the
            // screen-backed PixMap, so it applies to the regions too.
            content_rect = (bounds_top, bounds_left, bounds_bottom, bounds_right);
            region_content_rect = content_rect;
        }
        eprintln!(
            "[WINDOW-INIT] init_cgraf_window: window=${:08X} bounds=({},{},{},{}) MBarHeight={} → visRgn.top={}",
            window_ptr,
            wind_top,
            wind_left,
            wind_bottom,
            wind_right,
            mbar_h,
            content_rect.0,
        );

        // visRgn — in local coordinates
        let vis_rgn = bus.alloc(10);
        bus.write_word(vis_rgn, 10);
        bus.write_word(vis_rgn + 2, content_rect.0 as u16);
        bus.write_word(vis_rgn + 4, 0u16);
        bus.write_word(vis_rgn + 6, content_rect.2 as u16);
        bus.write_word(vis_rgn + 8, content_rect.3 as u16);
        let vis_rgn_handle = bus.alloc_master_pointer();
        bus.write_long(vis_rgn_handle, vis_rgn);
        bus.write_long(window_ptr + 24, vis_rgn_handle);

        // clipRgn — in local coordinates
        let clip_rgn = bus.alloc(10);
        bus.write_word(clip_rgn, 10);
        bus.write_word(clip_rgn + 2, content_rect.0 as u16);
        bus.write_word(clip_rgn + 4, 0u16);
        bus.write_word(clip_rgn + 6, content_rect.2 as u16);
        bus.write_word(clip_rgn + 8, content_rect.3 as u16);
        let clip_rgn_handle = bus.alloc_master_pointer();
        bus.write_long(clip_rgn_handle, clip_rgn);
        bus.write_long(window_ptr + 28, clip_rgn_handle);

        // Pen state defaults
        bus.write_long(window_ptr + 48, 0); // pnLoc
        bus.write_word(window_ptr + 52, 1); // pnSize.v
        bus.write_word(window_ptr + 54, 1); // pnSize.h
        bus.write_word(window_ptr + 56, 8); // pnMode (patCopy)
        self.init_cgraf_port_defaults(window_ptr, bus);
        // The WindowRecord's contRgn is the window's whole content area. The
        // menu-bar exclusion belongs to visRgn alone (CalcVis re-derives it,
        // and re-derives it again whenever the window moves) — baking it into
        // contRgn would follow the window around in local coordinates and
        // permanently blank its top rows. SimCity 2000 opens its budget and
        // palette windows at the top of the screen and then moves them down,
        // which lost the first row of every one of them.
        // Inside Macintosh Volume I, I-273 (content region);
        // Inside Macintosh Volume V, V-245 (visRgn excludes the menu bar).
        self.window_list
            .set_window_proc_id(window_ptr, wind_proc_id);
        self.m68k_framed_windows.insert(window_ptr);
        self.init_window_manager_fields(
            bus,
            window_ptr,
            region_content_rect,
            wind_proc_id,
            visible,
            go_away_flag,
            ref_con,
        );
        if !visible {
            // A hidden window has no pixels visible on the screen. Its
            // GrafPort remains a valid drawing destination, but QuickDraw's
            // visRgn must be empty so controls and other drawing cannot paint
            // through it until ShowWindow makes the window visible.
            // Inside Macintosh Volume I, pp. I-278, I-283.
            Self::write_region_handle_rect(bus, bus.read_long(window_ptr + 24), None);
        }
        let window_def_proc = self.window_def_proc_handle(bus, wind_proc_id);
        bus.write_long(window_ptr + Self::WINDOW_DEF_PROC_OFFSET, window_def_proc);
        // OpenPort/OpenCPort initializes clipRgn to an arbitrarily large
        // rectangle; only visRgn is constrained to the visible content.
        Self::write_region_handle_rect(
            bus,
            bus.read_long(window_ptr + 28),
            Some((-32767, -32767, 32767, 32767)),
        );

        // Allocate a StringHandle for the title and store it in the window record.
        // Inside Macintosh Volume I, I-276: titleHandle is a StringHandle.
        Self::set_title_handle(bus, window_ptr, &encode_mac_roman_lossy(wind_title));

        // OpenPort/OpenCPort make the new port current. The NewWindow family
        // traps restore the caller's port afterwards, as NewWindowCommon does.
        self.set_current_port_state(bus, cpu, window_ptr, Some(gd_handle));

        // If the previous front window had a striped title bar (document or
        // movable modal), redraw its title bar as inactive (no close box, no
        // stripes). On a real Mac, only the front window shows active chrome.
        if self.front_window != 0
            && self.window_visible(bus, self.front_window)
            && (Self::window_is_document_proc(self.window_proc_id) || self.window_proc_id == 5)
            && visible
        {
            self.draw_window_chrome(bus, false);
        }

        self.refresh_window_offscreen_placement(
            window_ptr,
            (wind_top, wind_left, wind_bottom, wind_right),
        );

        self.front_window = window_ptr;
        self.window_title = wind_title.to_string();
        self.window_bounds = (wind_top, wind_left, wind_bottom, wind_right);
        self.window_proc_id = wind_proc_id;
        self.ensure_window_aux_record(bus, window_ptr, gd_ctab_handle);
        self.go_away_flag = go_away_flag;

        let fullscreen = wind_top <= 0
            && wind_left <= 0
            && wind_bottom >= screen_h as i16
            && wind_right >= screen_w as i16;
        if fullscreen && !visible {
            self.hidden_fullscreen_windows.insert(window_ptr);
        } else {
            self.hidden_fullscreen_windows.remove(&window_ptr);
        }
        eprintln!(
            "[WINDOW] CGrafWindow: window=${:08X} pixmap=${:08X} bounds=({},{},{},{}) goAway={}",
            window_ptr, pixmap, wind_top, wind_left, wind_bottom, wind_right, go_away_flag
        );

        let hidden_menu_fullscreen_top = if mbar_h > 0 {
            mbar_h.saturating_add(2)
        } else {
            22
        };
        let suppress_document_chrome = self.menu_bar_hidden
            && Self::window_is_document_proc(wind_proc_id)
            && wind_top <= hidden_menu_fullscreen_top
            && wind_left <= 2
            && wind_bottom >= screen_h as i16 - 2
            && wind_right >= screen_w as i16 - 2;
        if visible {
            self.save_window_under_pixels_for_proc(bus, window_ptr, wind_proc_id);
            if draw_initial_frame
                && !suppress_document_chrome
                && !self.window_uses_custom_def_proc(bus, window_ptr)
            {
                self.draw_window_frame(bus);
            }
            self.queue_window_update_event(window_ptr);
        }
    }

    /// Initialise an old-style WindowRecord whose first field is a GrafPort.
    ///
    /// NewWindow and GetNewWindow call OpenPort and expose an embedded BitMap
    /// at offsets 2..15. NewCWindow/GetNewCWindow instead expose a
    /// PixMapHandle at offset 2. The records have the same total size, but
    /// callers such as HyperCard legitimately inspect the embedded portBits.
    pub(crate) fn init_graf_window<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        window_ptr: u32,
        screen_base: u32,
        wind_top: i16,
        wind_left: i16,
        wind_bottom: i16,
        wind_right: i16,
        wind_title: &str,
        wind_proc_id: i16,
        visible: bool,
        draw_initial_frame: bool,
        go_away_flag: bool,
        ref_con: u32,
    ) {
        self.init_cgraf_window(
            bus,
            cpu,
            window_ptr,
            screen_base,
            wind_top,
            wind_left,
            wind_bottom,
            wind_right,
            wind_title,
            wind_proc_id,
            visible,
            draw_initial_frame,
            go_away_flag,
            ref_con,
        );

        // Preserve the private PixMap used by the host renderer in
        // window_original_pixmaps, while publishing the documented GrafPort
        // layout to guest code. BitMap.rowBytes does not carry PixMap's high
        // flag bit.
        let pixmap_handle = self.window_original_pixmaps[&window_ptr];
        let pixmap = bus.read_long(pixmap_handle);
        bus.write_long(window_ptr + 2, Self::offscreen_pixmap_base_ptr(bus, pixmap));
        bus.write_word(window_ptr + 6, bus.read_word(pixmap + 4) & 0x3FFF);
        for offset in 0..8 {
            bus.write_byte(window_ptr + 8 + offset, bus.read_byte(pixmap + 6 + offset));
        }
    }

    /// Paint the newly exposed content of a visible window with its
    /// background pattern after its final z-order has been established.
    ///
    /// The Window Manager's PaintOne operation draws the frame, erases the
    /// exposed content with the window background pattern, and adds that
    /// content to updateRgn (Inside Macintosh Volume I, pp. I-278, I-296).
    /// NewWindow then reports an update event for the whole content area
    /// (pp. I-282..I-283).  The erase matters even when an application draws
    /// immediately instead of waiting for that event: transparent QuickDraw
    /// text modes preserve the destination outside their glyphs.
    ///
    /// A frontmost full-screen window uses the initial stage color. A
    /// full-screen window behind other windows uses the same clipped erase
    /// as smaller windows so it preserves the content in front of it.
    fn paint_new_window_content<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        window_ptr: u32,
        visible: bool,
    ) {
        if !visible {
            return;
        }
        let Some(&pixmap_handle) = self.window_original_pixmaps.get(&window_ptr) else {
            return;
        };

        if self.window_covers_screen(bus, window_ptr)
            && self.frontmost_visible_window_in_list(bus) == window_ptr
        {
            let (_, row_bytes, width, height, depth) = self.screen_mode;
            let base = Self::offscreen_pixmap_base_ptr(bus, bus.read_long(pixmap_handle));
            Self::fb_fill_rect(
                bus,
                base,
                row_bytes,
                depth,
                width as i16,
                height as i16,
                0,
                0,
                height as i16,
                width as i16,
                self.menu_bar_hidden,
            );
        } else {
            self.erase_window_port_content(bus, cpu, window_ptr, None);
        }
    }

    fn window_covers_screen(&self, bus: &MacMemoryBus, window_ptr: u32) -> bool {
        let (top, left, bottom, right) = self.window_global_port_rect(bus, window_ptr);
        let (_, _, screen_width, screen_height, _) = self.screen_mode;
        top <= 0 && left <= 0 && bottom >= screen_height as i16 && right >= screen_width as i16
    }

    /// ShowWindow and ShowHide reveal a hidden window through PaintOne, which
    /// erases its content (Inside Macintosh Volume I, pp. I-285, I-296).
    /// Window creation only paints windows that start visible. A full-screen
    /// backdrop created hidden, such as MegaPong's WIND 1005, is erased here
    /// when first revealed. Kiosk mode keeps its black stage.
    fn paint_revealed_window_content<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        window_ptr: u32,
    ) {
        if !self.window_original_pixmaps.contains_key(&window_ptr) {
            return;
        }
        let created_hidden_fullscreen = self.hidden_fullscreen_windows.remove(&window_ptr);
        let mut below_menu_bar = None;
        if self.window_covers_screen(bus, window_ptr) {
            if !created_hidden_fullscreen || self.menu_bar_hidden {
                return;
            }
            // GrayRgn, and with it the window's visRgn, starts below the
            // menu bar (Inside Macintosh Volume V, V-245).
            let menu_bar_height = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
            let (global_top, _, _, _) = self.window_global_port_rect(bus, window_ptr);
            let (local_top, _, _, _) = self.window_port_rect(bus, window_ptr);
            below_menu_bar =
                Some(local_top.saturating_add(menu_bar_height.saturating_sub(global_top).max(0)));
        }
        self.erase_window_port_content(bus, cpu, window_ptr, below_menu_bar);
    }

    fn erase_window_port_content<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        window_ptr: u32,
        min_local_top: Option<i16>,
    ) {
        let (top, left, bottom, right) = self.window_port_rect(bus, window_ptr);
        let top = min_local_top.map_or(top, |min_top| top.max(min_top));
        let old_port = *self.current_port;
        let old_gdevice = *self.current_gdevice;
        // PaintOne erases the content region from the Window Manager port,
        // so the application's clipRgn (often still sized for an earlier
        // portRect) must not narrow the erase. boot3 WindowMgr.a, PaintOneGuts.
        let old_clip = bus.read_long(window_ptr + 28);
        let content_clip = Self::alloc_rect_region_handle(bus, Some((top, left, bottom, right)));
        bus.write_long(window_ptr + 28, content_clip);
        self.set_current_port_state(bus, cpu, window_ptr, None);
        self.draw_rect(
            cpu,
            bus,
            &Rect {
                top,
                left,
                bottom,
                right,
            },
            ShapeOp::Erase,
        );
        bus.write_long(window_ptr + 28, old_clip);
        self.set_current_port_state(bus, cpu, old_port, Some(old_gdevice));
        let pointer = bus.read_long(content_clip);
        bus.free(pointer);
        bus.free(content_clip);
    }

    /// Capture visibility from the stacking geometry, independently of any
    /// application-narrowed visRgn (for example, a scrolling viewport).
    /// Inside Macintosh Volume I, I-297: CalcVis.
    fn snapshot_window_visibility(&self, bus: &mut MacMemoryBus, window: u32) -> u32 {
        let region = Self::alloc_rect_region_handle(bus, None);
        let saved_vis = bus.read_long(window + 24);
        bus.write_long(window + 24, region);
        self.calc_window_vis_region(bus, window);
        bus.write_long(window + 24, saved_vis);
        // Only visible screen pixels can survive a move or resize. Keep the
        // snapshot local, including a nonzero SetOrigin (IM:I, I-297).
        let (_, _, width, height, _) = self.get_screen_params();
        let (top, left) = self.port_bounds_top_left(bus, window);
        let screen = Self::alloc_rect_region_handle(
            bus,
            Some((top, left, top.saturating_add(height), left.saturating_add(width))),
        );
        self.write_region_boolean_op(
            bus, region, region, screen, RegionBooleanOp::Intersection,
        );
        let screen_ptr = bus.read_long(screen);
        bus.free(screen_ptr);
        bus.free(screen);
        region
    }

    /// Reordering windows paints newly exposed backgrounds and frames before
    /// reporting update events. Preserve all previously visible content and
    /// the caller's port/clip; release the captured region after use.
    /// Macintosh Toolbox Essentials (1992), pp. 4-90..4-91;
    /// Inside Macintosh Volume I, I-296: PaintOne.
    fn paint_newly_exposed_window<C: CpuOps>(
        &mut self,
        bus: &mut MacMemoryBus,
        cpu: &mut C,
        window: u32,
        old_visible: u32,
        accumulate_update: bool,
        erase_content: bool,
    ) {
        let new_visible = self.snapshot_window_visibility(bus, window);
        self.write_region_boolean_op(
            bus,
            old_visible,
            new_visible,
            old_visible,
            RegionBooleanOp::Difference,
        );
        if let Some(exposed) = Self::region_handle_rect(bus, old_visible) {
            if erase_content {
                let old_port = *self.current_port;
                let old_gdevice = *self.current_gdevice;
                let old_clip = bus.read_long(window + 28);
                let old_vis = bus.read_long(window + 24);
                bus.write_long(window + 28, old_visible);
                bus.write_long(window + 24, new_visible);
                self.set_current_port_state(bus, cpu, window, None);
                self.draw_rect(
                    cpu,
                    bus,
                    &Rect {
                        top: exposed.0,
                        left: exposed.1,
                        bottom: exposed.2,
                        right: exposed.3,
                    },
                    ShapeOp::Erase,
                );
                bus.write_long(window + 28, old_clip);
                bus.write_long(window + 24, old_vis);
                self.set_current_port_state(bus, cpu, old_port, Some(old_gdevice));
            }
            if accumulate_update {
                self.invalidate_window_rect(bus, window, exposed);
            }
        }
        if self.window_visible(bus, window) {
            let hilited = bus.read_byte(window + Self::WINDOW_HILITED_OFFSET) != 0;
            self.draw_single_window_chrome_inline(bus, window, hilited);
        }
        for region in [old_visible, new_visible] {
            let pointer = bus.read_long(region);
            bus.free(pointer);
            bus.free(region);
        }
    }

    pub(crate) fn dispatch_window<C: CpuOps>(
        &mut self,
        is_tool: bool,
        trap_num: u16,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
    ) -> Option<Result<()>> {
        self.read_tick_count(bus);
        Some(match (is_tool, trap_num) {
            // LayerDispatch ($A829), selector 2: IsLayer.
            //
            // LayerDispatch is a private Window/Layer Manager interface rather
            // than a documented Toolbox API. Myst's 68K call sites establish
            // the Pascal ABI used here: D0 selects IsLayer, the caller pushes a
            // four-byte WindowPtr after reserving a Boolean result word, and
            // the dispatcher consumes the pointer while leaving the result.
            // System 7.5.3 returns FALSE for ordinary WindowPtrs; this also
            // matches the clean-room compatibility behavior reported by MACE.
            // The root layer reported by selector 3 answers TRUE.
            (true, 0x029) if cpu.read_reg(Register::D0) as u16 == 2 => {
                let sp = cpu.read_reg(Register::A7);
                let window_or_layer = bus.read_long(sp);
                let is_layer = window_or_layer != 0 && window_or_layer == self.root_layer;
                bus.write_word(sp + 4, if is_layer { 0x0100 } else { 0 });
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // LayerDispatch ($A829), selector 3: current layer.
            //
            // HyperCard 2.4's 68K call site reserves a four-byte result,
            // pushes nothing else, and keeps the result to pass to selector 6.
            // Systemless keeps every window in one list, so it reports a
            // single root layer: a zeroed window-record-sized block that stays
            // the same for the whole session. NIL if it cannot be allocated.
            (true, 0x029) if cpu.read_reg(Register::D0) as u16 == 3 => {
                let sp = cpu.read_reg(Register::A7);
                let layer = self.ensure_root_layer(bus);
                bus.write_long(sp, layer);
                Ok(())
            }

            // LayerDispatch ($A829), selector 6: first window of a layer.
            //
            // The caller reserves a four-byte result and pushes a layer
            // pointer, which the dispatcher consumes. HyperCard 2.4 reads the
            // WindowList global ($09D6) instead when LayerDispatch is not
            // implemented; with a single layer both give the frontmost window.
            (true, 0x029) if cpu.read_reg(Register::D0) as u16 == 6 => {
                let sp = cpu.read_reg(Register::A7);
                let _layer = bus.read_long(sp);
                let first_window = bus.read_long(Self::LOWMEM_WINDOW_LIST);
                bus.write_long(sp + 4, first_window);
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // InitWindows ($A912)
            // PROCEDURE InitWindows;
            // Inside Macintosh Volume I (1985), p. I-281:
            // initializes the Window Manager and creates the Window Manager
            // port, retrievable via GetWMgrPort; the assembly-language note
            // on p. I-282 says it initializes GrayRgn to the desktop region.
            //
            // Systemless keeps most InitWindows side effects as no-ops, but it
            // now ensures stable WMgrPort ($09DE) and GrayRgn ($09EE)
            // low-memory globals exist for callers using GetWMgrPort or the
            // GetGrayRgn macro.
            (true, 0x112) => {
                self.initialize_application_palette(bus);
                let _ = self.ensure_window_manager_port(bus);
                let (top, left, bottom, right) = self.desktop_gray_region_rect(bus);
                self.fill_theme_desktop_rect(bus, top, left, bottom, right);
                Ok(())
            }

            // NewWindow ($A913)
            // FUNCTION NewWindow(wStorage: Ptr; boundsRect: Rect; title: Str255;
            //   visible: BOOLEAN; procID: INTEGER; behind: WindowPtr;
            //   goAwayFlag: BOOLEAN; refCon: LONGINT): WindowPtr;
            // Inside Macintosh Volume I, I-299
            // NewWindow ($A913): Allocates full port structure with visRgn/clipRgn, reads procID/title/bounds, sets as front window
            (true, 0x113) => {
                let sp = cpu.read_reg(Register::A7);
                if self.finish_frame_redraws(cpu, bus, sp, bus.read_long(sp + 26)) {
                    cpu.write_reg(Register::A7, sp + 26);
                    return Some(Ok(()));
                }
                // Stack layout (26 bytes params + 4 bytes result):
                //   SP+0:  refCon (4)
                //   SP+4:  goAwayFlag (2)
                //   SP+6:  behind (4)
                //   SP+10: procID (2)
                //   SP+12: visible (2)
                //   SP+14: title (4)
                //   SP+18: boundsRect (4)
                //   SP+22: wStorage (4)
                //   SP+26: result (4)
                let bounds_rect_ptr = bus.read_long(sp + 18);
                let bounds_top = bus.read_word(bounds_rect_ptr) as i16;
                let bounds_left = bus.read_word(bounds_rect_ptr + 2) as i16;
                let bounds_bottom = bus.read_word(bounds_rect_ptr + 4) as i16;
                let bounds_right = bus.read_word(bounds_rect_ptr + 6) as i16;
                let title_ptr = bus.read_long(sp + 14);
                // Read Pascal BOOLEAN as the HIGH byte of its 2-byte stack
                // slot — MPW C pushes Boolean (1-byte type) into a word-
                // aligned slot with the value at the even offset and an
                // uninitialised garbage byte at the odd offset. Inside
                // Macintosh Volume V, V-238 (Pascal calling convention).
                let visible = bus.read_byte(sp + 12) != 0;
                let proc_id = bus.read_word(sp + 10) as i16;
                let go_away = bus.read_byte(sp + 4) != 0;
                let ref_con = bus.read_long(sp);
                let storage_ptr = bus.read_long(sp + 22);

                // Read title Pascal string
                let title = if title_ptr != 0 {
                    decode_mac_roman(&bus.read_pstring(title_ptr))
                } else {
                    String::new()
                };

                // Honor the caller's wStorage parameter per IM:I I-299:
                // "If wStorage is NIL, NewWindow allocates the necessary
                // storage itself; otherwise it uses the storage pointed
                // to by wStorage."
                let window_ptr = if storage_ptr != 0 {
                    storage_ptr
                } else {
                    bus.alloc(256)
                };
                let (screen_base, _, scr_w, scr_h, _) = self.screen_mode;

                let behind = bus.read_long(sp + 6);

                eprintln!(
                    "[WINDOW] NewWindow: window=${:08X} procID={} visible={} behind=${:08X} title=\"{}\" bounds=({},{},{},{}) screen={}x{}",
                    window_ptr,
                    proc_id,
                    visible,
                    behind,
                    title,
                    bounds_top,
                    bounds_left,
                    bounds_bottom,
                    bounds_right,
                    scr_w,
                    scr_h,
                );

                let old_front = self.front_window;
                let old_current_port = *self.current_port;
                let old_current_gdevice = *self.current_gdevice;
                self.init_graf_window(
                    bus,
                    cpu,
                    window_ptr,
                    screen_base,
                    bounds_top,
                    bounds_left,
                    bounds_bottom,
                    bounds_right,
                    &title,
                    proc_id,
                    visible,
                    true,
                    go_away,
                    ref_con,
                );

                // Honor the Pascal `behind` parameter at SP+6 per IM:I
                // I-299 (factored into apply_behind_parameter).
                self.apply_behind_parameter(bus, window_ptr, behind);
                self.activate_frontmost_created_window_if_needed(
                    bus, window_ptr, visible, behind, old_front,
                );
                self.paint_new_window_content(bus, cpu, window_ptr, visible);
                // NewWindowCommon brackets creation with GetPort/SetPort, so
                // the caller's port survives for every visibility and plane.
                self.set_current_port_state(bus, cpu, old_current_port, Some(old_current_gdevice));

                let param_size = 26u32;
                bus.write_long(sp + param_size, window_ptr);
                cpu.write_reg(Register::A7, sp + param_size);
                self.arm_window_defs_on_create(
                    cpu, bus, window_ptr, proc_id, visible, behind, old_front, sp,
                );
                Ok(())
            }

            // GetNewWindow ($A9BD)
            //
            // Honors wStorage at SP+4 per IM:I I-300. Stack layout:
            // SP+0 behind(4), SP+4 wStorage(4), SP+8 windowID(2),
            // SP+10 result(4). NIL wStorage → allocate; non-NIL → use
            // the caller's WindowRecord.
            // GetNewWindow ($A9BD): Reads WIND resource, creates window with procID-based chrome, queues updateEvt
            (true, 0x1BD) => {
                let sp = cpu.read_reg(Register::A7);
                if self.finish_frame_redraws(cpu, bus, sp, bus.read_long(sp + 10)) {
                    cpu.write_reg(Register::A7, sp + 10);
                    return Some(Ok(()));
                }
                let window_id = bus.read_word(sp + 8) as i16;
                let Some((_, wind_ptr)) = self.find_or_load_resource_any(bus, *b"WIND", window_id)
                else {
                    // MTE 1992 p. 4-78: return NIL when the WIND template
                    // (or its defproc) cannot be read.
                    eprintln!(
                        "[WINDOW] GetNewWindow: WIND {} not found, returning NIL",
                        window_id
                    );
                    bus.write_long(sp + 10, 0);
                    cpu.write_reg(Register::A7, sp + 10);
                    return Some(Ok(()));
                };
                let wind_len = bus.get_alloc_size(wind_ptr).unwrap_or(0);
                let Some(template) = Self::parse_wind_template(bus, wind_ptr, wind_len) else {
                    eprintln!(
                        "[WINDOW] GetNewWindow: WIND {} is malformed, returning NIL",
                        window_id
                    );
                    bus.write_long(sp + 10, 0);
                    cpu.write_reg(Register::A7, sp + 10);
                    return Some(Ok(()));
                };
                let (top, left, bottom, right) = self.positioned_window_bounds(
                    bus,
                    template.bounds,
                    template.position,
                    template.proc_id,
                );
                eprintln!(
                    "[WINDOW] GetNewWindow: WIND {} bounds=({},{},{},{}) procID={} position=${:04X} title=\"{}\"",
                    window_id, top, left, bottom, right, template.proc_id, template.position, template.title
                );

                let storage_ptr = bus.read_long(sp + 4);
                let window_ptr = if storage_ptr != 0 {
                    storage_ptr
                } else {
                    bus.alloc(256)
                };
                let screen_base: u32 = bus.read_long(0x0824);
                bus.write_word(window_ptr, 0);

                let old_front = self.front_window;
                let old_current_port = *self.current_port;
                let old_current_gdevice = *self.current_gdevice;
                self.init_graf_window(
                    bus,
                    cpu,
                    window_ptr,
                    screen_base,
                    top,
                    left,
                    bottom,
                    right,
                    &template.title,
                    template.proc_id,
                    template.visible,
                    true,
                    template.go_away,
                    template.ref_con,
                );
                self.port_draw_states
                    .insert(window_ptr, PortDrawState::default());
                self.port_pen_patterns_written.remove(&window_ptr);

                eprintln!(
                    "[WINDOW] GetNewWindow: window=${:08X} screen_base=${:08X}",
                    window_ptr, screen_base
                );

                let palette = self.copy_palette_resource(bus, window_id);
                if palette != 0 {
                    self.set_window_palette_association(window_ptr, palette, -0x2000);
                }

                // GetNewWindow stack is SP+0: behind(4), SP+4: wStorage(4),
                // SP+8: windowID(2). Honor `behind` post-init.
                let behind = bus.read_long(sp);
                self.apply_behind_parameter(bus, window_ptr, behind);
                self.activate_frontmost_created_window_if_needed(
                    bus,
                    window_ptr,
                    template.visible,
                    behind,
                    old_front,
                );
                self.paint_new_window_content(bus, cpu, window_ptr, template.visible);
                // GetNewWindow/GetNewCWindow go through NewWindowCommon too.
                self.set_current_port_state(bus, cpu, old_current_port, Some(old_current_gdevice));

                bus.write_long(sp + 10, window_ptr);
                cpu.write_reg(Register::A7, sp + 10);
                self.arm_window_defs_on_create(
                    cpu,
                    bus,
                    window_ptr,
                    template.proc_id,
                    template.visible,
                    behind,
                    old_front,
                    sp,
                );
                Ok(())
            }

            // NewCWindow ($AA45)
            // FUNCTION NewCWindow(wStorage: Ptr; boundsRect: Rect; title: Str255;
            //   visible: BOOLEAN; procID: INTEGER; behind: WindowPtr;
            //   goAwayFlag: BOOLEAN; refCon: LONGINT): CWindowPtr;
            // Inside Macintosh Volume V, V-216
            // NewCWindow ($AA45): Creates CGrafPort with PixMap from explicit bounds/procID/title params (Inside Mac V, V-216)
            (true, 0x245) => {
                let sp = cpu.read_reg(Register::A7);
                if self.finish_frame_redraws(cpu, bus, sp, bus.read_long(sp + 26)) {
                    cpu.write_reg(Register::A7, sp + 26);
                    return Some(Ok(()));
                }
                // 68K Pascal stack (BOOLEAN = 2 bytes on A7):
                //   SP+0: refCon(4) SP+4: goAwayFlag(2) SP+6: behind(4)
                //   SP+10: procID(2) SP+12: visible(2)  SP+14: title(4)
                //   SP+18: boundsRect(4) SP+22: wStorage(4) SP+26: result(4)
                let bounds_rect_ptr = bus.read_long(sp + 18);
                let wind_top = bus.read_word(bounds_rect_ptr) as i16;
                let wind_left = bus.read_word(bounds_rect_ptr + 2) as i16;
                let wind_bottom = bus.read_word(bounds_rect_ptr + 4) as i16;
                let wind_right = bus.read_word(bounds_rect_ptr + 6) as i16;
                let title_ptr = bus.read_long(sp + 14);
                let wind_proc_id = bus.read_word(sp + 10) as i16;
                // Read Pascal BOOLEAN as the HIGH byte of its 2-byte
                // stack slot (MPW C convention).
                let visible = bus.read_byte(sp + 12) != 0;
                let go_away_flag = bus.read_byte(sp + 4) != 0;
                let ref_con = bus.read_long(sp);
                let storage_ptr = bus.read_long(sp + 22);

                let wind_title = if title_ptr != 0 {
                    decode_mac_roman(&bus.read_pstring(title_ptr))
                } else {
                    String::new()
                };

                eprintln!(
                    "[WINDOW] NewCWindow: bounds=({},{},{},{}) procID={} visible={} title=\"{}\"",
                    wind_top, wind_left, wind_bottom, wind_right, wind_proc_id, visible, wind_title
                );

                // Honor wStorage same as NewWindow above.
                let window_ptr = if storage_ptr != 0 {
                    storage_ptr
                } else {
                    bus.alloc(256)
                };
                let screen_base: u32 = bus.read_long(0x0824);
                let old_front = self.front_window;
                let old_current_port = *self.current_port;
                let old_current_gdevice = *self.current_gdevice;
                self.init_cgraf_window(
                    bus,
                    cpu,
                    window_ptr,
                    screen_base,
                    wind_top,
                    wind_left,
                    wind_bottom,
                    wind_right,
                    &wind_title,
                    wind_proc_id,
                    visible,
                    true,
                    go_away_flag,
                    ref_con,
                );

                // Honor `behind` at SP+6 (same Pascal layout as NewWindow
                // since NewCWindow has identical signature).
                let behind = bus.read_long(sp + 6);
                self.apply_behind_parameter(bus, window_ptr, behind);
                self.activate_frontmost_created_window_if_needed(
                    bus, window_ptr, visible, behind, old_front,
                );
                self.paint_new_window_content(bus, cpu, window_ptr, visible);
                // NewWindowCommon brackets creation with GetPort/SetPort, so
                // the caller's port survives for every visibility and plane.
                self.set_current_port_state(bus, cpu, old_current_port, Some(old_current_gdevice));

                let param_size = 26;
                bus.write_long(sp + param_size, window_ptr);
                cpu.write_reg(Register::A7, sp + param_size);
                self.arm_window_defs_on_create(
                    cpu,
                    bus,
                    window_ptr,
                    wind_proc_id,
                    visible,
                    behind,
                    old_front,
                    sp,
                );
                Ok(())
            }

            // GetNewCWindow ($AA46)
            // FUNCTION GetNewCWindow(windowID: INTEGER; wStorage: Ptr;
            //   behind: CWindowPtr): CWindowPtr;
            // Inside Macintosh Volume V, V-207
            // GetNewCWindow ($AA46): Creates CGrafPort from WIND resource template (Inside Mac V, V-207)
            (true, 0x246) => {
                let sp = cpu.read_reg(Register::A7);
                if self.finish_frame_redraws(cpu, bus, sp, bus.read_long(sp + 10)) {
                    cpu.write_reg(Register::A7, sp + 10);
                    return Some(Ok(()));
                }

                let window_id = bus.read_word(sp + 8) as i16;
                let Some((_, wind_ptr)) = self.find_or_load_resource_any(bus, *b"WIND", window_id)
                else {
                    // MTE 1992 p. 4-77: return NIL when the WIND template
                    // (or its defproc) cannot be read.
                    eprintln!(
                        "[WINDOW] GetNewCWindow: WIND {} not found, returning NIL",
                        window_id
                    );
                    bus.write_long(sp + 10, 0);
                    cpu.write_reg(Register::A7, sp + 10);
                    return Some(Ok(()));
                };
                let wind_len = bus.get_alloc_size(wind_ptr).unwrap_or(0);
                let Some(template) = Self::parse_wind_template(bus, wind_ptr, wind_len) else {
                    eprintln!(
                        "[WINDOW] GetNewCWindow: WIND {} is malformed, returning NIL",
                        window_id
                    );
                    bus.write_long(sp + 10, 0);
                    cpu.write_reg(Register::A7, sp + 10);
                    return Some(Ok(()));
                };
                let (top, left, bottom, right) = self.positioned_window_bounds(
                    bus,
                    template.bounds,
                    template.position,
                    template.proc_id,
                );
                eprintln!(
                    "[WINDOW] GetNewCWindow: WIND {} bounds=({},{},{},{}) procID={} position=${:04X} title=\"{}\"",
                    window_id, top, left, bottom, right, template.proc_id, template.position, template.title
                );

                // Honor wStorage at SP+4 (same layout as GetNewWindow).
                let storage_ptr = bus.read_long(sp + 4);
                let window_ptr = if storage_ptr != 0 {
                    storage_ptr
                } else {
                    bus.alloc(256)
                };
                let screen_base: u32 = bus.read_long(0x0824);
                let old_front = self.front_window;
                let old_current_port = *self.current_port;
                let old_current_gdevice = *self.current_gdevice;
                self.init_cgraf_window(
                    bus,
                    cpu,
                    window_ptr,
                    screen_base,
                    top,
                    left,
                    bottom,
                    right,
                    &template.title,
                    template.proc_id,
                    template.visible,
                    true,
                    template.go_away,
                    template.ref_con,
                );
                let wctab = self.copy_window_color_table_resource(bus, window_id);
                if wctab != 0 {
                    self.ensure_window_aux_record(bus, window_ptr, wctab);
                    self.apply_window_color_table(bus, window_ptr, wctab);
                }
                let palette = self.copy_palette_resource(bus, window_id);
                if palette != 0 {
                    self.set_window_palette_association(window_ptr, palette, -0x2000);
                }

                // Same `behind` stack slot as GetNewWindow.
                let behind = bus.read_long(sp);
                self.apply_behind_parameter(bus, window_ptr, behind);
                self.activate_frontmost_created_window_if_needed(
                    bus,
                    window_ptr,
                    template.visible,
                    behind,
                    old_front,
                );
                self.paint_new_window_content(bus, cpu, window_ptr, template.visible);
                // GetNewWindow/GetNewCWindow go through NewWindowCommon too.
                self.set_current_port_state(bus, cpu, old_current_port, Some(old_current_gdevice));

                bus.write_long(sp + 10, window_ptr);
                cpu.write_reg(Register::A7, sp + 10);
                self.arm_window_defs_on_create(
                    cpu,
                    bus,
                    window_ptr,
                    template.proc_id,
                    template.visible,
                    behind,
                    old_front,
                    sp,
                );
                Ok(())
            }

            // CloseWindow and DisposeWindow hide the window and dispose its
            // controls before invoking its definition with the record still live.
            (true, 0x12D | 0x114) => {
                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp);
                if self.finish_frame_redraws(cpu, bus, sp, the_window) {
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                let was_front = self.front_window == the_window;
                if the_window != 0 && self.window_visible(bus, the_window) {
                    let exposed_rect = self.window_structure_rect(bus, the_window);
                    let windows_behind = self.visible_windows_behind(bus, the_window);
                    self.erase_window_for_removal(bus, the_window);
                    self.invalidate_exposed_windows(bus, &windows_behind, exposed_rect);
                }
                self.dispose_window_controls(bus, the_window);
                if self.arm_window_def_dispose(cpu, bus, the_window, sp) {
                    return Some(Ok(()));
                }
                self.untrack_window(bus, cpu, the_window);
                self.apply_closewindow_front_promotion_side_effects(bus, the_window, was_front);
                cpu.write_reg(Register::A7, sp + 4);
                if was_front && self.window_visible(bus, self.front_window) {
                    self.arm_window_frame_redraws(
                        cpu,
                        bus,
                        &[(self.front_window, WindowDefinitionEvent::Redraw)],
                        the_window,
                        sp,
                    );
                }
                Ok(())
            }

            // SelectWindow ($A91F)
            // Brings the specified window to the front and highlights it.
            // PROCEDURE SelectWindow (theWindow: WindowPtr);
            // Inside Macintosh Volume I, I-286
            //
            // Per IM:I I-286 SelectWindow must unhilite the old front,
            // bring theWindow to the front, hilite it, and queue
            // deactivate+activate events. Shared with MoveWindow(front=TRUE).
            // SelectWindow ($A91F): Brings window to front; queues deactivate event for old front and activate event for new front per IM:I I-284
            (true, 0x11F) => {
                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp);
                if self.finish_frame_redraws(cpu, bus, sp, the_window) {
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                // Inside Macintosh Volume I, I-286: if the specified window is
                // already the active frontmost window (and at the head of
                // WindowList), SelectWindow has no effect.
                if the_window != 0
                    && the_window == self.front_window
                    && self.window_list.first() == Some(the_window)
                {
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                let previous_front = Some(self.front_window).filter(|&front| front != 0);
                // Dialog activation redraws its own contents. Ordinary windows
                // need PaintOne for newly exposed areas, just like BringToFront
                // (Inside Macintosh I-284, I-286, I-296).
                let old_visible = (the_window != 0 && !self.dialog_items.contains_key(&the_window))
                    .then(|| self.snapshot_window_visibility(bus, the_window));
                cpu.write_reg(Register::A7, sp + 4);
                self.activate_as_front_window(bus, the_window);
                if let Some(old_visible) = old_visible {
                    self.paint_newly_exposed_window(bus, cpu, the_window, old_visible, true, true);
                }
                if the_window != 0 {
                    self.arm_frames_redrawn_bringing_forward(
                        cpu,
                        bus,
                        window_definition::BringForward::Select,
                        the_window,
                        previous_front,
                        sp,
                    );
                }
                Ok(())
            }

            // ShowWindow ($A915)
            // Makes the specified window visible.
            // PROCEDURE ShowWindow (theWindow: WindowPtr);
            // Inside Macintosh Volume I, I-286
            // ShowWindow ($A915): Sets visible flag, updates visRgn/clipRgn, queues updateEvt, and redraws chrome per IM:I I-284/I-286
            (true, 0x115) => {
                let sp = cpu.read_reg(Register::A7);
                let requested_window = bus.read_long(sp);
                if self.finish_frame_redraws(cpu, bus, sp, requested_window) {
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                let mut resolved_user_item_proc = false;
                // userItem item fields are ProcPtrs, not WindowPtrs
                // (IM:I I-405/I-421). In the documented hidden-dialog
                // setup flow, SetDItem installs those procs before
                // ShowWindow reveals the dialog. If the current front
                // dialog owns the supplied ProcPtr, reveal that dialog
                // and queue its userItem draw procs instead of writing
                // through procedure memory as though it were a WindowRecord.
                let the_window = if let Some(dialog_ptr) =
                    self.front_dialog_for_user_item_proc(requested_window)
                {
                    resolved_user_item_proc = true;
                    if std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some() {
                        eprintln!(
                                "[INVAL] ShowWindow resolved userItem proc ${:08X} to front dialog ${:08X}",
                                requested_window, dialog_ptr
                            );
                    }
                    dialog_ptr
                } else {
                    requested_window
                };
                if std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some() {
                    eprintln!(
                        "[INVAL] ShowWindow pc=${:08X} requested=${:08X} window=${:08X} front=${:08X} tick={}",
                        cpu.read_reg(Register::PC).wrapping_sub(2),
                        requested_window,
                        the_window,
                        self.front_window,
                        self.current_tick()
                    );
                }
                // A userItem ProcPtr is not a WindowPtr.
                if self.front_dialog_has_user_item_proc(the_window) {
                    if std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some() {
                        eprintln!(
                            "[INVAL] ShowWindow skipped userItem proc ${:08X} on front dialog ${:08X}",
                            the_window,
                            self.front_window
                        );
                    }
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                // ShowHide leaves a window already in the requested state
                // untouched: no region recalculation, frame redraw or update
                // (boot3 WindowMgr.a ShowWindow/ShowHide; IM:I I-285). An
                // application may call ShowWindow on its visible main window
                // while a dialog sits in front of it; rebuilding that
                // window's visRgn from its content would let its drawing
                // paint over the dialog.
                if the_window != 0
                    && !resolved_user_item_proc
                    && self.window_visible(bus, the_window)
                {
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                let mut arm_custom_wdef_draw = false;
                let mut deactivated_front = 0u32;
                if the_window != 0 {
                    let was_visible = self.window_visible(bus, the_window);
                    let was_front = self.frontmost_tracked_window(bus) == the_window;
                    // GetNewDialog can cache a hidden dialog as front. Resolve
                    // its visible predecessor before changing the visible byte.
                    let old_front = if was_front && self.front_window == the_window {
                        self.frontmost_visible_window_in_list(bus)
                    } else {
                        self.front_window
                    };
                    // A hidden window may have had its portRect edited directly.
                    // The Window Manager derives its content region from the
                    // current port rectangle when revealing it (IM:I I-284, I-289).
                    self.resync_window_geometry_from_port_rect(bus, the_window);
                    if !was_visible {
                        self.centre_over_main_window_before_show(bus, cpu, the_window);
                    }
                    bus.write_byte(
                        the_window + Self::WINDOW_VISIBLE_OFFSET,
                        Self::WINDOW_VISIBLE_TRUE,
                    );
                    self.set_window_vis_from_content(bus, the_window, true);
                    if !was_visible {
                        self.save_window_under_pixels(bus, the_window);
                        self.paint_revealed_window_content(bus, cpu, the_window);
                    }
                    if !was_visible {
                        if was_front {
                            // Inside Macintosh Volume I, I-285: ShowWindow
                            // of an invisible frontmost window highlights it
                            // and generates an activate event.
                            if old_front != 0 && old_front != the_window {
                                deactivated_front = old_front;
                            }
                            self.activate_shown_front_window(bus, the_window, old_front);
                        }
                        if let Some(content_rect) = self.window_content_global_rect(bus, the_window)
                        {
                            Self::write_region_handle_rect(
                                bus,
                                bus.read_long(the_window + Self::WINDOW_UPDATE_RGN_OFFSET),
                                Some(content_rect),
                            );
                            self.queue_window_update_event(the_window);
                        }
                    }
                    // Redraw the now-visible window's chrome inline so
                    // captures that don't run a composite_frame pass still
                    // show the title bar. Uses the window's HILITED byte
                    // for active/inactive state.
                    if self.dialog_items.contains_key(&the_window) && !was_visible {
                        self.redraw_dialog_window_contents(bus, the_window);
                        if resolved_user_item_proc {
                            self.queue_modeless_dialog_draw_procs(bus, the_window);
                        }
                        if !self.modeless_dialog_cdef_draw_queue.contains(&the_window) {
                            self.modeless_dialog_cdef_draw_queue.push_back(the_window);
                        }
                    } else {
                        let hilited = bus.read_byte(the_window + Self::WINDOW_HILITED_OFFSET) != 0;
                        if self.window_uses_custom_def_proc(bus, the_window) {
                            arm_custom_wdef_draw = !was_visible;
                        } else {
                            self.draw_single_window_chrome_inline(bus, the_window, hilited);
                        }
                    }
                    self.capture_gui_frame(bus, &format!("show_window_{:08X}", the_window));
                }
                cpu.write_reg(Register::A7, sp + 4);
                let deactivated_custom_front = deactivated_front != 0
                    && self.window_visible(bus, deactivated_front)
                    && self.window_uses_custom_def_proc(bus, deactivated_front);
                if deactivated_custom_front {
                    let mut frames = vec![(deactivated_front, WindowDefinitionEvent::Redraw)];
                    if arm_custom_wdef_draw {
                        frames.push((the_window, WindowDefinitionEvent::Reveal));
                    }
                    self.arm_window_frame_redraws(cpu, bus, &frames, requested_window, sp);
                } else if arm_custom_wdef_draw {
                    self.arm_window_def_draw(cpu, bus, the_window);
                }
                Ok(())
            }
            // HideWindow ($A916)
            // Makes the specified window invisible.
            // PROCEDURE HideWindow (theWindow: WindowPtr);
            // Inside Macintosh Volume I, I-286
            //
            // If the hidden window was the front window, the first
            // visible window behind it becomes the new front per IM:I
            // I-286 ("If the window is the front window, the window
            // behind it becomes the front window and receives an
            // activate event"). ShowWindow does NOT touch stacking
            // order (correct per IM).
            // HideWindow ($A916): Clears visible flag, erases chrome, promotes next visible window to front, updates hilited bytes; missing activate event for promoted window (IM:I I-285)
            (true, 0x116) => {
                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp);
                if self.finish_frame_redraws(cpu, bus, sp, the_window) {
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                let mut promoted_front = 0u32;
                if std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some() {
                    eprintln!(
                        "[INVAL] HideWindow pc=${:08X} window=${:08X} front=${:08X} tick={}",
                        cpu.read_reg(Register::PC).wrapping_sub(2),
                        the_window,
                        self.front_window,
                        self.current_tick()
                    );
                }
                // A userItem ProcPtr is not a WindowPtr. Treat ProcPtrs
                // installed on the current front dialog as invalid window
                // arguments here rather than writing through code memory.
                if self.front_dialog_has_user_item_proc(the_window) {
                    if std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some() {
                        eprintln!(
                            "[INVAL] HideWindow skipped userItem proc ${:08X} on front dialog ${:08X}",
                            the_window,
                            self.front_window
                        );
                    }
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                if the_window != 0 {
                    if self.dialog_items.contains_key(&the_window) {
                        self.dialog_visible_snapshots.remove(&the_window);
                        if self
                            .retained_modal_dialog_click
                            .as_ref()
                            .is_some_and(|click| click.dialog_ptr == the_window)
                        {
                            self.retained_modal_dialog_click = None;
                        }
                    }
                    let was_visible = self.window_visible(bus, the_window);
                    if !was_visible {
                        bus.write_byte(the_window + Self::WINDOW_VISIBLE_OFFSET, 0x00);
                        self.set_window_vis_from_content(bus, the_window, false);
                        self.clear_queued_update_events(the_window);
                        if *self.current_port == the_window {
                            self
                                .current_port
                                .with_mut(|current_port| *current_port = self.front_window);
                        }
                        cpu.write_reg(Register::A7, sp + 4);
                        return Some(Ok(()));
                    }
                    let exposed_rect = self.window_structure_rect(bus, the_window);
                    let windows_behind = self.visible_windows_behind(bus, the_window);
                    let foreground = self.save_pixels_above_window(bus, the_window);
                    // Erase the window's chrome area BEFORE clearing
                    // visible so the screen doesn't retain stale chrome.
                    let (wind_top, wind_left, wind_bottom, wind_right) = {
                        let port_version = bus.read_word(the_window + 6);
                        let (pmap_top, pmap_left) = if (port_version & 0xC000) == 0xC000 {
                            let pm_handle = bus.read_long(the_window + 2);
                            let pm_ptr = bus.read_long(pm_handle);
                            (
                                bus.read_word(pm_ptr + 6) as i16,
                                bus.read_word(pm_ptr + 8) as i16,
                            )
                        } else {
                            (
                                bus.read_word(the_window + 8) as i16,
                                bus.read_word(the_window + 10) as i16,
                            )
                        };
                        // wrapping ops match 68k Mac OS i16 wrap-
                        // around (avoids debug-build panic on
                        // ports with bounds.topLeft = i16::MIN or
                        // span exceeding i16 range).
                        let wt = pmap_top.wrapping_neg();
                        let wl = pmap_left.wrapping_neg();
                        let pb = bus.read_word(the_window + 20) as i16;
                        let pr = bus.read_word(the_window + 22) as i16;
                        (wt, wl, wt.wrapping_add(pb), wl.wrapping_add(pr))
                    };
                    bus.write_byte(the_window + Self::WINDOW_VISIBLE_OFFSET, 0x00);
                    self.set_window_vis_from_content(bus, the_window, false);
                    self.clear_queued_update_events(the_window);
                    if !self.restore_window_under_pixels(bus, the_window) {
                        // Restore the exposed structure area from the desktop
                        // background. A full Window Manager would also repaint
                        // uncovered windows behind; this keeps desktop exposure
                        // mode-correct when no save-under snapshot exists.
                        let (_, _, screen_width, screen_height, _) = self.get_screen_params();
                        self.erase_exposed_desktop_rect(
                            bus,
                            wind_top.saturating_sub(19).max(0),
                            wind_left.saturating_sub(1).max(0),
                            wind_bottom.saturating_add(2).min(screen_height),
                            wind_right.saturating_add(2).min(screen_width),
                        );
                    }
                    // HideWindow exposes only pixels not covered by visible
                    // windows in front (IM:I I-286, I-296). Restore those
                    // foreground spans before any legitimate activation draw.
                    Self::restore_pixels_above_window(bus, foreground);
                    if self.front_window == the_window {
                        // Find first visible window in the list (other
                        // than the one we just hid). window_list is
                        // ordered front-to-back so the first visible
                        // entry after the hidden one becomes the new
                        // front.
                        let list = self.window_list.to_vec();
                        let new_front = list
                            .into_iter()
                            .find(|&w| w != the_window && self.window_visible(bus, w))
                            .unwrap_or(0);
                        // Per IM:I I-285/I-286, hiding the front window
                        // promotes the next visible window and generates
                        // the same activate/deactivate side effects as
                        // bringing that window frontmost directly.
                        bus.write_byte(the_window + Self::WINDOW_HILITED_OFFSET, 0x00);
                        if new_front != 0 {
                            promoted_front = new_front;
                            self.activate_as_front_window(bus, new_front);
                        } else {
                            self.front_window = 0;
                        }
                        if *self.current_port == the_window {
                            self
                                .current_port
                                .with_mut(|current_port| *current_port = new_front);
                        }
                    }
                    self.invalidate_exposed_windows(bus, &windows_behind, exposed_rect);
                    self.capture_gui_frame(bus, &format!("hide_window_{:08X}", the_window));
                }
                cpu.write_reg(Register::A7, sp + 4);
                if promoted_front != 0 {
                    self.arm_window_frame_redraws(
                        cpu,
                        bus,
                        &[(promoted_front, WindowDefinitionEvent::Redraw)],
                        the_window,
                        sp,
                    );
                }
                Ok(())
            }

            // SetWTitle ($A91A)
            // Sets the window's title to the given string.
            // PROCEDURE SetWTitle(theWindow: WindowPtr; title: Str255);
            // Inside Macintosh Volume I, I-284
            //
            // SetWTitle ($A91A): Allocates StringHandle and writes Pascal string to window+134 per IM:I I-284
            (true, 0x11A) => {
                let sp = cpu.read_reg(Register::A7);
                let title_ptr = bus.read_long(sp);
                let the_window = bus.read_long(sp + 4);
                if the_window != 0 && title_ptr != 0 {
                    let bytes = bus.read_pstring(title_ptr);
                    Self::set_title_handle(bus, the_window, &bytes);
                    if the_window == self.front_window {
                        self.window_title = decode_mac_roman(&bytes);
                    }
                    if self.window_visible(bus, the_window) {
                        let hilited = bus.read_byte(the_window + Self::WINDOW_HILITED_OFFSET) != 0;
                        self.draw_single_window_chrome_inline(bus, the_window, hilited);
                    }
                }
                cpu.write_reg(Register::A7, sp + 8);
                Ok(())
            }

            // GetWTitle ($A919)
            // Returns the window's title as the value of the title parameter.
            // PROCEDURE GetWTitle(theWindow: WindowPtr; VAR title: Str255);
            // Inside Macintosh Volume I, I-284
            //
            // GetWTitle ($A919): Reads title from titleHandle StringHandle at window+134 per IM:I I-284
            (true, 0x119) => {
                let sp = cpu.read_reg(Register::A7);
                let title_out = bus.read_long(sp);
                let the_window = bus.read_long(sp + 4);
                if title_out != 0 {
                    let title_handle = bus.read_long(the_window + Self::WINDOW_TITLE_HANDLE_OFFSET);
                    if the_window != 0 && title_handle != 0 {
                        let str_ptr = bus.read_long(title_handle);
                        if str_ptr != 0 {
                            let bytes = bus.read_pstring(str_ptr);
                            bus.write_pstring(title_out, &bytes);
                        } else {
                            bus.write_byte(title_out, 0);
                        }
                    } else {
                        bus.write_byte(title_out, 0);
                    }
                }
                cpu.write_reg(Register::A7, sp + 8);
                Ok(())
            }

            // FrontWindow ($A924)
            // FUNCTION FrontWindow: WindowPtr;
            // Inside Macintosh Volume I, I-274
            //
            // Returns the first visible window in the Window Manager list.
            // If there are no visible windows, it returns NIL. The low-memory
            // GhostWindow is skipped when present.
            // Inside Macintosh Volume I, I-274; Macintosh Toolbox Essentials
            // 1992, p. 4-93.
            (true, 0x124) => {
                let sp = cpu.read_reg(Register::A7);
                let result = self.front_window_for_trap(bus);
                bus.write_long(sp, result);
                Ok(())
            }

            // FindWindow ($A92C)
            // FUNCTION FindWindow(thePt: Point; VAR whichWindow: WindowPtr): INTEGER;
            // Pascal stack (last param at top): SP+0=whichWindow(4), SP+4=thePt(4), SP+8=result(2)
            // FindWindow ($A92C): Returns inContent (3) if point is inside any window bounds
            (true, 0x12C) => {
                let sp = cpu.read_reg(Register::A7);
                let wnd_ptr_ptr = bus.read_long(sp); // VAR whichWindow
                let pt_v = bus.read_word(sp + 4) as i16; // thePt.v
                let pt_h = bus.read_word(sp + 6) as i16; // thePt.h

                // Determine which part of the screen was clicked.
                // Mac FindWindow part codes:
                //   0 = inDesk, 1 = inMenuBar, 3 = inContent, 4 = inDrag, 5 = inGrow
                // When games hide the menu bar they set MBarHeight=0; clicks at the
                // top of the screen then fall through to window hit-testing instead.
                // Inside Macintosh Volume I, I-287; Inside Macintosh Volume V, V-245
                let mbar_h = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
                let native_menu_click = self.pending_native_menu_selection.is_some();

                // An application window definition asked with wHit returns
                // here, to this trap with its arguments still on the stack.
                let mut answered = None;
                let mut asked = None;
                if let Some(index) = self
                    .find_window_hits
                    .iter()
                    .rposition(|hit| hit.stack_ptr == sp && hit.point == (pt_v, pt_h))
                {
                    let hit = self.find_window_hits.remove(index);
                    self.set_current_port_state(bus, cpu, hit.port, Some(hit.device));
                    let answer = self.take_window_def_hit_answer(bus, hit.answer);
                    match window_definition::find_window_part(answer) {
                        Some(part) => answered = Some((part, hit.window_ptr)),
                        None => asked = Some(hit.window_ptr),
                    }
                }

                let (part, window_ptr) = if let Some(found) = answered {
                    found
                } else if native_menu_click || (mbar_h > 0 && pt_v < mbar_h) {
                    (1, 0) // inMenuBar
                } else {
                    match self.find_window_at_point(bus, pt_v, pt_h, mbar_h, asked) {
                        FindWindowStep::Found(part, window_ptr) => (part, window_ptr),
                        FindWindowStep::Ask(window_ptr) => {
                            // FindWindow asks an application definition which
                            // part of its window the point is in (wHit,
                            // Macintosh Toolbox Essentials (1992), p. 4-122).
                            // An auto-pop call has no trap to return to.
                            let port = *self.current_port;
                            let device = *self.current_gdevice;
                            let return_pc = cpu.read_reg(Register::PC);
                            if self.current_trap_caller.is_none() {
                                cpu.write_reg(Register::PC, return_pc.wrapping_sub(2));
                                if let Some(answer) =
                                    self.arm_window_def_hit(cpu, bus, window_ptr, (pt_v, pt_h))
                                {
                                    self.find_window_hits.push(super::dispatch::FindWindowHit {
                                        stack_ptr: sp,
                                        point: (pt_v, pt_h),
                                        window_ptr,
                                        answer,
                                        port,
                                        device,
                                    });
                                    return Some(Ok(()));
                                }
                                cpu.write_reg(Register::PC, return_pc);
                            }
                            (
                                self.standard_window_part(bus, window_ptr, pt_v, pt_h, mbar_h)
                                    .unwrap_or(3),
                                window_ptr,
                            )
                        }
                    }
                };

                // MTE 1992 p. 4-91: `theWindow` must be NIL when the point
                // is not in a window (for example inDesk or inMenuBar).
                if wnd_ptr_ptr != 0 {
                    bus.write_long(wnd_ptr_ptr, window_ptr);
                }

                if super::dispatch::trace_input_enabled() {
                    eprintln!(
                        "[INPUT] FindWindow point=({}, {}) -> part={} window=${:08X}",
                        pt_v, pt_h, part, window_ptr
                    );
                }
                if trace_dragwindow_enabled() {
                    eprintln!(
                        "[DRAGWINDOW] FindWindow point=({}, {}) -> part={} window=${:08X}",
                        pt_v, pt_h, part, window_ptr
                    );
                }

                bus.write_word(sp + 8, part as u16);
                cpu.write_reg(Register::A7, sp + 8);
                Ok(())
            }

            // BeginUpdate ($A922)
            // BeginUpdate ($A922): Saves visRgn, clips to updateRgn intersection, clears update events per IM:I I-291
            (true, 0x122) => {
                let sp = cpu.read_reg(Register::A7);
                let window = bus.read_long(sp);
                self.begin_update_window(bus, window);
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // EndUpdate ($A923)
            // EndUpdate ($A923): Restores visRgn saved by BeginUpdate per IM:I I-291
            (true, 0x123) => {
                let sp = cpu.read_reg(Register::A7);
                let window = bus.read_long(sp);
                self.end_update_window(bus, window);
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // SetWRefCon ($A918)
            // Sets the reference constant for the specified window.
            // PROCEDURE SetWRefCon (theWindow: WindowPtr; data: LONGINT);
            // Inside Macintosh Volume I, I-293
            // SetWRefCon ($A918): Writes refCon at window+152
            (true, 0x118) => {
                let sp = cpu.read_reg(Register::A7);
                let data = bus.read_long(sp);
                let the_window = bus.read_long(sp + 4);
                if the_window != 0 {
                    // refCon is at offset 152 in WindowRecord
                    // (108-byte GrafPort + window manager fields)
                    bus.write_long(the_window + Self::WINDOW_REFCON_OFFSET, data);
                }
                cpu.write_reg(Register::A7, sp + 8);
                Ok(())
            }

            // GetWRefCon ($A917)
            // Returns the reference constant for the specified window.
            // FUNCTION GetWRefCon (theWindow: WindowPtr): LONGINT;
            // Inside Macintosh Volume I, I-293
            // GetWRefCon ($A917): Reads refCon from window+152
            (true, 0x117) => {
                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp);
                let refcon = if the_window != 0 {
                    bus.read_long(the_window + Self::WINDOW_REFCON_OFFSET)
                } else {
                    0
                };
                bus.write_long(sp + 4, refcon);
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // MoveWindow ($A91B)
            // PROCEDURE MoveWindow(theWindow: WindowPtr; hGlobal, vGlobal: INTEGER; front: BOOLEAN);
            // Stack (auto-pop): SP+0=front(2), SP+2=vGlobal(2), SP+4=hGlobal(2), SP+6=theWindow(4)
            //
            // Honor the `front` parameter per IM:I I-287. "If front is
            // TRUE, the window is made the active window ... equivalent
            // to calling SelectWindow."
            // MoveWindow ($A91B): Updates portRect, visRgn, clipRgn, and FindWindow hit-test bounds
            (true, 0x11B) => {
                let sp = cpu.read_reg(Register::A7);
                // Pascal BOOLEAN in high byte of 2-byte stack slot
                // (MPW C convention).
                let front_flag = bus.read_byte(sp) != 0;
                let v_global = bus.read_word(sp + 2) as i16;
                let h_global = bus.read_word(sp + 4) as i16;
                let the_window = bus.read_long(sp + 6);

                self.move_window_to_global(bus, cpu, the_window, h_global, v_global, front_flag);

                cpu.write_reg(Register::A7, sp + 10);
                self.arm_window_def_move(cpu, bus, the_window);
                Ok(())
            }

            // SizeWindow ($A91D)
            // PROCEDURE SizeWindow(theWindow: WindowPtr; w, h: INTEGER; fUpdate: BOOLEAN);
            // Stack (auto-pop): SP+0=fUpdate(2), SP+2=h(2), SP+4=w(2), SP+6=theWindow(4)
            //
            // Honor fUpdate per IM:I I-287. "If fUpdate is TRUE,
            // SizeWindow calls InvalRect on the window for any part that
            // is newly uncovered." Conservative implementation:
            // invalidate the full new content rect when fUpdate=TRUE.
            // That's a superset of the strictly newly-uncovered area
            // but bbox-approx region storage can't represent the precise
            // diff anyway.
            // SizeWindow ($A91D): Updates portRect, visRgn, and FindWindow hit-test bounds; leaves clipRgn alone
            (true, 0x11D) => {
                let sp = cpu.read_reg(Register::A7);
                // Pascal BOOLEAN in high byte (MPW C convention).
                let f_update = bus.read_byte(sp) != 0;
                let h = bus.read_word(sp + 2) as i16;
                let w = bus.read_word(sp + 4) as i16;
                let the_window = bus.read_long(sp + 6);

                self.size_window_to(bus, cpu, the_window, w, h, f_update);

                cpu.write_reg(Register::A7, sp + 10);
                if the_window != 0 {
                    self.arm_window_def_geometry(
                        cpu,
                        bus,
                        the_window,
                        WindowDefinitionEvent::Resize,
                    );
                }
                Ok(())
            }

            // ============================================================
            // Window Manager interactive-tracking family
            // ($A91E TrackGoAway / $A925 DragWindow / $A92B GrowWindow /
            //  $A926 DragTheRgn — and out-of-arm $A905 DragGrayRgn at
            //  src/trap/toolbox.rs:2794)
            //
            // Per IM:I I-289..I-302 + IM:V V-201 + Macintosh Toolbox
            // Essentials 1992 4-83..4-95 each of these traps drives a
            // `WaitMouseUp`-driven mouse-poll loop that:
            //   - hit-tests against window chrome (close box / drag region
            //     / grow region) on each iteration of the loop
            //   - XOR-paints a feedback indicator (close-box hilite for
            //     TrackGoAway; gray outline of structure region for
            //     DragWindow; gray outline of size box for GrowWindow;
            //     dotted outline of an arbitrary region for DragTheRgn /
            //     DragGrayRgn) tracking cursor position
            //   - calls the DragHook ProcPtr at low-mem global $09F6 once
            //     per loop iteration if non-NIL (per IM:I I-289..I-302
            //     "DragHook" assembly-language note)
            //   - on mouse-up, returns the final cursor location packed
            //     into a LONGINT (high word=v, low word=h) for the
            //     FUNCTION-typed traps; PROCEDUREs (DragWindow) just call
            //     MoveWindow at the final location
            //
            // The retained HLE behavior is:
            //   - TrackGoAway → retain until release, toggle the standard
            //     WDEF close-box highlight as the cursor crosses its hit
            //     region, and return whether release occurred inside
            //   - DragWindow  → retain until release, then move by the
            //     release-start delta via MoveWindow semantics when the
            //     release point is inside boundsRect
            //   - GrowWindow  → 0 (LONGINT zero == "no drag" sentinel
            //     per IM:I I-298: "GrowWindow returns 0 if the user
            //     releases the mouse button without moving it")
            //   - DragTheRgn / DragGrayRgn → retain until release; pin the
            //     offset point to limitRect, hide/re-show the outline at the
            //     slopRect boundary, honor axis constraints, and return the
            //     bounded offset or $80008000 no-drag sentinel.
            //
            // Pascal frame discipline (Rect args BY POINTER per IM:I-91
            // PEA-sizeRect example: "a Rect is an 8-byte record, so push
            // a pointer to it"):
            //   $A91E TrackGoAway theWindow(4) + thePt(4) = 8 args + 2
            //                     BOOLEAN result slot @ sp+8, pop 8
            //   $A925 DragWindow  theWindow(4) + startPt(4) + boundsRect
            //                     ptr(4) = 12, pop 12 (PROCEDURE no
            //                     result slot)
            //   $A92B GrowWindow  theWindow(4) + startPt(4) + sizeRect
            //                     ptr(4) = 12 args + 4 LONGINT result
            //                     slot @ sp+12, pop 12
            //   $A926 DragTheRgn  theRgn(4) + startPt(4) + limitRect
            //                     ptr(4) + slopRect ptr(4) + axis(2) +
            //                     actionProc(4) = 22 args + 4 LONGINT
            //                     result slot @ sp+22, pop 22
            //   $A905 DragGrayRgn same as DragTheRgn — they are macro
            //                     aliases per IM:I I-93 ("DragGrayRgn |
            //                     _DragGrayRgn or, after setting the
            //                     global variable DragPattern,
            //                     _DragTheRgn"). Identical Pascal sig,
            //                     identical pop count of 22.
            //
            // Tests pin: (a) pop discipline matches IM Pascal frame, (b)
            // retained window/region move and no-move cases, (c) result-slot
            // sentinel value for FUNCTION traps, (d) other registers
            // (A0/A1/D1) not mutated, (e) caller stack ABOVE the pop
            // window not mutated (defensive against future "update
            // DragHook ptr" half-fixes that touch caller-owned bytes).
            // ============================================================

            // DragWindow ($A925)
            // PROCEDURE DragWindow(theWindow: WindowPtr; startPt: Point; boundsRect: Rect);
            // Inside Macintosh Volume I, I-296
            // DragWindow ($A925): retains its 12-byte Pascal frame while the
            // button is down, tracks a gray outline at the live mouse delta,
            // then applies MoveWindow semantics and pops the frame on release.
            // Command-drag moves without activating the window.
            // Inside Macintosh Volume I (1985), pp. I-91 and I-296;
            // Macintosh Toolbox Essentials (1992), pp. 4-94 to 4-95.
            (true, 0x125) => {
                if let Some(mut tracking) = self.window_tracking.take() {
                    let (down, mouse) = self.poll_window_tracking(bus);
                    if down {
                        self.refresh_window_drag_outline(bus, &mut tracking, mouse);
                        cpu.write_reg(Register::A7, tracking.stack_ptr);
                        self.window_tracking = Some(tracking);
                        return Some(Ok(()));
                    }

                    self.restore_window_drag_outline_pixels(bus, &tracking.outline_saved_pixels);
                    let mut moved_window = None;
                    if Self::point_in_rect(mouse.0, mouse.1, tracking.bounds_rect)
                        && mouse != tracking.start_mouse
                    {
                        let new_v = tracking
                            .original_port_origin
                            .0
                            .wrapping_add(mouse.0.wrapping_sub(tracking.start_mouse.0));
                        let new_h = tracking
                            .original_port_origin
                            .1
                            .wrapping_add(mouse.1.wrapping_sub(tracking.start_mouse.1));
                        if self.enter_patched_move_window_from_drag(
                            bus,
                            cpu,
                            tracking.stack_ptr,
                            tracking.window_ptr,
                            new_h,
                            new_v,
                            !tracking.command_down,
                        ) {
                            return Some(Ok(()));
                        }
                        self.move_window_to_global(
                            bus,
                            cpu,
                            tracking.window_ptr,
                            new_h,
                            new_v,
                            !tracking.command_down,
                        );
                        moved_window = Some(tracking.window_ptr);
                        if trace_dragwindow_enabled() {
                            eprintln!(
                                "[DRAGWINDOW] moved window=${:08X} from=({}, {}) to=({}, {}) front={}",
                                tracking.window_ptr,
                                tracking.original_port_origin.0,
                                tracking.original_port_origin.1,
                                new_v,
                                new_h,
                                !tracking.command_down
                            );
                        }
                    } else if trace_dragwindow_enabled() {
                        eprintln!("[DRAGWINDOW] no move");
                    }
                    cpu.write_reg(Register::A7, tracking.stack_ptr + 12);
                    if let Some(window) = moved_window {
                        self.arm_window_def_move(cpu, bus, window);
                    }
                    return Some(Ok(()));
                }

                let sp = cpu.read_reg(Register::A7);
                let bounds_rect_ptr = bus.read_long(sp);
                let start_mouse = (bus.read_word(sp + 4) as i16, bus.read_word(sp + 6) as i16);
                let window_ptr = bus.read_long(sp + 8);
                if window_ptr == 0 || bounds_rect_ptr == 0 {
                    cpu.write_reg(Register::A7, sp + 12);
                    return Some(Ok(()));
                }

                let bounds_rect = (
                    bus.read_word(bounds_rect_ptr) as i16,
                    bus.read_word(bounds_rect_ptr + 2) as i16,
                    bus.read_word(bounds_rect_ptr + 4) as i16,
                    bus.read_word(bounds_rect_ptr + 6) as i16,
                );
                let mouse = self.window_tracking_mouse_pos(bus);
                if trace_dragwindow_enabled() {
                    eprintln!(
                        "[DRAGWINDOW] DragWindow window=${:08X} start=({}, {}) live=({}, {}) bounds=({},{},{},{})",
                        window_ptr,
                        start_mouse.0,
                        start_mouse.1,
                        mouse.0,
                        mouse.1,
                        bounds_rect.0,
                        bounds_rect.1,
                        bounds_rect.2,
                        bounds_rect.3
                    );
                }

                let original_port_origin = {
                    let (top, left, _, _) = self.window_global_port_rect(bus, window_ptr);
                    (top, left)
                };
                let original_outline_rect = self
                    .window_structure_rect(bus, window_ptr)
                    .unwrap_or_else(|| self.window_global_port_rect(bus, window_ptr));
                let mut tracking = super::dispatch::WindowTrackingState {
                    window_ptr,
                    stack_ptr: sp,
                    start_mouse,
                    original_port_origin,
                    bounds_rect,
                    original_outline_rect,
                    outline_rect: original_outline_rect,
                    outline_saved_pixels: Vec::new(),
                    command_down: self.key_is_down(0x37),
                };

                if self.window_tracking_button_down(bus) {
                    self.refresh_window_drag_outline(bus, &mut tracking, mouse);
                    self.window_tracking = Some(tracking);
                    cpu.write_reg(Register::A7, sp);
                } else {
                    let mut moved_window = None;
                    if Self::point_in_rect(mouse.0, mouse.1, bounds_rect) && mouse != start_mouse {
                        let new_v = original_port_origin
                            .0
                            .wrapping_add(mouse.0.wrapping_sub(start_mouse.0));
                        let new_h = original_port_origin
                            .1
                            .wrapping_add(mouse.1.wrapping_sub(start_mouse.1));
                        if self.enter_patched_move_window_from_drag(
                            bus,
                            cpu,
                            sp,
                            window_ptr,
                            new_h,
                            new_v,
                            !tracking.command_down,
                        ) {
                            return Some(Ok(()));
                        }
                        self.move_window_to_global(
                            bus,
                            cpu,
                            window_ptr,
                            new_h,
                            new_v,
                            !tracking.command_down,
                        );
                        moved_window = Some(window_ptr);
                    }
                    cpu.write_reg(Register::A7, sp + 12);
                    if let Some(window) = moved_window {
                        self.arm_window_def_move(cpu, bus, window);
                    }
                }
                Ok(())
            }

            // TrackGoAway ($A91E)
            // FUNCTION TrackGoAway(theWindow: WindowPtr; thePt: Point): BOOLEAN;
            // Retains its Pascal frame through the Window Manager's tracking
            // loop, toggles the standard WDEF's close-box XOR highlight, and
            // writes TRUE iff mouse-up occurs inside the go-away region.
            // Inside Macintosh Volume I (1985), pp. I-288 and I-294;
            // Macintosh Toolbox Essentials (1992), pp. 4-103 to 4-104.
            (true, 0x11E) => {
                if let Some(tracking) = self
                    .go_away_tracking
                    .take_if(|tracking| tracking.definition.is_some())
                {
                    return Some(self.continue_definition_go_away(cpu, bus, tracking));
                }
                if let Some(mut tracking) = self.go_away_tracking.take() {
                    let (down, mouse) = self.go_away_tracking_state(bus);
                    let inside = Self::in_standard_go_away(
                        mouse,
                        tracking.hit_rect,
                        tracking.highlight_rect,
                    );
                    if down {
                        if inside != tracking.highlighted {
                            self.toggle_title_box_highlight(bus, tracking.highlight_rect);
                            tracking.highlighted = inside;
                        }
                        cpu.write_reg(Register::A7, tracking.stack_ptr);
                        self.go_away_tracking = Some(tracking);
                        return Some(Ok(()));
                    }

                    if tracking.highlighted {
                        self.toggle_title_box_highlight(bus, tracking.highlight_rect);
                    }
                    // Mouse-up belongs to TrackGoAway's private loop rather
                    // than the application's next Event Manager call.
                    if let Some(index) = self.event_queue.iter().position(|event| event.what == 2) {
                        self.event_queue.remove(index);
                    }
                    // Mac Pascal BOOLEAN occupies the high byte of its
                    // two-byte result slot (TRUE = $0100).
                    bus.write_word(tracking.stack_ptr + 8, if inside { 0x0100 } else { 0 });
                    cpu.write_reg(Register::A7, tracking.stack_ptr + 8);
                    return Some(Ok(()));
                }

                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp + 4);
                let initial_point = (bus.read_word(sp) as i16, bus.read_word(sp + 2) as i16);
                if self.window_uses_custom_def_proc(bus, the_window)
                    && self.current_trap_caller.is_none()
                    && self.window_visible(bus, the_window)
                    && self.window_tracking_button_down(bus)
                {
                    return Some(self.start_definition_go_away(
                        cpu,
                        bus,
                        the_window,
                        initial_point,
                    ));
                }
                let Some((hit_rect, highlight_rect)) = self.standard_go_away_rects(bus, the_window)
                else {
                    bus.write_word(sp + 8, 0);
                    cpu.write_reg(Register::A7, sp + 8);
                    return Some(Ok(()));
                };

                if !Self::in_standard_go_away(initial_point, hit_rect, highlight_rect)
                    || !self.window_tracking_button_down(bus)
                {
                    bus.write_word(sp + 8, 0);
                    cpu.write_reg(Register::A7, sp + 8);
                    return Some(Ok(()));
                }

                let mouse = self.window_tracking_mouse_pos(bus);
                let highlighted = Self::in_standard_go_away(mouse, hit_rect, highlight_rect);
                if highlighted {
                    self.toggle_title_box_highlight(bus, highlight_rect);
                }
                self.go_away_tracking = Some(super::dispatch::GoAwayTrackingState {
                    window_ptr: the_window,
                    stack_ptr: sp,
                    hit_rect,
                    highlight_rect,
                    highlighted,
                    definition: None,
                });
                cpu.write_reg(Register::A7, sp);
                Ok(())
            }

            // GrowWindow ($A92B)
            // FUNCTION GrowWindow(theWindow: WindowPtr; startPt: Point; sizeRect: Rect): LongInt;
            // Retain the Pascal frame through mouse-up, track the proposed
            // structure outline, and return packed height/width. Inside
            // Macintosh Volume I (1985), pp. I-297--I-299.
            (true, 0x12B) => {
                if let Some(mut tracking) = self.grow_window_tracking.take() {
                    let (down, mouse) = self.poll_window_tracking(bus);
                    let valid_surface = self.screen_mode == tracking.screen_mode;
                    let valid_window = self.window_list.contains(&tracking.window_ptr)
                        && self.window_visible(bus, tracking.window_ptr)
                        && self.window_global_port_rect(bus, tracking.window_ptr)
                            == tracking.original_content_rect;
                    if down && valid_surface && valid_window {
                        self.refresh_window_grow_outline(bus, &mut tracking, mouse);
                        cpu.write_reg(Register::A7, tracking.stack_ptr);
                        self.grow_window_tracking = Some(tracking);
                        return Some(Ok(()));
                    }

                    if valid_surface {
                        self.restore_window_drag_outline_pixels(
                            bus,
                            &tracking.outline_saved_pixels,
                        );
                    }
                    let result = if valid_surface && valid_window {
                        let (height, width) = crate::window_manager::grow_dimensions_from_drag(
                            tracking.original_content_rect,
                            tracking.size_rect,
                            tracking.start_point,
                            mouse,
                        );
                        let old_height = tracking
                            .original_content_rect
                            .2
                            .saturating_sub(tracking.original_content_rect.0);
                        let old_width = tracking
                            .original_content_rect
                            .3
                            .saturating_sub(tracking.original_content_rect.1);
                        if height == old_height && width == old_width {
                            0
                        } else {
                            (u32::from(height as u16) << 16) | u32::from(width as u16)
                        }
                    } else {
                        0
                    };
                    bus.write_long(tracking.stack_ptr + 12, result);
                    cpu.write_reg(Register::A7, tracking.stack_ptr + 12);
                    return Some(Ok(()));
                }

                let sp = cpu.read_reg(Register::A7);
                let size_rect_ptr = bus.read_long(sp);
                let window_ptr = bus.read_long(sp + 8);
                if window_ptr == 0
                    || size_rect_ptr == 0
                    || !self.window_list.contains(&window_ptr)
                    || !self.window_visible(bus, window_ptr)
                    || !self.window_tracking_button_down(bus)
                {
                    bus.write_long(sp + 12, 0);
                    cpu.write_reg(Register::A7, sp + 12);
                    return Some(Ok(()));
                }
                let original_content_rect = self.window_global_port_rect(bus, window_ptr);
                let original_outline_rect = self
                    .window_structure_rect(bus, window_ptr)
                    .unwrap_or_else(|| {
                        self.window_structure_global_rect_for_window(
                            bus,
                            window_ptr,
                            original_content_rect,
                        )
                    });
                let size_rect = (
                    bus.read_word(size_rect_ptr) as i16,
                    bus.read_word(size_rect_ptr + 2) as i16,
                    bus.read_word(size_rect_ptr + 4) as i16,
                    bus.read_word(size_rect_ptr + 6) as i16,
                );
                let mouse = self.window_tracking_mouse_pos(bus);
                let mut tracking = super::dispatch::GrowWindowTrackingState {
                    window_ptr,
                    stack_ptr: sp,
                    screen_mode: self.screen_mode,
                    original_content_rect,
                    original_outline_rect,
                    start_point: (bus.read_word(sp + 4) as i16, bus.read_word(sp + 6) as i16),
                    size_rect,
                    outline_rect: original_outline_rect,
                    outline_saved_pixels: Vec::new(),
                };
                self.refresh_window_grow_outline(bus, &mut tracking, mouse);
                self.grow_window_tracking = Some(tracking);
                cpu.write_reg(Register::A7, sp);
                Ok(())
            }

            // InvalRect ($A928)
            // InvalRect ($A928): Adds rect to window's update region
            (true, 0x128) => {
                let sp = cpu.read_reg(Register::A7);
                let rect_ptr = bus.read_long(sp);
                let target_window = self.current_window_port();
                if trace_inval_enabled() {
                    eprintln!(
                        "[INVAL] InvalRect tick={} port=${:08X} window=${:08X} front=${:08X}",
                        self.current_tick(), *self.current_port, target_window, self.front_window
                    );
                }
                if target_window != 0 && rect_ptr != 0 {
                    let rect = (
                        bus.read_word(rect_ptr) as i16,
                        bus.read_word(rect_ptr + 2) as i16,
                        bus.read_word(rect_ptr + 4) as i16,
                        bus.read_word(rect_ptr + 6) as i16,
                    );
                    self.invalidate_window_rect(bus, target_window, rect);
                }
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // ValidRect ($A92A)
            // ValidRect ($A92A): Removes rect from window's update region
            (true, 0x12A) => {
                let sp = cpu.read_reg(Register::A7);
                let rect_ptr = bus.read_long(sp);
                let target_window = self.current_window_port();
                if target_window != 0 && rect_ptr != 0 {
                    let rect = (
                        bus.read_word(rect_ptr) as i16,
                        bus.read_word(rect_ptr + 2) as i16,
                        bus.read_word(rect_ptr + 4) as i16,
                        bus.read_word(rect_ptr + 6) as i16,
                    );
                    self.validate_window_rect(bus, target_window, rect);
                }
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // ShowHide ($A908)
            // Sets window visibility without changing its order or activation.
            // PROCEDURE ShowHide(theWindow: WindowPtr; showFlag: BOOLEAN);
            // Inside Macintosh Volume I, I-285
            (true, 0x108) => {
                let sp = cpu.read_reg(Register::A7);
                // Byte predecrement through A7 reserves two bytes but writes at
                // the new A7 address. The second byte is unused stack padding.
                // The ROM stores this byte verbatim in wVisible, and only
                // its low bit decides the state (WindowMgr.a ShowHide).
                let show_byte = bus.read_byte(sp);
                let show_flag = show_byte & 1 != 0;
                let the_window = bus.read_long(sp + 2);
                if std::env::var_os("SYSTEMLESS_TRACE_INVAL").is_some() {
                    eprintln!(
                        "[INVAL] ShowHide pc=${:08X} window=${:08X} show={} visible={} structure={:?} tick={}",
                        cpu.read_reg(Register::PC).wrapping_sub(2),
                        the_window,
                        show_flag,
                        the_window != 0 && self.window_visible(bus, the_window),
                        self.window_structure_rect(bus, the_window),
                        self.current_tick()
                    );
                }
                let mut arm_custom_wdef_draw = false;
                if the_window != 0 {
                    let was_visible = self.window_visible(bus, the_window);
                    if show_flag && !was_visible {
                        self.centre_over_main_window_before_show(bus, cpu, the_window);
                    }
                    if !show_flag {
                        self.dialog_visible_snapshots.remove(&the_window);
                    }
                    let exposed_rect = (!show_flag && was_visible)
                        .then(|| self.window_structure_rect(bus, the_window))
                        .flatten();
                    let windows_behind = if exposed_rect.is_some() {
                        self.visible_windows_behind(bus, the_window)
                    } else {
                        Vec::new()
                    };
                    // Hiding a window repaints what it uncovered in the
                    // windows behind: with PaintWhite set, each one's newly
                    // exposed content is erased and added to its update
                    // region (Inside Macintosh Volume I, I-285 and I-296 to
                    // I-297). On a genuine Quadra 650 ROM with Mac OS 7.5.3,
                    // the state after Fluffy's Adventure 1.2 closes its
                    // Keyboard Settings dialog with Cancel is a clean status
                    // bar, although the game's own update skips its erase on
                    // that path (observed after the update; no pixel was
                    // sampled before event dispatch). Record what each window
                    // behind could see before the hide.
                    let visibility_before_hide: Vec<(u32, u32)> = windows_behind
                        .iter()
                        .map(|&window| (window, self.snapshot_window_visibility(bus, window)))
                        .collect();
                    let visible_byte = bus.read_byte(the_window + Self::WINDOW_VISIBLE_OFFSET);
                    if (visible_byte ^ show_byte) & 1 != 0 {
                        bus.write_byte(the_window + Self::WINDOW_VISIBLE_OFFSET, show_byte);
                    }
                    self.set_window_vis_from_content(bus, the_window, show_flag);
                    if show_flag {
                        if !was_visible {
                            self.save_window_under_pixels(bus, the_window);
                            self.paint_revealed_window_content(bus, cpu, the_window);
                        }
                        if self.front_window == 0 || !self.window_visible(bus, self.front_window) {
                            // ShowHide deliberately leaves z-order and
                            // activation events alone (IM:I I-285), but the
                            // Window Manager's internal active-window cache
                            // must recover after the last visible window was
                            // hidden and a window is later revealed.
                            self.front_window = self.front_window_for_internal_state(bus);
                            self.sync_cached_front_window_render_state(bus);
                        }
                        if let Some(content_rect) = self.window_content_global_rect(bus, the_window)
                        {
                            Self::write_region_handle_rect(
                                bus,
                                bus.read_long(the_window + Self::WINDOW_UPDATE_RGN_OFFSET),
                                Some(content_rect),
                            );
                            self.queue_window_update_event(the_window);
                        }
                        // ShowHide's DrawNew paints the revealed window's
                        // frame through its WDEF (boot3 WindowMgr.a ShowHide).
                        // Windows parked wholly off-screen draw nothing.
                        if !was_visible
                            && !self.dialog_items.contains_key(&the_window)
                            && !self.windows_placed_offscreen.contains(&the_window)
                        {
                            if self.window_uses_custom_def_proc(bus, the_window) {
                                arm_custom_wdef_draw = true;
                            } else {
                                let hilited = bus
                                    .read_byte(the_window + Self::WINDOW_HILITED_OFFSET)
                                    != 0;
                                self.draw_single_window_chrome_inline(bus, the_window, hilited);
                            }
                        }
                    } else {
                        self.clear_queued_update_events(the_window);
                        self.invalidate_exposed_windows(bus, &windows_behind, exposed_rect);
                    }
                    let erase_content =
                        bus.read_word(crate::memory::globals::addr::PAINT_WHITE) != 0;
                    for (window, old_visible) in visibility_before_hide {
                        self.paint_newly_exposed_window(
                            bus,
                            cpu,
                            window,
                            old_visible,
                            true,
                            erase_content,
                        );
                    }
                }
                cpu.write_reg(Register::A7, sp + 6);
                if arm_custom_wdef_draw {
                    self.arm_window_def_draw(cpu, bus, the_window);
                }
                Ok(())
            }

            // CalcVis ($A909)
            // Recalculates the visible region (visRgn) of the given window.
            // PROCEDURE CalcVis(theWindow: WindowPeek);
            // Inside Macintosh Volume I, I-296
            // BasiliskII leaves CalcVis itself as a stack-only no-op;
            // CalcVisBehind handles the recompute path for windows
            // behind a clobbered region.
            (true, 0x109) => {
                let sp = cpu.read_reg(Register::A7);
                let _the_window = bus.read_long(sp);

                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // CalcVisBehind ($A90A)
            // PROCEDURE CalcVisBehind(startWindow: WindowPeek; clobberedRgn: RgnHandle);
            // Inside Macintosh Volume I, I-297
            // CalcVisBehind ($A90A): Recomputes visible regions while preserving
            // application clipping and window geometry. IM:I, p. I-297.
            (true, 0x10A) => {
                let sp = cpu.read_reg(Register::A7);
                let clobbered_rgn = bus.read_long(sp);
                let start_window = bus.read_long(sp + 4);

                if clobbered_rgn != 0 {
                    let Some(clobbered_rect) = Self::region_handle_rect(bus, clobbered_rgn) else {
                        cpu.write_reg(Register::A7, sp + 8);
                        return Some(Ok(()));
                    };

                    let mut window_ptr = if start_window == 0 {
                        self.window_list.first().unwrap_or(0)
                    } else {
                        start_window
                    };

                    while window_ptr != 0 {
                        let content_rect = self.window_content_rect(bus, window_ptr);
                        let clobbered_local =
                            self.global_rect_to_window_local(bus, window_ptr, clobbered_rect);
                        let intersects = content_rect
                            .and_then(|content| Self::rect_intersection(content, clobbered_local));
                        if intersects.is_some() {
                            self.calc_window_vis_region(bus, window_ptr);
                        }
                        window_ptr = bus.read_long(window_ptr + Self::WINDOW_NEXT_WINDOW_OFFSET);
                    }
                }

                cpu.write_reg(Register::A7, sp + 8);
                Ok(())
            }

            // ClipAbove ($A90B)
            // PROCEDURE ClipAbove(startWindow: WindowPeek);
            // Inside Macintosh Volume I, I-296
            //
            // Approximate the Window Manager port clip by subtracting the
            // structure rects of visible windows in front of startWindow.
            // The clip handle itself is preserved; only its region contents
            // are rewritten.
            (true, 0x10B) => {
                let sp = cpu.read_reg(Register::A7);
                let start_window = bus.read_long(sp);
                cpu.write_reg(Register::A7, sp + 4);

                if start_window == 0 {
                    return Some(Ok(()));
                }

                let wmgr_port = self.ensure_window_manager_port(bus);
                let clip_handle = bus.read_long(wmgr_port + 28);
                let Some(mut clip_rect) = Self::region_handle_rect(bus, clip_handle) else {
                    return Some(Ok(()));
                };

                self.window_list.with_ref(|windows| {
                    if let Some(start_idx) = windows.iter().position(|&w| w == start_window) {
                        for &front_window in windows.iter().take(start_idx) {
                            if !self.window_visible(bus, front_window) {
                                continue;
                            }
                            let front_rect = self.window_port_rect(bus, front_window);
                            clip_rect = Self::rect_difference_bbox(clip_rect, front_rect)
                                .unwrap_or((0, 0, 0, 0));
                            if Self::rect_is_empty(clip_rect) {
                                break;
                            }
                        }
                    }
                });

                Self::write_region_handle_rect(bus, clip_handle, Some(clip_rect));
                Ok(())
            }

            // PaintOne ($A90C)
            // Paints the portion of theWindow that lies within
            // clobberedRgn. NIL clobberedRgn = paint the whole window.
            // PROCEDURE PaintOne(theWindow: WindowPeek; clobberedRgn: RgnHandle);
            // Inside Macintosh Volume I, I-296
            //
            // Paints the frame, erases exposed content with the background
            // pattern, and adds that content to the update region. NIL means
            // the full window; an empty region currently follows the same
            // full-portRect path observed on BasiliskII.
            (true, 0x10C) => {
                let sp = cpu.read_reg(Register::A7);
                let rgn_handle = bus.read_long(sp);
                let the_window = bus.read_long(sp + 4);
                cpu.write_reg(Register::A7, sp + 8);
                if the_window == 0 {
                    return Some(Ok(()));
                }
                let rect = if rgn_handle != 0 {
                    Self::region_handle_rect(bus, rgn_handle)
                        .map(|rect| self.global_rect_to_window_local(bus, the_window, rect))
                } else {
                    None
                };
                let rect = rect.unwrap_or_else(|| self.window_port_rect(bus, the_window));
                self.erase_window_content_rect(bus, the_window, rect);
                self.invalidate_window_rect(bus, the_window, rect);
                Ok(())
            }

            // PaintBehind ($A90D)
            // Paints every visible area of startWindow and the windows
            // behind it that lies within clobberedRgn.
            // PROCEDURE PaintBehind(startWindow: WindowPeek; clobberedRgn: RgnHandle);
            // Inside Macintosh Volume I, I-293
            //
            // Iterates from startWindow backward through window_list and
            // InvalRects the clobbered bbox on each — the next BeginUpdate
            // / EndUpdate cycle repaints the areas. If startWindow is NIL,
            // the whole list is invalidated.
            // PaintBehind ($A90D): Inval-rects clobberedRgn bbox on startWindow and visible windows behind it per IM:I I-293
            (true, 0x10D) => {
                let sp = cpu.read_reg(Register::A7);
                let rgn_handle = bus.read_long(sp);
                let start_window = bus.read_long(sp + 4);
                cpu.write_reg(Register::A7, sp + 8);
                if rgn_handle == 0 {
                    return Some(Ok(()));
                }
                let rect = match Self::region_handle_rect(bus, rgn_handle) {
                    Some(r) => r,
                    None => return Some(Ok(())),
                };
                let windows = self.window_list.to_vec();
                let start_idx = if start_window == 0 {
                    0
                } else {
                    windows
                        .iter()
                        .position(|&w| w == start_window)
                        .unwrap_or(windows.len())
                };
                let skip_count = if start_window == 0 { 0 } else { start_idx };
                let erase_content = bus.read_word(crate::memory::globals::addr::PAINT_WHITE) != 0;
                for &w in windows.iter().skip(skip_count) {
                    if self.window_visible(bus, w) {
                        if erase_content
                            && bus.read_long(w + 24) != 0
                            && bus.read_long(w + 2) != 0
                        {
                            let new_visible = self.snapshot_window_visibility(bus, w);
                            let clobbered_local = self.global_rect_to_window_local(bus, w, rect);
                            let clobbered_rgn =
                                Self::alloc_rect_region_handle(bus, Some(clobbered_local));
                            self.write_region_boolean_op(
                                bus,
                                clobbered_rgn,
                                new_visible,
                                clobbered_rgn,
                                RegionBooleanOp::Intersection,
                            );
                            if let Some(exposed) = Self::region_handle_rect(bus, clobbered_rgn) {
                                let old_port = *self.current_port;
                                let old_gdevice = *self.current_gdevice;
                                let old_clip = bus.read_long(w + 28);
                                let old_vis = bus.read_long(w + 24);
                                bus.write_long(w + 28, clobbered_rgn);
                                bus.write_long(w + 24, new_visible);
                                self.set_current_port_state(bus, cpu, w, None);
                                self.draw_rect(
                                    cpu,
                                    bus,
                                    &Rect {
                                        top: exposed.0,
                                        left: exposed.1,
                                        bottom: exposed.2,
                                        right: exposed.3,
                                    },
                                    ShapeOp::Erase,
                                );
                                bus.write_long(w + 28, old_clip);
                                bus.write_long(w + 24, old_vis);
                                self.set_current_port_state(
                                    bus,
                                    cpu,
                                    old_port,
                                    Some(old_gdevice),
                                );
                            }
                            for region in [new_visible, clobbered_rgn] {
                                let pointer = bus.read_long(region);
                                bus.free(pointer);
                                bus.free(region);
                            }
                        }
                        self.invalidate_window_global_rect(bus, w, rect);
                    }
                }
                Ok(())
            }

            // SaveOld ($A90E)
            // PROCEDURE SaveOld(theWindow: WindowPeek);
            // SaveOld ($A90E): Saves theWindow's current structure/content
            // regions for the next DrawNew per IM:I I-296.
            (true, 0x10E) => {
                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp);
                if the_window != 0 {
                    self.saved_draw_old_regions.insert(
                        the_window,
                        DrawOldState {
                            structure: Self::region_handle_rect(
                                bus,
                                bus.read_long(the_window + Self::WINDOW_STRUC_RGN_OFFSET),
                            ),
                            content: self.window_content_global_rect(bus, the_window),
                        },
                    );
                }
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // DrawNew ($A90F)
            // PROCEDURE DrawNew(theWindow: WindowPeek; fUpdate: BOOLEAN);
            // Inside Macintosh Volume I, I-296
            //
            // Per IM:I I-296: SaveOld/DrawNew use (OldStructure XOR NewStructure)
            // UNION (OldContent XOR NewContent). Systemless approximates the TRUE
            // path by merging the saved old/new structure and content bboxes into
            // the window update region. The FALSE path leaves any existing update
            // region alone so a previously pending update remains pending.
            //
            // Stack: SP+0 fUpdate(2), SP+2 theWindow(4). Pop 6.
            // DrawNew ($A90F): TRUE merges the saved/current region bbox; FALSE no-op per IM:I I-296
            (true, 0x10F) => {
                let sp = cpu.read_reg(Register::A7);
                // Pascal BOOLEAN in high byte (MPW C convention).
                let f_update = bus.read_byte(sp) != 0;
                let the_window = bus.read_long(sp + 2);
                cpu.write_reg(Register::A7, sp + 6);
                if the_window != 0 {
                    let saved_old = self.saved_draw_old_regions.remove(&the_window);
                    if f_update {
                        let current_structure = Self::region_handle_rect(
                            bus,
                            bus.read_long(the_window + Self::WINDOW_STRUC_RGN_OFFSET),
                        );
                        let current_content = self.window_content_global_rect(bus, the_window);
                        let draw_rect = if let Some(saved_old) = saved_old {
                            Self::rect_union_all([
                                saved_old.structure,
                                current_structure,
                                saved_old.content,
                                current_content,
                            ])
                        } else {
                            current_content
                        };
                        if let Some(draw_rect) = draw_rect {
                            self.merge_window_update_region(bus, the_window, draw_rect);
                            self.queue_window_update_event(the_window);
                        }
                    }
                }
                Ok(())
            }

            // GetWMgrPort ($A910)
            // PROCEDURE GetWMgrPort(VAR wPort: GrafPtr);
            // Inside Macintosh Volume I (1985), p. I-282:
            // writes the Window Manager port pointer into wPort.
            (true, 0x110) => {
                let sp = cpu.read_reg(Register::A7);
                let port_ptr_ptr = bus.read_long(sp);
                if port_ptr_ptr != 0 {
                    let wmgr_port = self.ensure_window_manager_port(bus);
                    bus.write_long(port_ptr_ptr, wmgr_port);
                }
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // CheckUpdate ($A911)
            // FUNCTION CheckUpdate(VAR theEvent: EventRecord): BOOLEAN;
            // Macintosh Toolbox Essentials (1992), p. 4-116
            // CheckUpdate ($A911): Redraws dirty windowPic windows, then dequeues an updateEvt for the next ordinary dirty window
            (true, 0x111) => {
                let sp = cpu.read_reg(Register::A7);
                let event_ptr = bus.read_long(sp);
                let next_window = self.service_window_picture_updates(cpu, bus, true);
                let (where_v, where_h) = self.input_state.mouse_position();
                let modifiers = self.current_event_modifiers();
                let event = next_window
                    .and_then(|window| {
                        let mut ev = self
                            .event_queue
                            .iter()
                            .position(|event| event.what == 6 && event.message == window)
                            .and_then(|idx| self.event_queue.remove(idx))
                            .unwrap_or(QueuedEvent {
                                what: 6,
                                message: window,
                                when: self.current_tick(),
                                where_v,
                                where_h,
                                modifiers,
                            });
                        ev.when = self.current_tick();
                        ev.where_v = where_v;
                        ev.where_h = where_h;
                        ev.modifiers = modifiers;
                        Some(ev)
                    })
                    .or_else(|| {
                        self.event_queue
                            .iter()
                            .position(|event| event.what == 6)
                            .and_then(|idx| self.event_queue.remove(idx))
                            .map(|mut ev| {
                                if self.window_list.contains(&ev.message) {
                                    ev.when = self.current_tick();
                                    ev.where_v = where_v;
                                    ev.where_h = where_h;
                                    ev.modifiers = modifiers;
                                }
                                ev
                            })
                    })
                    .or_else(|| self.pending_update_event(bus, 1u16 << 6));
                if let Some(ev) = event {
                    if event_ptr != 0 {
                        self.write_event_record(
                            bus,
                            event_ptr,
                            ev.what,
                            ev.message,
                            ev.when,
                            ev.where_v,
                            ev.where_h,
                            ev.modifiers,
                        );
                    }
                    // Pascal BOOLEAN result: truth byte in the high half of
                    // the word-aligned slot (Executor PascalToCCall).
                    bus.write_word(sp + 4, 0x0100);
                } else {
                    bus.write_word(sp + 4, 0);
                }
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // HiliteWindow ($A91C)
            // Highlights or unhighlights a window.
            // PROCEDURE HiliteWindow(theWindow: WindowPtr; fHilite: BOOLEAN);
            // Inside Macintosh Volume I, I-286
            //
            // HiliteWindow ($A91C): Sets/clears hilited byte at window+111 per IM:I I-286
            (true, 0x11C) => {
                let sp = cpu.read_reg(Register::A7);
                // Pascal BOOLEAN in high byte of 2-byte slot (MPW C
                // convention). read_word would pick up the garbage low
                // byte and mis-hilite when it happened to be non-zero.
                let f_hilite = bus.read_byte(sp) != 0;
                let the_window = bus.read_long(sp + 2);
                if self.finish_frame_redraws(cpu, bus, sp, the_window) {
                    cpu.write_reg(Register::A7, sp + 6);
                    return Some(Ok(()));
                }
                let mut hilite_changed = false;
                if the_window != 0 {
                    let was_hilited = bus.read_byte(the_window + Self::WINDOW_HILITED_OFFSET) != 0;
                    hilite_changed = was_hilited != f_hilite;
                    bus.write_byte(
                        the_window + Self::WINDOW_HILITED_OFFSET,
                        if f_hilite { 0xFF } else { 0x00 },
                    );
                    // Redraw the affected window's chrome inline so the
                    // on-screen active/inactive state reflects the HILITED
                    // byte change — matches real-Mac behavior where
                    // HiliteWindow is documented as "makes the window
                    // active or inactive" (a visible state change).
                    self.draw_single_window_chrome_inline(bus, the_window, f_hilite);
                }
                cpu.write_reg(Register::A7, sp + 6);
                if the_window != 0 && hilite_changed {
                    self.arm_window_frame_redraws(
                        cpu,
                        bus,
                        &[(the_window, WindowDefinitionEvent::Redraw)],
                        the_window,
                        sp,
                    );
                }
                Ok(())
            }

            // BringToFront ($A920)
            // PROCEDURE BringToFront(theWindow: WindowPtr);
            // BringToFront ($A920): Re-orders WindowList to put theWindow
            // visually first. It deliberately does not change highlighting
            // or activation; callers use SelectWindow for that.
            // Macintosh Toolbox Essentials (1992), p. 4-90.
            (true, 0x120) => {
                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp);
                if self.finish_frame_redraws(cpu, bus, sp, the_window) {
                    cpu.write_reg(Register::A7, sp + 4);
                    return Some(Ok(()));
                }
                cpu.write_reg(Register::A7, sp + 4);
                if the_window != 0 {
                    let previous_front =
                        Some(self.frontmost_tracked_window(bus)).filter(|&front| front != 0);
                    let old_visible = self.snapshot_window_visibility(bus, the_window);
                    self.track_window_front(bus, the_window);
                    self.paint_newly_exposed_window(bus, cpu, the_window, old_visible, true, true);
                    if let Some(content) = self.window_content_rect(bus, the_window) {
                        self.invalidate_window_rect(bus, the_window, content);
                    }
                    self.arm_frames_redrawn_bringing_forward(
                        cpu,
                        bus,
                        window_definition::BringForward::BringToFront,
                        the_window,
                        previous_front,
                        sp,
                    );
                }
                Ok(())
            }

            // SendBehind ($A921)
            // PROCEDURE SendBehind(theWindow: WindowPtr; behindWindow: WindowPtr);
            // Inside Macintosh Volume I, I-283
            //
            // Updates window_list z-order, re-links windowNext pointers,
            // transfers activation only when the moved window was active, and
            // inval-rects the old visible area so exposed windows redraw.
            // Macintosh Toolbox Essentials (1992), p. 4-91.
            (true, 0x121) => {
                let sp = cpu.read_reg(Register::A7);
                let behind = bus.read_long(sp);
                let the_window = bus.read_long(sp + 4);
                if self.finish_frame_redraws(cpu, bus, sp, the_window) {
                    cpu.write_reg(Register::A7, sp + 8);
                    return Some(Ok(()));
                }
                cpu.write_reg(Register::A7, sp + 8);
                let mut hilite_redraws = Vec::new();
                if the_window != 0 && self.window_list.contains(&the_window) {
                    let mut old_visibility = Vec::new();
                    for window in self.window_list.windows() {
                        if self.window_visible(bus, window) {
                            old_visibility.push((window, self.snapshot_window_visibility(bus, window)));
                        }
                    }
                    let was_active = self.front_window == the_window;
                    // Read bounds (portRect, port+16..22) for follow-on
                    // inval before the move reshuffles indices.
                    let bounds = if the_window >= 0x100 {
                        Some(self.window_global_port_rect(bus, the_window))
                    } else {
                        None
                    };
                    self.window_list.send_behind(the_window, behind);
                    self.sync_window_list_links(bus);
                    if was_active {
                        let new_active = self.front_window_for_internal_state(bus);
                        if new_active != the_window {
                            bus.write_byte(the_window + Self::WINDOW_HILITED_OFFSET, 0x00);
                            self.queue_window_activation_event(bus, the_window, false);
                            self.draw_single_window_chrome_inline(bus, the_window, false);
                            hilite_redraws.push((the_window, WindowDefinitionEvent::Redraw));
                            self.front_window = new_active;
                            self.sync_cached_front_window_render_state(bus);
                            if new_active != 0 {
                                bus.write_byte(new_active + Self::WINDOW_HILITED_OFFSET, 0xFF);
                                self.queue_window_activation_event(bus, new_active, true);
                                self.draw_single_window_chrome_inline(bus, new_active, true);
                                hilite_redraws.push((new_active, WindowDefinitionEvent::Redraw));
                                self.activate_palette_for_window(bus, new_active);
                                if let Some(content) = self.window_content_rect(bus, new_active) {
                                    self.invalidate_window_rect(bus, new_active, content);
                                }
                            }
                        }
                    }
                    for (window, old_visible) in old_visibility {
                        self.paint_newly_exposed_window(bus, cpu, window, old_visible, true, true);
                    }
                    if let Some(rect) = bounds {
                        // Any window that was behind and is now exposed
                        // should redraw. Conservatively inval each
                        // surviving window's bounds intersected with the
                        // moved window's old rect.
                        let windows = self.window_list.to_vec();
                        for &w in &windows {
                            if w == the_window {
                                continue;
                            }
                            self.invalidate_window_global_rect(bus, w, rect);
                        }
                    }
                }
                if !hilite_redraws.is_empty() {
                    self.arm_window_frame_redraws(cpu, bus, &hilite_redraws, the_window, sp);
                }
                Ok(())
            }

            // DragTheRgn ($A926)
            // FUNCTION DragTheRgn(theRgn: RgnHandle; startPt: Point;
            //                     limitRect, slopRect: Rect;
            //                     axis: INTEGER;
            //                     actionProc: ProcPtr): LongInt;
            // Inside Macintosh Volume I, I-302
            //
            // Macro-aliased to $A905 DragGrayRgn per IM:I I-93 ("DragGrayRgn |
            // _DragGrayRgn or, after setting the global variable DragPattern,
            // _DragTheRgn"). Same Pascal sig, same pop count of 22.
            // See family-level rationale block above $A925 DragWindow arm.
            // DragTheRgn ($A926): Pops 22 args bytes (theRgn 4 + startPt 4 + limitRect ptr 4 + slopRect ptr 4 + axis 2 + actionProc 4) per IM:I-91 PEA convention + writes the bounded offset or $80008000 no-drag sentinel to the 4-byte LONGINT result slot @ sp+22 per IM:I I-302.
            (true, 0x126) => self.handle_drag_region_trap(cpu, bus, true),

            // InvalRgn ($A927)
            // PROCEDURE InvalRgn(badRgn: RgnHandle);
            // Forwards the region's bbox into the window's update region
            // per the bbox-approx semantics also used by SectRgn/UnionRgn.
            // Malformed region headers (rgnSize < 10) are ignored defensively.
            // InvalRgn ($A927): Forwards rgn bbox into current window's update region (bbox approximation, not full region semantics) per IM:I I-291
            (true, 0x127) => {
                let sp = cpu.read_reg(Register::A7);
                let rgn_handle = bus.read_long(sp);
                cpu.write_reg(Register::A7, sp + 4);
                let target_window = self.current_window_port();
                if target_window != 0 && rgn_handle != 0 {
                    if let Some(rect) = Self::region_handle_rect_with_min_size(bus, rgn_handle, 10)
                    {
                        self.invalidate_window_rect(bus, target_window, rect);
                    }
                }
                Ok(())
            }

            // ValidRgn ($A929)
            // PROCEDURE ValidRgn(goodRgn: RgnHandle);
            // Removes the region's bbox from the update region, mirroring
            // ValidRect.
            // Malformed region headers (rgnSize < 10) are ignored defensively.
            // ValidRgn ($A929): Removes rgn bbox from current window's update region (bbox approximation) per IM:I I-291
            (true, 0x129) => {
                let sp = cpu.read_reg(Register::A7);
                let rgn_handle = bus.read_long(sp);
                cpu.write_reg(Register::A7, sp + 4);
                let target_window = self.current_window_port();
                if target_window != 0 && rgn_handle != 0 {
                    if let Some(rect) = Self::region_handle_rect_with_min_size(bus, rgn_handle, 10)
                    {
                        self.validate_window_rect(bus, target_window, rect);
                    }
                }
                Ok(())
            }

            // SetWindowPic ($A92E)
            // Stores a picture handle in the window record for automatic redrawing.
            // PROCEDURE SetWindowPic(theWindow: WindowPtr; pic: PicHandle);
            // Inside Macintosh Volume I, I-293
            //
            // SetWindowPic ($A92E): Stores PicHandle at window+148 per IM:I I-293
            (true, 0x12E) => {
                let sp = cpu.read_reg(Register::A7);
                let pic = bus.read_long(sp);
                let the_window = bus.read_long(sp + 4);
                if the_window != 0 {
                    bus.write_long(the_window + Self::WINDOW_PIC_OFFSET, pic);
                }
                cpu.write_reg(Register::A7, sp + 8);
                Ok(())
            }

            // GetWindowPic ($A92F)
            // Returns the picture handle stored in the window record.
            // FUNCTION GetWindowPic(theWindow: WindowPtr): PicHandle;
            // Inside Macintosh Volume I, I-293
            //
            // GetWindowPic ($A92F): Reads PicHandle from window+148 per IM:I I-293
            (true, 0x12F) => {
                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp);
                let pic = if the_window != 0 {
                    bus.read_long(the_window + Self::WINDOW_PIC_OFFSET)
                } else {
                    0
                };
                bus.write_long(sp + 4, pic);
                cpu.write_reg(Register::A7, sp + 4);
                Ok(())
            }

            // GetWVariant ($A80A)
            // Returns the variation code of a window.
            // FUNCTION GetWVariant(theWindow: WindowPtr): INTEGER;
            // Inside Macintosh Volume V, V-208 (Macintosh Plus, SE, II);
            // Macintosh Toolbox Essentials 1992, p. 4-112.
            //
            // The window definition ID is `16 * resourceID + variation_code`
            // (Inside Macintosh Volume I 1985, p. I-282 "Defining Your Own
            // Windows"): the upper 12 bits select the WDEF resource, the
            // low 4 bits select the variant. NewWindow / GetNewWindow store
            // both into the WindowRecord — the resolved WDEF handle into
            // windowDefProc (offset 126) and historically the variation
            // code into the high-order byte of that field. Per Macintosh
            // Toolbox Essentials 1992 p. 4-66 (windowDefProc field): "In
            // Macintosh models that use only 24-bit addressing, this field
            // contains both a handle to the window's definition function
            // and the window's variation code. If you need to know the
            // variation code, regardless of the addressing mode, call the
            // GetWVariant function." Guests must NOT read the high byte of
            // windowDefProc directly under 32-bit-clean addressing.
            //
            // Systemless's NewWindow / NewCWindow / GetNewWindow / GetNewCWindow
            // record the original procID in the process window list, which
            // PowerPC callers share, indexed by the WindowPtr directly
            // (windows are pointers, not handles, so no dereference is
            // needed). GetWVariant recovers the variation code by reading
            // procID from that shared entry and masking the
            // low 4 bits — the canonical IM:I I-282 definition. Same
            // formula independent of WDEF resource ID:
            //   documentProc=0      → variant 0
            //   dBoxProc=1          → variant 1
            //   plainDBoxProc=2     → variant 2
            //   altDBoxProc=3       → variant 3
            //   noGrowDocProc=4     → variant 4
            //   movableDBoxProc=5   → variant 5
            //   zoomDocProc=8       → variant 8
            //   zoomNoGrow=12       → variant 12
            //   rDocProc=16         → variant 0 (WDEF resID 1, variant 0)
            //
            // Stack layout (Pascal FUNCTION): caller pre-allocates 2-byte
            // INTEGER result slot at sp+4, pushes 4-byte WindowPtr arg at
            // sp+0. Trap reads arg, advances A7 by 4, writes INTEGER result
            // at the former sp+4. NIL theWindow returns 0.
            //
            // MPW Universal Headers `MacWindows.h`:
            //   EXTERN_API(short) GetWVariant(WindowRef window) ONEWORDINLINE(0xA80A);
            (true, 0x00A) => {
                let sp = cpu.read_reg(Register::A7);
                let window_ptr = bus.read_long(sp);
                let variant: i16 = if window_ptr != 0 {
                    let proc_id = self.window_list.window_proc_id(window_ptr).unwrap_or(0);
                    proc_id & 0xF
                } else {
                    0
                };
                cpu.write_reg(Register::A7, sp + 4);
                bus.write_word(sp + 4, variant as u16);
                Ok(())
            }

            // ZoomWindow ($A83A)
            // PROCEDURE ZoomWindow(theWindow: WindowPtr; partCode: INTEGER; front: BOOLEAN);
            // Stack: SP+0=front(2), SP+2=partCode(2), SP+4=theWindow(4). Pop 8.
            //
            // WindowMgr.a ZoomWindow: CallWCalc first (the standard WDEF's
            // IsItSmall records a moved or resized window's rect as the
            // WStateData userState), then MoveGuts and SizeGuts, the code
            // MoveWindow and SizeWindow share. Those recalculate the regions
            // of this window and every window behind it, clip drawing to the
            // windows above, and repaint what the old structure uncovered.
            // A front window is then selected and the whole portRect
            // invalidated; clipRgn is the application's and is untouched.
            // Inside Macintosh Volume IV (1986), IV-50 and IV-66.
            (true, 0x03A) => {
                let sp = cpu.read_reg(Register::A7);
                let front_flag = bus.read_byte(sp) != 0;
                let part_code = bus.read_word(sp + 2) as i16;
                let the_window = bus.read_long(sp + 4);
                cpu.write_reg(Register::A7, sp + 8);

                let state = if the_window != 0 {
                    let data_handle = bus.read_long(the_window + Self::WINDOW_DATA_HANDLE_OFFSET);
                    if data_handle != 0 { bus.read_long(data_handle) } else { 0 }
                } else {
                    0
                };
                if state != 0 {
                    self.record_zoom_user_state(bus, the_window, state);
                    // inZoomIn=7 -> userState (+0); inZoomOut=8 -> stdState (+8).
                    let rect_off: u32 = if part_code == 7 { 0 } else { 8 };
                    let top = bus.read_word(state + rect_off) as i16;
                    let left = bus.read_word(state + rect_off + 2) as i16;
                    let bottom = bus.read_word(state + rect_off + 4) as i16;
                    let right = bus.read_word(state + rect_off + 6) as i16;

                    self.move_window_to_global(bus, cpu, the_window, left, top, false);
                    self.size_window_to(
                        bus,
                        cpu,
                        the_window,
                        right.wrapping_sub(left),
                        bottom.wrapping_sub(top),
                        true,
                    );
                    if front_flag {
                        self.activate_as_front_window(bus, the_window);
                    }
                    let port_rect = self.window_port_rect(bus, the_window);
                    self.invalidate_window_rect(bus, the_window, port_rect);
                    self.arm_window_def_geometry(
                        cpu,
                        bus,
                        the_window,
                        WindowDefinitionEvent::Resize,
                    );
                }
                Ok(())
            }

            // TrackBox ($A83B)
            // FUNCTION TrackBox(theWindow: WindowPtr; thePt: Point; partCode: INTEGER): BOOLEAN;
            // Inside Macintosh Volume IV, IV-66
            // Stack: SP+0: partCode(2), SP+2: thePt(4), SP+6: theWindow(4). Result at SP+10. Pop 10.
            (true, 0x03B) => {
                if let Some(mut tracking) = self.zoom_box_tracking.take() {
                    let (down, mouse) = self.poll_window_tracking(bus);
                    let inside = Self::point_in_rect(mouse.0, mouse.1, tracking.hit_rect);
                    if tracking.highlighted != (down && inside) {
                        self.toggle_title_box_highlight(bus, tracking.highlight_rect);
                        tracking.highlighted = down && inside;
                    }
                    if down {
                        cpu.write_reg(Register::A7, tracking.stack_ptr);
                        self.zoom_box_tracking = Some(tracking);
                        return Some(Ok(()));
                    }
                    bus.write_word(tracking.stack_ptr + 10, if inside { 0x0100 } else { 0 });
                    cpu.write_reg(Register::A7, tracking.stack_ptr + 10);
                    return Some(Ok(()));
                }

                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp + 6);
                let initial_point = (bus.read_word(sp + 2) as i16, bus.read_word(sp + 4) as i16);
                let Some(hit_rect) = self.standard_zoom_rect(bus, the_window) else {
                    bus.write_word(sp + 10, 0);
                    cpu.write_reg(Register::A7, sp + 10);
                    return Some(Ok(()));
                };

                if !Self::point_in_rect(initial_point.0, initial_point.1, hit_rect)
                    || !self.window_tracking_button_down(bus)
                {
                    bus.write_word(
                        sp + 10,
                        if Self::point_in_rect(initial_point.0, initial_point.1, hit_rect) {
                            0x0100
                        } else {
                            0
                        },
                    );
                    cpu.write_reg(Register::A7, sp + 10);
                    return Some(Ok(()));
                }

                // Track the full control column, but invert only the visible glyph.
                let (top, left, _, right) = self.window_global_port_rect(bus, the_window);
                let menu = bus.read_word(crate::memory::globals::addr::MBAR_HEIGHT) as i16;
                let (y, _, start, end) = Self::title_box_geometry(top, left, menu);
                let highlight_rect = (
                    y.max(start),
                    right.saturating_sub(13).max(left),
                    y.saturating_add(11).min(end),
                    right.saturating_sub(2),
                );
                let mouse = self.window_tracking_mouse_pos(bus);
                let highlighted = Self::point_in_rect(mouse.0, mouse.1, hit_rect);
                if highlighted {
                    self.toggle_title_box_highlight(bus, highlight_rect);
                }
                self.zoom_box_tracking = Some(super::dispatch::ZoomBoxTrackingState {
                    highlight_rect,
                    highlighted,
                    _window_ptr: the_window,
                    stack_ptr: sp,
                    hit_rect,
                });
                cpu.write_reg(Register::A7, sp);
                Ok(())
            }

            // SetWinColor ($AA41)
            // PROCEDURE SetWinColor(theWindow: WindowPtr; newColorTable: WCTabHandle);
            // Macintosh Toolbox Essentials (1992), pp. 4-114..4-115.
            // SetWinColor ($AA41): Updates the window's existing AuxWin
            // record in place, applies the WCTab via apply_window_color_table,
            // and queues an update event so the window is redrawn in its new
            // colors. BasiliskII/System 7.5.3 already gives fresh windows an
            // AuxWin record, so SetWinColor rewrites `awCTable` instead of
            // allocating the first aux record lazily.
            (true, 0x241) => {
                let sp = cpu.read_reg(Register::A7);
                // Pascal stack order in this trap surface: 2nd parameter at
                // SP, 1st parameter at SP+4.
                let color_table = bus.read_long(sp);
                let the_window = bus.read_long(sp + 4);
                if the_window != 0 && color_table != 0 {
                    self.ensure_window_aux_record(bus, the_window, color_table);
                    self.apply_window_color_table(bus, the_window, color_table);
                    self.queue_window_update_event(the_window);
                }
                cpu.write_reg(Register::A7, sp + 8);
                Ok(())
            }

            // GetAuxWin ($AA42)
            // FUNCTION GetAuxWin(theWindow: WindowPtr; VAR awCTable: AuxWinHandle): BOOLEAN;
            // Macintosh Toolbox Essentials (1992), p. 4-115.
            // GetAuxWin ($AA42): Returns the tracked AuxWinHandle for fresh
            // windows created through NewWindow/NewCWindow/GetNewWindow/
            // GetNewCWindow. BasiliskII/System 7.5.3 returns TRUE with a
            // non-NIL AuxWin record for freshly created windows, so Systemless
            // mirrors that caller-observable contract for tracked windows.
            (true, 0x242) => {
                let sp = cpu.read_reg(Register::A7);
                let the_window = bus.read_long(sp + 4);
                let aux_ptr = bus.read_long(sp);
                let aux_handle = match self.window_aux_records.get(&the_window).copied() {
                    Some(handle) => handle,
                    None => self.native_dialog_aux_record(bus, the_window),
                };
                if aux_ptr != 0 {
                    bus.write_long(aux_ptr, aux_handle);
                }
                bus.write_word(sp + 8, if aux_handle != 0 { 0x0100 } else { 0 });
                cpu.write_reg(Register::A7, sp + 8);
                Ok(())
            }

            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod definition_tests;

/// Offset (vertical, horizontal) that centres `structure` over `main`, both
/// (top, left, bottom, right), or `None` when `structure` already lies inside
/// `main`, is too large to fit inside it, or the move does not fit in QuickDraw
/// coordinates. Arithmetic is in `i32`, because a rectangle's width or height
/// can exceed `i16::MAX`.
pub(crate) fn centring_offset(
    structure: (i16, i16, i16, i16),
    main: (i16, i16, i16, i16),
) -> Option<(i16, i16)> {
    let widen = |(top, left, bottom, right): (i16, i16, i16, i16)| {
        (
            i32::from(top),
            i32::from(left),
            i32::from(bottom),
            i32::from(right),
        )
    };
    let (top, left, bottom, right) = widen(structure);
    let (main_top, main_left, main_bottom, main_right) = widen(main);
    if bottom <= top || right <= left || main_bottom <= main_top || main_right <= main_left {
        return None;
    }
    let inside =
        top >= main_top && left >= main_left && bottom <= main_bottom && right <= main_right;
    let fits = bottom - top <= main_bottom - main_top && right - left <= main_right - main_left;
    if inside || !fits {
        return None;
    }
    let dv = (main_top + main_bottom) / 2 - (top + bottom) / 2;
    let dh = (main_left + main_right) / 2 - (left + right) / 2;
    // The moved rectangle must itself be a valid QuickDraw rectangle.
    let in_range = |value: i32| i16::try_from(value).is_ok();
    if !(in_range(top + dv) && in_range(bottom + dv) && in_range(left + dh) && in_range(right + dh))
    {
        return None;
    }
    Some((i16::try_from(dv).ok()?, i16::try_from(dh).ok()?))
}
