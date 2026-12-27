use super::dialog_manager::{make_test_ditl, make_test_ditl_item_typed};
use super::*;

const SF_TEST_DIALOG_ID: i16 = 417;
const SF_TEST_ORIGIN: (i16, i16) = (60, 80);
const SF_TEST_LIST: (i16, i16, i16, i16) = (35, 18, 163, 236);
const SF_TEST_EXTRA: (i16, i16, i16, i16) = (170, 258, 191, 338);
const SF_TEST_HOOK: u32 = PPC_CODE_BASE + 0x1000;
const SF_TEST_FILTER: u32 = PPC_CODE_BASE + 0x1200;
const SF_TEST_FILE_FILTER: u32 = PPC_CODE_BASE + 0x1400;
const SF_TEST_HOOK_RECORD: u32 = PPC_DATA_BASE + 0x1800;
const SF_TEST_FILTER_RECORD: u32 = PPC_DATA_BASE + 0x1a00;
const SF_TEST_REPLY: u32 = PPC_DATA_BASE + 0x1c00;
const SF_TEST_STRINGS: u32 = PPC_DATA_BASE + 0x1e00;
const SF_TEST_ACTIVATE: u32 = PPC_CODE_BASE + 0x1600;
const SF_TEST_ACTIVATE_RECORD: u32 = PPC_DATA_BASE + 0x2200;
const SF_TEST_ACTIVE_LIST: u32 = PPC_DATA_BASE + 0x2400;
const SF_TEST_YOUR_DATA: u32 = 0xfeed_face;
/// A hook mapping that matches no item.
const SF_TEST_NO_ITEM: u32 = 0x7fff;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SfTestLayout {
    /// The original get dialog: Cancel is item 3, the scroll bar item 8.
    LegacyGet,
    /// The System 7 get dialog: Cancel is item 2, the popup item 8.
    ModernGet,
    /// `ModernGet` with a text field of the application's own, item 11.
    ModernGetWithField,
    /// The System 7 put dialog, with its name field and prompt.
    ModernPut,
    /// `ModernPut` with a text field of the application's own, item 13.
    ModernPutWithField,
}

/// A dialog template in an open resource file other than the current one,
/// with one button of the application's own as its last item.
fn push_sf_test_dialog(loaded: &mut PpcLoadedApp, layout: SfTestLayout) {
    let button = PPC_DIALOG_ITEM_BUTTON;
    let user = PPC_DIALOG_ITEM_USER_ITEM;
    let text = PPC_DIALOG_ITEM_STATIC_TEXT;
    let item = make_test_ditl_item_typed;
    let (list_top, list_left, list_bottom, list_right) = SF_TEST_LIST;
    let mut items = vec![
        item(138, 258, 159, 338, button, b"Open"),
        match layout {
            SfTestLayout::LegacyGet => item(0, 0, 0, 0, user | PPC_DIALOG_ITEM_DISABLED, b""),
            _ => item(110, 258, 131, 338, button, b"Cancel"),
        },
        match layout {
            SfTestLayout::LegacyGet => item(110, 258, 131, 338, button, b"Cancel"),
            _ => item(0, 0, 0, 0, user | PPC_DIALOG_ITEM_DISABLED, b""),
        },
        item(12, 258, 31, 352, user | PPC_DIALOG_ITEM_DISABLED, b""),
        item(38, 258, 59, 338, button, b"Eject"),
        item(66, 258, 87, 338, button, b"Desktop"),
    ];
    match layout {
        SfTestLayout::LegacyGet => items.extend([
            item(list_top, list_left, list_bottom, list_right, user, b""),
            item(
                list_top,
                list_right - 1,
                list_bottom,
                list_right + 15,
                user,
                b"",
            ),
            item(98, 258, 99, 338, user | PPC_DIALOG_ITEM_DISABLED, b""),
            item(0, 0, 0, 0, text | PPC_DIALOG_ITEM_DISABLED, b""),
        ]),
        _ => items.extend([
            item(list_top, list_left, list_bottom, list_right + 15, user, b""),
            item(12, 18, 31, 92, user, b""),
            item(98, 258, 99, 338, user | PPC_DIALOG_ITEM_DISABLED, b""),
        ]),
    }
    if matches!(
        layout,
        SfTestLayout::ModernPut | SfTestLayout::ModernPutWithField
    ) {
        items.extend([
            item(196, 18, 212, 236, PPC_DIALOG_ITEM_EDIT_TEXT, b""),
            item(176, 18, 192, 236, text | PPC_DIALOG_ITEM_DISABLED, b"Name:"),
        ]);
    }
    items.push(item(
        SF_TEST_EXTRA.0,
        SF_TEST_EXTRA.1,
        SF_TEST_EXTRA.2,
        SF_TEST_EXTRA.3,
        button,
        b"Skip",
    ));
    if layout == SfTestLayout::ModernGetWithField {
        items.push(item(196, 18, 212, 236, PPC_DIALOG_ITEM_EDIT_TEXT, b""));
    }
    if layout == SfTestLayout::ModernPutWithField {
        items.push(item(196, 258, 212, 338, PPC_DIALOG_ITEM_EDIT_TEXT, b""));
    }
    let mut dlog = vec![0; 22];
    for (offset, value) in [(0, 40i16), (2, 40), (4, 260), (6, 400)] {
        dlog[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
    }
    dlog[8..10].copy_from_slice(&1i16.to_be_bytes());
    dlog[10] = 1;
    dlog[18..20].copy_from_slice(&SF_TEST_DIALOG_ID.to_be_bytes());
    let ref_num = *loaded.process_file_system.current_resource_file + 7;
    for (res_type, data) in [(*b"DLOG", dlog), (*b"DITL", make_test_ditl(&items))] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num,
                path: "Extra Resources".to_string(),
                res_type: u32::from_be_bytes(res_type),
                res_id: SF_TEST_DIALOG_ID,
                name: Vec::new(),
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
}

fn push_sf_test_files(loaded: &mut PpcLoadedApp) {
    for (path, file_type) in [("Alpha", *b"TEXT"), ("Beta", *b"PICT")] {
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: path.to_string(),
            data: b"data".to_vec().into(),
            creator: 0,
            file_type: u32::from_be_bytes(file_type),
            finder_flags: 0,
            dirty: false,
        });
    }
    loaded.vfs_directories.push(PpcVfsDirectory {
        dir_id: 42,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Folder".to_string(),
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        finder_flags: 0,
        dirty: false,
    });
}

fn sf_test_load_address(register: u8, address: u32) -> [u32; 2] {
    [
        d_form_u(15, register, 0, (address >> 16) as u16), // lis
        d_form_u(24, register, register, address as u16),  // ori
    ]
}

fn sf_test_install_code(loaded: &mut PpcLoadedApp, code: u32, words: &[u32]) {
    let bytes = words.iter().flat_map(|word| word.to_be_bytes()).collect();
    loaded.memory.add_region(code, bytes);
}

