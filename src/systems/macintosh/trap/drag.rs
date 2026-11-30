//! Drag Manager (`_DragDispatch`, `$ABED`) 68K adapter.
//!
//! The routine number arrives in D0 (Drag.h glue `MOVEQ #n,D0; _DragDispatch`)
//! and each routine takes a Pascal frame: the last argument is at SP and the
//! OSErr (or Boolean) result sits just above the arguments. Drag records,
//! items, flavors and handlers live in the process [`DragManager`](crate::systems::macintosh::drag_manager::DragManager) shared with
//! the PowerPC DragLib imports. There is no interactive drag tracking yet:
//! TrackDrag ends as if the user cancelled, and Gestalt still reports the
//! Drag Manager as absent so careful applications keep their own paths.
//! Contracts and results follow Mac OS 8.1 and Apple's Drag Manager
//! Reference (Drag.h).

use super::dispatch::TrapDispatcher;
use crate::cpu::{CpuOps, Register};
use crate::drag_manager::{DragFlavor, DragHandler, DragHandlerKind, BAD_DRAG_FLAVOR_ERR};
use crate::error::Result;
use crate::memory::{MacMemoryBus, MemoryBus};

const PARAM_ERR: i16 = -50;
const MEM_FULL_ERR: i16 = -108;
const USER_CANCELED_ERR: i16 = -128;
/// SetDragImage's result on Mac OS 8.1 when no translucent drag image can be
/// shown.
const DRAG_IMAGE_UNSUPPORTED_ERR: i16 = -1858;

enum DragResult {
    /// OSErr stored in the result slot and D0.
    Status(i16),
    /// Pascal Boolean stored in the result slot.
    Boolean(bool),
}

