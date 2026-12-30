use super::*;

const SCRATCH: u32 = PPC_DATA_BASE + 0x1000;

fn loaded_with(symbol: &[u8]) -> PpcLoadedApp {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(symbol)).unwrap();
    loaded.memory.add_region(SCRATCH, vec![0; 0x400]);
    loaded
}

fn ae(operation: PpcAppleEventCompatibilityOperation) -> PpcImportDispatcherTarget {
    PpcImportDispatcherTarget::AppleEventCompatibility(operation)
}

fn system(operation: PpcSystemCompatibilityOperation) -> PpcImportDispatcherTarget {
    PpcImportDispatcherTarget::SystemCompatibility(operation)
}

fn toolbox(operation: PpcToolboxCompatOperation) -> PpcImportDispatcherTarget {
    PpcImportDispatcherTarget::ToolboxCompat(operation)
}

#[test]
fn system_imports_resolve_to_native_targets() {
    for symbol in [
        "AECoercePtr",
        "AEGetTheCurrentEvent",
        "AESizeOfNthItem",
        "CMAbort",
        "CMActivate",
        "CMEvent",
        "CMGetConnEnvirons",
        "CMGetToolName",
        "CMGetUserData",
        "CMReset",
        "CMResume",
        "CMSetUserData",
        "CountComponents",
        "GetComponentInfo",
        "CrsrDevButtons",
        "CrsrDevDisposeDevice",
        "CrsrDevFlush",
        "CrsrDevMove",
        "CrsrDevNewDevice",
        "CrsrDevSetButtons",
        "CrsrDevUnitsPerInch",
        "DMDisableDisplay",
        "DMEnableDisplay",
        "DateToSeconds",
        "DeferUserFn",
        "EGetInfo",
        "GetPageState",
        "InlineGetHandleSize",
        "LMGetApplLimit",
        "LMGetEventQueue",
        "LMGetROM85",
        "LMGetWMgrPort",
        "LMSetCursorNew",
        "LMSetMouseTemp",
        "LMSetRawMouseLocation",
        "MIDIConnectData",
        "MaxMemSys",
        "OpenSlot",
        "PrDlgMain",
        "PrJobInit",
        "ReplaceGestaltValue",
        "SerStatus",
        "SleepQInstall",
        "SleepQRemove",
        "SysBreak",
        "SystemEvent",
    ] {
        assert_ne!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::Unsupported,
            "{symbol}"
        );
    }
    for (symbol, target) in [
        (
            "InlineGetHandleSize",
            PpcImportDispatcherTarget::GetHandleSize,
        ),
        ("MaxMemSys", PpcImportDispatcherTarget::MaxMem),
        ("LMGetApplLimit", PpcImportDispatcherTarget::GetApplLimit),
        (
            "LMGetEventQueue",
            system(PpcSystemCompatibilityOperation::GetEvQHdr),
        ),
        (
            "SerStatus",
            toolbox(PpcToolboxCompatOperation::UnopenedDriver),
        ),
        (
            "DMDisableDisplay",
            PpcImportDispatcherTarget::ReturnError(-6220),
        ),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            target,
            "{symbol}"
        );
    }
}

#[test]
fn apple_event_pointer_coercion_item_sizes_and_current_event() {
    let mut loaded = loaded_with(b"AECoercePtr");
    let (text, result) = (SCRATCH, SCRATCH + 0x10);
    loaded.memory.write_bytes(text, b"cows").unwrap();
    let text_type = u32::from_be_bytes(*b"TEXT");
    loaded.cpu.gpr[3] = text_type;
    loaded.cpu.gpr[4] = text;
    loaded.cpu.gpr[5] = 4;
    loaded.cpu.gpr[6] = text_type;
    loaded.cpu.gpr[7] = result;
    run_test_import(
        &mut loaded,
        ae(PpcAppleEventCompatibilityOperation::CoercePtr),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(result), Some(text_type));
    assert_ne!(loaded.memory.read_u32_be(result + 4), Some(0));

    loaded.cpu.gpr[3] = text_type;
    loaded.cpu.gpr[4] = text;
    loaded.cpu.gpr[5] = 4;
    loaded.cpu.gpr[6] = u32::from_be_bytes(*b"long");
    loaded.cpu.gpr[7] = SCRATCH + 0x20;
    run_test_import(
        &mut loaded,
        ae(PpcAppleEventCompatibilityOperation::CoercePtr),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-1700));
    assert_eq!(loaded.memory.read_u32_be(SCRATCH + 0x24), Some(0));

    let list = SCRATCH + 0x40;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = list;
    run_test_import(
        &mut loaded,
        ae(PpcAppleEventCompatibilityOperation::CreateList),
    );
    loaded.cpu.gpr[3] = list;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = result;
    run_test_import(
        &mut loaded,
        ae(PpcAppleEventCompatibilityOperation::PutDesc),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    let (type_out, size_out) = (SCRATCH + 0x60, SCRATCH + 0x64);
    loaded.cpu.gpr[3] = list;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = type_out;
    loaded.cpu.gpr[6] = size_out;
    run_test_import(
        &mut loaded,
        ae(PpcAppleEventCompatibilityOperation::SizeOfNthItem),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(type_out), Some(text_type));
    assert_eq!(loaded.memory.read_u32_be(size_out), Some(4));
    loaded.cpu.gpr[3] = list;
    loaded.cpu.gpr[4] = 2;
    run_test_import(
        &mut loaded,
        ae(PpcAppleEventCompatibilityOperation::SizeOfNthItem),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-1701));

    let current = SCRATCH + 0x80;
    loaded
        .memory
        .write_u32_be(current + 4, 0xdead_beef)
        .unwrap();
    loaded.cpu.gpr[3] = current;
    run_test_import(
        &mut loaded,
        ae(PpcAppleEventCompatibilityOperation::GetTheCurrentEvent),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(current),
        Some(u32::from_be_bytes(*b"null"))
    );
    assert_eq!(loaded.memory.read_u32_be(current + 4), Some(0));
}