/// Install a dialog hook that logs each call and answers with the item it
/// was given, except that the item at record+16 is answered with the item at
/// record+20.
///
/// Record: call count, r4 (dialog), r5 (yourDataPtr), the word at `probe`
/// when called, the mapping, then a ring of 32 logged items.
fn install_sf_test_hook(loaded: &mut PpcLoadedApp, probe: u32) {
    let mut words = sf_test_load_address(11, SF_TEST_HOOK_RECORD).to_vec();
    words.extend([
        d_form_u(32, 12, 11, 0),  // lwz r12, 0(r11)
        d_form_u(28, 12, 10, 31), // andi. r10, r12, 31
        (21 << 26) | (10 << 21) | (10 << 16) | (2 << 11) | (29 << 1), // slwi r10, r10, 2
        x_form(31, 10, 10, 11, 266, false), // add r10, r10, r11
        x_form(31, 3, 3, 0, 922, false), // extsh r3, r3
        d_form_u(36, 3, 10, 24),  // stw r3, 24(r10)
        d_form_u(14, 12, 12, 1),  // addi r12, r12, 1
        d_form_u(36, 12, 11, 0),  // stw r12, 0(r11)
        d_form_u(36, 4, 11, 4),   // stw r4, 4(r11)
        d_form_u(36, 5, 11, 8),   // stw r5, 8(r11)
    ]);
    words.extend(sf_test_load_address(9, probe));
    words.extend([
        d_form_u(32, 9, 9, 0),         // lwz r9, 0(r9)
        d_form_u(36, 9, 11, 12),       // stw r9, 12(r11)
        d_form_u(32, 9, 11, 16),       // lwz r9, 16(r11)
        x_form(31, 0, 3, 9, 0, false), // cmpw r3, r9
        0x4082_0008,                   // bne +8
        d_form_u(32, 3, 11, 20),       // lwz r3, 20(r11)
        BLR,
    ]);
    sf_test_install_code(loaded, SF_TEST_HOOK, &words);
    loaded
        .memory
        .add_region(SF_TEST_HOOK_RECORD, vec![0; 24 + 32 * 4]);
    sf_test_map_hook_item(loaded, SF_TEST_NO_ITEM, 0);
}

fn sf_test_map_hook_item(loaded: &mut PpcLoadedApp, from: u32, to: u32) {
    loaded
        .memory
        .write_u32_be(SF_TEST_HOOK_RECORD + 16, from)
        .unwrap();
    loaded
        .memory
        .write_u32_be(SF_TEST_HOOK_RECORD + 20, to)
        .unwrap();
}

/// The items the hook has been called with, without its null events.
fn sf_test_hook_items(loaded: &mut PpcLoadedApp) -> Vec<i32> {
    let count = loaded.memory.read_u32_be(SF_TEST_HOOK_RECORD).unwrap();
    assert!(count <= 32, "the hook log holds 32 calls");
    (0..count)
        .map(|index| {
            loaded
                .memory
                .read_u32_be(SF_TEST_HOOK_RECORD + 24 + index * 4)
                .unwrap() as i32
        })
        .filter(|item| *item != 100)
        .collect()
}

/// Install a modal-dialog filter that counts its calls and answers with the
/// Boolean at record+16, storing the item at record+20 through itemHit when
/// that item is not zero.
///
/// Record: call count, r3 (dialog), r6 (yourDataPtr), the event's `what`.
fn install_sf_test_filter(loaded: &mut PpcLoadedApp) {
    let mut words = sf_test_load_address(11, SF_TEST_FILTER_RECORD).to_vec();
    words.extend([
        d_form_u(32, 12, 11, 0),  // lwz r12, 0(r11)
        d_form_u(14, 12, 12, 1),  // addi r12, r12, 1
        d_form_u(36, 12, 11, 0),  // stw r12, 0(r11)
        d_form_u(36, 3, 11, 4),   // stw r3, 4(r11)
        d_form_u(36, 6, 11, 8),   // stw r6, 8(r11)
        d_form_u(40, 12, 4, 0),   // lhz r12, 0(r4)
        d_form_u(36, 12, 11, 12), // stw r12, 12(r11)
        d_form_u(32, 12, 11, 20), // lwz r12, 20(r11)
        d_form_u(11, 0, 12, 0),   // cmpwi r12, 0
        0x4182_0008,              // beq +8
        d_form_u(44, 12, 5, 0),   // sth r12, 0(r5)
        d_form_u(32, 3, 11, 16),  // lwz r3, 16(r11)
        BLR,
    ]);
    sf_test_install_code(loaded, SF_TEST_FILTER, &words);
    loaded.memory.add_region(SF_TEST_FILTER_RECORD, vec![0; 24]);
}

fn sf_test_point(point: (i16, i16)) -> u32 {
    (u32::from(point.0 as u16) << 16) | u32::from(point.1 as u16)
}

fn sf_test_app(symbol: &[u8], layout: Option<SfTestLayout>) -> PpcLoadedApp {
    let pef = synthetic_pef_with_import(symbol);
    let mut loaded = load_pef_application(&pef).unwrap();
    if let Some(layout) = layout {
        push_sf_test_dialog(&mut loaded, layout);
    }
    push_sf_test_files(&mut loaded);
    loaded.memory.add_region(SF_TEST_REPLY, vec![0xaa; 96]);
    loaded.memory.add_region(SF_TEST_STRINGS, vec![0; 64]);
    loaded.cpu.gpr[1] -= PPC_INITIAL_STACK_FRAME_SIZE;
    for slot in 0..4 {
        let address =
            ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT + slot)
                .unwrap();
        loaded.memory.write_u32_be(address, 0).unwrap();
    }
    loaded
}

/// SFPGetFile(where, prompt, fileFilter, numTypes, typeList, dlgHook, reply,
/// dlgID, filterProc) listing every file type.
fn sfp_get_file_app(layout: Option<SfTestLayout>, dialog_id: i16, hook: u32) -> PpcLoadedApp {
    let mut loaded = sf_test_app(b"SFPGetFile", layout);
    loaded.cpu.gpr[3] = sf_test_point(SF_TEST_ORIGIN);
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = u32::MAX;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = hook;
    loaded.cpu.gpr[9] = SF_TEST_REPLY;
    loaded.cpu.gpr[10] = dialog_id as u16 as u32;
    loaded
}

/// CustomGetFile(fileFilter, numTypes, typeList, reply, dlgID, where,
/// dlgHook, filterProc, activeList, activate, yourDataPtr).
fn custom_get_file_app(hook: u32, filter: u32, your_data: u32) -> PpcLoadedApp {
    custom_get_file_app_with_layout(SfTestLayout::ModernGet, hook, filter, your_data)
}

fn custom_get_file_app_with_layout(
    layout: SfTestLayout,
    hook: u32,
    filter: u32,
    your_data: u32,
) -> PpcLoadedApp {
    let mut loaded = sf_test_app(b"CustomGetFile", Some(layout));
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = u32::MAX;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = SF_TEST_REPLY;
    loaded.cpu.gpr[7] = SF_TEST_DIALOG_ID as u16 as u32;
    loaded.cpu.gpr[8] = sf_test_point(SF_TEST_ORIGIN);
    loaded.cpu.gpr[9] = hook;
    loaded.cpu.gpr[10] = filter;
    let address =
        ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT + 2)
            .unwrap();
    loaded.memory.write_u32_be(address, your_data).unwrap();
    loaded
}

fn sf_test_mouse_down(local: (i16, i16)) -> PpcQueuedEvent {
    PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 50,
        where_v: SF_TEST_ORIGIN.0 + local.0,
        where_h: SF_TEST_ORIGIN.1 + local.1,
        modifiers: 0,
    }
}

fn sf_test_key(character: u8) -> PpcQueuedEvent {
    PpcQueuedEvent {
        what: 3,
        message: u32::from(character),
        when: 60,
        where_v: 0,
        where_h: 0,
        modifiers: 0,
    }
}

fn sf_test_list_row(row: i16) -> (i16, i16) {
    (
        SF_TEST_LIST.0 + 2 + row * PPC_STANDARD_FILE_GET_ROW_HEIGHT + 5,
        SF_TEST_LIST.1 + 40,
    )
}

