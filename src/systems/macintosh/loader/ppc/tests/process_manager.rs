use super::*;

#[test]
fn hle_import_runner_enumerates_the_application_then_the_finder() {
    // Inside Macintosh: Processes (1994), p. 2-22: GetNextProcess walks every
    // open process. The Finder is always among them, and applications such as
    // Prof. Tim's Incredible Machines loop until they find it.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let psn_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(psn_ptr, vec![0; 8]);
    let get_next_process = PpcImportDispatcherTarget::SystemCompatibility(
        PpcSystemCompatibilityOperation::GetNextProcess,
    );

    for expected in [ProcessSerialNumber::CURRENT, ProcessSerialNumber::FINDER] {
        loaded.cpu.gpr[3] = psn_ptr;
        run_test_import(&mut loaded, get_next_process.clone());
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.memory.read_u32_be(psn_ptr), Some(expected.high));
        assert_eq!(loaded.memory.read_u32_be(psn_ptr + 4), Some(expected.low));
    }

    loaded.cpu.gpr[3] = psn_ptr;
    run_test_import(&mut loaded, get_next_process.clone());

    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PROC_NOT_FOUND_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(psn_ptr),
        Some(ProcessSerialNumber::NONE.high)
    );
    assert_eq!(
        loaded.memory.read_u32_be(psn_ptr + 4),
        Some(ProcessSerialNumber::NONE.low)
    );

    loaded.memory.write_u32_be(psn_ptr + 4, 4).unwrap();
    loaded.cpu.gpr[3] = psn_ptr;
    run_test_import(&mut loaded, get_next_process);

    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.memory.read_u32_be(psn_ptr + 4), Some(4));
}

#[test]
fn hle_import_runner_describes_the_finder_process() {
    let pef = synthetic_pef_with_import(b"GetProcessInformation");
    let mut loaded = load_pef_application(&pef).unwrap();
    let psn_ptr = PPC_DATA_BASE + 0x1000;
    let info_ptr = PPC_DATA_BASE + 0x1100;
    let name_ptr = PPC_DATA_BASE + 0x1200;
    let spec_ptr = PPC_DATA_BASE + 0x1300;
    loaded.memory.add_region(psn_ptr, vec![0; 8]);
    loaded.memory.add_region(info_ptr, vec![0xcc; 60]);
    loaded.memory.add_region(name_ptr, vec![0xaa; 64]);
    loaded.memory.add_region(spec_ptr, vec![0xbb; 70]);
    loaded
        .memory
        .write_u32_be(psn_ptr, ProcessSerialNumber::FINDER.high)
        .unwrap();
    loaded
        .memory
        .write_u32_be(psn_ptr + 4, ProcessSerialNumber::FINDER.low)
        .unwrap();
    loaded.memory.write_u32_be(info_ptr, 60).unwrap();
    loaded.memory.write_u32_be(info_ptr + 4, name_ptr).unwrap();
    loaded.memory.write_u32_be(info_ptr + 56, spec_ptr).unwrap();
    loaded.cpu.gpr[3] = psn_ptr;
    loaded.cpu.gpr[4] = info_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 8),
        Some(ProcessSerialNumber::FINDER.high)
    );
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 12),
        Some(ProcessSerialNumber::FINDER.low)
    );
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 16),
        Some(u32::from_be_bytes(*b"FNDR"))
    );
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 20),
        Some(u32::from_be_bytes(*b"MACS"))
    );
    for offset in (24..56).step_by(4) {
        assert_eq!(
            loaded.memory.read_u32_be(info_ptr + offset),
            Some(0),
            "offset {offset}"
        );
    }
    assert_eq!(loaded.memory.read_u8(name_ptr), Some(6));
    let name: Vec<u8> = (1..=6)
        .map(|i| loaded.memory.read_u8(name_ptr + i).unwrap())
        .collect();
    assert_eq!(name, b"Finder");
    assert_eq!(
        loaded.memory.read_u16_be(spec_ptr),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(
        loaded.memory.read_u32_be(spec_ptr + 2),
        Some(PPC_SYSTEM_FOLDER_DIR_ID)
    );
    assert_eq!(loaded.memory.read_u8(spec_ptr + 6), Some(6));
}

