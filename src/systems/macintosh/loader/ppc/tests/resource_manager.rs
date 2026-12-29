use super::*;

#[test]
fn system_wctb_lookup_preserves_open_map_precedence_and_get1_scope() {
    use PpcImportDispatcherTarget::{Get1Resource, GetResource};

    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetResource")).unwrap();
    let res_type = u32::from_be_bytes(*b"wctb");
    let lookup = |loaded: &mut PpcLoadedApp, target, id: u16| {
        loaded.cpu.gpr[3] = res_type;
        loaded.cpu.gpr[4] = u32::from(id);
        run_test_import(loaded, target);
        loaded.cpu.gpr[3]
    };

    assert_eq!(lookup(&mut loaded, Get1Resource, 0), 0);
    assert_eq!(lookup(&mut loaded, GetResource, 1), 0);
    let fallback = lookup(&mut loaded, GetResource, 0);
    assert_ne!(fallback, 0);
    let bytes = ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), fallback)
        .expect("materialized WinCTab");
    assert_eq!(bytes.len(), 112);
    assert_eq!(&bytes[..16], &[0, 0, 0, 0, 0, 0, 0, 12, 0, 0, 255, 255, 255, 255, 255, 255]);
    assert_eq!(lookup(&mut loaded, GetResource, 0), fallback);
    assert_eq!(lookup(&mut loaded, Get1Resource, 0), 0);

    let mut actual = bytes;
    actual[10..12].copy_from_slice(&0x1234u16.to_be_bytes());
    loaded.process_file_system.extend_vfs_resources([PpcVfsResourceRecord {
        ref_num: 7,
        path: "OpenFile".to_string(),
        res_type,
        res_id: 0,
        name: Vec::new(),
        data: actual.clone().into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    }]);
    let real = lookup(&mut loaded, GetResource, 0);
    assert_ne!(real, 0);
    assert_ne!(real, fallback);
    assert_eq!(
        ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), real),
        Some(actual)
    );
    assert_eq!(lookup(&mut loaded, Get1Resource, 0), 0);
    loaded.set_current_resource_refnum(7);
    assert_eq!(lookup(&mut loaded, Get1Resource, 0), real);
}

#[test]
fn system_kchr_lookup_supplies_the_us_keyboard_layout() {
    // The Dig builds its key table with GetResource('KCHR', 0) and
    // KeyTranslate. A NIL handle made it translate through low memory, so
    // Space never produced ' ' and skipped scenes instead of pausing.
    use PpcImportDispatcherTarget::{Get1Resource, GetResource};

    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetResource")).unwrap();
    let lookup = |loaded: &mut PpcLoadedApp, target, id: u16| {
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"KCHR");
        loaded.cpu.gpr[4] = u32::from(id);
        run_test_import(loaded, target);
        loaded.cpu.gpr[3]
    };

    assert_eq!(lookup(&mut loaded, GetResource, 1), 0);
    assert_eq!(lookup(&mut loaded, Get1Resource, 0), 0);
    let handle = lookup(&mut loaded, GetResource, 0);
    assert_ne!(handle, 0);
    let bytes = ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle)
        .expect("materialized KCHR");
    assert_eq!(bytes, crate::trap::dispatch::standard_us_kchr_bytes());
    // Unmodified table: modifier index 0 selects a 128-byte table after the
    // 258-byte header and table count (Inside Macintosh: Text, C-18--C-20).
    let table = usize::from(bytes[2]);
    let key = |code: usize| bytes[260 + table * 128 + code];
    assert_eq!(key(49), b' ', "virtual key 49 is the space bar");
    assert_eq!(key(0), b'a');
    assert_eq!(key(36), b'\r');
    assert_eq!(lookup(&mut loaded, GetResource, 0), handle);
}

#[test]
fn get_intl_resource_supplies_roman_numeric_format_from_system_file() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetIntlResource")).unwrap();
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetIntlResource);
    let handle = loaded.cpu.gpr[3];
    assert_ne!(handle, 0);
    let data = loaded.memory.read_u32_be(handle).unwrap();
    assert_eq!(loaded.memory.read_u8(data), Some(b'.'));
    assert_eq!(loaded.memory.read_u8(data + 1), Some(b','));
    assert_eq!(loaded.memory.read_u8(data + 9), Some(b'/'));
}