fn sf_test_extra_button() -> (i16, i16) {
    (SF_TEST_EXTRA.0 + 5, SF_TEST_EXTRA.1 + 20)
}

/// Run until the dialog waits for an event, and return its DialogPtr.
fn sf_test_run_open(loaded: &mut PpcLoadedApp) -> u32 {
    let probe = loaded.run_with_hle_imports(4096);
    assert!(
        matches!(probe.result, PpcRunResult::CycleLimit { .. }),
        "the dialog stays up: {:?}",
        probe.result
    );
    let state = loaded
        .toolbox_startup
        .standard_file_custom
        .as_ref()
        .expect("the call runs the application's dialog");
    assert_eq!(loaded.cpu.lr, state.call.return_address);
    state.dialog
}

/// Run until the call returns to its caller.
fn sf_test_run_closed(loaded: &mut PpcLoadedApp, dialog: u32) {
    let probe = loaded.run_with_hle_imports(4096);
    assert!(
        matches!(
            probe.result,
            PpcRunResult::Halted {
                pc: PPC_HALT_PC,
                ..
            }
        ),
        "the call returns: {:?}",
        probe.result
    );
    assert!(loaded.toolbox_startup.standard_file_custom.is_none());
    assert!(!loaded.toolbox_startup.standard_file_active());
    assert!(loaded.gworlds.iter().all(|record| record.port != dialog));
    assert!(loaded.dialog_callback_stack.is_empty());
}

fn sf_test_reply_name(loaded: &mut PpcLoadedApp, offset: u32) -> Vec<u8> {
    ppc_read_pstring_bytes(&mut loaded.memory, SF_TEST_REPLY + offset).unwrap()
}

#[test]
fn sfp_get_file_builds_the_named_dialog_and_calls_its_hook_first() {
    let mut loaded = sfp_get_file_app(
        Some(SfTestLayout::LegacyGet),
        SF_TEST_DIALOG_ID,
        SF_TEST_HOOK,
    );
    install_sf_test_hook(&mut loaded, SF_TEST_REPLY + 10);
    let caller_sp = loaded.cpu.gpr[1];

    let dialog = sf_test_run_open(&mut loaded);

    // The template comes from an open resource file that is not the current
    // one, and the dialog is a real one the hook can address.
    assert!(loaded.toolbox_startup.standard_file_get_tracking.is_none());
    assert!(ppc_window_is_visible(&mut loaded.memory, dialog));
    assert_eq!(
        loaded
            .memory
            .read_u32_be(dialog + PPC_CGRAF_PORT_WINDOW_REF_CON_OFFSET),
        Some(u32::from_be_bytes(*b"stdf"))
    );
    assert_eq!(
        ppc_dialog_global_bounds(&mut loaded.memory, &loaded.gworlds, dialog),
        Some((60, 80, 280, 440))
    );
    let items =
        ppc_dialog_items_for_dialog(&mut loaded.memory, &test_handle_records!(loaded), dialog)
            .unwrap();
    assert_eq!(items.len(), 11);
    assert_eq!(sf_test_hook_items(&mut loaded), [-1]);
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_HOOK_RECORD + 4),
        Some(dialog)
    );
    assert_eq!(loaded.cpu.gpr[1], caller_sp);
    let state = loaded
        .toolbox_startup
        .standard_file_custom
        .as_ref()
        .unwrap();
    let names: Vec<&[u8]> = state
        .entries
        .iter()
        .map(|entry| entry.name.as_slice())
        .collect();
    assert_eq!(names, [&b"Alpha"[..], b"Beta", b"Folder", b"System Folder"]);
    assert_eq!(state.selected, Some(0));

    // A click in the list selects the row and reports the list item; the
    // hook finds the selection in the reply record.
    loaded.set_event_queue([sf_test_mouse_down(sf_test_list_row(1))]);
    sf_test_run_open(&mut loaded);
    assert_eq!(sf_test_hook_items(&mut loaded), [-1, 7]);
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_HOOK_RECORD + 12),
        Some(u32::from_be_bytes(*b"\x04Bet"))
    );
    assert_eq!(
        loaded
            .toolbox_startup
            .standard_file_custom
            .as_ref()
            .unwrap()
            .selected,
        Some(1)
    );

    // The application's own button reaches the hook, which turns it into
    // the Cancel item.
    sf_test_map_hook_item(&mut loaded, 11, 2);
    loaded.set_event_queue([sf_test_mouse_down(sf_test_extra_button())]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(sf_test_hook_items(&mut loaded), [-1, 7, 11]);
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(0));
    assert_eq!(loaded.cpu.gpr[1], caller_sp);
}

#[test]
fn sfp_get_file_hook_can_refuse_and_then_accept_the_open_item() {
    let mut loaded = sfp_get_file_app(
        Some(SfTestLayout::LegacyGet),
        SF_TEST_DIALOG_ID,
        SF_TEST_HOOK,
    );
    install_sf_test_hook(&mut loaded, SF_TEST_REPLY + 10);
    let dialog = sf_test_run_open(&mut loaded);

    // Item 100 tells Standard File to do nothing with the Open button.
    sf_test_map_hook_item(&mut loaded, 1, 100);
    loaded.set_event_queue([sf_test_key(0x0d)]);
    sf_test_run_open(&mut loaded);
    assert_eq!(sf_test_hook_items(&mut loaded), [-1, 1]);
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(0xaa));

    // The same item left alone opens the selected file.
    sf_test_map_hook_item(&mut loaded, SF_TEST_NO_ITEM, 0);
    loaded.set_event_queue([sf_test_key(0x0d)]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(sf_test_hook_items(&mut loaded), [-1, 1, 1]);
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(1));
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_REPLY + 2),
        Some(u32::from_be_bytes(*b"TEXT"))
    );
    assert_eq!(
        loaded.memory.read_u16_be(SF_TEST_REPLY + 6),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(sf_test_reply_name(&mut loaded, 10), b"Alpha");
}

#[test]
fn sfp_get_file_hook_can_turn_its_own_item_into_open() {
    let mut loaded = sfp_get_file_app(
        Some(SfTestLayout::LegacyGet),
        SF_TEST_DIALOG_ID,
        SF_TEST_HOOK,
    );
    install_sf_test_hook(&mut loaded, SF_TEST_REPLY + 10);
    let dialog = sf_test_run_open(&mut loaded);

    // Type-select moves to the second file before the hook accepts it.
    loaded.set_event_queue([sf_test_key(b'b')]);
    sf_test_run_open(&mut loaded);
    sf_test_map_hook_item(&mut loaded, 11, 1);
    loaded.set_event_queue([sf_test_mouse_down(sf_test_extra_button())]);
    sf_test_run_closed(&mut loaded, dialog);

    assert_eq!(sf_test_hook_items(&mut loaded), [-1, 11]);
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(1));
    assert_eq!(sf_test_reply_name(&mut loaded, 10), b"Beta");
}