#[test]
fn communications_toolbox_and_component_queries_find_nothing() {
    let mut loaded = loaded_with(b"CMGetToolName");
    loaded.memory.write_u8(SCRATCH, 5).unwrap();
    loaded.cpu.gpr[3] = 7;
    loaded.cpu.gpr[4] = SCRATCH;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "CMGetToolName"),
    );
    assert_eq!(loaded.memory.read_u8(SCRATCH), Some(0));
    for (symbol, expected) in [
        ("CMGetUserData", 0),
        ("CMGetConnEnvirons", ppc_i16_result(-1)),
        ("CountComponents", 0),
        ("GetComponentInfo", ppc_i16_result(-3000)),
    ] {
        loaded.cpu.gpr[3] = 0;
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", symbol),
        );
        assert_eq!(loaded.cpu.gpr[3], expected, "{symbol}");
    }
}

#[test]
fn cursor_device_records_hold_settings_and_move_the_mouse_globals() {
    use crate::memory::globals::addr;
    let mut loaded = loaded_with(b"CrsrDevNewDevice");
    loaded.cpu.gpr[3] = SCRATCH;
    run_test_import(
        &mut loaded,
        system(PpcSystemCompatibilityOperation::CursorDeviceNew),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let device = loaded.memory.read_u32_be(SCRATCH).unwrap();
    assert_ne!(device, 0);

    // Adjacent byte-sized fields and the buttonOp array must survive
    // updates to cntButtons and buttons (Universal Interfaces CursorDevices.h).
    loaded.memory.write_bytes(device + 24, &[0xa5; 12]).unwrap();
    for (operation, value, offset) in [
        (
            PpcSystemCompatibilityOperation::CursorDeviceSetButtons,
            3,
            25,
        ),
        (PpcSystemCompatibilityOperation::CursorDeviceButtons, 1, 27),
    ] {
        loaded.cpu.gpr[3] = device;
        loaded.cpu.gpr[4] = value;
        run_test_import(&mut loaded, system(operation));
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u8(device + offset), Some(value as u8));
    }
    for offset in [24, 26, 28, 29, 30, 31, 32, 33, 34, 35] {
        assert_eq!(loaded.memory.read_u8(device + offset), Some(0xa5));
    }
    loaded.cpu.gpr[3] = device;
    loaded.cpu.gpr[4] = 400 << 16;
    run_test_import(
        &mut loaded,
        system(PpcSystemCompatibilityOperation::CursorDeviceUnitsPerInch),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(device + 20), Some(400 << 16));

    loaded.set_input_snapshot(PpcInputSnapshot {
        key_map: [0; 16],
        mouse_button: true,
        mouse_v: 100,
        mouse_h: 200,
    });
    loaded.input_sprocket.device_mouse_h = Some(190);
    loaded.input_sprocket.device_mouse_v = Some(95);
    loaded.cpu.gpr[3] = device;
    loaded.cpu.gpr[4] = (-20i32) as u32;
    loaded.cpu.gpr[5] = 5;
    run_test_import(
        &mut loaded,
        system(PpcSystemCompatibilityOperation::CursorDeviceMove),
    );
    for global in [addr::M_TEMP, addr::MOUSE_LOC, addr::MOUSE_LOC2] {
        assert_eq!(loaded.memory.read_u32_be(global), Some((105 << 16) | 180));
    }

    loaded.cpu.gpr[3] = device;
    run_test_import(
        &mut loaded,
        system(PpcSystemCompatibilityOperation::CursorDeviceFlush),
    );
    assert_eq!(loaded.current_input_snapshot().mouse_v, 105);
    assert_eq!(loaded.current_input_snapshot().mouse_h, 180);
    assert!(loaded.current_input_snapshot().mouse_button);
    assert_eq!(loaded.input_sprocket.device_mouse_h, Some(180));
    assert_eq!(loaded.input_sprocket.device_mouse_v, Some(105));
    let input = loaded.current_input_snapshot();
    assert_eq!(
        ppc_isp_device_element_next_event(
            PPC_ISP_MOUSE_X_ELEMENT,
            input,
            &mut loaded.input_sprocket,
        ),
        Some((10 * crate::loader::ppc::sprockets::PPC_ISP_MOUSE_DELTA_PER_PIXEL) as u32)
    );
    assert_eq!(
        ppc_isp_device_element_next_event(
            PPC_ISP_MOUSE_X_ELEMENT,
            input,
            &mut loaded.input_sprocket,
        ),
        None
    );
    assert_eq!(
        loaded.memory.read_u32_be(addr::MOUSE_LOC2),
        Some((105 << 16) | 180)
    );

    loaded.cpu.gpr[3] = device;
    run_test_import(
        &mut loaded,
        system(PpcSystemCompatibilityOperation::CursorDeviceDispose),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
}

fn write_date(memory: &mut PpcSectionMem, address: u32, fields: [u16; 6]) {
    for (index, field) in fields.into_iter().enumerate() {
        memory
            .write_u16_be(address + index as u32 * 2, field)
            .unwrap();
    }
}

#[test]
fn date_to_seconds_inverts_seconds_to_date() {
    let mut loaded = loaded_with(b"DateToSeconds");
    let (date, out) = (SCRATCH, SCRATCH + 0x20);
    for (fields, seconds) in [
        ([1904, 1, 1, 0, 0, 0], 0u32),
        ([2000, 1, 1, 0, 0, 0], 3_029_529_600),
        ([1999, 13, 1, 0, 0, 0], 3_029_529_600),
        ([1904, 3, 1, 1, 2, 3], 60 * 86_400 + 3_723),
    ] {
        write_date(&mut loaded.memory, date, fields);
        loaded.cpu.gpr[3] = date;
        loaded.cpu.gpr[4] = out;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DateToSeconds);
        assert_eq!(loaded.memory.read_u32_be(out), Some(seconds), "{fields:?}");
    }

    loaded.cpu.gpr[3] = 3_029_529_600 + 86_400 * 40 + 3_661;
    loaded.cpu.gpr[4] = date;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SecondsToDate);
    loaded.cpu.gpr[3] = date;
    loaded.cpu.gpr[4] = out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DateToSeconds);
    assert_eq!(
        loaded.memory.read_u32_be(out),
        Some(3_029_529_600 + 86_400 * 40 + 3_661)
    );
}