impl TrapDispatcher {
    pub(crate) fn dispatch_drag_manager<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
    ) -> Result<()> {
        let selector = cpu.read_reg(Register::D0) as u16;
        let sp = cpu.read_reg(Register::A7);
        let long = |offset: u32| bus.read_long(sp + offset);
        let word = |offset: u32| bus.read_word(sp + offset);
        let manager = self.drag_manager.shared_handle();

        let (argument_bytes, result): (u32, DragResult) = match selector {
            // InstallTrackingHandler / InstallReceiveHandler(handler, window, refCon)
            1 | 2 => {
                let handler = DragHandler {
                    kind: if selector == 1 {
                        DragHandlerKind::Tracking
                    } else {
                        DragHandlerKind::Receive
                    },
                    window: long(4),
                    procedure: long(8),
                    refcon: long(0),
                    rtoc: 0,
                };
                (12, status(manager.with_mut(|state| state.install_handler(handler))))
            }
            // RemoveTrackingHandler / RemoveReceiveHandler(handler, window)
            3 | 4 => {
                let kind = if selector == 3 {
                    DragHandlerKind::Tracking
                } else {
                    DragHandlerKind::Receive
                };
                let (window, procedure) = (long(0), long(4));
                (8, status(manager.with_mut(|state| state.remove_handler(kind, window, procedure))))
            }
            // NewDrag(VAR theDrag)
            5 => {
                let output = long(0);
                let result = manager.with_mut(|state| state.new_drag()).map(|reference| {
                    if output != 0 {
                        bus.write_long(output, reference);
                    }
                });
                (4, status(result))
            }
            // DisposeDrag(theDrag)
            6 => {
                let drag = long(0);
                (4, status(manager.with_mut(|state| state.dispose(drag))))
            }
            // AddDragItemFlavor(theDrag, itemRef, type, dataPtr, dataSize, flags)
            7 => {
                let (flags, size, data_ptr) = (long(0), long(4) as i32, long(8));
                let (flavor_type, item, drag) = (long(12), long(16), long(20));
                let result = if data_ptr != 0 && size < 0 {
                    Err(PARAM_ERR)
                } else {
                    let data = (data_ptr != 0).then(|| bus.read_bytes(data_ptr, size as usize));
                    let flavor = DragFlavor {
                        flavor_type,
                        flags,
                        data,
                    };
                    manager.with_mut(|state| state.get_mut(drag)?.add_flavor(item, flavor))
                };
                (24, status(result))
            }
            // SetDragItemFlavorData(theDrag, itemRef, type, dataPtr, dataSize, dataOffset)
            9 => {
                let (offset, size, data_ptr) = (long(0) as usize, long(4) as i32, long(8));
                let (flavor_type, item, drag) = (long(12), long(16), long(20));
                let bytes = if data_ptr != 0 && size > 0 {
                    bus.read_bytes(data_ptr, size as usize)
                } else {
                    Vec::new()
                };
                let result = manager.with_mut(|state| {
                    let flavor = state
                        .get_mut(drag)?
                        .item_mut(item)?
                        .flavors
                        .iter_mut()
                        .find(|flavor| flavor.flavor_type == flavor_type)
                        .ok_or(BAD_DRAG_FLAVOR_ERR)?;
                    let data = flavor.data.get_or_insert_with(Vec::new);
                    let end = offset.saturating_add(bytes.len());
                    if data.len() < end {
                        data.resize(end, 0);
                    }
                    data[offset..end].copy_from_slice(&bytes);
                    Ok(())
                });
                (24, status(result))
            }
            // SetDragSendProc / SetDragInputProc / SetDragDrawingProc(theDrag, proc, refCon)
            10..=12 => {
                let drag = long(8);
                (12, status(manager.with_ref(|state| state.get(drag).map(|_| ()))))
            }
            // TrackDrag(theDrag, theEvent, theRegion): no interactive tracking,
            // so the drag ends as if cancelled.
            13 => {
                let drag = long(8);
                let result = manager.with_ref(|state| state.get(drag).map(|_| ()));
                (12, status(result.and(Err(USER_CANCELED_ERR))))
            }
            // CountDragItems(theDrag, VAR numItems: UInt16)
            14 => {
                let (output, drag) = (long(0), long(4));
                let result = manager.with_ref(|state| state.get(drag).map(|record| record.items.len()));
                (8, status(result.map(|count| write_word(bus, output, count as u16))))
            }
            // GetDragItemReferenceNumber(theDrag, index: UInt16, VAR itemRef)
            15 => {
                let (output, index, drag) = (long(0), word(4), long(6));
                let result = manager.with_ref(|state| {
                    let record = state.get(drag)?;
                    index
                        .checked_sub(1)
                        .and_then(|index| record.items.get(usize::from(index)))
                        .map(|item| item.reference)
                        .ok_or(crate::drag_manager::BAD_DRAG_ITEM_ERR)
                });
                (10, status(result.map(|reference| write_long(bus, output, reference))))
            }
            // CountDragItemFlavors(theDrag, itemRef, VAR numFlavors: UInt16)
            16 => {
                let (output, item, drag) = (long(0), long(4), long(8));
                let result = manager
                    .with_ref(|state| state.get(drag)?.item(item).map(|item| item.flavors.len()));
                (12, status(result.map(|count| write_word(bus, output, count as u16))))
            }
            // GetFlavorType(theDrag, itemRef, index: UInt16, VAR type)
            17 => {
                let (output, index, item, drag) = (long(0), word(4), long(6), long(10));
                let result = manager.with_ref(|state| {
                    let item = state.get(drag)?.item(item)?;
                    index
                        .checked_sub(1)
                        .and_then(|index| item.flavors.get(usize::from(index)))
                        .map(|flavor| flavor.flavor_type)
                        .ok_or(BAD_DRAG_FLAVOR_ERR)
                });
                // Mac OS 8.1 clears the output when the index is out of range.
                write_long(bus, output, *result.as_ref().unwrap_or(&0));
                (14, status(result.map(|_| ())))
            }
            // GetFlavorFlags / GetFlavorDataSize(theDrag, itemRef, type, VAR value)
            18 | 19 => {
                let (output, flavor_type, item, drag) = (long(0), long(4), long(8), long(12));
                let result = manager.with_ref(|state| {
                    let flavor = state.get(drag)?.flavor(item, flavor_type)?;
                    if selector == 18 {
                        Ok(flavor.flags)
                    } else {
                        flavor
                            .data
                            .as_ref()
                            .map(|data| data.len() as u32)
                            .ok_or(crate::drag_manager::CANT_GET_FLAVOR_ERR)
                    }
                });
                (16, status(result.map(|value| write_long(bus, output, value))))
            }
            // GetFlavorData(theDrag, itemRef, type, dataPtr, VAR dataSize, dataOffset)
            20 => {
                let (offset, size_ptr, data_ptr) = (long(0) as usize, long(4), long(8));
                let (flavor_type, item, drag) = (long(12), long(16), long(20));
                let capacity = if size_ptr != 0 {
                    bus.read_long(size_ptr) as usize
                } else {
                    0
                };
                let result = manager.with_ref(|state| {
                    state
                        .get(drag)?
                        .flavor_data(item, flavor_type, offset, capacity)
                        .map(<[u8]>::to_vec)
                });
                let result = result.map(|bytes| {
                    if data_ptr != 0 {
                        bus.write_bytes(data_ptr, &bytes);
                    }
                    write_long(bus, size_ptr, bytes.len() as u32);
                });
                (24, status(result))
            }
            // GetDragItemBounds(theDrag, itemRef, VAR itemBounds)
            21 => {
                let (output, item, drag) = (long(0), long(4), long(8));
                let result = manager.with_ref(|state| state.get(drag)?.item_bounds(item));
                let result = result.map(|(top, left, bottom, right)| {
                    if output != 0 {
                        for (index, value) in [top, left, bottom, right].into_iter().enumerate() {
                            bus.write_word(output + index as u32 * 2, value as u16);
                        }
                    }
                });
                (12, status(result))
            }
            // SetDragItemBounds(theDrag, itemRef, itemBounds)
            22 => {
                let (rect, item, drag) = (long(0), long(4), long(8));
                let bounds = (rect != 0).then(|| {
                    let read = |index: u32| bus.read_word(rect + index * 2) as i16;
                    (read(0), read(1), read(2), read(3))
                });
                let result = match bounds {
                    None => Err(PARAM_ERR),
                    Some(bounds) => manager.with_mut(|state| {
                        state.get_mut(drag)?.item_mut(item)?.bounds = Some(bounds);
                        Ok(())
                    }),
                };
                (12, status(result))
            }
            // GetDropLocation(theDrag, VAR dropLocation: AEDesc): no drop has
            // happened, so the location is a null descriptor.
            23 => {
                let (output, drag) = (long(0), long(4));
                let result = manager.with_ref(|state| state.get(drag).map(|record| record.drop_location));
                let result = result.map(|location| {
                    let (descriptor_type, data_handle) =
                        location.unwrap_or((u32::from_be_bytes(*b"null"), 0));
                    // The caller receives its own copy of the descriptor's
                    // data, as AEDuplicateDesc would make.
                    let data_handle = self.duplicate_classic_handle(bus, data_handle);
                    if output != 0 {
                        bus.write_long(output, descriptor_type);
                        bus.write_long(output + 4, data_handle);
                    }
                });
                (8, status(result))
            }
            // SetDropLocation(theDrag, dropLocation)
            24 => {
                let (location, drag) = (long(0), long(4));
                let descriptor = if location != 0 {
                    (bus.read_long(location), bus.read_long(location + 4))
                } else {
                    (u32::from_be_bytes(*b"null"), 0)
                };
                let result = manager.with_mut(|state| {
                    state.get_mut(drag)?.drop_location = Some(descriptor);
                    Ok(())
                });
                (8, status(result))
            }
            // GetDragAttributes(theDrag, VAR flags)
            25 => {
                let (output, drag) = (long(0), long(4));
                let result = manager.with_ref(|state| state.get(drag).map(|record| record.attributes));
                (8, status(result.map(|flags| write_long(bus, output, flags))))
            }
            // GetDragMouse(theDrag, VAR mouse, VAR pinnedMouse)
            26 => {
                let (pinned, mouse, drag) = (long(0), long(4), long(8));
                // No drag is being tracked, so the live mouse is the origin of
                // the record; the pinned location is what SetDragMouse set.
                let result = manager.with_ref(|state| {
                    state
                        .get(drag)
                        .map(|record| (record.mouse, record.pinned_mouse.unwrap_or(record.mouse)))
                });
                let result = result.map(|(live, pinned_point)| {
                    write_point(bus, mouse, live);
                    write_point(bus, pinned, pinned_point);
                });
                (12, status(result))
            }
            // SetDragMouse(theDrag, pinnedMouse: Point)
            27 => {
                let (point, drag) = ((word(0) as i16, word(2) as i16), long(4));
                let result = manager.with_mut(|state| {
                    state.get_mut(drag)?.pinned_mouse = Some(point);
                    Ok(())
                });
                (8, status(result))
            }
            // GetDragOrigin(theDrag, VAR initialMouse)
            28 => {
                let (output, drag) = (long(0), long(4));
                let result = manager.with_ref(|state| state.get(drag).map(|record| record.origin));
                (8, status(result.map(|origin| write_point(bus, output, origin))))
            }
            // GetDragModifiers(theDrag, VAR modifiers, VAR mouseDownModifiers,
            //   VAR mouseUpModifiers): no keys were held during the drag.
            29 => {
                let (up, down, modifiers, drag) = (long(0), long(4), long(8), long(12));
                let result = manager.with_ref(|state| state.get(drag).map(|_| ()));
                let result = result.map(|()| {
                    for output in [modifiers, down, up] {
                        write_word(bus, output, 0);
                    }
                });
                (16, status(result))
            }
            // ShowDragHilite(theDrag, hiliteFrame, inside: Boolean)
            30 => (10, DragResult::Status(0)),
            // HideDragHilite(theDrag)
            31 => (4, DragResult::Status(0)),
            // DragPreScroll(theDrag, dH, dV) / DragPostScroll(theDrag): with no
            // drag highlight showing, Mac OS 8.1 reports memFullErr.
            32 => (8, DragResult::Status(MEM_FULL_ERR)),
            33 => (4, DragResult::Status(MEM_FULL_ERR)),
            // UpdateDragHilite(theDrag, updateRgn)
            34 => (8, DragResult::Status(0)),
            // FUNCTION WaitMouseMoved(initialMouse: Point): Boolean
            // TRUE once the mouse leaves its initial point with the button
            // still down; FALSE when it is released first.
            35 => {
                let initial = (word(0) as i16, word(2) as i16);
                let moved = matches!(
                    crate::drag_manager::wait_mouse_moved(
                        initial,
                        self.input_state.mouse_position(),
                        self.input_state.mouse_button_pressed(),
                    ),
                    crate::drag_manager::MouseMoveWaitResult::Moved
                );
                (4, DragResult::Boolean(moved))
            }
            // ZoomRects(fromRect, toRect, zoomSteps, direction) and
            // ZoomRegion(region, zoomDistance, zoomSteps, direction): the
            // zooming outline animation is purely cosmetic and is skipped.
            36 | 37 => (12, DragResult::Status(0)),
            // GetDragHiliteColor(window, VAR color): the system highlight colour.
            38 => {
                let output = long(0);
                if output != 0 {
                    for index in 0..3 {
                        let component = bus.read_word(crate::memory::globals::addr::HILITE_RGB + index * 2);
                        bus.write_word(output + index * 2, component);
                    }
                }
                (8, DragResult::Status(0))
            }
            // SetDragImage(theDrag, imagePixMap, imageRgn, imageOffsetPt, theImageFlags)
            39 => (20, DragResult::Status(DRAG_IMAGE_UNSUPPORTED_ERR)),
            _ => {
                eprintln!("[DRAG] Unknown _DragDispatch routine {selector}");
                cpu.write_reg(Register::D0, PARAM_ERR as i32 as u32);
                return Ok(());
            }
        };

        let result_slot = sp + argument_bytes;
        match result {
            DragResult::Status(error) => {
                bus.write_word(result_slot, error as u16);
                cpu.write_reg(Register::D0, error as i32 as u32);
            }
            DragResult::Boolean(value) => {
                bus.write_word(result_slot, if value { 0x0100 } else { 0 });
            }
        }
        cpu.write_reg(Register::A7, result_slot);
        Ok(())
    }
}