/// Replace the callback at `code` with one that answers item 11 by calling
/// SFPGetFile with the supplied template ID, then returns `result`.
fn install_sf_test_nested_call(
    loaded: &mut PpcLoadedApp,
    code: u32,
    reply: u32,
    result: u16,
    template: i16,
) {
    // The import's address is the same in every application built from the
    // same fragment.
    let import_pc = {
        let mut probe = sfp_get_file_app(Some(SfTestLayout::LegacyGet), SF_TEST_DIALOG_ID, 0);
        sf_test_run_open(&mut probe);
        probe.cpu.pc
    };
    let mut words = vec![
        d_form_u(11, 0, 3, 11), // cmpwi r3, 11
        0x4182_0008,            // beq +8
        BLR,
        0x7c08_02a6,                          // mflr r0
        d_form_u(36, 0, 1, 8),                // stw r0, 8(r1)
        d_form_u(37, 1, 1, (-128i16) as u16), // stwu r1, -128(r1)
        d_form_u(14, 0, 0, 0),                // li r0, 0
        d_form_u(36, 0, 1, 56),               // stw r0, 56(r1)
    ];
    words.extend([
        d_form_u(14, 3, 0, 0),                // li r3, 0
        d_form_u(14, 4, 0, 0),                // li r4, 0
        d_form_u(14, 5, 0, 0),                // li r5, 0
        d_form_u(14, 6, 0, u16::MAX),         // li r6, -1
        d_form_u(14, 7, 0, 0),                // li r7, 0
        d_form_u(14, 8, 0, 0),                // li r8, 0
        d_form_u(14, 10, 0, template as u16), // li r10, template
    ]);
    words.extend(sf_test_load_address(9, reply));
    words.extend(sf_test_load_address(12, import_pc));
    words.extend([
        0x7d89_03a6,                // mtctr r12
        0x4e80_0421,                // bctrl
        d_form_u(14, 1, 1, 128),    // addi r1, r1, 128
        d_form_u(32, 0, 1, 8),      // lwz r0, 8(r1)
        0x7c08_03a6,                // mtlr r0
        d_form_u(14, 3, 0, result), // li r3, result
        BLR,
    ]);
    sf_test_install_code(loaded, code, &words);
}

#[test]
fn sfp_get_file_hook_can_run_another_file_dialog() {
    check_nested_dialog(0);
}

#[test]
fn sfp_get_file_hook_can_run_another_named_dialog() {
    check_nested_dialog(SF_TEST_DIALOG_ID);
}

fn check_nested_dialog(template: i16) {
    const NESTED_REPLY: u32 = PPC_DATA_BASE + 0x2000;
    let mut loaded = sfp_get_file_app(
        Some(SfTestLayout::LegacyGet),
        SF_TEST_DIALOG_ID,
        SF_TEST_HOOK,
    );
    loaded.memory.add_region(NESTED_REPLY, vec![0xaa; 96]);
    install_sf_test_nested_call(&mut loaded, SF_TEST_HOOK, NESTED_REPLY, 100, template);
    let caller_sp = loaded.cpu.gpr[1];
    let dialog = sf_test_run_open(&mut loaded);

    loaded.set_event_queue([sf_test_mouse_down(sf_test_extra_button())]);
    if template == 0 {
        loaded.run_with_hle_imports(4096);
        assert!(loaded.toolbox_startup.standard_file_get_tracking.is_some());
        assert_eq!(
            loaded
                .toolbox_startup
                .standard_file_custom
                .as_ref()
                .unwrap()
                .dialog,
            dialog
        );
    } else {
        let inner = sf_test_run_open(&mut loaded);
        assert_ne!(inner, dialog);
        assert!(loaded.toolbox_startup.standard_file_get_tracking.is_none());
    }

    // Cancelling it fills its own reply and resumes the hook.
    loaded.set_event_queue([sf_test_key(0x1b)]);
    assert_eq!(sf_test_run_open(&mut loaded), dialog);
    assert!(loaded.toolbox_startup.standard_file_get_tracking.is_none());
    assert_eq!(loaded.memory.read_u8(NESTED_REPLY), Some(0));
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(0xaa));

    // The first dialog still accepts its selection.
    loaded.set_event_queue([sf_test_key(0x0d)]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(1));
    assert_eq!(sf_test_reply_name(&mut loaded, 10), b"Alpha");
    assert_eq!(loaded.cpu.gpr[1], caller_sp);
}

#[test]
fn sfp_get_file_double_click_opens_folders_and_files() {
    let mut loaded = sfp_get_file_app(
        Some(SfTestLayout::LegacyGet),
        SF_TEST_DIALOG_ID,
        SF_TEST_HOOK,
    );
    install_sf_test_hook(&mut loaded, SF_TEST_REPLY + 10);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Folder/Nested".to_string(),
        data: b"data".to_vec().into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"TEXT"),
        finder_flags: 0,
        dirty: false,
    });
    let dialog = sf_test_run_open(&mut loaded);

    let click = sf_test_mouse_down(sf_test_list_row(2));
    loaded.set_event_queue([click]);
    sf_test_run_open(&mut loaded);
    loaded.set_event_queue([click]);
    sf_test_run_open(&mut loaded);
    let state = loaded
        .toolbox_startup
        .standard_file_custom
        .as_ref()
        .unwrap();
    assert_eq!(state.current_dir_id, 42);
    assert_eq!(state.entries.len(), 1);
    assert_eq!(sf_test_hook_items(&mut loaded), [-1, 7, 1]);

    let click = sf_test_mouse_down(sf_test_list_row(0));
    loaded.set_event_queue([click]);
    sf_test_run_open(&mut loaded);
    loaded.set_event_queue([click]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(1));
    assert_eq!(sf_test_reply_name(&mut loaded, 10), b"Nested");
    // The original reply names the folder by a working directory.
    let wd_ref = loaded.memory.read_u16_be(SF_TEST_REPLY + 6).unwrap() as i16;
    assert_ne!(wd_ref, PPC_BOOT_VOLUME_REF_NUM);
}

#[test]
fn sfp_get_file_offers_each_file_to_the_file_filter() {
    let mut loaded = sfp_get_file_app(Some(SfTestLayout::LegacyGet), SF_TEST_DIALOG_ID, 0);
    // The filter excludes files of type 'PICT' (ioFlFndrInfo.fdType).
    let mut words = vec![d_form_u(32, 3, 3, 32)]; // lwz r3, 32(r3)
    words.extend(sf_test_load_address(4, u32::from_be_bytes(*b"PICT")));
    words.extend([
        x_form(31, 0, 3, 4, 0, false), // cmpw r3, r4
        d_form_u(14, 3, 0, 0),         // li r3, 0
        0x4082_0008,                   // bne +8
        d_form_u(14, 3, 0, 1),         // li r3, 1
        BLR,
    ]);
    sf_test_install_code(&mut loaded, SF_TEST_FILE_FILTER, &words);
    loaded.cpu.gpr[5] = SF_TEST_FILE_FILTER;

    let dialog = sf_test_run_open(&mut loaded);

    let state = loaded
        .toolbox_startup
        .standard_file_custom
        .as_ref()
        .unwrap();
    let names: Vec<&[u8]> = state
        .entries
        .iter()
        .map(|entry| entry.name.as_slice())
        .collect();
    assert_eq!(names, [&b"Alpha"[..], b"Folder", b"System Folder"]);
    loaded.set_event_queue([sf_test_key(0x1b)]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(0));
}

#[test]
fn custom_get_file_filter_sees_events_and_can_handle_them() {
    let your_data = 0x1234_5678;
    let mut loaded = custom_get_file_app(0, SF_TEST_FILTER, your_data);
    install_sf_test_filter(&mut loaded);

    // The filter declines the dialog's update event.
    let dialog = sf_test_run_open(&mut loaded);
    let calls = loaded.memory.read_u32_be(SF_TEST_FILTER_RECORD).unwrap();
    assert!(calls >= 1);
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_FILTER_RECORD + 4),
        Some(dialog)
    );
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_FILTER_RECORD + 8),
        Some(your_data)
    );

    // It handles a press outside every item by reporting the Cancel item.
    loaded
        .memory
        .write_u32_be(SF_TEST_FILTER_RECORD + 16, 1)
        .unwrap();
    loaded
        .memory
        .write_u32_be(SF_TEST_FILTER_RECORD + 20, 2)
        .unwrap();
    loaded.set_event_queue([sf_test_mouse_down((200, 20))]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_FILTER_RECORD + 12),
        Some(1)
    );
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(0));
}

