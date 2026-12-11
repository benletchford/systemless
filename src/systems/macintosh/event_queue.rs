//! Architecture-neutral ownership for Event Manager queue and redraw state.

use std::borrow::Borrow;
use std::collections::VecDeque;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_EVENT_QUEUE_VERSION: AtomicU64 = AtomicU64::new(1);

#[inline]
fn next_event_queue_version() -> u64 {
    NEXT_EVENT_QUEUE_VERSION.fetch_add(1, Ordering::Relaxed)
}

/// A queued Mac event (mouseDown, mouseUp, keyDown, etc.).
///
/// The Operating System Event Manager owns one queue, and `EventRecord.where`
/// uses global coordinates. Inside Macintosh Volume I, I-244 and I-259.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueuedEvent {
    /// Event type (1=mouseDown, 2=mouseUp, 3=keyDown, etc.).
    pub what: u16,
    /// Event message (key code for key events, window ptr for activate, etc.).
    pub message: u32,
    /// Guest tick when the event was posted. Retrieval must not rewrite this
    /// timestamp; EventRecord.when is the posting time on classic Mac OS.
    pub when: u32,
    /// Mouse location at event time, in global Macintosh coordinates.
    pub where_v: i16,
    pub where_h: i16,
    /// Modifier flags.
    pub modifiers: u16,
}

/// The event to deliver once priority has chosen `chosen`: an autoKey is
/// generated only while its key is down, so it can never follow that key's
/// keyUp (Macintosh Toolbox Essentials, p. 2-38). One posted at the tick it
/// fell due, before the release, is still delivered, but ahead of the keyUp
/// its lower priority would put it behind; otherwise the application sees the
/// key pressed again after the release. `deliverable` is the caller's mask
/// test.
pub(crate) fn autokey_before_its_keyup(
    events: impl IntoIterator<Item = impl Borrow<QueuedEvent>>,
    chosen: usize,
    deliverable: impl Fn(u16) -> bool,
) -> usize {
    const KEY_UP: u16 = 4;
    const AUTO_KEY: u16 = 5;
    let mut earlier_auto_keys = Vec::new();
    for (index, event) in events.into_iter().enumerate() {
        let event = event.borrow();
        if index == chosen {
            if event.what != KEY_UP {
                return chosen;
            }
            return earlier_auto_keys
                .into_iter()
                .find(|&(_, message): &(usize, u32)| message & 0xFF00 == event.message & 0xFF00)
                .map_or(chosen, |(index, _)| index);
        }
        if event.what == AUTO_KEY && deliverable(AUTO_KEY) {
            earlier_auto_keys.push((index, event.message));
        }
    }
    chosen
}

/// Removes the event at `index` and, if it is a `keyUp`, retires any earlier
/// queued `autoKey` events for the same virtual key code. Called only when an
/// event is consumed (never when peeking), so a `keyUp`-only poll followed by
/// a broader poll cannot deliver a stale repeat after the release. Repeats for
/// other keys and events queued after the `keyUp` survive.
pub(crate) fn remove_event_and_retire_earlier_autokeys(
    queue: &mut VecDeque<QueuedEvent>,
    index: usize,
) -> Option<QueuedEvent> {
    const KEY_UP: u16 = 4;
    const AUTO_KEY: u16 = 5;
    let event = queue.remove(index)?;
    if event.what == KEY_UP {
        let key_code = event.message & 0xFF00;
        for earlier in (0..index).rev() {
            if queue[earlier].what == AUTO_KEY && (queue[earlier].message & 0xFF00) == key_code {
                queue.remove(earlier);
            }
        }
    }
    Some(event)
}

/// Architecture-neutral semantic copy of the EventRecord most recently
/// exposed to guest code. Keeping the full-width message and posting tick
/// here lets 68K and PowerPC showcase probes assert identical behavior
/// without reading ABI-specific guest memory layouts.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EventRecordSnapshot {
    pub what: u16,
    pub message: u32,
    pub when: u32,
    pub where_v: i16,
    pub where_h: i16,
    pub modifiers: u16,
}

/// Result from one Event Manager queue probe call.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EventProbeResult {
    pub available: bool,
    pub record: EventRecordSnapshot,
}

/// Architecture-neutral results from the Event Manager queue probe used by
/// the showcase. Each optional value records the most recent call of that
/// kind, preserving the returned event type even after a later call consumes
/// the queue entry.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EventQueueProbeSnapshot {
    pub post_result: Option<i16>,
    pub event_avail: Option<EventProbeResult>,
    pub os_event_avail: Option<EventProbeResult>,
    pub get_os_event: Option<EventProbeResult>,
}

/// Architecture-neutral Event Manager state exposed by deterministic fixture
/// runners. This is intentionally semantic: callers can assert queue order,
/// live input, lifecycle delivery, and cursor state on either CPU adapter.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct EventManagerSnapshot {
    pub last_record: Option<EventRecordSnapshot>,
    pub queue_probe: EventQueueProbeSnapshot,
    pub queue_len: usize,
    pub queued_event_types: Vec<u16>,
    pub mouse_position: (i16, i16),
    pub mouse_button: bool,
    pub button_result: Option<bool>,
    pub still_down_result: Option<bool>,
    pub wait_mouse_up_result: Option<bool>,
    pub key_map: [u8; 16],
    pub lifecycle_activation_seen: bool,
    pub lifecycle_update_seen: bool,
    pub cursor_visible: bool,
    pub cursor_level: i16,
}

