//! PowerPC loaded application input snapshot, event queue, and cursor state
//! methods on [`PpcLoadedApp`].

use super::*;
use crate::memory::globals::addr;

/// Apply a pending absolute cursor warp the way the cursor VBL task does.
///
/// Classic code moves the cursor by storing a point in RawMouse and MTemp and
/// then copying CrsrCouple into CrsrNew; the next cursor maintenance pass
/// publishes MTemp as RawMouse and Mouse and clears CrsrNew. Apple Technical
/// Note DV520, "How the Macintosh mouse/cursor mechanism works"; Inside
/// Macintosh Volume V (1986), V-365. Returns whether a warp was applied.
pub(crate) fn ppc_apply_pending_cursor_warp(memory: &mut PpcSectionMem) -> bool {
    if memory.read_u8(addr::CRSR_NEW).unwrap_or(0) == 0 {
        return false;
    }
    let Some(point) = memory.read_u32_be(addr::M_TEMP) else {
        return false;
    };
    let _ = memory.write_u32_be(addr::MOUSE_LOC, point);
    let _ = memory.write_u32_be(addr::MOUSE_LOC2, point);
    let _ = memory.write_u8(addr::CRSR_NEW, 0);
    true
}

impl PpcLoadedApp {
    pub(crate) fn rebase_physical_mouse_position(&mut self, position: (i16, i16)) {
        self.input.mouse_v = position.0;
        self.input.mouse_h = position.1;
        self.process_input.set_mouse_position(position);
    }

    pub fn set_input_snapshot(&mut self, input: PpcInputSnapshot) {
        self.mirror_input_low_memory(input);
        self.input = input;
        self.process_input.set_key_map_snapshot(input.key_map);
        self.process_input
            .set_mouse_state((input.mouse_v, input.mouse_h), input.mouse_button);
    }

    pub(crate) fn mirror_input_low_memory(&mut self, input: PpcInputSnapshot) {
        // Native mouse and keyboard drivers mirror the current device state
        // into low memory. PowerPC applications may poll these globals
        // directly instead of calling Button, GetMouse, or GetKeys.
        let _ = self
            .memory
            .write_u8(addr::MB_STATE, if input.mouse_button { 0x00 } else { 0x80 });
        let _ = self.memory.write_bytes(addr::KEY_MAP_LM, &input.key_map);
        for point_addr in [addr::M_TEMP, addr::MOUSE_LOC, addr::MOUSE_LOC2] {
            let _ = self.memory.write_u16_be(point_addr, input.mouse_v as u16);
            let _ = self
                .memory
                .write_u16_be(point_addr + 2, input.mouse_h as u16);
        }
        if let Some(records) = self.process_input.cursor_device_records() {
            let _ = self.memory.write_bytes(
                records.data + 8,
                &crate::cursor_manager::cursor_device_position_bytes((
                    input.mouse_v,
                    input.mouse_h,
                )),
            );
            let _ = self
                .memory
                .write_u8(records.data + 21, u8::from(input.mouse_button));
            let _ = self
                .memory
                .write_u8(records.device + 27, u8::from(input.mouse_button));
        }
    }

    pub(crate) fn current_input_snapshot(&self) -> PpcInputSnapshot {
        let key_map = self.process_input.key_map_snapshot();
        let ((mouse_v, mouse_h), mouse_button) = self.process_input.mouse_state_snapshot();
        PpcInputSnapshot {
            key_map,
            mouse_button,
            mouse_v,
            mouse_h,
        }
    }

    pub fn set_event_queue<I>(&mut self, events: I)
    where
        I: IntoIterator<Item = PpcQueuedEvent>,
    {
        self.event_queue.clear();
        self.event_queue.extend(events);
    }

    #[cfg(test)]
    pub(crate) fn event_queue(&self) -> &SharedProcessEventQueue {
        &self.event_queue
    }

    pub fn cursor_level(&self) -> i16 {
        self.cursor_state.level()
    }

    pub fn cursor_data(&self) -> Option<([u8; 32], [u8; 32], i16, i16)> {
        self.cursor_state.mono_parts()
    }
}