#[test]
fn hle_import_runner_handles_get_current_process() {
    let pef = synthetic_pef_with_import(b"GetCurrentProcess");
    let mut loaded = load_pef_application(&pef).unwrap();
    let psn_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(psn_ptr, vec![0xaa; 8]);
    loaded.cpu.gpr[3] = psn_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(psn_ptr),
        Some(ProcessSerialNumber::CURRENT.high)
    );
    assert_eq!(
        loaded.memory.read_u32_be(psn_ptr + 4),
        Some(ProcessSerialNumber::CURRENT.low)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn hle_import_runner_handles_wake_up_process() {
    let pef = synthetic_pef_with_import(b"WakeUpProcess");
    let mut loaded = load_pef_application(&pef).unwrap();
    let psn_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(psn_ptr, vec![0; 8]);
    loaded
        .memory
        .write_u32_be(psn_ptr, ProcessSerialNumber::CURRENT.high)
        .unwrap();
    loaded
        .memory
        .write_u32_be(psn_ptr + 4, ProcessSerialNumber::CURRENT.low)
        .unwrap();
    loaded.cpu.gpr[3] = psn_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = psn_ptr;
    loaded
        .memory
        .write_u32_be(psn_ptr + 4, ProcessSerialNumber::CURRENT.low + 1)
        .unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PROC_NOT_FOUND_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0x0600_0000;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn hle_import_runner_handles_same_process() {
    let pef = synthetic_pef_with_import(b"SameProcess");
    let mut loaded = load_pef_application(&pef).unwrap();
    let first_psn_ptr = PPC_DATA_BASE + 0x1000;
    let second_psn_ptr = PPC_DATA_BASE + 0x1008;
    let result_ptr = PPC_DATA_BASE + 0x1010;
    loaded.memory.add_region(first_psn_ptr, vec![0; 17]);
    for psn_ptr in [first_psn_ptr, second_psn_ptr] {
        loaded
            .memory
            .write_u32_be(psn_ptr, ProcessSerialNumber::CURRENT.high)
            .unwrap();
        loaded
            .memory
            .write_u32_be(psn_ptr + 4, ProcessSerialNumber::CURRENT.low)
            .unwrap();
    }
    loaded.cpu.gpr[3] = first_psn_ptr;
    loaded.cpu.gpr[4] = second_psn_ptr;
    loaded.cpu.gpr[5] = result_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u8(result_ptr), Some(1));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = first_psn_ptr;
    loaded.cpu.gpr[4] = second_psn_ptr;
    loaded.cpu.gpr[5] = result_ptr;
    loaded
        .memory
        .write_u32_be(second_psn_ptr + 4, ProcessSerialNumber::CURRENT.low + 1)
        .unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u8(result_ptr), Some(0));
}

