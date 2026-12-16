//! Architecture-neutral Control Manager records and list operations.

/// Split a standard-CDEF procID into its control kind and `useWFont` flag.
/// Adding `useWFont` (8) to pushButProc (0), checkBoxProc (1) or
/// radioButProc (2) keeps the control kind and only draws the title in the
/// owning window's font rather than the system font. Inside Macintosh
/// Volume I (1985), Control Manager, "Controls and Windows"; MPW Universal
/// Headers `Controls.h` kControlUsesOwningWindowsFontVariant = 1 << 3.
pub(crate) fn standard_control_kind(proc_id: i16) -> (i16, bool) {
    const USE_W_FONT: i16 = 8;
    if matches!(proc_id, 8..=10) {
        (proc_id - USE_W_FONT, true)
    } else {
        (proc_id, false)
    }
}

/// Accept a global start point from legacy callers only when it is exactly
/// the live, held mouse over a standard button. Correct local points retain
/// their ordinary meaning. Executor ctlMouse.cpp documents a GetMouse fallback
/// for this calling pattern; this narrower form cannot accept an arbitrary miss.
pub(crate) fn standard_button_tracking_start_point(
    rect: (i16, i16, i16, i16),
    start: (i16, i16),
    live_global: (i16, i16),
    owner_origin: (i16, i16),
    button_down: bool,
    proc_id: i16,
) -> (i16, i16) {
    if !button_down || !matches!(proc_id & 0x0fff, 0 | 1 | 2) {
        return start;
    }
    live_control_tracking_start_point(rect, start, live_global, owner_origin)
}

/// Guard the legacy global-point fallback before the caller performs its
/// control-specific hit test. This does not determine a custom control's part.
///
/// The mouse need not still be held. Monkey Shines plays its click sound
/// synchronously between FindControl and TrackControl, then passes the
/// event's global `where` as startPt, so a short click has already been
/// released when TrackControl starts. The mouse then rests where it went up,
/// and a start point exactly equal to it is still the event's global location
/// rather than an arbitrary miss.
pub(crate) fn live_control_tracking_start_point(
    rect: (i16, i16, i16, i16),
    start: (i16, i16),
    live_global: (i16, i16),
    owner_origin: (i16, i16),
) -> (i16, i16) {
    let inside = |(v, h): (i16, i16)| v >= rect.0 && v < rect.2 && h >= rect.1 && h < rect.3;
    if inside(start) || start != live_global {
        return start;
    }
    let local = (
        live_global.0.wrapping_sub(owner_origin.0),
        live_global.1.wrapping_sub(owner_origin.1),
    );
    if inside(local) {
        local
    } else {
        start
    }
}

/// Tagged property associated with a ControlRef in Appearance Manager / Carbon.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessControlProperty {
    pub(crate) creator: u32,
    pub(crate) tag: u32,
    pub(crate) attributes: u32,
    pub(crate) data: Vec<u8>,
}

/// Host metadata for one guest `ControlRecord`.
///
/// The relocatable record and its window-list link remain canonical guest
/// memory. This process-owned entry retains only information that the HLE
/// cannot recover reliably from the record, including the original control
/// definition ID, pop-up definition private values, embedding hierarchy,
/// and Carbon custom properties. Inside Macintosh Volume I (1985),
/// pp. I-316--I-319 and I-328--I-333; Mac OS 8.5 Appearance Manager (1998).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessControlRecord {
    pub(crate) handle: u32,
    pub(crate) pointer: u32,
    pub(crate) proc_id: i16,
    pub(crate) popup_menu_id: i16,
    pub(crate) popup_title_width: Option<i16>,
    pub(crate) active: bool,
    pub(crate) font_style: Option<ControlFontStyle>,
    pub(crate) is_root: bool,
    pub(crate) parent: u32,
    pub(crate) sub_controls: Vec<u32>,
    pub(crate) properties: Vec<ProcessControlProperty>,
    pub(crate) color_proc: u32,
    pub(crate) control_id: (u32, i32),
    pub(crate) command_id: u32,
    pub(crate) has_focus: bool,
    pub(crate) focus_part: i16,
    pub(crate) drag_tracking_enabled: bool,
    pub(crate) native_definition_pending_init: bool,
    pub(crate) native_definition_draws: std::cell::RefCell<Vec<u64>>,
    /// Tab titles of an Appearance tab control, read from its 'tab#'
    /// resource when the control is created.
    pub(crate) tab_titles: Vec<Vec<u8>>,
}