#[test]
fn custom_get_file_accepts_the_selection_after_the_hook_s_last_call() {
    let your_data = 0x0bad_cafe;
    let mut loaded = custom_get_file_app(SF_TEST_HOOK, 0, your_data);
    install_sf_test_hook(&mut loaded, SF_TEST_REPLY + 12);
    let dialog = sf_test_run_open(&mut loaded);
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_HOOK_RECORD + 8),
        Some(your_data)
    );

    // A keystroke reaches the hook as sfHookCharOffset plus its character
    // before it selects by name.
    loaded.set_event_queue([sf_test_key(b'b')]);
    sf_test_run_open(&mut loaded);
    assert_eq!(
        sf_test_hook_items(&mut loaded),
        [-1, 0x1000 + i32::from(b'b')]
    );
    assert_eq!(
        loaded
            .toolbox_startup
            .standard_file_custom
            .as_ref()
            .unwrap()
            .selected,
        Some(1)
    );

    loaded.set_event_queue([sf_test_mouse_down((138 + 5, 258 + 20))]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(
        sf_test_hook_items(&mut loaded),
        [-1, 0x1000 + i32::from(b'b'), 1, -2]
    );
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(1));
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_REPLY + 2),
        Some(u32::from_be_bytes(*b"PICT"))
    );
    assert_eq!(
        loaded.memory.read_u16_be(SF_TEST_REPLY + 6),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_REPLY + 8),
        Some(PPC_ROOT_DIR_ID)
    );
    assert_eq!(sf_test_reply_name(&mut loaded, 12), b"Beta");
}

#[test]
fn custom_get_file_reply_holds_the_outcome_at_the_hook_s_last_call() {
    let accept = sf_test_mouse_down((138 + 5, 258 + 20));
    for (event, stale, good) in [(accept, 0, 1), (sf_test_key(0x1b), 1, 0)] {
        let mut loaded = custom_get_file_app(SF_TEST_HOOK, 0, 0);
        install_sf_test_hook(&mut loaded, SF_TEST_REPLY);
        loaded.memory.write_u8(SF_TEST_REPLY, stale).unwrap();
        let dialog = sf_test_run_open(&mut loaded);
        loaded.set_event_queue([event]);
        sf_test_run_closed(&mut loaded, dialog);
        assert_eq!(sf_test_hook_items(&mut loaded).last(), Some(&-2));
        // The hook logs the reply's first word on each call.
        assert_eq!(loaded.memory.read_u8(SF_TEST_HOOK_RECORD + 12), Some(good));
        assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(good));
    }
}

#[test]
fn custom_get_file_leaves_typing_to_the_application_s_text_field() {
    let mut loaded =
        custom_get_file_app_with_layout(SfTestLayout::ModernGetWithField, SF_TEST_HOOK, 0, 0);
    install_sf_test_hook(&mut loaded, SF_TEST_REPLY);
    let dialog = sf_test_run_open(&mut loaded);
    let selected = |loaded: &PpcLoadedApp| {
        loaded
            .toolbox_startup
            .standard_file_custom
            .as_ref()
            .unwrap()
            .selected
    };
    assert_eq!(selected(&loaded), Some(0));

    // The letter goes into the field instead of selecting "Beta".
    loaded.set_event_queue([sf_test_key(b'B')]);
    sf_test_run_open(&mut loaded);
    let items =
        ppc_dialog_items_for_dialog(&mut loaded.memory, &test_handle_records!(loaded), dialog)
            .unwrap();
    assert_eq!(
        ppc_handle_bytes(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            items[10].handle
        )
        .unwrap(),
        b"B"
    );
    assert_eq!(selected(&loaded), Some(0));

    // The down arrow still moves the selection, and Return opens it.
    loaded.set_event_queue([sf_test_key(0x1f)]);
    sf_test_run_open(&mut loaded);
    assert_eq!(selected(&loaded), Some(1));
    loaded.set_event_queue([sf_test_key(0x0d)]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(sf_test_reply_name(&mut loaded, 12), b"Beta");
}

/// Install an activation procedure that logs its four arguments.
///
/// Record: call count, three unused words, then 16 calls of four words.
fn install_sf_test_activate(loaded: &mut PpcLoadedApp) {
    let mut words = sf_test_load_address(11, SF_TEST_ACTIVATE_RECORD).to_vec();
    words.extend([
        d_form_u(32, 12, 11, 0), // lwz r12, 0(r11)
        (21 << 26) | (12 << 21) | (10 << 16) | (4 << 11) | (27 << 1), // slwi r10, r12, 4
        x_form(31, 10, 10, 11, 266, false), // add r10, r10, r11
        d_form_u(36, 3, 10, 16), // stw r3, 16(r10)
        d_form_u(36, 4, 10, 20), // stw r4, 20(r10)
        d_form_u(36, 5, 10, 24), // stw r5, 24(r10)
        d_form_u(36, 6, 10, 28), // stw r6, 28(r10)
        d_form_u(14, 12, 12, 1), // addi r12, r12, 1
        d_form_u(36, 12, 11, 0), // stw r12, 0(r11)
        BLR,
    ]);
    sf_test_install_code(loaded, SF_TEST_ACTIVATE, &words);
    loaded
        .memory
        .add_region(SF_TEST_ACTIVATE_RECORD, vec![0; 16 + 16 * 16]);
}

/// The (item, activating) pairs the activation procedure has been called
/// with, each with the dialog and the caller's data pointer.
fn sf_test_activations(loaded: &mut PpcLoadedApp, dialog: u32) -> Vec<(u32, u32)> {
    let count = loaded.memory.read_u32_be(SF_TEST_ACTIVATE_RECORD).unwrap();
    assert!(count <= 16, "the activation log holds 16 calls");
    (0..count)
        .map(|index| {
            let call = SF_TEST_ACTIVATE_RECORD + 16 + index * 16;
            let mut word = |offset| loaded.memory.read_u32_be(call + offset).unwrap();
            assert_eq!((word(0), word(12)), (dialog, SF_TEST_YOUR_DATA));
            (word(4), word(8))
        })
        .collect()
}

fn sf_test_write_active_list(loaded: &mut PpcLoadedApp, list: u32, count: i16, items: &[i16]) {
    let bytes = std::iter::once(&count)
        .chain(items)
        .flat_map(|word| word.to_be_bytes())
        .collect();
    loaded.memory.add_region(list, bytes);
}

fn sf_test_set_stack_argument(loaded: &mut PpcLoadedApp, slot: usize, value: u32) {
    let address =
        ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT + slot)
            .unwrap();
    loaded.memory.write_u32_be(address, value).unwrap();
}

/// CustomGetFile with a text field of the application's own, item 11, the
/// active list at `list` and an activation procedure.
fn custom_get_file_app_with_active_list(list: u32) -> PpcLoadedApp {
    let mut loaded =
        custom_get_file_app_with_layout(SfTestLayout::ModernGetWithField, 0, 0, SF_TEST_YOUR_DATA);
    install_sf_test_activate(&mut loaded);
    sf_test_set_stack_argument(&mut loaded, 0, list);
    sf_test_set_stack_argument(&mut loaded, 1, SF_TEST_ACTIVATE);
    loaded
}