#[test]
fn import_bindings_classify_resource_cleanup_imports() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ReleaseResource"),
        PpcImportDispatcherTarget::ReleaseResource
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DetachResource"),
        PpcImportDispatcherTarget::DetachResource
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HLock"),
        PpcImportDispatcherTarget::HLock
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HLockHi"),
        PpcImportDispatcherTarget::HLockHi
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HUnlock"),
        PpcImportDispatcherTarget::HUnlock
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "MoveHHi"),
        PpcImportDispatcherTarget::MoveHHi
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HNoPurge"),
        PpcImportDispatcherTarget::HNoPurge
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HPurge"),
        PpcImportDispatcherTarget::HPurge
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "TickCount"),
        PpcImportDispatcherTarget::TickCount
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetZone"),
        PpcImportDispatcherTarget::GetZone
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetZone"),
        PpcImportDispatcherTarget::SetZone
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "InitZone"),
        PpcImportDispatcherTarget::InitZone
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SystemZone"),
        PpcImportDispatcherTarget::SystemZone
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ApplicZone"),
        PpcImportDispatcherTarget::ApplicationZone
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ApplicationZone"),
        PpcImportDispatcherTarget::ApplicationZone
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DisposeCTable"),
        PpcImportDispatcherTarget::DisposeCTable
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "CloseComponent"),
        PpcImportDispatcherTarget::CloseComponent
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "NewRoutineDescriptor"),
        PpcImportDispatcherTarget::NewRoutineDescriptor
    );
}

#[test]
fn import_bindings_classify_resource_write_imports() {
    for (symbol, target) in [
        ("AddResource", PpcImportDispatcherTarget::AddResource),
        (
            "ChangedResource",
            PpcImportDispatcherTarget::ChangedResource,
        ),
        ("WriteResource", PpcImportDispatcherTarget::WriteResource),
        ("RemoveResource", PpcImportDispatcherTarget::RemoveResource),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            target,
            "{symbol}"
        );
    }
}

#[test]
fn import_bindings_classify_resource_read_imports() {
    for (symbol, target) in [
        ("OpenResFile", PpcImportDispatcherTarget::OpenResFile),
        ("GetResource", PpcImportDispatcherTarget::GetResource),
        ("Get1Resource", PpcImportDispatcherTarget::Get1Resource),
        (
            "GetNamedResource",
            PpcImportDispatcherTarget::GetNamedResource,
        ),
        (
            "Get1NamedResource",
            PpcImportDispatcherTarget::Get1NamedResource,
        ),
        ("GetIndResource", PpcImportDispatcherTarget::GetIndResource),
        (
            "Get1IndResource",
            PpcImportDispatcherTarget::Get1IndResource,
        ),
        ("GetIndString", PpcImportDispatcherTarget::GetIndString),
        ("getindstring", PpcImportDispatcherTarget::GetIndCString),
        ("GetString", PpcImportDispatcherTarget::GetString),
        ("GetResAttrs", PpcImportDispatcherTarget::GetResAttrs),
        ("SetResAttrs", PpcImportDispatcherTarget::SetResAttrs),
        ("GetResInfo", PpcImportDispatcherTarget::GetResInfo),
        ("SetResInfo", PpcImportDispatcherTarget::SetResInfo),
        ("HomeResFile", PpcImportDispatcherTarget::HomeResFile),
        ("CountResources", PpcImportDispatcherTarget::CountResources),
        (
            "Count1Resources",
            PpcImportDispatcherTarget::Count1Resources,
        ),
        ("CountTypes", PpcImportDispatcherTarget::CountTypes),
        ("Count1Types", PpcImportDispatcherTarget::Count1Types),
        ("GetIndType", PpcImportDispatcherTarget::GetIndType),
        ("Get1IndType", PpcImportDispatcherTarget::Get1IndType),
        ("UniqueID", PpcImportDispatcherTarget::UniqueID),
        ("Unique1ID", PpcImportDispatcherTarget::Unique1ID),
        ("UpdateResFile", PpcImportDispatcherTarget::UpdateResFile),
        (
            "ReadPartialResource",
            PpcImportDispatcherTarget::ReadPartialResource,
        ),
        ("HCreateResFile", PpcImportDispatcherTarget::HCreateResFile),
        ("GetIcon", PpcImportDispatcherTarget::GetIcon),
        ("GetPattern", PpcImportDispatcherTarget::GetPattern),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            target,
            "{symbol}"
        );
    }
}