/// The Appearance Manager style override associated with a ControlRef.
/// RGBColor components are stored in guest byte order as decoded host words.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ControlFontStyle {
    pub(crate) flags: i16,
    pub(crate) font: i16,
    pub(crate) size: i16,
    pub(crate) style: i16,
    pub(crate) mode: i16,
    pub(crate) justification: i16,
    pub(crate) foreground: [u16; 3],
    pub(crate) background: [u16; 3],
}

/// Canonical Control Manager metadata for one Macintosh process.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ProcessControlManagerState {
    records: Vec<ProcessControlRecord>,
}

impl ProcessControlManagerState {
    pub(crate) fn is_pristine(&self) -> bool {
        self.records.is_empty()
    }

    pub(crate) fn register(&mut self, handle: u32, pointer: u32, proc_id: i16, popup_menu_id: i16) {
        self.records
            .retain(|record| handle == 0 || record.handle != handle || record.pointer == pointer);
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.pointer == pointer && pointer != 0)
        {
            if handle != 0 {
                record.handle = handle;
            }
            record.proc_id = proc_id;
            record.popup_menu_id = popup_menu_id;
            return;
        }
        self.records.push(ProcessControlRecord {
            handle,
            pointer,
            proc_id,
            popup_menu_id,
            popup_title_width: None,
            active: true,
            font_style: None,
            is_root: false,
            parent: 0,
            sub_controls: Vec::new(),
            properties: Vec::new(),
            color_proc: 0,
            control_id: (0, 0),
            command_id: 0,
            has_focus: false,
            focus_part: 0,
            drag_tracking_enabled: false,
            native_definition_pending_init: false,
            native_definition_draws: Default::default(),
            tab_titles: Vec::new(),
        });
    }

    #[allow(dead_code)]
    pub(crate) fn color_proc(&self, handle: u32) -> u32 {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .map_or(0, |record| record.color_proc)
    }

    #[allow(dead_code)]
    pub(crate) fn set_color_proc(&mut self, handle: u32, proc: u32) {
        if let Some(record) = self.records.iter_mut().find(|record| record.handle == handle) {
            record.color_proc = proc;
        }
    }

    #[allow(dead_code)]
    pub(crate) fn control_id(&self, handle: u32) -> (u32, i32) {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .map_or((0, 0), |record| record.control_id)
    }

    #[allow(dead_code)]
    pub(crate) fn set_control_id(&mut self, handle: u32, signature: u32, id: i32) {
        if let Some(record) = self.records.iter_mut().find(|record| record.handle == handle) {
            record.control_id = (signature, id);
        }
    }

    #[allow(dead_code)]
    pub(crate) fn command_id(&self, handle: u32) -> u32 {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .map_or(0, |record| record.command_id)
    }

    #[allow(dead_code)]
    pub(crate) fn set_command_id(&mut self, handle: u32, command_id: u32) {
        if let Some(record) = self.records.iter_mut().find(|record| record.handle == handle) {
            record.command_id = command_id;
        }
    }

    #[allow(dead_code)]
    pub(crate) fn has_focus(&self, handle: u32) -> bool {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .is_some_and(|record| record.has_focus)
    }

    #[allow(dead_code)]
    pub(crate) fn set_has_focus(&mut self, handle: u32, focus: bool) {
        if let Some(record) = self.records.iter_mut().find(|record| record.handle == handle) {
            record.has_focus = focus;
        }
    }

    #[allow(dead_code)]
    pub(crate) fn focus_part(&self, handle: u32) -> i16 {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .map_or(0, |record| record.focus_part)
    }

    #[allow(dead_code)]
    pub(crate) fn set_focus_part(&mut self, handle: u32, part: i16) {
        if let Some(record) = self.records.iter_mut().find(|record| record.handle == handle) {
            record.focus_part = part;
            record.has_focus = part != 0;
        }
    }

    #[allow(dead_code)]
    pub(crate) fn drag_tracking_enabled(&self, handle: u32) -> bool {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .is_some_and(|record| record.drag_tracking_enabled)
    }

    #[allow(dead_code)]
    pub(crate) fn set_drag_tracking_enabled(&mut self, handle: u32, enabled: bool) {
        if let Some(record) = self.records.iter_mut().find(|record| record.handle == handle) {
            record.drag_tracking_enabled = enabled;
        }
    }

    /// Follow a ControlRecord the Memory Manager moved to `new_pointer`.
    pub(crate) fn note_record_moved(&mut self, old_pointer: u32, new_pointer: u32) {
        for record in &mut self.records {
            if record.pointer == old_pointer {
                record.pointer = new_pointer;
            }
        }
    }

    pub(crate) fn proc_id(&self, pointer: u32) -> i16 {
        self.records
            .iter()
            .find(|record| record.pointer == pointer)
            .map_or(0, |record| record.proc_id)
    }

    pub(crate) fn contains_pointer(&self, pointer: u32) -> bool {
        self.records.iter().any(|record| record.pointer == pointer)
    }

    pub(crate) fn set_font_style(&mut self, pointer: u32, style: Option<ControlFontStyle>) {
        if let Some(record) = self.records.iter_mut().find(|record| record.pointer == pointer) {
            record.font_style = style;
        }
    }

    pub(crate) fn set_proc_id(&mut self, pointer: u32, proc_id: i16) {
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.pointer == pointer)
        {
            record.proc_id = proc_id;
        } else {
            self.register(0, pointer, proc_id, 0);
        }
    }

    pub(crate) fn associate_handle(&mut self, handle: u32, pointer: u32) {
        self.records
            .retain(|record| record.handle != handle || record.pointer == pointer);
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.pointer == pointer)
        {
            record.handle = handle;
        } else {
            self.register(handle, pointer, 0, 0);
        }
    }

    pub(crate) fn set_popup_title_width(&mut self, pointer: u32, width: i16) {
        if !self.records.iter().any(|record| record.pointer == pointer) {
            self.register(0, pointer, 0, 0);
        }
        if let Some(record) = self
            .records
            .iter_mut()
            .find(|record| record.pointer == pointer)
        {
            record.popup_title_width = Some(width);
        }
    }

    pub(crate) fn popup_title_width(&self, pointer: u32, fallback: i16) -> i16 {
        self.records
            .iter()
            .find(|record| record.pointer == pointer)
            .and_then(|record| record.popup_title_width)
            .unwrap_or(fallback)
    }

    pub(crate) fn remove_pointer(&mut self, pointer: u32) {
        let handle = self
            .records
            .iter()
            .find(|record| record.pointer == pointer)
            .map_or(0, |record| record.handle);
        if handle != 0 {
            self.remove_handle(handle);
        } else {
            self.records.retain(|record| record.pointer != pointer);
        }
    }

    pub(crate) fn remove_handle(&mut self, handle: u32) {
        let parent = self.parent(handle);
        if parent != 0 {
            if let Some(parent_rec) = self.records.iter_mut().find(|r| r.handle == parent) {
                parent_rec.sub_controls.retain(|h| *h != handle);
            }
        }
        for record in self.records.iter_mut() {
            if record.parent == handle {
                record.parent = 0;
            }
            record.sub_controls.retain(|h| *h != handle);
        }
        self.records.retain(|record| record.handle != handle);
    }

    #[allow(dead_code)]
    pub(crate) fn is_root(&self, handle: u32) -> bool {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .is_some_and(|record| record.is_root)
    }

    #[allow(dead_code)]
    pub(crate) fn set_is_root(&mut self, handle: u32, is_root: bool) {
        if let Some(record) = self.records.iter_mut().find(|record| record.handle == handle) {
            record.is_root = is_root;
        }
    }

    pub(crate) fn parent(&self, handle: u32) -> u32 {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .map_or(0, |record| record.parent)
    }

    #[allow(dead_code)]
    pub(crate) fn count_sub_controls(&self, handle: u32) -> u16 {
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .map_or(0, |record| record.sub_controls.len() as u16)
    }

    #[allow(dead_code)]
    pub(crate) fn indexed_sub_control(&self, handle: u32, index: u16) -> Option<u32> {
        if index == 0 {
            return None;
        }
        self.records
            .iter()
            .find(|record| record.handle == handle)
            .and_then(|record| record.sub_controls.get((index - 1) as usize).copied())
    }

    #[allow(dead_code)]
    pub(crate) fn embed_control(&mut self, control: u32, container: u32) -> Result<(), i16> {
        if control == 0 {
            return Err(-30582);
        }
        if control == container {
            return Err(-30594);
        }
        let mut curr = container;
        while curr != 0 {
            if curr == control {
                return Err(-30594);
            }
            curr = self.parent(curr);
        }

        let old_parent = self.parent(control);
        if old_parent != 0 {
            if let Some(old_rec) = self.records.iter_mut().find(|r| r.handle == old_parent) {
                old_rec.sub_controls.retain(|h| *h != control);
            }
        }

        if let Some(rec) = self.records.iter_mut().find(|r| r.handle == control) {
            rec.parent = container;
        } else {
            self.records.push(ProcessControlRecord {
                handle: control,
                parent: container,
                ..Default::default()
            });
        }

        if container != 0 {
            if let Some(container_rec) = self.records.iter_mut().find(|r| r.handle == container) {
                if !container_rec.sub_controls.contains(&control) {
                    container_rec.sub_controls.push(control);
                }
            } else {
                self.records.push(ProcessControlRecord {
                    handle: container,
                    sub_controls: vec![control],
                    ..Default::default()
                });
            }
        }
        Ok(())
    }

    #[allow(dead_code)]
    pub(crate) fn set_property(
        &mut self,
        control: u32,
        creator: u32,
        tag: u32,
        attributes: u32,
        data: Vec<u8>,
    ) {
        if control == 0 {
            return;
        }
        let record = if let Some(rec) = self.records.iter_mut().find(|r| r.handle == control) {
            rec
        } else {
            self.records.push(ProcessControlRecord {
                handle: control,
                ..Default::default()
            });
            self.records.last_mut().unwrap()
        };

        if let Some(prop) = record
            .properties
            .iter_mut()
            .find(|p| p.creator == creator && p.tag == tag)
        {
            prop.attributes = attributes;
            prop.data = data;
        } else {
            record.properties.push(ProcessControlProperty {
                creator,
                tag,
                attributes,
                data,
            });
        }
    }

    #[allow(dead_code)]
    pub(crate) fn get_property(
        &self,
        control: u32,
        creator: u32,
        tag: u32,
    ) -> Option<&ProcessControlProperty> {
        self.records
            .iter()
            .find(|r| r.handle == control)
            .and_then(|r| r.properties.iter().find(|p| p.creator == creator && p.tag == tag))
    }

    #[allow(dead_code)]
    pub(crate) fn remove_property(&mut self, control: u32, creator: u32, tag: u32) -> bool {
        if let Some(rec) = self.records.iter_mut().find(|r| r.handle == control) {
            let before = rec.properties.len();
            rec.properties.retain(|p| !(p.creator == creator && p.tag == tag));
            rec.properties.len() < before
        } else {
            false
        }
    }

    #[allow(dead_code)]
    pub(crate) fn change_property_attributes(
        &mut self,
        control: u32,
        creator: u32,
        tag: u32,
        set: u32,
        clear: u32,
    ) -> Result<u32, i16> {
        if let Some(rec) = self.records.iter_mut().find(|r| r.handle == control) {
            if let Some(prop) = rec
                .properties
                .iter_mut()
                .find(|p| p.creator == creator && p.tag == tag)
            {
                prop.attributes = (prop.attributes | set) & !clear;
                return Ok(prop.attributes);
            }
        }
        Err(-5604)
    }

    #[allow(dead_code)]
    pub(crate) fn set_control_data(
        &mut self,
        control: u32,
        _part: i16,
        tag: u32,
        data: Vec<u8>,
    ) {
        if control == 0 {
            return;
        }
        let record = if let Some(rec) = self.records.iter_mut().find(|r| r.handle == control) {
            rec
        } else {
            self.records.push(ProcessControlRecord {
                handle: control,
                ..Default::default()
            });
            self.records.last_mut().unwrap()
        };

        if let Some(prop) = record.properties.iter_mut().find(|p| p.tag == tag) {
            prop.data = data;
        } else {
            record.properties.push(ProcessControlProperty {
                creator: 0,
                tag,
                attributes: 0,
                data,
            });
        }
    }

    #[allow(dead_code)]
    pub(crate) fn get_control_data(
        &self,
        control: u32,
        _part: i16,
        tag: u32,
    ) -> Option<&[u8]> {
        self.records
            .iter()
            .find(|r| r.handle == control)
            .and_then(|r| {
                r.properties
                    .iter()
                    .find(|p| p.creator == 0 && p.tag == tag)
                    .or_else(|| r.properties.iter().find(|p| p.tag == tag))
            })
            .map(|p| p.data.as_slice())
    }

    #[allow(dead_code)]
    pub(crate) fn get_control_data_size(
        &self,
        control: u32,
        part: i16,
        tag: u32,
    ) -> Option<usize> {
        self.get_control_data(control, part, tag).map(|d| d.len())
    }
}