fn sf_test_send(loaded: &mut PpcLoadedApp, event: PpcQueuedEvent) {
    loaded.set_event_queue([event]);
    sf_test_run_open(loaded);
}

fn sf_test_selected(loaded: &PpcLoadedApp) -> Option<usize> {
    loaded
        .toolbox_startup
        .standard_file_custom
        .as_ref()
        .unwrap()
        .selected
}

fn sf_test_item_text(loaded: &mut PpcLoadedApp, dialog: u32, item: usize) -> Vec<u8> {
    let items =
        ppc_dialog_items_for_dialog(&mut loaded.memory, &test_handle_records!(loaded), dialog)
            .unwrap();
    ppc_handle_bytes(
        &mut loaded.memory,
        &test_handle_records!(loaded),
        items[item - 1].handle,
    )
    .unwrap()
}

#[test]
fn custom_get_file_tab_moves_the_keyboard_through_the_active_list() {
    // Item 10 is a button, which takes no typing; the dialog has no item
    // 99, -3 or 0.
    let items = [7, 11, 99, 10, -3, 0, 7];
    let mut loaded = custom_get_file_app_with_active_list(SF_TEST_ACTIVE_LIST);
    sf_test_write_active_list(&mut loaded, SF_TEST_ACTIVE_LIST, 7, &items);
    let caller_sp = loaded.cpu.gpr[1];
    let dialog = sf_test_run_open(&mut loaded);
    assert_eq!(sf_test_activations(&mut loaded, dialog), []);

    // The file list has the keyboard first.
    sf_test_send(&mut loaded, sf_test_key(b'b'));
    assert_eq!(sf_test_selected(&loaded), Some(1));
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 11), b"");

    sf_test_send(&mut loaded, sf_test_key(b'\t'));
    let mut calls = vec![(7, 0), (11, 1)];
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    sf_test_send(&mut loaded, sf_test_key(b'S'));
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 11), b"S");
    assert_eq!(sf_test_selected(&loaded), Some(1));

    sf_test_send(&mut loaded, sf_test_key(b'\t'));
    calls.extend([(11, 0), (10, 1)]);
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    for character in [b'S', 0x1f] {
        sf_test_send(&mut loaded, sf_test_key(character));
    }
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 11), b"S");
    assert_eq!(sf_test_selected(&loaded), Some(1));

    // Tab goes from the last item back to the first.
    sf_test_send(&mut loaded, sf_test_key(b'\t'));
    calls.extend([(10, 0), (7, 1)]);
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    sf_test_send(&mut loaded, sf_test_key(0x1e));
    assert_eq!(sf_test_selected(&loaded), Some(0));
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 11), b"S");

    loaded.set_event_queue([sf_test_key(0x0d)]);
    sf_test_run_closed(&mut loaded, dialog);
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    assert_eq!(sf_test_reply_name(&mut loaded, 12), b"Alpha");
    assert_eq!(loaded.cpu.gpr[1], caller_sp);
}

#[test]
fn custom_get_file_clicks_activate_only_listed_items() {
    let field = sf_test_mouse_down((204, 40));
    let mut loaded = custom_get_file_app_with_active_list(SF_TEST_ACTIVE_LIST);
    sf_test_write_active_list(&mut loaded, SF_TEST_ACTIVE_LIST, 2, &[11, 7]);
    let dialog = sf_test_run_open(&mut loaded);
    sf_test_send(&mut loaded, field);
    let mut calls = vec![(7, 0), (11, 1)];
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    sf_test_send(&mut loaded, sf_test_key(b'S'));
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 11), b"S");
    sf_test_send(&mut loaded, sf_test_mouse_down(sf_test_list_row(1)));
    calls.extend([(11, 0), (7, 1)]);
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    assert_eq!(sf_test_selected(&loaded), Some(1));

    // With the file list alone listed, neither a click nor Tab moves the
    // keyboard to the text field.
    let mut loaded = custom_get_file_app_with_active_list(SF_TEST_ACTIVE_LIST);
    sf_test_write_active_list(&mut loaded, SF_TEST_ACTIVE_LIST, 1, &[7, 11]);
    let dialog = sf_test_run_open(&mut loaded);
    for event in [field, sf_test_key(b'\t'), sf_test_key(b's')] {
        sf_test_send(&mut loaded, event);
    }
    assert_eq!(sf_test_activations(&mut loaded, dialog), []);
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 11), b"");
    assert_eq!(sf_test_selected(&loaded), Some(3));
}

#[test]
fn custom_get_file_without_a_usable_active_list_types_into_the_text_field() {
    const LIST: u32 = 0x7000_0000;
    // (list address, count, the item numbers in memory)
    let cases: [(u32, i16, &[i16]); 6] = [
        (0, 2, &[7, 11]),
        (LIST, 0, &[7, 11]),
        (LIST, -1, &[7, 11]),
        (LIST, 3, &[7, 11]),
        (LIST, i16::MAX, &[7, 11]),
        (LIST, 2, &[0, 99]),
    ];
    for (list, count, items) in cases {
        let mut loaded = custom_get_file_app_with_active_list(list);
        sf_test_write_active_list(&mut loaded, LIST, count, items);
        let dialog = sf_test_run_open(&mut loaded);
        for character in [b'S', b'\t', b'S'] {
            sf_test_send(&mut loaded, sf_test_key(character));
        }
        // Tab selects the field's text, which the second letter replaces.
        assert_eq!(sf_test_item_text(&mut loaded, dialog, 11), b"S");
        assert_eq!(sf_test_selected(&loaded), Some(0));
        assert_eq!(sf_test_activations(&mut loaded, dialog), []);
    }
}

/// CustomPutFile(prompt, defaultName, reply, dlgID, where, dlgHook,
/// filterProc, activeList, activate, yourDataPtr) with a hook that logs the
/// word at `probe`.
fn custom_put_file_app(default_name: &[u8], probe: u32) -> PpcLoadedApp {
    custom_put_file_app_with_layout(SfTestLayout::ModernPut, default_name, probe)
}

fn custom_put_file_app_with_layout(
    layout: SfTestLayout,
    default_name: &[u8],
    probe: u32,
) -> PpcLoadedApp {
    let mut loaded = sf_test_app(b"CustomPutFile", Some(layout));
    install_sf_test_hook(&mut loaded, probe);
    for (address, text) in [
        (SF_TEST_STRINGS, b"Save as:".as_slice()),
        (SF_TEST_STRINGS + 32, default_name),
    ] {
        assert!(ppc_write_pstring_bytes(&mut loaded.memory, address, text));
    }
    loaded.cpu.gpr[3] = SF_TEST_STRINGS;
    loaded.cpu.gpr[4] = SF_TEST_STRINGS + 32;
    loaded.cpu.gpr[5] = SF_TEST_REPLY;
    loaded.cpu.gpr[6] = SF_TEST_DIALOG_ID as u16 as u32;
    loaded.cpu.gpr[7] = sf_test_point(SF_TEST_ORIGIN);
    loaded.cpu.gpr[8] = SF_TEST_HOOK;
    loaded.cpu.gpr[9] = 0;
    loaded.cpu.gpr[10] = 0;
    loaded
}