impl TrapDispatcher {
    /// A new handle holding a copy of `handle`'s data; NIL for NIL or on
    /// failure.
    fn duplicate_classic_handle(&mut self, bus: &mut MacMemoryBus, handle: u32) -> u32 {
        if handle == 0 || bus.read_long(handle) == 0 {
            return 0;
        }
        let size = self.process_handle_size(bus, handle).unwrap_or(0);
        let bytes = bus.read_bytes(bus.read_long(handle), size as usize);
        let manager = self.process_memory_manager();
        manager.borrow_mut().attach_classic_memory_bus(bus);
        let created = manager.borrow_mut().new_classic_handle(bus, size);
        match created {
            Ok((copy, data)) => {
                bus.write_bytes(data, &bytes);
                copy
            }
            Err(_) => 0,
        }
    }
}

fn status(result: std::result::Result<(), i16>) -> DragResult {
    DragResult::Status(result.err().unwrap_or(0))
}

fn write_word(bus: &mut MacMemoryBus, address: u32, value: u16) {
    if address != 0 {
        bus.write_word(address, value);
    }
}

fn write_long(bus: &mut MacMemoryBus, address: u32, value: u32) {
    if address != 0 {
        bus.write_long(address, value);
    }
}

fn write_point(bus: &mut MacMemoryBus, address: u32, (v, h): (i16, i16)) {
    if address != 0 {
        bus.write_word(address, v as u16);
        bus.write_word(address + 2, h as u16);
    }
}