#[test]
fn replace_gestalt_value_requires_an_existing_selector() {
    let mut loaded = loaded_with(b"ReplaceGestaltValue");
    let response = SCRATCH;
    let custom = u32::from_be_bytes(*b"Xtst");
    loaded.cpu.gpr[3] = custom;
    loaded.cpu.gpr[4] = 7;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ReplaceGestaltValue);
    assert_eq!(
        loaded.cpu.gpr[3],
        ppc_i16_result(PPC_GESTALT_UNDEF_SELECTOR_ERR)
    );

    loaded.cpu.gpr[3] = custom;
    loaded.cpu.gpr[4] = 7;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGestaltValue);
    let system_version = u32::from_be_bytes(*b"sysv");
    for selector in [custom, system_version] {
        loaded.cpu.gpr[3] = selector;
        loaded.cpu.gpr[4] = 0x1234;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::ReplaceGestaltValue);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        loaded.cpu.gpr[3] = selector;
        loaded.cpu.gpr[4] = response;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::Gestalt);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u32_be(response), Some(0x1234));
    }
}

#[test]
fn peerless_interprocess_imports_succeed() {
    let mut loaded = loaded_with(b"PPCInit");
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ReserveMemSys"),
        dispatcher_target_for_import("InterfaceLib", "ReserveMem")
    );
    for symbol in ["PPCInit", "AEInstallCoercionHandler"] {
        loaded.cpu.gpr[3] = 1;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", symbol));
        assert_eq!(loaded.cpu.gpr[3], 0, "{symbol}");
    }
}