#[test]
fn hle_import_runner_handles_get_process_information() {
    let pef = synthetic_pef_with_import(b"GetProcessInformation");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.vfs_directories.push(PpcVfsDirectory {
        dir_id: 100,
        path: "Gridz Demo ƒ".to_string(),
        parent_dir_id: PPC_ROOT_DIR_ID,
        finder_flags: 0,
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        dirty: false,
    });
    loaded.vfs_directories.push(PpcVfsDirectory {
        dir_id: 101,
        path: "Source Folder".to_string(),
        parent_dir_id: PPC_ROOT_DIR_ID,
        finder_flags: 0,
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        dirty: false,
    });
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Source Folder/Installer".to_string(),
        data: (Vec::new()).into(),
        creator: u32::from_be_bytes(*b"SRC!"),
        file_type: u32::from_be_bytes(*b"APPL"),
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Gridz Demo ƒ/Gridz™ Demo".to_string(),
        data: (Vec::new()).into(),
        creator: u32::from_be_bytes(*b"Grid"),
        file_type: u32::from_be_bytes(*b"APPL"),
        finder_flags: 0,
        dirty: false,
    });
    loaded.set_launched_app_path("Gridz Demo ƒ/Gridz™ Demo");
    let psn_ptr = PPC_DATA_BASE + 0x1000;
    let info_ptr = PPC_DATA_BASE + 0x1100;
    let name_ptr = PPC_DATA_BASE + 0x1200;
    let spec_ptr = PPC_DATA_BASE + 0x1300;
    loaded.memory.add_region(psn_ptr, vec![0; 8]);
    loaded.memory.add_region(info_ptr, vec![0; 60]);
    loaded.memory.add_region(name_ptr, vec![0xaa; 64]);
    loaded.memory.add_region(spec_ptr, vec![0xbb; 70]);
    loaded
        .memory
        .write_u32_be(psn_ptr, ProcessSerialNumber::CURRENT.high)
        .unwrap();
    loaded
        .memory
        .write_u32_be(psn_ptr + 4, ProcessSerialNumber::CURRENT.low)
        .unwrap();
    loaded.memory.write_u16_be(info_ptr, 60).unwrap();
    loaded.memory.write_u32_be(info_ptr + 4, name_ptr).unwrap();
    loaded.memory.write_u32_be(info_ptr + 56, spec_ptr).unwrap();
    loaded.cpu.gpr[3] = psn_ptr;
    loaded.cpu.gpr[4] = info_ptr;
    let gridz_demo_name = [
        b'G', b'r', b'i', b'd', b'z', 0xAA, b' ', b'D', b'e', b'm', b'o',
    ];

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 8),
        Some(ProcessSerialNumber::CURRENT.high)
    );
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 12),
        Some(ProcessSerialNumber::CURRENT.low)
    );
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 16),
        Some(u32::from_be_bytes(*b"APPL"))
    );
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 20),
        Some(u32::from_be_bytes(*b"Grid"))
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(),
        Some(&gridz_demo_name[..])
    );
    assert_eq!(
        loaded.memory.read_u16_be(spec_ptr),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(loaded.memory.read_u32_be(spec_ptr + 2), Some(100));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, spec_ptr + 6).as_deref(),
        Some(&gridz_demo_name[..])
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = psn_ptr;
    loaded.cpu.gpr[4] = info_ptr;
    loaded
        .memory
        .write_u32_be(psn_ptr + 4, ProcessSerialNumber::CURRENT.low + 2)
        .unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PROC_NOT_FOUND_ERR));
}

#[test]
fn process_information_reports_the_loaded_stack_boundary() {
    let bus = MacMemoryBus::new(128 * 1024 * 1024);
    let reservation = bus.synthetic_reservation_range().unwrap();
    let mut loaded = load_pef_application_with_config_and_system_reservation(
        &synthetic_pef_with_import(b"GetProcessInformation"),
        PpcLoadConfig::default(),
        reservation,
    )
    .unwrap();
    let psn_ptr = PPC_DATA_BASE + 0x1000;
    let info_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(psn_ptr, vec![0; 8]);
    loaded.memory.add_region(info_ptr, vec![0; 60]);
    loaded
        .memory
        .write_u32_be(psn_ptr, ProcessSerialNumber::CURRENT.high)
        .unwrap();
    loaded
        .memory
        .write_u32_be(psn_ptr + 4, ProcessSerialNumber::CURRENT.low)
        .unwrap();
    loaded.memory.write_u16_be(info_ptr, 60).unwrap();
    loaded.cpu.gpr[3] = psn_ptr;
    loaded.cpu.gpr[4] = info_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(info_ptr + 32),
        Some(reservation.0 - PPC_CODE_BASE)
    );
}

#[test]
fn import_bindings_classify_process_manager_imports() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetCurrentProcess"),
        PpcImportDispatcherTarget::GetCurrentProcess
    );
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "GetCurrentProcess"),
        PpcImportDispatcherTarget::GetCurrentProcess
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetFrontProcess"),
        PpcImportDispatcherTarget::GetFrontProcess
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "WakeUpProcess"),
        PpcImportDispatcherTarget::WakeUpProcess
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetProcessInformation"),
        PpcImportDispatcherTarget::GetProcessInformation
    );
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "GetProcessInformation"),
        PpcImportDispatcherTarget::GetProcessInformation
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ExitToShell"),
        PpcImportDispatcherTarget::ExitToShell
    );
}