#[test]
fn carbonlib_reuses_exact_interface_toolbox_symbols() {
    for symbol in ["GetIndString", "GetCurrentProcess", "WaitNextEvent"] {
        assert_eq!(
            dispatcher_target_for_import("CarbonLib", symbol),
            dispatcher_target_for_import("InterfaceLib", symbol),
            "{symbol}"
        );
    }
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "UnknownToolboxExport"),
        PpcImportDispatcherTarget::Unsupported
    );
    assert_eq!(
        dispatcher_target_for_import("OtherLibrary", "GetIndString"),
        PpcImportDispatcherTarget::Unsupported
    );
}

#[test]
fn hle_import_runner_handles_init_resources() {
    let pef = synthetic_pef_with_import(b"InitResources");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], (-1i16) as i32 as u32);
}

#[test]
fn hle_import_runner_handles_cur_res_file() {
    let pef = synthetic_pef_with_import(b"CurResFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_current_resource_refnum(7);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 7);
}

#[test]
fn hle_import_runner_handles_use_res_file_and_res_error_state() {
    let pef = synthetic_pef_with_import(b"UseResFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 5;
    loaded.set_test_resource_error(-192);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 5);
    assert_eq!(*loaded.process_file_system.current_resource_file, 5);
    assert_eq!(loaded.test_resource_error(), 0);
}

#[test]
fn hle_import_runner_handles_signed_res_error() {
    let pef = synthetic_pef_with_import(b"ResError");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_test_resource_error(-192);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
}

#[test]
fn hle_import_runner_lm_get_sys_map_reads_the_system_file_refnum() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMGetSysMap"),
        PpcImportDispatcherTarget::LMGetSysMap
    );
    let pef = synthetic_pef_with_import(b"LMGetSysMap");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.write_u16_be(crate::memory::globals::addr::SYS_MAP, 96).unwrap();
    loaded.cpu.gpr[3] = 0xdead_beef;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 96);
}

#[test]
fn hle_import_runner_lm_get_cur_ap_ref_num_reads_signed_low_memory_word() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMGetCurApRefNum"),
        PpcImportDispatcherTarget::LMGetCurApRefNum
    );
    let pef = synthetic_pef_with_import(b"LMGetCurApRefNum");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::CUR_APREF_NUM, 0xfffe)
        .unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-2));
}

#[test]
fn hle_import_runner_lm_get_hw_cfg_flags_reads_signed_low_memory_word() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMGetHWCfgFlags"),
        PpcImportDispatcherTarget::LMGetHWCfgFlags
    );
    let pef = synthetic_pef_with_import(b"LMGetHWCfgFlags");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.write_u16_be(0x0b22, 0x8123).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(0x8123u16 as i16));
}

#[test]
fn hle_import_runner_get_vcbq_hdr_returns_low_memory_queue_address() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetVCBQHdr"),
        PpcImportDispatcherTarget::GetVCBQHdr
    );
    let pef = synthetic_pef_with_import(b"GetVCBQHdr");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], crate::memory::globals::addr::VCB_Q_HDR);
}

#[test]
fn hle_import_runner_get_drvq_hdr_returns_low_memory_queue_address() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetDrvQHdr"),
        PpcImportDispatcherTarget::GetDrvQHdr
    );
    let pef = synthetic_pef_with_import(b"GetDrvQHdr");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], crate::memory::globals::addr::DRV_Q_HDR);
}

#[test]
fn hle_import_runner_reports_resource_autoload_state() {
    let pef = synthetic_pef_with_import(b"LMGetResLoad");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);
}

#[test]
fn closing_application_resource_file_releases_file_reference() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CloseResFile")).unwrap();
    loaded.set_launched_app_path("Games/Test App");
    loaded.initialize_application_resource_reference().unwrap();
    let app_ref = loaded.memory.read_u16_be(crate::memory::globals::addr::CUR_APREF_NUM).unwrap();
    loaded.push_resource_file(PpcResourceFileRecord {
        ref_num: 130,
        path: "Games/Other Resources".to_string(),
        writable: None,
    });
    loaded.set_current_resource_refnum(130);
    loaded.cpu.gpr[3] = u32::from(app_ref);
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    assert_eq!(loaded.current_resource_refnum(), 130);
    assert!(!loaded.files.iter().any(|file| file.ref_num == app_ref as i16));
    loaded.cpu.gpr[3] = u32::from(app_ref);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseResFile);
    assert_eq!(loaded.test_resource_error(), PPC_RES_F_NOT_FOUND_ERR);
}