#[test]
fn top_map_handle_accessors_share_the_low_memory_global() {
    use crate::memory::globals::addr;
    let mut loaded = loaded_with(b"LMSetTopMapHndl");
    loaded.cpu.gpr[3] = 0x1234_5678;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "LMSetTopMapHndl"),
    );
    assert_eq!(loaded.memory.read_u32_be(addr::TOP_MAP_HNDL), Some(0x1234_5678));
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "LMGetTopMapHndl"),
    );
    assert_eq!(loaded.cpu.gpr[3], 0x1234_5678);
}

#[test]
fn fractional_width_setters_share_the_low_memory_global() {
    let mut loaded = loaded_with(b"SetFractEnable");
    for (symbol, value) in [("SetFractEnable", 1), ("LMSetFractEnable", 0)] {
        loaded.cpu.gpr[3] = value;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", symbol));
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", "LMGetFractEnable"),
        );
        assert_eq!(loaded.cpu.gpr[3], value, "{symbol}");
    }
}

#[test]
fn mmu32bit_getter_reports_32_bit_addressing() {
    let mut loaded = loaded_with(b"LMGetMMU32Bit");
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", "LMGetMMU32Bit"));
    assert_eq!(loaded.cpu.gpr[3], 1);
}

#[test]
fn system_font_setters_share_the_low_memory_globals() {
    // Quake's Options dialog swaps in Geneva 10 with LMSetSysFontFam and
    // LMSetSysFontSize, then restores the values it read back first.
    use crate::memory::globals::addr;
    let mut loaded = loaded_with(b"LMSetSysFontFam");
    for (getter, default) in [("LMGetSysFontFam", 0), ("LMGetSysFontSize", 12)] {
        loaded.cpu.gpr[3] = 0xffff_ffff;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", getter));
        assert_eq!(loaded.cpu.gpr[3], default, "{getter}");
    }
    for (setter, getter, address, value) in [
        ("LMSetSysFontFam", "LMGetSysFontFam", addr::SYS_FONT_FAM, 3),
        ("LMSetSysFontSize", "LMGetSysFontSize", addr::SYS_FONT_SIZE, 10),
    ] {
        loaded.cpu.gpr[3] = value;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", setter));
        assert_eq!(loaded.memory.read_u16_be(address), Some(value as u16), "{setter}");
        loaded.cpu.gpr[3] = 0;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", getter));
        assert_eq!(loaded.cpu.gpr[3], value, "{getter}");
    }
}

#[test]
fn application_font_accessors_share_the_ap_font_id_global() {
    use crate::memory::globals::addr;
    let mut loaded = loaded_with(b"LMGetApFontID");
    loaded.cpu.gpr[3] = 0xffff_ffff;
    run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", "LMGetApFontID"));
    assert_eq!(loaded.cpu.gpr[3], 3);

    loaded.cpu.gpr[3] = 4;
    run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", "LMSetApFontID"));
    assert_eq!(loaded.memory.read_u16_be(addr::AP_FONT_ID), Some(4));
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", "LMGetApFontID"));
    assert_eq!(loaded.cpu.gpr[3], 4);
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", "GetAppFont"));
    assert_eq!(loaded.cpu.gpr[3], 4);

    // Font IDs are signed shorts; both getters sign-extend them.
    loaded.cpu.gpr[3] = 0xffff;
    run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", "LMSetApFontID"));
    for getter in ["LMGetApFontID", "GetAppFont"] {
        loaded.cpu.gpr[3] = 0;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", getter));
        assert_eq!(loaded.cpu.gpr[3], 0xffff_ffff, "{getter}");
    }
}

#[test]
fn screen_resolution_accessors_report_the_seeded_72_dpi() {
    let mut loaded = loaded_with(b"LMGetScrHRes");
    for symbol in ["LMGetScrHRes", "LMGetScrVRes"] {
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", symbol));
        assert_eq!(loaded.cpu.gpr[3], 72, "{symbol}");
    }
}

#[test]
fn ppc_open_and_close_complete_their_parameter_blocks() {
    let mut loaded = loaded_with(b"PPCOpenSync");
    let pb = SCRATCH;
    for symbol in ["PPCOpenSync", "PPCCloseSync"] {
        loaded.memory.write_u16_be(pb + 16, 0xffff).unwrap();
        loaded.cpu.gpr[3] = pb;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", symbol));
        assert_eq!(loaded.cpu.gpr[3], 0, "{symbol}");
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(0), "{symbol}");
        if symbol == "PPCOpenSync" {
            assert_ne!(loaded.memory.read_u16_be(pb + 38), Some(0));
        }
    }
}

#[test]
fn peerless_high_level_event_lookups_report_no_port_or_process() {
    let mut loaded = loaded_with(b"GetSpecificHighLevelEvent");
    loaded.memory.write_u16_be(SCRATCH, 0).unwrap();
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[5] = SCRATCH;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "GetSpecificHighLevelEvent"),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(SCRATCH), Some((-903i16) as u16));
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "GetPortNameFromProcessSerialNumber"),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PROC_NOT_FOUND_ERR));
}