#[test]
fn custom_put_file_tells_the_hook_s_last_call_whether_it_replaces_a_file() {
    for (name, replacing) in [(b"Alpha", 1), (b"Draft", 0)] {
        let mut loaded = custom_put_file_app(name, SF_TEST_REPLY);
        let dialog = sf_test_run_open(&mut loaded);
        loaded.set_event_queue([sf_test_key(0x0d)]);
        sf_test_run_closed(&mut loaded, dialog);
        assert_eq!(sf_test_hook_items(&mut loaded).last(), Some(&-2));
        // The hook logs the reply's first word: sfGood, then sfReplacing.
        for reply in [SF_TEST_HOOK_RECORD + 12, SF_TEST_REPLY] {
            assert_eq!(loaded.memory.read_u8(reply), Some(1));
            assert_eq!(loaded.memory.read_u8(reply + 1), Some(replacing));
        }
    }
}

#[test]
fn custom_put_file_returns_the_name_typed_in_the_dialog_s_field() {
    let mut loaded = custom_put_file_app(b"Draft", SF_TEST_REPLY + 12);

    let dialog = sf_test_run_open(&mut loaded);
    let items =
        ppc_dialog_items_for_dialog(&mut loaded.memory, &test_handle_records!(loaded), dialog)
            .unwrap();
    assert_eq!(
        ppc_handle_bytes(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            items[9].handle
        )
        .unwrap(),
        b"Draft"
    );
    assert_eq!(
        ppc_handle_bytes(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            items[10].handle
        )
        .unwrap(),
        b"Save as:"
    );

    // Typing replaces the selected default name.
    loaded.set_event_queue([sf_test_key(b'N')]);
    sf_test_run_open(&mut loaded);
    loaded.set_event_queue([sf_test_key(0x0d)]);
    sf_test_run_closed(&mut loaded, dialog);

    assert_eq!(sf_test_hook_items(&mut loaded), [-1, 1, -2]);
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(1));
    assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY + 1), Some(0));
    assert_eq!(
        loaded.memory.read_u32_be(SF_TEST_REPLY + 8),
        Some(PPC_ROOT_DIR_ID)
    );
    assert_eq!(sf_test_reply_name(&mut loaded, 12), b"N");
}

#[test]
fn standard_file_without_a_dialog_template_keeps_the_standard_dialog() {
    // No dialog ID, and a dialog ID no open resource file has.
    for dialog_id in [0, 999] {
        let mut loaded = sfp_get_file_app(Some(SfTestLayout::LegacyGet), dialog_id, SF_TEST_HOOK);
        install_sf_test_hook(&mut loaded, SF_TEST_REPLY + 10);

        let probe = loaded.run_with_hle_imports(4096);

        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded.toolbox_startup.standard_file_custom.is_none());
        let tracking = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .expect("the standard dialog is up");
        assert_eq!(tracking.entries.len(), 4);
        assert_eq!(loaded.memory.read_u32_be(SF_TEST_HOOK_RECORD), Some(0));
        assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(0xaa));
    }
}

#[test]
fn folder_popup_item_can_be_wider_than_the_file_list() {
    let (popup, list) = ((12, 18, 31, 213), (35, 18, 163, 210));
    assert_eq!(
        ppc_standard_file_folder_popup_rect(popup, list, &[(42, b"Folder".to_vec())]),
        (12, 17, 31, 212)
    );
    // A long name is cut off at the list's width.
    assert_eq!(
        ppc_standard_file_folder_popup_rect((12, 18, 31, 92), list, &[(42, vec![b'W'; 60])]),
        (12, 18, 31, 210)
    );
}

#[test]
fn original_get_dialog_with_an_empty_scroll_bar_item_keeps_the_bar_in_the_list() {
    use super::super::dispatch_dialog::ppc_parse_dialog_items;
    use super::super::dispatch_standard_file::PpcStandardFileMode;
    use super::super::dispatch_standard_file_custom::ppc_sf_custom_rects;
    let user = PPC_DIALOG_ITEM_USER_ITEM;
    let rects = |scroll: (i16, i16, i16, i16)| {
        let mut items: Vec<_> = (0..6)
            .map(|_| make_test_ditl_item_typed(0, 0, 0, 0, user, b""))
            .collect();
        items.push(make_test_ditl_item_typed(75, 10, 221, 202, user, b""));
        items.push(make_test_ditl_item_typed(
            scroll.0, scroll.1, scroll.2, scroll.3, user, b"",
        ));
        let items = ppc_parse_dialog_items(&make_test_ditl(&items)).unwrap();
        let rects = ppc_sf_custom_rects(&items, PpcStandardFileMode::GetLegacy, &[]);
        (rects.list, rects.scroll)
    };
    assert_eq!(
        rects((75, 201, 221, 217)),
        (Some((75, 10, 221, 202)), Some((75, 201, 221, 217)))
    );
    assert_eq!(
        rects((0, 0, 0, 0)),
        (Some((75, 10, 221, 187)), Some((75, 186, 221, 202)))
    );
}

#[test]
fn oversized_dialog_items_are_not_used_as_the_file_list() {
    use super::super::dispatch_dialog::ppc_parse_dialog_items;
    use super::super::dispatch_standard_file::PpcStandardFileMode;
    use super::super::dispatch_standard_file_custom::ppc_sf_custom_rects;
    let user = PPC_DIALOG_ITEM_USER_ITEM;
    let rects = |mode, list: (i16, i16, i16, i16), scroll: (i16, i16, i16, i16)| {
        let mut items: Vec<_> = (0..6)
            .map(|_| make_test_ditl_item_typed(0, 0, 0, 0, user, b""))
            .collect();
        for (top, left, bottom, right) in [list, scroll] {
            items.push(make_test_ditl_item_typed(
                top, left, bottom, right, user, b"",
            ));
        }
        let items = ppc_parse_dialog_items(&make_test_ditl(&items)).unwrap();
        ppc_sf_custom_rects(&items, mode, &[(42, b"Folder".to_vec())])
    };
    let list = (75, 10, 221, 202);
    let bar = (75, 201, 221, 217);
    let wide = (75, -20_000, 221, 20_000);
    let tall = (-20_000, 10, 20_000, 202);
    let far = (75, 32_700, 221, 32_760);
    for mode in [
        PpcStandardFileMode::GetLegacy,
        PpcStandardFileMode::GetModern,
        PpcStandardFileMode::PutModern,
    ] {
        for oversized in [wide, tall, far] {
            assert_eq!(rects(mode, oversized, bar).list, None);
        }
    }
    // Without a usable scroll bar item, the bar is drawn inside the list.
    for oversized in [wide, tall, far] {
        let rects = rects(PpcStandardFileMode::GetLegacy, list, oversized);
        assert_eq!(rects.list, Some((75, 10, 221, 187)));
        assert_eq!(rects.scroll, Some((75, 186, 221, 202)));
    }
    // Each item is usable, but a rectangle around both is not.
    let apart = rects(
        PpcStandardFileMode::GetLegacy,
        (75, -20_000, 221, -19_800),
        (75, 20_000, 221, 20_016),
    );
    assert!(apart.list.is_some() && apart.scroll.is_some());
    // A folder popup much wider than a list near the left limit.
    let _ = rects(
        PpcStandardFileMode::GetModern,
        (75, -30_000, 221, -29_800),
        (40, -10_000, 60, 20_000),
    );
}