#[test]
fn get_process_bundle_location_names_the_application_package() {
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "GetProcessBundleLocation"),
        PpcImportDispatcherTarget::GetProcessBundleLocation
    );
    let pef = synthetic_pef_with_import(b"GetProcessBundleLocation");
    let mut loaded = load_pef_application(&pef).unwrap();
    for (dir_id, path, parent) in [
        (100, "Game", PPC_ROOT_DIR_ID),
        (101, "Game/Game App", 100),
        (102, "Game/Game App/Contents", 101),
        (103, "Game/Game App/Contents/MacOSClassic", 102),
    ] {
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id,
            path: path.to_string(),
            parent_dir_id: parent,
            finder_flags: 0,
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            dirty: false,
        });
    }
    let app_path = "Game/Game App/Contents/MacOSClassic/Game App";
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: app_path.to_string(),
        data: (Vec::new()).into(),
        creator: u32::from_be_bytes(*b"Game"),
        file_type: u32::from_be_bytes(*b"APPL"),
        finder_flags: 0,
        dirty: false,
    });
    loaded.set_launched_app_path(app_path);
    let psn_ptr = PPC_DATA_BASE + 0x1000;
    let location = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(psn_ptr, vec![0; 8]);
    loaded.memory.add_region(location, vec![0; 80]);
    loaded
        .memory
        .write_u32_be(psn_ptr, ProcessSerialNumber::CURRENT.high)
        .unwrap();
    loaded
        .memory
        .write_u32_be(psn_ptr + 4, ProcessSerialNumber::CURRENT.low)
        .unwrap();
    loaded.cpu.gpr[3] = psn_ptr;
    loaded.cpu.gpr[4] = location;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    // The ref names the package folder "Game App" inside "Game" (dir 100).
    assert_eq!(loaded.memory.read_u32_be(location + 6), Some(100));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, location + 10).as_deref(),
        Some(&b"Game App"[..])
    );
}

#[test]
fn switching_to_the_finder_suspends_until_the_user_returns() {
    // Inside Macintosh: Processes (1994), pp. 2-25--2-26, and Macintosh
    // Toolbox Essentials (1992), pp. 2-36--2-37. Afterlife's "Switch to
    // Finder" calls SetFrontProcess(Finder), hides its windows and polls
    // GetFrontProcess until it is frontmost again.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let psn_ptr = PPC_DATA_BASE + 0x1000;
    let event_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(psn_ptr, vec![0; 8]);
    loaded.memory.add_region(event_ptr, vec![0; 16]);
    let front_process = |loaded: &mut PpcLoadedApp| {
        loaded.cpu.gpr[3] = psn_ptr;
        run_test_import(loaded, PpcImportDispatcherTarget::GetFrontProcess);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        ProcessSerialNumber::new(
            loaded.memory.read_u32_be(psn_ptr).unwrap(),
            loaded.memory.read_u32_be(psn_ptr + 4).unwrap(),
        )
    };
    let next_event = |loaded: &mut PpcLoadedApp| {
        loaded.cpu.gpr[3] = u32::from(u16::MAX);
        loaded.cpu.gpr[4] = event_ptr;
        loaded.cpu.gpr[5] = 0;
        run_test_import(
            loaded,
            PpcImportDispatcherTarget::GetNextEvent(PpcEventPollOperation::WaitNextEvent),
        );
        (
            loaded.memory.read_u16_be(event_ptr).unwrap(),
            loaded.memory.read_u32_be(event_ptr + 2).unwrap(),
        )
    };
    assert_eq!(front_process(&mut loaded), ProcessSerialNumber::CURRENT);

    loaded
        .memory
        .write_u32_be(psn_ptr, ProcessSerialNumber::FINDER.high)
        .unwrap();
    loaded
        .memory
        .write_u32_be(psn_ptr + 4, ProcessSerialNumber::FINDER.low)
        .unwrap();
    loaded.cpu.gpr[3] = psn_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::SetFrontProcess,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(front_process(&mut loaded), ProcessSerialNumber::FINDER);
    // osEvt with suspendResumeMessage and the resume flag clear.
    assert_eq!(next_event(&mut loaded), (15, 0x0100_0000));
    assert_eq!(next_event(&mut loaded).0, 0);
    assert_eq!(front_process(&mut loaded), ProcessSerialNumber::FINDER);

    // The user's next click chooses the application again.
    loaded.set_event_queue([PpcQueuedEvent {
        what: 1,
        message: 0,
        when: 0,
        where_v: 200,
        where_h: 300,
        modifiers: 0,
    }]);
    assert_eq!(next_event(&mut loaded), (15, 0x0100_0001));
    assert_eq!(front_process(&mut loaded), ProcessSerialNumber::CURRENT);
    assert_eq!(next_event(&mut loaded).0, 0);
}