#[test]
fn icon_id_to_rgn_reports_failure_instead_of_leaving_the_region_stale() {
    let mut loaded = loaded_with(b"IconIDToRgn");
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "IconIDToRgn"),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn imperialism_low_memory_getters_read_current_values() {
    use crate::memory::globals::addr;
    let mut loaded = loaded_with(b"LMGetFSFCBLen");
    assert_eq!(loaded.memory.read_u16_be(addr::FS_FCB_LEN), Some(4));
    for (symbol, address, value) in [
        ("LMGetDoubleTime", addr::DOUBLE_TIME, 0xfedc_ba98),
        ("LMGetGZMoveHnd", addr::GZ_MOVE_HND, 0x1234_5678),
        ("LMGetGZRootHnd", addr::GZ_ROOT_HND, 0x8765_4321),
    ] {
        let target = dispatcher_target_for_import("InterfaceLib", symbol);
        assert_ne!(target, PpcImportDispatcherTarget::Unsupported, "{symbol}");
        assert_eq!(dispatcher_target_for_import("CarbonLib", symbol), target);
        loaded.memory.write_u32_be(address, value).unwrap();
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], value, "{symbol}");
        loaded.memory.write_u32_be(address, 0).unwrap();
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], 0, "{symbol}");
    }
    for (symbol, address) in [
        ("LMGetFSFCBLen", addr::FS_FCB_LEN),
        ("LMGetTheMenu", addr::THE_MENU),
    ] {
        let target = dispatcher_target_for_import("InterfaceLib", symbol);
        assert_ne!(target, PpcImportDispatcherTarget::Unsupported, "{symbol}");
        assert_eq!(dispatcher_target_for_import("CarbonLib", symbol), target);
        loaded.memory.write_u16_be(address, 0x8001).unwrap();
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], 0xffff_8001, "{symbol}");
        loaded.memory.write_u16_be(address, 0x1234).unwrap();
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], 0x1234, "{symbol}");
    }
}