#[test]
fn custom_dialogs_need_a_whole_reply_record_in_writable_memory() {
    const RECORD: u32 = 0x7000_0000;
    // CustomGetFile takes a StandardFileReply, SFPGetFile an SFReply.
    let calls: [(fn() -> PpcLoadedApp, usize, u32); 2] = [
        (|| custom_get_file_app(SF_TEST_HOOK, 0, 0), 6, 88),
        (
            || {
                sfp_get_file_app(
                    Some(SfTestLayout::LegacyGet),
                    SF_TEST_DIALOG_ID,
                    SF_TEST_HOOK,
                )
            },
            9,
            74,
        ),
    ];
    // What a reply that wraps around could reach, and CurDirStore.
    let low_memory = |loaded: &mut PpcLoadedApp| -> Vec<Option<u8>> {
        let cur_dir_store = crate::memory::globals::addr::CUR_DIR_STORE;
        (0..0x100)
            .chain(cur_dir_store..cur_dir_store + 4)
            .map(|address| loaded.memory.read_u8(address))
            .collect()
    };
    for (app, reply_register, size) in calls {
        let run = |reply: u32, mapped: u32| {
            let mut loaded = app();
            loaded
                .memory
                .add_region(RECORD, vec![0xaa; mapped as usize]);
            assert_eq!(loaded.memory.read_u8(RECORD + mapped), None);
            install_sf_test_hook(&mut loaded, SF_TEST_REPLY);
            loaded.cpu.gpr[reply_register] = reply;
            loaded
        };
        for (reply, mapped) in [
            (RECORD, size - 1),
            (RECORD, 1),
            (0, size),
            (u32::MAX, size),
            (u32::MAX - 40, size),
        ] {
            let mut loaded = run(reply, mapped);
            let before = low_memory(&mut loaded);
            sf_test_run_closed(&mut loaded, 0);
            assert_eq!(low_memory(&mut loaded), before, "reply={reply:08x}");
            assert_eq!(loaded.memory.read_u32_be(SF_TEST_HOOK_RECORD), Some(0));
            for offset in 0..mapped {
                assert_eq!(loaded.memory.read_u8(RECORD + offset), Some(0xaa));
            }
        }
        let mut loaded = run(RECORD, size);
        sf_test_run_open(&mut loaded);
    }
}

#[test]
fn custom_put_file_moves_the_keyboard_between_the_name_and_the_file_list() {
    // A NIL list means the same two targets.
    for (list, activate) in [
        (SF_TEST_ACTIVE_LIST, SF_TEST_ACTIVATE),
        (SF_TEST_ACTIVE_LIST, 0),
        (0, SF_TEST_ACTIVATE),
        (0, 0),
    ] {
        let mut loaded = custom_put_file_app(b"Draft", SF_TEST_REPLY);
        install_sf_test_activate(&mut loaded);
        // The name field has the keyboard first, wherever it is listed.
        sf_test_write_active_list(&mut loaded, SF_TEST_ACTIVE_LIST, 2, &[7, 10]);
        loaded.cpu.gpr[10] = list;
        sf_test_set_stack_argument(&mut loaded, 0, activate);
        sf_test_set_stack_argument(&mut loaded, 1, SF_TEST_YOUR_DATA);
        let dialog = sf_test_run_open(&mut loaded);

        // In the list, the arrows and letters select folders alone.
        sf_test_send(&mut loaded, sf_test_key(b'\t'));
        assert_eq!(sf_test_selected(&loaded), None);
        for (character, selected) in [(0x1f, 2), (0x1f, 3), (0x1e, 2), (0x1e, 2), (b's', 3)] {
            sf_test_send(&mut loaded, sf_test_key(character));
            assert_eq!(sf_test_selected(&loaded), Some(selected));
        }
        assert_eq!(sf_test_item_text(&mut loaded, dialog, 10), b"Draft");

        // Back in the name field, typing replaces the whole name and Return
        // saves under it instead of opening the folder.
        sf_test_send(&mut loaded, sf_test_key(b'\t'));
        assert_eq!(sf_test_selected(&loaded), None);
        sf_test_send(&mut loaded, sf_test_key(b'N'));
        assert_eq!(sf_test_item_text(&mut loaded, dialog, 10), b"N");
        loaded.set_event_queue([sf_test_key(0x0d)]);
        sf_test_run_closed(&mut loaded, dialog);
        assert_eq!(loaded.memory.read_u8(SF_TEST_REPLY), Some(1));
        assert_eq!(sf_test_reply_name(&mut loaded, 12), b"N");
        let calls: &[(u32, u32)] = if activate == 0 {
            &[]
        } else {
            &[(10, 0), (7, 1), (7, 0), (10, 1)]
        };
        assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    }
}

#[test]
fn custom_put_file_without_an_active_list_accepts_clicks_in_the_application_s_field() {
    let field = sf_test_mouse_down((204, 280));
    let mut loaded =
        custom_put_file_app_with_layout(SfTestLayout::ModernPutWithField, b"Draft", SF_TEST_REPLY);
    install_sf_test_activate(&mut loaded);
    sf_test_set_stack_argument(&mut loaded, 0, SF_TEST_ACTIVATE);
    sf_test_set_stack_argument(&mut loaded, 1, SF_TEST_YOUR_DATA);
    let dialog = sf_test_run_open(&mut loaded);

    sf_test_send(&mut loaded, field);
    sf_test_send(&mut loaded, sf_test_key(b'S'));
    let mut calls = vec![(10, 0), (13, 1)];
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 13), b"S");
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 10), b"Draft");

    // A click in the file list takes the keyboard back from the field.
    sf_test_send(&mut loaded, sf_test_mouse_down(sf_test_list_row(2)));
    sf_test_send(&mut loaded, sf_test_key(b's'));
    calls.extend([(13, 0), (7, 1)]);
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    assert_eq!(sf_test_selected(&loaded), Some(3));
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 13), b"S");

    // From the field, Tab goes to the first default target.
    sf_test_send(&mut loaded, field);
    sf_test_send(&mut loaded, sf_test_key(b'\t'));
    calls.extend([(7, 0), (13, 1), (13, 0), (10, 1)]);
    assert_eq!(sf_test_activations(&mut loaded, dialog), calls);
    sf_test_send(&mut loaded, sf_test_key(b'N'));
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 10), b"N");
}

#[test]
fn custom_put_file_click_below_the_last_entry_activates_the_file_list() {
    let mut loaded = custom_put_file_app(b"Draft", SF_TEST_REPLY);
    install_sf_test_activate(&mut loaded);
    sf_test_set_stack_argument(&mut loaded, 0, SF_TEST_ACTIVATE);
    sf_test_set_stack_argument(&mut loaded, 1, SF_TEST_YOUR_DATA);
    let dialog = sf_test_run_open(&mut loaded);
    let entries = &loaded
        .toolbox_startup
        .standard_file_custom
        .as_ref()
        .unwrap()
        .entries;
    let blank_row = sf_test_list_row(entries.len() as i16);
    assert!(blank_row.0 < SF_TEST_LIST.2);

    sf_test_send(&mut loaded, sf_test_mouse_down(blank_row));
    assert_eq!(sf_test_activations(&mut loaded, dialog), [(10, 0), (7, 1)]);
    assert_eq!(sf_test_selected(&loaded), None);
    sf_test_send(&mut loaded, sf_test_key(b's'));
    assert_eq!(sf_test_selected(&loaded), Some(3));
    assert_eq!(sf_test_item_text(&mut loaded, dialog, 10), b"Draft");
}

#[test]
fn custom_put_file_typing_past_the_last_folder_selects_it() {
    let mut loaded = custom_put_file_app(b"Draft", SF_TEST_REPLY);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Zeta".to_string(),
        data: b"data".to_vec().into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"TEXT"),
        finder_flags: 0,
        dirty: false,
    });
    sf_test_run_open(&mut loaded);
    sf_test_send(&mut loaded, sf_test_key(b'\t'));
    // The files after the last folder cannot be selected.
    sf_test_send(&mut loaded, sf_test_key(b'z'));
    assert_eq!(sf_test_selected(&loaded), Some(3));
}