#[test]
fn closing_top_resource_file_returns_to_application_not_system() {
    // Quake (PPC) closes its preferences file and then reads its Options
    // dialog panes with Get1Resource; the System file record is listed after
    // the application but sits at the bottom of the chain.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CloseResFile")).unwrap();
    loaded.set_launched_app_path("Games/Test App");
    loaded.initialize_application_resource_reference().unwrap();
    loaded.memory.write_u16_be(crate::memory::globals::addr::SYS_MAP, 96).unwrap();
    loaded.push_resource_file(PpcResourceFileRecord {
        ref_num: 96,
        path: "System Folder/System".to_string(),
        writable: Some(false),
    });
    loaded.push_resource_file(PpcResourceFileRecord {
        ref_num: 190,
        path: "System Folder/Preferences/Test Prefs".to_string(),
        writable: Some(false),
    });
    loaded.set_current_resource_refnum(190);
    loaded.cpu.gpr[3] = 190;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    assert_eq!(loaded.current_resource_refnum(), 0, "the application map becomes current");
}

#[test]
fn launched_application_resource_reference_is_usable_by_file_manager() {
    let mut resource = load_pef_application(&synthetic_pef_with_import(b"LMGetCurMap")).unwrap();
    resource.set_launched_app_path("Games/Test App");
    resource.initialize_application_resource_reference().unwrap();
    let probe = resource.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    let app_ref = resource.cpu.gpr[3] as u16;
    assert_ne!(app_ref, 0, "the application map must have a guest file reference");
    assert_eq!(resource.memory.read_u16_be(crate::memory::globals::addr::CUR_APREF_NUM), Some(app_ref));
    assert_eq!(resource.memory.read_u16_be(PPC_CUR_RES_FILE_ADDR), Some(app_ref));

    let mut file = load_pef_application(&synthetic_pef_with_import(b"GetVRefNum")).unwrap();
    file.set_launched_app_path("Games/Test App");
    file.initialize_application_resource_reference().unwrap();
    let output = PPC_DATA_BASE + 0x1000;
    file.memory.add_region(output, vec![0; 4]);
    file.cpu.gpr[3] = u32::from(app_ref);
    file.cpu.gpr[4] = output;
    let probe = file.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(file.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(file.memory.read_u16_be(output), Some(PPC_BOOT_VOLUME_REF_NUM as u16));
    file.cpu.gpr[3] = 0;
    file.cpu.gpr[4] = output;
    file.memory.write_u16_be(output, 0x1234).unwrap();
    run_test_import(&mut file, PpcImportDispatcherTarget::GetVRefNum);
    assert_eq!(file.cpu.gpr[3], ppc_i16_result(PPC_RF_NUM_ERR));
    assert_eq!(file.memory.read_u16_be(output), Some(0x1234));

    let mut switch = load_pef_application(&synthetic_pef_with_import(b"UseResFile")).unwrap();
    switch.set_launched_app_path("Games/Test App");
    switch.initialize_application_resource_reference().unwrap();
    switch.set_current_resource_refnum(130);
    switch.cpu.gpr[3] = u32::from(app_ref);
    let probe = switch.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(switch.current_resource_refnum(), 0);
    assert_eq!(switch.memory.read_u16_be(PPC_CUR_RES_FILE_ADDR), Some(app_ref));

    let mut eof = load_pef_application(&synthetic_pef_with_import(b"GetEOF")).unwrap();
    eof.seed_vfs_files_and_resources(Vec::new(), vec![PpcVfsResourceFileRecord {
        path: "Games/Test App".to_string(), creator: 0, file_type: 0, finder_flags: 0,
        resource_len: 4, raw_data: Some(vec![1, 2, 3, 4].into()), map_attrs: 0, dirty: false,
    }], Vec::new());
    eof.set_launched_app_path("Games/Test App");
    eof.initialize_application_resource_reference().unwrap();
    eof.memory.add_region(output, vec![0; 4]);
    eof.cpu.gpr[3] = u32::from(app_ref);
    eof.cpu.gpr[4] = output;
    let probe = eof.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(eof.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(eof.memory.read_u32_be(output), Some(4));

    let mut reopen = load_pef_application(&synthetic_pef_with_import(b"OpenResFile")).unwrap();
    // At launch the default directory is the application's folder, where
    // OpenResFile looks (More Macintosh Toolbox (1993), p. 1-66).
    let games_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
    let mut directories = initial_ppc_vfs_directories();
    directories.push(PpcVfsDirectory {
        dir_id: games_dir_id,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Games".to_string(),
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        finder_flags: 0,
        dirty: false,
    });
    reopen.seed_vfs_directories(directories, games_dir_id, games_dir_id + 1);
    reopen
        .memory
        .write_u32_be(crate::memory::globals::addr::CUR_DIR_STORE, games_dir_id)
        .unwrap();
    reopen.set_launched_app_path("Games/Test App");
    reopen.initialize_application_resource_reference().unwrap();
    reopen.push_resource_file(PpcResourceFileRecord {
        ref_num: 130,
        path: "Games/Other Resources".to_string(),
        writable: None,
    });
    reopen.set_current_resource_refnum(130);
    let name = PPC_DATA_BASE + 0x2000;
    reopen.memory.add_region(name, b"\x08Test App".to_vec());
    reopen.cpu.gpr[3] = name;
    let selections = reopen.powerpc_resource_selections();
    let probe = reopen.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(reopen.cpu.gpr[3], u32::from(app_ref));
    assert_eq!(reopen.current_resource_refnum(), 130);
    assert_eq!(reopen.powerpc_resource_selections(), selections);

    let mut home = load_pef_application(&synthetic_pef_with_import(b"HomeResFile")).unwrap();
    home.seed_vfs_files_and_resources(Vec::new(), Vec::new(), vec![PpcVfsResourceRecord {
        ref_num: 0, path: "Games/Test App".to_string(), res_type: u32::from_be_bytes(*b"TEST"),
        res_id: 128, name: Vec::new(), data: vec![1].into(), raw_data: None,
        raw_attrs: None, attrs: 0, handle: 0x1234,
    }]);
    home.set_launched_app_path("Games/Test App");
    home.initialize_application_resource_reference().unwrap();
    home.cpu.gpr[3] = 0x1234;
    let probe = home.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(home.cpu.gpr[3], u32::from(app_ref));
}

#[test]
fn hle_import_runner_lm_get_cur_map_reads_shared_signed_reference_without_error_changes() {
    assert_eq!(dispatcher_target_for_import("InterfaceLib", "LMGetCurMap"),
        PpcImportDispatcherTarget::LMGetCurMap);
    assert_eq!(dispatcher_target_for_import("CarbonLib", "LMGetCurMap"),
        PpcImportDispatcherTarget::LMGetCurMap);
    assert_eq!(dispatcher_target_for_import("OtherLibrary", "LMGetCurMap"),
        PpcImportDispatcherTarget::Unsupported);
    for reference in [7i16, -1, i16::MIN] {
        let pef = synthetic_pef_with_import(b"LMGetCurMap");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_current_resource_refnum(reference);
        loaded.set_test_resource_error(-192);
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], reference as i32 as u32);
        assert_eq!(*loaded.process_file_system.current_resource_file, reference);
        assert_eq!(loaded.test_resource_error(), -192);
    }
}