#[test]
fn low_memory_driver_paging_and_printing_calls_report_the_runtime_state() {
    use crate::memory::globals::addr;
    let mut loaded = loaded_with(b"LMGetROM85");
    loaded.memory.write_u16_be(addr::ROM85, 0x3fff).unwrap();
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LowMemoryAccessor(PpcLowMemoryAccessor::GetRom85),
    );
    assert_eq!(loaded.cpu.gpr[3], 0x3fff);
    for (accessor, global) in [
        (PpcLowMemoryAccessor::SetMouseTemp, addr::M_TEMP),
        (PpcLowMemoryAccessor::SetRawMouseLocation, addr::MOUSE_LOC),
    ] {
        loaded.cpu.gpr[3] = (12 << 16) | 34;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::LowMemoryAccessor(accessor),
        );
        assert_eq!(loaded.memory.read_u32_be(global), Some((12 << 16) | 34));
    }
    loaded.cpu.gpr[3] = 0xff;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::LowMemoryAccessor(PpcLowMemoryAccessor::SetCursorNew),
    );
    // Cursor maintenance consumes CrsrNew and publishes MTemp as Mouse.
    // Apple Technical Note DV520, "How the Macintosh mouse/cursor mechanism works".
    assert_eq!(loaded.memory.read_u8(addr::CRSR_NEW), Some(0));
    assert_eq!(
        loaded.memory.read_u32_be(addr::MOUSE_LOC2),
        loaded.memory.read_u32_be(addr::M_TEMP)
    );

    run_test_import(&mut loaded, toolbox(PpcToolboxCompatOperation::WMgrPort));
    assert_eq!(loaded.cpu.gpr[3], PPC_WMGR_PORT);
    run_test_import(
        &mut loaded,
        toolbox(PpcToolboxCompatOperation::GetPageState),
    );
    assert_eq!(loaded.cpu.gpr[3], 2);

    loaded.memory.write_u16_be(SCRATCH + 16, 0).unwrap();
    loaded.cpu.gpr[3] = SCRATCH;
    run_test_import(&mut loaded, toolbox(PpcToolboxCompatOperation::OpenSlot));
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_OPEN_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(SCRATCH + 16),
        Some(PPC_OPEN_ERR as u16)
    );

    for symbol in ["PrJobInit", "PrDlgMain", "SystemEvent"] {
        loaded.cpu.gpr[3] = SCRATCH;
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", symbol),
        );
        assert_eq!(loaded.cpu.gpr[3], 0, "{symbol}");
    }

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DeferUserFn);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn cursor_device_enumeration_and_absolute_moves_expose_live_physical_state() {
    use crate::memory::globals::addr;
    for name in [
        b"CrsrDevNextDevice".as_slice(),
        b"CursorDeviceNextDevice".as_slice(),
    ] {
        let mut loaded = loaded_with(name);
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_v: 40,
            mouse_h: 60,
            mouse_button: true,
            key_map: [0; 16],
        });
        loaded.cpu.gpr[3] = SCRATCH;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CrsrDevNextDevice);
        assert_eq!(loaded.cpu.gpr[3], 0);
        let device = loaded.memory.read_u32_be(SCRATCH).unwrap();
        assert_ne!(device, 0);
        let data = loaded.memory.read_u32_be(device + 4).unwrap();
        assert_eq!(loaded.memory.read_u32_be(data + 8), Some(60 << 16));
        assert_eq!(loaded.memory.read_u32_be(data + 12), Some(40 << 16));
        assert_eq!(loaded.memory.read_u8(data + 21), Some(1));
        assert_eq!(loaded.memory.read_u32_be(data + 22), Some(72));
        loaded.memory.write_u32_be(device + 8, 0x12345678).unwrap();
        loaded.memory.write_u16_be(data + 26, 0xabcd).unwrap();
        loaded.set_input_snapshot(PpcInputSnapshot {
            mouse_v: 45,
            mouse_h: 80,
            mouse_button: false,
            key_map: [0; 16],
        });
        assert_eq!(loaded.memory.read_u32_be(data + 16), Some((45 << 16) | 80));
        assert_eq!(loaded.memory.read_u8(data + 21), Some(0));
        loaded.cpu.gpr[3] = device;
        loaded.cpu.gpr[4] = 300;
        loaded.cpu.gpr[5] = (-20i32) as u32;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CrsrDevMoveTo);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.current_input_snapshot().mouse_v, -20);
        assert_eq!(loaded.current_input_snapshot().mouse_h, 300);
        for global in [addr::M_TEMP, addr::MOUSE_LOC, addr::MOUSE_LOC2] {
            assert_eq!(
                loaded.memory.read_u32_be(global),
                Some((0xffecu32 << 16) | 300)
            );
        }
        assert_eq!(loaded.memory.read_u32_be(data + 8), Some(300 << 16));
        assert_eq!(
            loaded.memory.read_u32_be(data + 12),
            Some(((-20i32) << 16) as u32)
        );
        assert_eq!(loaded.memory.read_u32_be(device + 8), Some(0x12345678));
        assert_eq!(loaded.memory.read_u16_be(data + 26), Some(0xabcd));
        loaded.cpu.gpr[3] = SCRATCH;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CrsrDevNextDevice);
        assert_eq!(loaded.memory.read_u32_be(SCRATCH), Some(0));
        loaded.memory.write_u32_be(SCRATCH, 0xbadcafe).unwrap();
        loaded.cpu.gpr[3] = SCRATCH;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CrsrDevNextDevice);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u32_be(SCRATCH), Some(0xbadcafe));
    }
    for name in ["CrsrDevMoveTo", "CursorDeviceMoveTo"] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", name),
            PpcImportDispatcherTarget::CrsrDevMoveTo
        );
    }
}

#[test]
fn cursor_device_rejects_invalid_output_or_device_without_moving_input() {
    let mut loaded = loaded_with(b"CrsrDevNextDevice");
    for out in [0, u32::MAX - 1, SCRATCH + 0x3fe] {
        loaded.cpu.gpr[3] = out;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CrsrDevNextDevice);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.process_input.cursor_device_records(), None);
    }
    let before = loaded.current_input_snapshot();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 100;
    loaded.cpu.gpr[5] = 200;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CrsrDevMoveTo);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.current_input_snapshot(), before);
}


#[test]
fn classic_fcb_pointer_accessor_reads_current_low_memory_without_dereferencing() {
    use crate::memory::globals::addr;
    let target = dispatcher_target_for_import("InterfaceLib", "LMGetFCBSPtr");
    assert_ne!(target, PpcImportDispatcherTarget::Unsupported);
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "LMGetFCBSPtr"),
        PpcImportDispatcherTarget::Unsupported
    );
    let mut loaded = loaded_with(b"LMGetFCBSPtr");
    for pointer in [0, 0xfedc_ba98, 0x1234_5678, 0] {
        loaded.memory.write_u32_be(addr::FCB_S_PTR, pointer).unwrap();
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], pointer);
        assert_eq!(loaded.memory.read_u32_be(addr::FCB_S_PTR), Some(pointer));
    }
}