/// Architecture-neutral Event Manager state. It owns the OS event queue and the
/// menu-bar-invalid bit consumed during Toolbox event scans.
#[derive(Debug)]
pub struct EventQueue {
    events: VecDeque<QueuedEvent>,
    menu_bar_invalid: bool,
    events_version: u64,
}

impl Default for EventQueue {
    fn default() -> Self {
        Self {
            events: VecDeque::new(),
            menu_bar_invalid: false,
            events_version: next_event_queue_version(),
        }
    }
}

impl Clone for EventQueue {
    fn clone(&self) -> Self {
        Self {
            events: self.events.clone(),
            menu_bar_invalid: self.menu_bar_invalid,
            events_version: next_event_queue_version(),
        }
    }
}

impl PartialEq for EventQueue {
    fn eq(&self, other: &Self) -> bool {
        self.events == other.events && self.menu_bar_invalid == other.menu_bar_invalid
    }
}

impl Eq for EventQueue {}

impl EventQueue {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::default()
    }

    #[inline]
    pub(crate) fn events_version(&self) -> u64 {
        self.events_version
    }

    pub(crate) fn is_pristine(&self) -> bool {
        self.events.is_empty() && !self.menu_bar_invalid
    }

    /// Mark the menu bar for one deferred redraw by the Toolbox Event
    /// Manager. Repeated invalidations coalesce until the next event scan.
    /// Macintosh Toolbox Essentials (1992), pp. 3-93 and 3-114.
    pub fn invalidate_menu_bar(&mut self) {
        self.menu_bar_invalid = true;
    }

    /// Consume the deferred menu-bar redraw request at an event scan.
    pub fn take_menu_bar_invalidation(&mut self) -> bool {
        std::mem::take(&mut self.menu_bar_invalid)
    }

    #[allow(dead_code)]
    pub fn menu_bar_is_invalid(&self) -> bool {
        self.menu_bar_invalid
    }

    /// Merge another detached queue into this one by preserving all existing events,
    /// appending the other queue's events, and OR-ing their menu bar invalidation flags.
    pub fn merge(&mut self, mut other: Self) {
        if other.take_menu_bar_invalidation() {
            self.invalidate_menu_bar();
        }
        if !other.events.is_empty() {
            self.events_version = next_event_queue_version();
            self.events.append(&mut other.events);
        }
    }
}

impl Deref for EventQueue {
    type Target = VecDeque<QueuedEvent>;

    fn deref(&self) -> &Self::Target {
        &self.events
    }
}

impl DerefMut for EventQueue {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.events_version = next_event_queue_version();
        &mut self.events
    }
}

impl FromIterator<QueuedEvent> for EventQueue {
    fn from_iter<T: IntoIterator<Item = QueuedEvent>>(iter: T) -> Self {
        Self {
            events: iter.into_iter().collect(),
            menu_bar_invalid: false,
            events_version: next_event_queue_version(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clone_is_a_detached_snapshot() {
        let mut live = EventQueue::default();
        live.push_back(QueuedEvent {
            what: 3,
            message: 0x1122_3344,
            when: 0,
            where_v: 10,
            where_h: 20,
            modifiers: 0x0100,
        });

        let mut snapshot = live.clone();
        snapshot.front_mut().unwrap().message = 0x5566_7788;
        snapshot.invalidate_menu_bar();

        assert_eq!(live.front().unwrap().message, 0x1122_3344);
        assert_eq!(snapshot.front().unwrap().message, 0x5566_7788);
        assert!(!live.menu_bar_is_invalid());
        assert!(snapshot.menu_bar_is_invalid());
    }

    #[test]
    fn repeated_menu_bar_invalidations_coalesce_until_consumed() {
        let mut queue = EventQueue::default();

        queue.invalidate_menu_bar();
        queue.invalidate_menu_bar();

        assert!(queue.take_menu_bar_invalidation());
        assert!(!queue.take_menu_bar_invalidation());
    }

    #[test]
    fn queue_ordering_and_mutations_are_preserved() {
        let mut queue = EventQueue::default();
        queue.push_back(QueuedEvent {
            what: 1,
            message: 0x100,
            when: 0,
            where_v: 1,
            where_h: 2,
            modifiers: 0,
        });
        queue.push_back(QueuedEvent {
            what: 2,
            message: 0x200,
            when: 0,
            where_v: 3,
            where_h: 4,
            modifiers: 0,
        });

        assert_eq!(queue.len(), 2);
        assert_eq!(queue.pop_front().map(|e| e.message), Some(0x100));
        assert_eq!(queue.pop_front().map(|e| e.message), Some(0x200));
        assert!(queue.is_empty());
    }

    #[test]
    fn merge_preserves_order_and_combines_invalidation() {
        let mut target = EventQueue::default();
        target.push_back(QueuedEvent {
            what: 1,
            message: 0x111,
            when: 0,
            where_v: 1,
            where_h: 2,
            modifiers: 0,
        });

        let mut source = EventQueue::default();
        source.push_back(QueuedEvent {
            what: 2,
            message: 0x222,
            when: 0,
            where_v: 3,
            where_h: 4,
            modifiers: 0,
        });
        source.invalidate_menu_bar();

        assert!(!target.menu_bar_is_invalid());
        assert!(source.menu_bar_is_invalid());

        target.merge(source);

        assert_eq!(target.len(), 2);
        assert_eq!(target[0].message, 0x111);
        assert_eq!(target[1].message, 0x222);
        assert!(target.menu_bar_is_invalid());
    }
}