#[test]
fn hle_import_runner_classic_resource_and_print_error_accessors_preserve_signed_state() {
    for error in [0i16, -192, i16::MIN] {
        let mut resource = load_pef_application(&synthetic_pef_with_import(b"LMGetResErr")).unwrap();
        resource.set_test_resource_error(error);
        let probe = resource.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(resource.cpu.gpr[3], error as i32 as u32);
        assert_eq!(resource.test_resource_error(), error);
        let mut printing = load_pef_application(&synthetic_pef_with_import(b"LMGetPrintErr")).unwrap();
        printing.toolbox_startup.printing_error = error;
        let probe = printing.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(printing.cpu.gpr[3], error as i32 as u32);
        assert_eq!(printing.toolbox_startup.printing_error, error);
    }
}

#[test]
fn lm_set_res_err_updates_the_shared_signed_word() {
    use crate::memory::globals::addr::RES_ERR;

    for library in ["InterfaceLib", "CarbonLib"] {
        assert_eq!(
            dispatcher_target_for_import(library, "LMSetResErr"),
            PpcImportDispatcherTarget::LMSetResErr
        );
    }
    assert_eq!(
        dispatcher_target_for_import("OtherLibrary", "LMSetResErr"),
        PpcImportDispatcherTarget::Unsupported
    );

    for error in [0i16, -192, i16::MIN, i16::MAX] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"LMSetResErr")).unwrap();
        assert_eq!(
            loaded.imports[0].dispatcher_target,
            PpcImportDispatcherTarget::LMSetResErr
        );
        loaded.set_test_resource_error(-1);
        loaded.memory.write_u16_be(RES_ERR + 2, 0x2468).unwrap();
        let argument = 0xabcd0000 | u32::from(error as u16);
        loaded.cpu.gpr[3] = argument;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetResErr);
        assert_eq!(loaded.cpu.gpr[3], argument);
        assert_eq!(loaded.memory.read_u16_be(RES_ERR), Some(error as u16));
        assert_eq!(loaded.memory.read_u16_be(RES_ERR + 2), Some(0x2468));
        run_test_import(&mut loaded, PpcImportDispatcherTarget::ResError);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(error));
    }
}