#[test]
fn absent_manager_imports_return_their_documented_errors() {
    for (library, symbol, error) in [
        ("InterfaceLib", "SCSIGet", 2),
        ("InterfaceLib", "OpenEdition", PPC_PARAM_ERR),
        ("InterfaceLib", "OpenComponentResFile", PPC_PARAM_ERR),
        ("Translation", "TranslateFile", PPC_PARAM_ERR),
        ("TextCommon", "TECGetInfo", -8749),
    ] {
        assert_eq!(
            dispatcher_target_for_import(library, symbol),
            PpcImportDispatcherTarget::ReturnError(error),
            "{symbol}"
        );
    }
    for (library, symbol) in [
        ("InterfaceLib", "OpenComponent"),
        ("InterfaceLib", "RegisterComponentResource"),
        ("InterfaceLib", "GetNextFOND"),
        ("QuickTimeLib", "MCIsPlayerEvent"),
        ("Translation", "GetFileTranslationPaths"),
        ("InterfaceLib", "SCSIStat"),
    ] {
        assert_eq!(
            dispatcher_target_for_import(library, symbol),
            PpcImportDispatcherTarget::ReturnNoErr,
            "{symbol}"
        );
    }

    let mut loaded = loaded_with(b"SCSIGet");
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "SCSIGet"),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(2));
    for symbol in ["PicComment", "ColorBit", "ResizePalette"] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::NoOpPreserve,
            "{symbol}"
        );
    }
}

#[test]
fn file_and_lowmem_aliases_bind_and_behave() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBGetVolSync"),
        dispatcher_target_for_import("InterfaceLib", "PBHGetVolSync")
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMGetTheGDevice"),
        PpcImportDispatcherTarget::GetGDevice
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "CustomGetFilePreview"),
        dispatcher_target_for_import("InterfaceLib", "CustomGetFile")
    );

    let mut loaded = loaded_with(b"ScreenRes");
    loaded.memory.write_u32_be(SCRATCH, 0).unwrap();
    loaded.cpu.gpr[3] = SCRATCH;
    loaded.cpu.gpr[4] = SCRATCH + 2;
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "ScreenRes"),
    );
    assert_eq!(loaded.memory.read_u16_be(SCRATCH), Some(72));
    assert_eq!(loaded.memory.read_u16_be(SCRATCH + 2), Some(72));
    {
        // ScreenRes reports the ScrHRes and ScrVRes globals.
        use crate::memory::globals::addr;
        loaded.memory.write_u16_be(addr::SCR_H_RES, 96).unwrap();
        loaded.memory.write_u16_be(addr::SCR_V_RES, 80).unwrap();
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", "ScreenRes"),
        );
        assert_eq!(loaded.memory.read_u16_be(SCRATCH), Some(96));
        assert_eq!(loaded.memory.read_u16_be(SCRATCH + 2), Some(80));
    }

    let mut loaded = loaded_with(b"LMSetMemErr");
    loaded.cpu.gpr[3] = ppc_i16_result(-108);
    run_test_import(
        &mut loaded,
        dispatcher_target_for_import("InterfaceLib", "LMSetMemErr"),
    );
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MemError);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-108));
}

#[test]
fn byte_range_and_file_id_imports_complete_their_parameter_blocks() {
    let mut loaded = loaded_with(b"PBLockRangeSync");
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Notes".into(),
        data: vec![0; 64].into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.memory.write_bytes(SCRATCH + 96, b"\x05Notes").unwrap();
    loaded.cpu.gpr[3] = SCRATCH + 96;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = SCRATCH + 24;
    run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", "FSOpen"));
    assert_eq!(loaded.cpu.gpr[3], 0);
    loaded.memory.write_u32_be(SCRATCH + 36, 8).unwrap();
    loaded.memory.write_u16_be(SCRATCH + 44, 1).unwrap();
    for (symbol, result) in [
        ("PBLockRangeSync", PPC_NO_ERR),
        ("PBUnlockRangeSync", PPC_NO_ERR),
        ("PBCreateFileIDRefSync", PPC_PARAM_ERR),
    ] {
        loaded.memory.write_u16_be(SCRATCH + 16, 0x7fff).unwrap();
        loaded.cpu.gpr[3] = SCRATCH;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", symbol));
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(result), "{symbol}");
        assert_eq!(
            loaded.memory.read_u16_be(SCRATCH + 16),
            Some(result as u16),
            "{symbol}"
        );
    }
}

#[test]
fn delta_point_subtracts_each_coordinate_into_its_own_word() {
    let mut loaded = loaded_with(b"DeltaPoint");
    for (pt_a, pt_b, delta) in [
        (0x000a_0003, 0x0004_0005, 0x0006_fffe),
        (0x0004_0005, 0x000a_0003, 0xfffa_0002),
    ] {
        loaded.cpu.gpr[3] = pt_a;
        loaded.cpu.gpr[4] = pt_b;
        run_test_import(
            &mut loaded,
            dispatcher_target_for_import("InterfaceLib", "DeltaPoint"),
        );
        assert_eq!(loaded.cpu.gpr[3], delta);
    }
}