impl std::ops::Deref for ProcessControlManagerState {
    type Target = Vec<ProcessControlRecord>;

    fn deref(&self) -> &Self::Target {
        &self.records
    }
}

impl std::ops::DerefMut for ProcessControlManagerState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.records
    }
}

/// Maximum number of controls accepted from one live guest `wControlList`.
///
/// This is a defensive corruption bound, not a guest-visible Control Manager
/// limit. A repeated handle terminates traversal before this bound is reached.
const MAX_CONTROL_LIST_ENTRIES: usize = 4096;

/// Standard `pushButProc` corner oval used by the classic control definition.
pub(crate) const STANDARD_BUTTON_OVAL: i16 = 10;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct CheckboxLayout {
    pub(crate) indicator: (i16, i16, i16, i16),
    pub(crate) label_left: i16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RadioButtonLayout {
    pub(crate) indicator: (i16, i16, i16, i16),
    pub(crate) label_left: i16,
}

/// Resolve standard checkbox indicator and label geometry from `contrlRect`.
///
/// The checkbox CDEF owns a 12-pixel indicator, inset two pixels from the
/// control's leading edge, with four pixels before its title. Macintosh
/// Toolbox Essentials (1992), pp. 5-15--5-16.
pub(crate) fn standard_checkbox_layout(
    (top, left, bottom, _right): (i16, i16, i16, i16),
) -> CheckboxLayout {
    let indicator_size = 12.min(bottom.saturating_sub(top).max(1));
    let indicator_top =
        top.saturating_add(bottom.saturating_sub(top).saturating_sub(indicator_size) / 2);
    let indicator_left = left.saturating_add(2);
    CheckboxLayout {
        indicator: (
            indicator_top,
            indicator_left,
            indicator_top.saturating_add(indicator_size),
            indicator_left.saturating_add(indicator_size),
        ),
        label_left: indicator_left
            .saturating_add(indicator_size)
            .saturating_add(4),
    }
}

/// Resolve standard radio-button indicator and label geometry from
/// `contrlRect`.
///
/// The standard radio-button CDEF uses a 12-pixel round indicator, inset two
/// pixels from the control's leading edge, with four pixels before its title.
/// Inside Macintosh Volume I (1985), p. I-322.
pub(crate) fn standard_radio_button_layout(
    (top, left, bottom, _right): (i16, i16, i16, i16),
) -> RadioButtonLayout {
    let indicator_size = 12.min(bottom.saturating_sub(top).max(1));
    let indicator_top =
        top.saturating_add(bottom.saturating_sub(top).saturating_sub(indicator_size) / 2);
    let indicator_left = left.saturating_add(2);
    RadioButtonLayout {
        indicator: (
            indicator_top,
            indicator_left,
            indicator_top.saturating_add(indicator_size),
            indicator_left.saturating_add(indicator_size),
        ),
        label_left: indicator_left
            .saturating_add(indicator_size)
            .saturating_add(4),
    }
}

/// Visit the two diagonal pixels for each row of a selected checkbox mark.
/// Inside Macintosh Volume I (1985), p. I-322, Figure 27.
pub(crate) fn for_each_standard_checkbox_mark_pixel(
    size: i16,
    mut visit: impl FnMut(i16, i16),
) {
    for offset in 1..size.saturating_sub(1) {
        visit(offset, offset);
        visit(size.saturating_sub(1).saturating_sub(offset), offset);
    }
}

/// Center one system-font label inside a standard control rectangle.
pub(crate) fn centered_control_label_origin(
    (top, left, bottom, right): (i16, i16, i16, i16),
    text_advance: i16,
    ascent: i16,
    descent: i16,
) -> (i16, i16) {
    (
        left.saturating_add(right.saturating_sub(left).saturating_sub(text_advance) / 2),
        top.saturating_add(
            bottom
                .saturating_sub(top)
                .saturating_sub(ascent.saturating_add(descent))
                / 2,
        )
        .saturating_add(ascent),
    )
}

/// Position explicit CR-separated title lines using the control font's leading.
/// Macintosh Toolbox Essentials, SetControlTitle: push-button lines are centered;
/// checkbox/radio titles use the script's justification (left for Roman text).
pub(crate) fn control_title_line_origins(
    rect: (i16, i16, i16, i16),
    widths: &[i16],
    ascent: i16,
    descent: i16,
    leading: i16,
    centered: bool,
) -> Vec<(i16, i16)> {
    let line_height = i32::from(ascent) + i32::from(descent) + i32::from(leading);
    let extra_height = i32::try_from(widths.len().saturating_sub(1))
        .unwrap_or(i32::MAX)
        .saturating_mul(line_height.max(1));
    let first_baseline = i32::from(centered_control_label_origin(rect, 0, ascent, descent).1)
        .saturating_sub(extra_height / 2);
    widths
        .iter()
        .enumerate()
        .map(|(index, width)| {
            let x = if centered {
                centered_control_label_origin(rect, *width, ascent, descent).0
            } else {
                rect.1
            };
            let y = first_baseline.saturating_add(
                i32::try_from(index)
                    .unwrap_or(i32::MAX)
                    .saturating_mul(line_height.max(1)),
            );
            (x, y.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16)
        })
        .collect()
}

/// Resolve the handles that `DrawControls` must present, in draw order.
///
/// `NewControl` prepends records to `wControlList`. `DrawControls` draws in
/// reverse order of creation: the newest-first guest chain is already in
/// draw order, leaving the first-created overlapping control frontmost.
/// CPU adapters remain responsible only for reading the live next-handle field
/// and presenting or invoking the resulting control. Macintosh Toolbox
/// Essentials (1992), pp. 5-82 and 5-87--5-88.
pub(crate) fn control_draw_order<Handle>(
    head: Handle,
    mut next: impl FnMut(Handle) -> Option<Handle>,
) -> Vec<Handle>
where
    Handle: Copy + Eq + Default,
{
    let nil = Handle::default();
    let mut newest_first = Vec::new();
    let mut handle = head;
    while handle != nil
        && newest_first.len() < MAX_CONTROL_LIST_ENTRIES
        && !newest_first.contains(&handle)
    {
        newest_first.push(handle);
        handle = next(handle).unwrap_or(nil);
    }
    newest_first
}

/// Appearance Manager north-facing tab controls: kControlTabLargeProc (128)
/// and kControlTabSmallProc (129). Appearance Manager 1.0, ControlDefinitions.h.
/// The other orientations (130..=139, Appearance 1.1) are not drawn here.
/// Pop-up menu buttons: the classic pop-up CDEF 63 (procIDs 1008-1023) and
/// the Appearance pop-up button CDEF 25 (`kControlPopupButtonProc`, procIDs
/// 400-415). Both take the title style, menu ID and title width in the
/// creation value/min/max and share the variant bits. Mac OS 8 Control
/// Manager Reference (1998), "Pop-Up Menu Button Control".
pub(crate) fn is_popup_button_proc(proc_id: i16) -> bool {
    matches!(proc_id, 400..=415 | 1008..=1023)
}

pub(crate) fn is_north_tab_control(proc_id: i16) -> bool {
    matches!(proc_id, 128 | 129)
}

/// Height of the strip that holds the tabs above a tab control's content
/// pane. Unverified: Apple's documentation gives no pixel metrics; these
/// match the platinum large and small tab sizes closely enough for hit
/// testing and drawing.
pub(crate) fn tab_strip_height(proc_id: i16) -> i16 {
    if proc_id == 129 { 17 } else { 22 }
}

/// Decode a 'tab#' resource: version (0), count, then per tab an icon suite
/// ID, a Pascal-string name, a reserved long and a reserved word.
/// Mac OS 8 Control Manager Reference (1998), "The Tab Information Resource".
pub(crate) fn decode_tab_titles(bytes: &[u8]) -> Option<Vec<Vec<u8>>> {
    if bytes.len() < 4 || bytes[0..2] != [0, 0] {
        return None;
    }
    let count = usize::from(u16::from_be_bytes([bytes[2], bytes[3]]));
    let mut titles = Vec::with_capacity(count);
    let mut offset = 4usize;
    for _ in 0..count {
        let len = usize::from(*bytes.get(offset + 2)?);
        let name = bytes.get(offset + 3..offset + 3 + len)?;
        titles.push(name.to_vec());
        offset += 3 + len + 6;
    }
    Some(titles)
}

/// Tab rectangles, left-aligned along the top of the control rectangle with
/// an inset, each sized to its title plus padding. `title_widths` holds the
/// pixel width of each title.
pub(crate) fn tab_control_tab_rects(
    bounds: (i16, i16, i16, i16),
    proc_id: i16,
    title_widths: &[i16],
) -> Vec<(i16, i16, i16, i16)> {
    let (top, left, _, right) = bounds;
    let bottom = top.saturating_add(tab_strip_height(proc_id));
    let padding = if proc_id == 129 { 8 } else { 12 };
    let mut h = left.saturating_add(8);
    let mut rects = Vec::with_capacity(title_widths.len());
    for width in title_widths {
        let tab_right = h
            .saturating_add(width.max(&0).saturating_add(padding * 2))
            .min(right.saturating_sub(1));
        rects.push((top, h, bottom, tab_right));
        h = tab_right;
    }
    rects
}

/// The 1-based tab under a point, which is also the part code the tab CDEF
/// reports and the value it selects.
pub(crate) fn tab_control_part_at(rects: &[(i16, i16, i16, i16)], v: i16, h: i16) -> i16 {
    rects
        .iter()
        .position(|&(top, left, bottom, right)| v >= top && v < bottom && h >= left && h < right)
        .map_or(0, |index| (index + 1) as i16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn tab_resource_titles_and_layout_follow_the_tab_strip() {
        // StarCraft 1.05 'tab#' 3206.
        let bytes = [
            0u8, 0, 0, 3, 0, 0, 7, b'G', b'e', b'n', b'e', b'r', b'a', b'l', 0, 0, 0, 0, 0, 0, 0, 0,
            8, b'A', b'd', b'v', b'a', b'n', b'c', b'e', b'd', 0, 0, 0, 0, 0, 0, 0, 0, 5, b'M',
            b'o', b'd', b'e', b'm', 0, 0, 0, 0, 0, 0,
        ];
        let titles = decode_tab_titles(&bytes).unwrap();
        assert_eq!(titles, [&b"General"[..], b"Advanced", b"Modem"]);
        assert_eq!(decode_tab_titles(&bytes[..20]), None);
        let rects = tab_control_tab_rects((172, 12, 376, 342), 128, &[40, 50, 30]);
        assert_eq!(rects, [(172, 20, 194, 84), (172, 84, 194, 158), (172, 158, 194, 212)]);
        assert_eq!(tab_control_part_at(&rects, 180, 100), 2);
        assert_eq!(tab_control_part_at(&rects, 200, 100), 0);
        assert_eq!(tab_control_part_at(&rects, 180, 300), 0);
        assert!(is_north_tab_control(128) && is_north_tab_control(129));
        assert!(!is_north_tab_control(130));
    }

    #[test]
    fn draw_order_preserves_the_newest_first_guest_chain() {
        let next = HashMap::from([(3u32, 2u32), (2, 1), (1, 0)]);
        assert_eq!(
            control_draw_order(3, |handle| next.get(&handle).copied()),
            [3, 2, 1]
        );
    }

    #[test]
    fn draw_order_stops_at_a_corrupt_cycle() {
        let next = HashMap::from([(3u32, 2u32), (2, 3)]);
        assert_eq!(
            control_draw_order(3, |handle| next.get(&handle).copied()),
            [3, 2]
        );
    }

    #[test]
    fn standard_checkbox_layout_is_shared_guest_geometry() {
        assert_eq!(
            standard_checkbox_layout((255, 185, 279, 315)),
            CheckboxLayout {
                indicator: (261, 187, 273, 199),
                label_left: 203,
            }
        );
    }

    #[test]
    fn standard_checkbox_mark_is_the_two_interior_diagonals() {
        let mut pixels = Vec::new();
        for_each_standard_checkbox_mark_pixel(5, |x, y| pixels.push((x, y)));
        assert_eq!(pixels, [(1, 1), (3, 1), (2, 2), (2, 2), (3, 3), (1, 3)]);
    }

    #[test]
    fn standard_radio_button_layout_is_shared_guest_geometry() {
        assert_eq!(
            standard_radio_button_layout((70, 250, 90, 390)),
            RadioButtonLayout {
                indicator: (74, 252, 86, 264),
                label_left: 268,
            }
        );
    }

    #[test]
    fn process_control_manager_state_evaluates_embedding_hierarchy() {
        let mut state = ProcessControlManagerState::default();
        state.register(10, 0x1000, 0, 0);
        state.register(20, 0x2000, 0, 0);
        state.register(30, 0x3000, 0, 0);

        state.set_is_root(10, true);
        assert!(state.is_root(10));
        assert!(!state.is_root(20));

        assert_eq!(state.count_sub_controls(10), 0);
        assert_eq!(state.embed_control(20, 10), Ok(()));
        assert_eq!(state.embed_control(30, 10), Ok(()));
        assert_eq!(state.embed_control(20, 20), Err(-30594));

        assert_eq!(state.count_sub_controls(10), 2);
        assert_eq!(state.indexed_sub_control(10, 1), Some(20));
        assert_eq!(state.indexed_sub_control(10, 2), Some(30));
        assert_eq!(state.indexed_sub_control(10, 3), None);

        assert_eq!(state.parent(20), 10);
        assert_eq!(state.parent(10), 0);

        state.remove_handle(20);
        assert_eq!(state.count_sub_controls(10), 1);
        assert_eq!(state.indexed_sub_control(10, 1), Some(30));
    }

    #[test]
    fn process_control_manager_state_evaluates_tagged_properties() {
        let mut state = ProcessControlManagerState::default();
        state.register(10, 0x1000, 0, 0);

        let creator = 0x5445_5354;
        let tag = 0x5441_4731;
        state.set_property(10, creator, tag, 0x01, vec![1, 2, 3]);

        let prop = state.get_property(10, creator, tag).unwrap();
        assert_eq!(prop.creator, creator);
        assert_eq!(prop.tag, tag);
        assert_eq!(prop.attributes, 0x01);
        assert_eq!(prop.data, vec![1, 2, 3]);

        assert_eq!(
            state.change_property_attributes(10, creator, tag, 0x10, 0x01),
            Ok(0x10)
        );
        let prop = state.get_property(10, creator, tag).unwrap();
        assert_eq!(prop.attributes, 0x10);

        assert!(state.remove_property(10, creator, tag));
        assert!(state.get_property(10, creator, tag).is_none());
        assert!(!state.remove_property(10, creator, tag));
    }

    #[test]
    fn process_control_manager_state_evaluates_focus_part_and_drag_tracking() {
        let mut state = ProcessControlManagerState::default();
        state.register(10, 0x1000, 0, 0);

        assert_eq!(state.focus_part(10), 0);
        assert!(!state.has_focus(10));
        assert!(!state.drag_tracking_enabled(10));

        state.set_focus_part(10, 1);
        assert_eq!(state.focus_part(10), 1);
        assert!(state.has_focus(10));

        state.set_focus_part(10, 0);
        assert_eq!(state.focus_part(10), 0);
        assert!(!state.has_focus(10));

        state.set_drag_tracking_enabled(10, true);
        assert!(state.drag_tracking_enabled(10));
    }
}

#[cfg(test)]
#[test]
fn track_control_start_point_fallback_requires_live_standard_button() {
    let rect = (20, 20, 40, 80);
    let choose = |start, live, down, proc| {
        standard_button_tracking_start_point(rect, start, live, (100, 80), down, proc)
    };
    assert_eq!(choose((130, 110), (130, 110), true, 0), (30, 30));
    assert_eq!(choose((30, 30), (130, 110), true, 0), (30, 30));
    assert_eq!(choose((130, 110), (130, 110), false, 0), (130, 110));
    assert_eq!(choose((130, 111), (130, 110), true, 0), (130, 111));
    assert_eq!(choose((110, 90), (110, 90), true, 0), (110, 90));
    for proc in [16, 1008, -1] {
        assert_eq!(choose((130, 110), (130, 110), true, proc), (130, 110));
    }
}
#[cfg(test)]
#[test]
fn multiline_control_title_origins_preserve_single_lines_and_font_leading() {
    let rect = (10, 20, 50, 120);
    assert_eq!(
        control_title_line_origins(rect, &[30, 10], 9, 3, 2, true),
        vec![(55, 26), (65, 40)]
    );
    assert_eq!(
        control_title_line_origins(rect, &[30, 10], 9, 3, 2, false),
        vec![(20, 26), (20, 40)]
    );
    assert_eq!(
        control_title_line_origins(rect, &[30], 9, 3, 2, true),
        vec![centered_control_label_origin(rect, 30, 9, 3)]
    );
    assert!(control_title_line_origins(rect, &[], 9, 3, 2, true).is_empty());
}