#[test]
fn hle_import_runner_lm_get_boot_drive_reads_signed_low_memory_word() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMGetBootDrive"),
        PpcImportDispatcherTarget::LMGetBootDrive
    );
    let pef = synthetic_pef_with_import(b"LMGetBootDrive");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::BOOT_DRIVE, (-1i16) as u16)
        .unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-1));
}

#[test]
fn hle_import_runner_lm_set_boot_drive_writes_low_memory_word() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMSetBootDrive"),
        PpcImportDispatcherTarget::LMSetBootDrive
    );
    let pef = synthetic_pef_with_import(b"LMSetBootDrive");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = (-3i16) as u16 as u32;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(crate::memory::globals::addr::BOOT_DRIVE),
        Some((-3i16) as u16)
    );
}

#[test]
fn resource_materialization_honors_attributes_and_preserves_resident_state() {
    for (attrs, expected) in [(0, 0x20), (0x20, 0x60), (0x10, 0xa0)] {
        let mut native = load_pef_application(&synthetic_pef_with_import(b"GetResource")).unwrap();
        native.with_process_memory_manager(|native, manager| {
            let allocator = manager.native_allocator_snapshot().unwrap();
            let mut cursor = allocator.heap.heap_cursor;
            let limit = allocator.heap.heap_limit;
            let mut mem_error = PPC_NO_ERR;
            let mut res_error = PPC_NO_ERR;
            let mut handles = manager.native_handle_records().to_vec();
            let mut resources = vec![PpcVfsResourceRecord {
                ref_num: 0,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"TEST"),
                res_id: 42,
                name: Vec::new(),
                data: b"resource state".to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs,
                handle: 0,
            }];
            let handle = ppc_materialize_vfs_resource_handle(
                manager,
                &mut native.memory,
                &mut cursor,
                limit,
                &mut mem_error,
                &mut handles,
                &mut resources,
                0,
                true,
                &mut res_error,
            );
            assert_ne!(handle, 0);
            assert_eq!(res_error, PPC_NO_ERR);
            assert_eq!(
                manager.state_for_handle(handle),
                Some(expected),
                "attrs={attrs:02x}"
            );
            manager.set_process_handle_purgeable(handle, false);
            manager.lock_process_handle(handle, true);
            let pointer = native.memory.read_u32_be(handle).unwrap();
            let again = ppc_materialize_vfs_resource_handle(
                manager,
                &mut native.memory,
                &mut cursor,
                limit,
                &mut mem_error,
                &mut handles,
                &mut resources,
                0,
                true,
                &mut res_error,
            );
            assert_eq!(again, handle);
            assert_eq!(native.memory.read_u32_be(handle), Some(pointer));
            assert_eq!(
                manager.state_for_handle(handle),
                Some(0xa0),
                "resident state must survive lookup"
            );
        });
    }
}

#[test]
fn resource_materialization_applies_changed_attributes_only_when_loading_data() {
    let mut native = load_pef_application(&synthetic_pef_with_import(b"GetResource")).unwrap();
    native.with_process_memory_manager(|native, manager| {
        let allocator = manager.native_allocator_snapshot().unwrap();
        let mut cursor = allocator.heap.heap_cursor;
        let limit = allocator.heap.heap_limit;
        let mut mem_error = PPC_NO_ERR;
        let mut res_error = PPC_NO_ERR;
        let mut handles = manager.native_handle_records().to_vec();
        let mut resources = vec![PpcVfsResourceRecord {
            ref_num: 0,
            path: "Test App".to_string(),
            res_type: u32::from_be_bytes(*b"TEST"),
            res_id: 42,
            name: Vec::new(),
            data: b"deferred resource".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0x20,
            handle: 0,
        }];
        macro_rules! lookup {
            ($load:expr) => {
                ppc_materialize_vfs_resource_handle(
                    manager,
                    &mut native.memory,
                    &mut cursor,
                    limit,
                    &mut mem_error,
                    &mut handles,
                    &mut resources,
                    0,
                    $load,
                    &mut res_error,
                )
            };
        }
        let handle = lookup!(false);
        assert_ne!(handle, 0);
        assert_eq!(native.memory.read_u32_be(handle), Some(0));
        assert_eq!(manager.state_for_handle(handle), Some(0x60));
        resources[0].attrs = 0x10;
        assert_eq!(lookup!(false), handle);
        assert_eq!(native.memory.read_u32_be(handle), Some(0));
        assert_eq!(manager.state_for_handle(handle), Some(0x60));
        assert_eq!(lookup!(true), handle);
        assert_ne!(native.memory.read_u32_be(handle), Some(0));
        assert_eq!(manager.state_for_handle(handle), Some(0xa0));
        manager.unlock_process_handle(handle);
        manager.set_process_handle_purgeable(handle, false);
        resources[0].attrs = 0x20;
        assert_eq!(lookup!(true), handle);
        assert_eq!(manager.state_for_handle(handle), Some(0x20));
        assert_eq!(
            manager.empty_native_handle(&mut native.memory, handle),
            PPC_NO_ERR
        );
        assert_eq!(native.memory.read_u32_be(handle), Some(0));
        assert_eq!(lookup!(true), handle);
        assert_eq!(manager.state_for_handle(handle), Some(0x60));
        assert_eq!(
            ppc_handle_bytes(&mut native.memory, &handles, handle).unwrap(),
            b"deferred resource"
        );
        assert_eq!(mem_error, PPC_NO_ERR);
        assert_eq!(res_error, PPC_NO_ERR);
    });
}