#[test]
fn init_pack_imports_return_without_halting_the_application() {
    // Domain's PowerPC slice calls InitPack during startup; an unsupported
    // import halted it before the first frame.
    for symbol in ["InitPack", "InitAllPacks"] {
        let target = dispatcher_target_for_import("InterfaceLib", symbol);
        assert_eq!(target, PpcImportDispatcherTarget::NoOpPreserve, "{symbol}");
        let mut loaded = loaded_with(symbol.as_bytes());
        loaded.cpu.gpr[3] = 6;
        run_test_import(&mut loaded, target);
        assert_eq!(loaded.cpu.gpr[3], 6, "{symbol}");
    }
}

#[test]
fn lm_get_main_device_returns_the_main_screen_gdevice() {
    // LowMem.h's LMGetMainDevice reads the MainDevice global, the handle
    // GetMainDevice returns (Inside Macintosh: Imaging With QuickDraw
    // (1994), p. 5-27).
    for symbol in [&b"LMGetMainDevice"[..], b"GetMainDevice"] {
        let mut loaded = loaded_with(symbol);
        let probe = loaded.run_with_hle_imports(64);
        let name = String::from_utf8_lossy(symbol);
        assert_eq!(probe.unsupported_import_index, None, "{name}");
        assert_eq!(probe.handled_import_count, 1, "{name}");
        assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_GDEVICE, "{name}");
    }
}

#[test]
fn low_memory_set_the_menu_updates_only_the_signed_menu_word() {
    use crate::memory::globals::addr;
    let mut loaded = loaded_with(b"LMGetTheMenu");
    let setter = dispatcher_target_for_import("InterfaceLib", "LMSetTheMenu");
    assert_ne!(setter, PpcImportDispatcherTarget::Unsupported);
    let getter = dispatcher_target_for_import("InterfaceLib", "LMGetTheMenu");
    loaded
        .memory
        .write_u32_be(addr::THE_MENU, 0x002a_cafe)
        .unwrap();
    for id in [-913_i16, 73, 0] {
        loaded.cpu.gpr[3] = id as u32;
        run_test_import(&mut loaded, setter.clone());
        assert_eq!(loaded.memory.read_u16_be(addr::THE_MENU), Some(id as u16));
        assert_eq!(loaded.memory.read_u16_be(addr::THE_MENU + 2), Some(0xcafe));
        loaded.cpu.gpr[3] = 99;
        run_test_import(&mut loaded, getter.clone());
        assert_eq!(loaded.cpu.gpr[3], id as u32);
    }
}

#[test]
fn screen_queries_read_distinct_main_device_and_list_globals() {
    let main = 0x0021_4000;
    let first = 0x0021_5000;
    for (symbol, expected) in [
        ("LMGetMainDevice", main),
        ("GetMainDevice", main),
        ("GetDeviceList", first),
    ] {
        let mut app = loaded_with(symbol.as_bytes());
        let initial_main = app.memory.read_u32_be(0x08a4);
        let initial_list = app.memory.read_u32_be(0x08a8);
        app.memory.write_u32_be(0x08a4, main).unwrap();
        app.memory.write_u32_be(0x08a8, first).unwrap();
        let result = app.run_with_hle_imports(64);
        assert_eq!(result.handled_import_count, 1, "{symbol}");
        assert_eq!(app.cpu.gpr[3], expected, "{symbol}");
        assert_eq!(initial_main, Some(PPC_MAIN_GDEVICE));
        assert_eq!(initial_list, Some(PPC_MAIN_GDEVICE));
    }
}

#[test]
fn range_calls_reject_unknown_file_references() {
    for symbol in ["PBLockRangeSync", "PBUnlockRangeSync"] {
        let mut loaded = loaded_with(symbol.as_bytes());
        let pb = SCRATCH + 128;
        loaded.memory.write_u16_be(pb + 16, 99).unwrap();
        loaded.memory.write_u16_be(pb + 24, 714).unwrap();
        loaded.memory.write_u32_be(pb + 36, 37).unwrap();
        loaded.memory.write_u16_be(pb + 44, 1).unwrap();
        loaded.memory.write_u32_be(pb + 46, 12).unwrap();
        loaded.cpu.gpr[3] = pb;
        run_test_import(&mut loaded, dispatcher_target_for_import("InterfaceLib", symbol));
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_RF_NUM_ERR), "{symbol}");
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_RF_NUM_ERR as u16));
    }
}