#[cfg(test)]
mod tests {
    use crate::cpu::{CpuOps, Register};
    use crate::memory::MemoryBus;
    use crate::trap::test_helpers::{setup, TEST_SP};

    fn drag_call(
        dispatcher: &mut crate::trap::dispatch::TrapDispatcher,
        cpu: &mut crate::trap::test_helpers::MockCpu,
        bus: &mut crate::memory::MacMemoryBus,
        selector: u32,
        arguments: &[u32],
    ) -> (u32, i16) {
        // Arguments are given in declaration order; Pascal pushes them left
        // to right, so the last one ends up at the stack pointer.
        let sp = TEST_SP - 4 * arguments.len() as u32;
        for (index, value) in arguments.iter().rev().enumerate() {
            bus.write_long(sp + 4 * index as u32, *value);
        }
        cpu.write_reg(Register::A7, sp);
        cpu.write_reg(Register::D0, selector);
        dispatcher.dispatch_drag_manager(cpu, bus).unwrap();
        let after = cpu.read_reg(Register::A7);
        (after, bus.read_word(after) as i16)
    }

    #[test]
    fn drag_items_flavors_and_frames_round_trip() {
        // NewDrag, AddDragItemFlavor, GetFlavorDataSize, GetFlavorData and
        // DisposeDrag pop their Pascal frames and keep the flavor bytes.
        let (mut dispatcher, mut cpu, mut bus) = setup();
        let out = 0x0030_0000;
        let (sp, error) = drag_call(&mut dispatcher, &mut cpu, &mut bus, 5, &[out]);
        assert_eq!((sp, error), (TEST_SP, 0));
        let drag = bus.read_long(out);
        assert_ne!(drag, 0);

        let data = 0x0030_0100;
        bus.write_bytes(data, b"hello");
        let text = u32::from_be_bytes(*b"TEXT");
        let (sp, error) = drag_call(&mut dispatcher, &mut cpu, &mut bus, 7, &[drag, 1, text, data, 5, 0]);
        assert_eq!((sp, error), (TEST_SP, 0));

        let size = 0x0030_0200;
        let (_, error) = drag_call(&mut dispatcher, &mut cpu, &mut bus, 19, &[drag, 1, text, size]);
        assert_eq!((error, bus.read_long(size)), (0, 5));

        let copy = 0x0030_0300;
        let (sp, error) = drag_call(&mut dispatcher, &mut cpu, &mut bus, 20, &[drag, 1, text, copy, size, 0]);
        assert_eq!((sp, error), (TEST_SP, 0));
        assert_eq!(bus.read_bytes(copy, 5), b"hello".to_vec());

        let (sp, error) = drag_call(&mut dispatcher, &mut cpu, &mut bus, 6, &[drag]);
        assert_eq!((sp, error), (TEST_SP, 0));
        let (_, error) = drag_call(&mut dispatcher, &mut cpu, &mut bus, 6, &[drag]);
        assert_eq!(error, crate::drag_manager::BAD_DRAG_REF_ERR);
    }

    #[test]
    fn wait_mouse_moved_and_zoom_rects_pop_their_frames() {
        let (mut dispatcher, mut cpu, mut bus) = setup();
        // WaitMouseMoved(initialMouse) with the button up: FALSE.
        let (sp, result) = drag_call(&mut dispatcher, &mut cpu, &mut bus, 35, &[0x0010_0010]);
        assert_eq!((sp, result), (TEST_SP, 0));
        // ZoomRects(fromRect, toRect, zoomSteps, direction): steps and
        // direction are words, packed here as one long.
        let (sp, result) = drag_call(&mut dispatcher, &mut cpu, &mut bus, 36, &[0x0030_0000, 0x0030_0008, 0x0004_0000]);
        assert_eq!((sp, result), (TEST_SP, 0));
    }
}