#[test]
fn lm_set_cur_map_preserves_raw_signed_word_and_resource_error() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMSetCurMap"),
        PpcImportDispatcherTarget::LMSetCurMap
    );
    for library in ["CarbonLib", "OtherLibrary"] {
        assert_eq!(
            dispatcher_target_for_import(library, "LMSetCurMap"),
            PpcImportDispatcherTarget::Unsupported
        );
    }
    for reference in [0i16, 7, -1, i16::MIN, i16::MAX, 42] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"LMSetCurMap")).unwrap();
        assert_eq!(
            loaded.imports[0].dispatcher_target,
            PpcImportDispatcherTarget::LMSetCurMap
        );
        loaded
            .memory
            .write_u16_be(crate::memory::globals::addr::CUR_APREF_NUM, 42)
            .unwrap();
        loaded
            .memory
            .write_u16_be(PPC_CUR_RES_FILE_ADDR - 2, 0x1357)
            .unwrap();
        loaded
            .memory
            .write_u16_be(PPC_CUR_RES_FILE_ADDR + 2, 0x2468)
            .unwrap();
        loaded.set_test_resource_error(-192);
        let argument = 0xabcd0000 | u32::from(reference as u16);
        loaded.cpu.gpr[3] = argument;
        loaded.cpu.gpr[4] = 0x12345678;
        let stack = loaded.cpu.gpr[1];
        run_test_import(&mut loaded, PpcImportDispatcherTarget::LMSetCurMap);
        assert_eq!(loaded.cpu.gpr[3], argument);
        assert_eq!(loaded.cpu.gpr[4], 0x12345678);
        assert_eq!(loaded.cpu.gpr[1], stack);
        assert_eq!(
            loaded.memory.read_u16_be(PPC_CUR_RES_FILE_ADDR),
            Some(reference as u16)
        );
        assert_eq!(
            loaded.memory.read_u16_be(PPC_CUR_RES_FILE_ADDR - 2),
            Some(0x1357)
        );
        assert_eq!(
            loaded.memory.read_u16_be(PPC_CUR_RES_FILE_ADDR + 2),
            Some(0x2468)
        );
        assert_eq!(
            *loaded.process_file_system.current_resource_file,
            if reference == 42 { 0 } else { reference }
        );
        assert_eq!(loaded.test_resource_error(), -192);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::LMGetCurMap);
        assert_eq!(loaded.cpu.gpr[3], reference as i32 as u32);
        assert_eq!(loaded.test_resource_error(), -192);
    }
}

#[test]
fn lowercase_named_resource_imports_decode_c_names_and_preserve_scope() {
    for (symbol, current_only) in [("getnamedresource", false), ("get1namedresource", true)] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(symbol.as_bytes())).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, b"sPLASH\0untouched".to_vec());
        let res_type = u32::from_be_bytes(*b"DATA");
        loaded.process_file_system.extend_vfs_resources([7, 9].map(|ref_num| {
            PpcVfsResourceRecord {
                ref_num,
                path: format!("Map{ref_num}"),
                res_type,
                res_id: ref_num,
                name: b"Splash".to_vec(),
                data: vec![ref_num as u8].into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            }
        }));
        // From refnum 11 the chain reaches 9 before 7.
        for (current, expected) in [(9, Some(9)), (11, (!current_only).then_some(9))] {
            loaded.set_current_resource_refnum(current);
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = res_type;
            loaded.cpu.gpr[4] = name_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None, "{symbol}");
            let handle = loaded.cpu.gpr[3];
            if let Some(byte) = expected {
                assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
                assert_eq!(
                    ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle),
                    Some(vec![byte])
                );
            } else {
                assert_eq!(handle, 0);
                assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
            }
            for (offset, byte) in b"sPLASH\0untouched".iter().enumerate() {
                assert_eq!(loaded.memory.read_u8(name_ptr + offset as u32), Some(*byte));
            }
        }
    }
}

#[test]
fn lowercase_named_resource_imports_reject_unreadable_or_unterminated_names() {
    for symbol in [b"getnamedresource".as_slice(), b"get1namedresource"] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(symbol)).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![b'A'; 256]);
        for address in [u32::MAX, name_ptr] {
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = u32::from_be_bytes(*b"DATA");
            loaded.cpu.gpr[4] = address;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
            assert_eq!(loaded.test_resource_error(), PPC_PARAM_ERR);
        }
    }
}

#[test]
fn lowercase_getresinfo_writes_a_c_name_and_prevalidates_outputs() {
    for capacity in [256, 4] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"getresinfo")).unwrap();
        let id_ptr = PPC_DATA_BASE + 0x1000;
        let type_ptr = id_ptr + 0x100;
        let name_ptr = id_ptr + 0x200;
        loaded.memory.add_region(id_ptr, vec![0xa1; 2]);
        loaded.memory.add_region(type_ptr, vec![0xa2; 4]);
        loaded.memory.add_region(name_ptr, vec![0xa3; capacity]);
        let handle = PPC_HEAP_BASE;
        let res_type = u32::from_be_bytes(*b"DATA");
        loaded.process_file_system.extend_vfs_resources([PpcVfsResourceRecord {
            ref_num: 7,
            path: "Current".to_string(),
            res_type,
            res_id: 123,
            name: b"caf\x8e".to_vec(),
            data: vec![1].into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle,
        }]);
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = id_ptr;
        loaded.cpu.gpr[5] = type_ptr;
        loaded.cpu.gpr[6] = name_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        if capacity == 256 {
            assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
            assert_eq!(loaded.memory.read_u16_be(id_ptr), Some(123));
            assert_eq!(loaded.memory.read_u32_be(type_ptr), Some(res_type));
            for (offset, byte) in b"caf\x8e\0".iter().enumerate() {
                assert_eq!(loaded.memory.read_u8(name_ptr + offset as u32), Some(*byte));
            }
            assert_eq!(loaded.memory.read_u8(name_ptr + 5), Some(0xa3));
        } else {
            assert_eq!(loaded.test_resource_error(), PPC_PARAM_ERR);
            assert_eq!(loaded.memory.read_u16_be(id_ptr), Some(0xa1a1));
            assert_eq!(loaded.memory.read_u32_be(type_ptr), Some(0xa2a2a2a2));
            assert_eq!(loaded.memory.read_u32_be(name_ptr), Some(0xa3a3a3a3));
        }
    }
}

#[test]
fn hle_import_runner_lm_get_drvq_hdr_returns_low_memory_queue_address() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMGetDrvQHdr"),
        PpcImportDispatcherTarget::GetDrvQHdr
    );
    let pef = synthetic_pef_with_import(b"LMGetDrvQHdr");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], crate::memory::globals::addr::DRV_Q_HDR);
}

#[test]
fn powerpc_resource_file_selections_are_counted_and_reads_are_not() {
    // A paused 68K call learns of a PowerPC selection from this count, so
    // a selection counts even when it names the current file again, and a
    // call that only reads the selection does not.
    for (symbol, counts) in [
        (&b"UseResFile"[..], true),
        (b"CurResFile", false),
        (b"OpenResFile", false),
        (b"CloseResFile", false),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(symbol)).unwrap();
        let before = loaded.powerpc_resource_selections();
        loaded.cpu.gpr[3] = match symbol {
            b"OpenResFile" => {
                let name = PPC_DATA_BASE + 0x2000;
                loaded.memory.add_region(name, b"\x07Missing".to_vec());
                name
            }
            b"CloseResFile" => 123,
            _ => 0,
        };
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        if symbol == b"OpenResFile" {
            assert_eq!(loaded.cpu.gpr[3] as i16, -1);
        }
        assert_eq!(
            loaded.powerpc_resource_selections(),
            before + u64::from(counts),
            "{}",
            String::from_utf8_lossy(symbol)
        );
    }
}
