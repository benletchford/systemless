use super::*;

#[test]
fn long_file_completion_resumes_without_changing_foreground_context() {
    let pef = synthetic_pef_with_import(b"PBReadAsync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let parameter_block = PPC_DATA_BASE + 0x1000;
    let callback = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(parameter_block, vec![0xff; 0x100]);
    loaded.memory.add_region(callback, vec![0; 0x100]);
    // 131,072 iterations exceed one 250,000-cycle runner slice.
    for (index, instruction) in [
        0x3c80_0002u32, // lis r4, 2
        0x3884_ffff,    // addi r4, r4, -1
        0x2c04_0000,    // cmpwi r4, 0
        0x4082_fff8,    // bne to addi
        0x9083_0000,    // stw r4, 0(r3)
        0x4e80_0020,    // blr
    ]
    .into_iter()
    .enumerate()
    {
        loaded
            .memory
            .write_u32_be(callback + (index as u32) * 4, instruction)
            .unwrap();
    }
    let foreground = loaded.cpu.capture_execution_context();
    let mut cfm = loaded.cfm.take().unwrap();
    let mut memory_manager = ProcessMemoryManager::default();

    let first = loaded.run_file_completion_callback_with_process_services(
        parameter_block,
        callback,
        250_000,
        false,
        false,
        &mut memory_manager,
        &mut cfm,
    );
    assert!(matches!(first.result, PpcRunResult::CycleLimit { .. }));
    assert!(loaded.file_completion_context.is_some());
    assert_eq!(
        loaded.cpu.capture_execution_context().architectural(),
        foreground.architectural()
    );
    assert_eq!(loaded.memory.read_u32_be(parameter_block), Some(0xffff_ffff));

    let second = loaded.run_file_completion_callback_with_process_services(
        parameter_block,
        callback,
        250_000,
        false,
        false,
        &mut memory_manager,
        &mut cfm,
    );
    assert!(matches!(second.result, PpcRunResult::Halted { .. }));
    assert!(loaded.file_completion_context.is_none());
    assert_eq!(
        loaded.cpu.capture_execution_context().architectural(),
        foreground.architectural()
    );
    assert_eq!(loaded.memory.read_u32_be(parameter_block), Some(0));
}

/// Inside Macintosh: Files (1992), "Completion Routines": a completion routine
/// runs at interrupt level, so the interrupted code does not run again before
/// it returns. Interleaving them let the foreground's calls overwrite the
/// routine's saved return address on the shared stack (DroidWorks returned to
/// $43300000 after Test Droid).
#[test]
fn long_file_completion_parks_until_it_returns_before_the_foreground_resumes() {
    let pef = synthetic_pef_with_import(b"PBReadAsync");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.toolbox_startup.execution.calls().start_native_engine();
    assert!(loaded.toolbox_startup.execution.calls().bind_task_entry_isa(
        crate::guest_call::ExecutionTaskId::APPLICATION,
        crate::guest_procedure::GuestIsa::PowerPc,
    ));
    let parameter_block = PPC_DATA_BASE + 0x1000;
    let callback = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(parameter_block, vec![0xff; 0x100]);
    loaded.memory.add_region(callback, vec![0; 0x100]);
    for (index, instruction) in [
        0x3880_0014u32, // li r4, 20
        0x3884_ffff,    // addi r4, r4, -1
        0x2c04_0000,    // cmpwi r4, 0
        0x4082_fff8,    // bne to addi
        0x9083_0000,    // stw r4, 0(r3)
        0x4e80_0020,    // blr
    ]
    .into_iter()
    .enumerate()
    {
        loaded
            .memory
            .write_u32_be(callback + (index as u32) * 4, instruction)
            .unwrap();
    }
    loaded.cpu.pc = PPC_HALT_PC;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0x1234_5678;
    let foreground = loaded.cpu.capture_execution_context();
    let mut cfm = loaded.cfm.take().unwrap();
    let mut memory_manager = ProcessMemoryManager::default();

    let first = loaded.run_file_completion_callback_with_process_services(
        parameter_block,
        callback,
        4,
        false,
        false,
        &mut memory_manager,
        &mut cfm,
    );
    loaded.cfm = Some(cfm);
    assert!(matches!(first.result, PpcRunResult::CycleLimit { .. }));
    assert!(loaded.parked_interrupt_callback.is_some());
    assert!(loaded.file_completion_context.is_none());
    assert!(loaded.interrupts_masked());
    assert_ne!(
        loaded.cpu.capture_execution_context().architectural(),
        foreground.architectural()
    );
    assert_eq!(loaded.memory.read_u32_be(parameter_block), Some(0xffff_ffff));

    let mut completed = false;
    for _ in 0..40 {
        let next = loaded.run_with_hle_imports(8);
        assert_eq!(next.unsupported_import_index, None);
        if loaded.parked_interrupt_callback.is_none() {
            completed = true;
            break;
        }
        assert!(matches!(next.result, PpcRunResult::CycleLimit { .. }));
    }
    assert!(completed, "a finite completion routine must resume and return");
    assert!(!loaded.interrupts_masked());
    assert_eq!(
        loaded.cpu.capture_execution_context().architectural(),
        foreground.architectural()
    );
    assert_eq!(loaded.memory.read_u32_be(parameter_block), Some(0));
}

#[test]
fn pb_read_async_queues_completion_on_eof() {
    let pef = synthetic_pef_with_import(b"PBReadAsync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let completion = 0x0123_4567;
    loaded.memory.add_region(pb, vec![0; 0x100]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Save/hero.map".to_string(),
        data: Vec::new().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Save/hero.map".to_string(),
        position: 0,
    });
    loaded.memory.write_u32_be(pb + 12, completion).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 24, PPC_FIRST_FILE_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 32, pb + 0x80).unwrap();
    loaded.memory.write_u32_be(pb + 36, 24).unwrap();
    loaded.memory.write_u16_be(pb + 44, 0).unwrap();
    loaded.memory.write_u32_be(pb + 46, 0).unwrap();
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_EOF_ERR as u16));
    assert_eq!(loaded.memory.read_u32_be(pb + 40), Some(0));
    assert_eq!(loaded.pending_file_completions.pop_front(), Some((pb, completion)));
    assert!(loaded.pending_file_completions.is_empty());
}

#[test]
fn carbonlib_pb_read_async_queues_completion_after_successful_read() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"PBReadAsync");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(loaded.imports[0].dispatcher_target, PpcImportDispatcherTarget::PBRead);
    let pb = PPC_DATA_BASE + 0x1000;
    let completion = 0x0123_4567;
    loaded.memory.add_region(pb, vec![0; 0x100]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Data/stream".to_string(),
        data: b"read".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Data/stream".to_string(),
        position: 0,
    });
    loaded.memory.write_u32_be(pb + 12, completion).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 24, PPC_FIRST_FILE_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 32, pb + 0x80).unwrap();
    loaded.memory.write_u32_be(pb + 36, 4).unwrap();
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(0));
    assert_eq!(loaded.memory.read_u32_be(pb + 40), Some(4));
    assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, pb + 0x80, 4), Some(b"read".to_vec()));
    assert_eq!(loaded.pending_file_completions.pop_front(), Some((pb, completion)));
    assert!(loaded.pending_file_completions.is_empty());
}

/// Run one `PBReadSync` of `requested` bytes at the mark of an open file
/// holding `data`, returning (result, ioActCount, ioPosOffset, bytes read).
fn pb_read_sync_at_mark(
    loaded: &mut PpcLoadedApp,
    requested: u32,
    pos_mode: u16,
) -> (i16, u32, u32, Vec<u8>) {
    let pb = PPC_DATA_BASE + 0x1000;
    let buffer = pb + 0x80;
    loaded
        .memory
        .write_u16_be(pb + 24, PPC_FIRST_FILE_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 32, buffer).unwrap();
    loaded.memory.write_u32_be(pb + 36, requested).unwrap();
    loaded.memory.write_u16_be(pb + 44, pos_mode).unwrap();
    loaded.memory.write_u32_be(pb + 46, 0).unwrap();
    loaded.cpu.gpr[3] = pb;
    loaded.cpu.pc = loaded.entry_pc;

    let probe = loaded.run_with_hle_imports(64);

    assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
    assert_eq!(probe.unsupported_import_index, None);
    let actual = loaded.memory.read_u32_be(pb + 40).unwrap();
    (
        loaded.memory.read_u16_be(pb + 16).unwrap() as i16,
        actual,
        loaded.memory.read_u32_be(pb + 46).unwrap(),
        ppc_memory_read_bytes(&mut loaded.memory, buffer, actual).unwrap(),
    )
}

fn load_pb_read_sync_with_open_file(data: &[u8]) -> PpcLoadedApp {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBReadSync")).unwrap();
    loaded
        .memory
        .add_region(PPC_DATA_BASE + 0x1000, vec![0; 0x400]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Prefs/roster.ini".to_string(),
        data: data.to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Prefs/roster.ini".to_string(),
        position: 0,
    });
    loaded
}

#[test]
fn pb_read_newline_mode_returns_one_line_per_read() {
    let mut loaded = load_pb_read_sync_with_open_file(b"[Section]\rKEY=VALUE\r\r");

    // Return-delimited newline mode at the mark, as a line-by-line reader asks.
    assert_eq!(
        pb_read_sync_at_mark(&mut loaded, 500, 0x0D80),
        (PPC_NO_ERR, 10, 10, b"[Section]\r".to_vec())
    );
    assert_eq!(
        pb_read_sync_at_mark(&mut loaded, 500, 0x0D80),
        (PPC_NO_ERR, 10, 20, b"KEY=VALUE\r".to_vec())
    );
    // The final newline is the file's last byte: still not end of file.
    assert_eq!(
        pb_read_sync_at_mark(&mut loaded, 500, 0x0D80),
        (PPC_NO_ERR, 1, 21, b"\r".to_vec())
    );
    assert_eq!(
        pb_read_sync_at_mark(&mut loaded, 500, 0x0D80),
        (PPC_EOF_ERR, 0, 21, Vec::new())
    );
}

#[test]
fn pb_read_newline_mode_returns_eof_without_delimiter() {
    let mut loaded = load_pb_read_sync_with_open_file(b"tail");

    assert_eq!(
        pb_read_sync_at_mark(&mut loaded, 16, 0x0D80),
        (PPC_EOF_ERR, 4, 4, b"tail".to_vec())
    );
}

#[test]
fn pb_read_async_returns_from_sound_doubleback_before_its_completion() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBReadAsync")).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let vector = PPC_DATA_BASE + 0x2000;
    let callback = PPC_CODE_BASE + 0x2000;
    let completion = PPC_CODE_BASE + 0x3000;
    loaded.memory.add_region(pb, vec![0; 0x100]);
    loaded.memory.add_region(vector, vec![0; 8]);
    loaded.memory.write_u32_be(vector, callback).unwrap();
    loaded.memory.write_u32_be(vector + 4, PPC_DATA_BASE).unwrap();
    let pb_hi = (pb >> 16) as u16;
    let pb_lo = pb as u16;
    let trap_hi = (PPC_IMPORT_TRAP_BASE >> 16) as u16;
    let trap_lo = PPC_IMPORT_TRAP_BASE as u16;
    let callback_code = [
        xfx_form(31, 30, 8, 339),     // mflr r30
        d_form_u(15, 3, 0, pb_hi),     // lis r3, pb@h
        d_form_u(24, 3, 3, pb_lo),     // ori r3, r3, pb@l
        d_form_u(15, 12, 0, trap_hi),  // lis r12, trap@h
        d_form_u(24, 12, 12, trap_lo), // ori r12, r12, trap@l
        xfx_form(31, 12, 9, 467),     // mtctr r12
        xl_form(19, 20, 0, 528, true), // bctrl
        xfx_form(31, 30, 8, 467),     // mtlr r30
        BLR,
    ];
    loaded.memory.add_region(
        callback,
        callback_code.into_iter().flat_map(u32::to_be_bytes).collect(),
    );
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Audio/stream".to_string(),
        data: Vec::new().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Audio/stream".to_string(),
        position: 0,
    });
    loaded.memory.write_u32_be(pb + 12, completion).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 24, PPC_FIRST_FILE_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 32, pb + 0x80).unwrap();
    loaded.memory.write_u32_be(pb + 36, 24).unwrap();

    let foreground = loaded.cpu.capture_execution_context();
    let probe = loaded.run_sound_doubleback_callback(
        PpcSoundDoubleBackRecord {
            architecture: CallbackTaskArchitecture::PowerPc,
            channel: 0,
            header: 0,
            exhausted_buffer: 0,
            exhausted_buffer_index: 0,
            callback: vector,
            tick: 0,
            instruction_count: 0,
        },
        1_000,
        false,
        false,
    );

    assert!(matches!(probe.invocation.result, PpcRunResult::Halted { .. }));
    assert_eq!(probe.invocation.unsupported_import_index, None);
    assert_eq!(loaded.pending_file_completions.pop_front(), Some((pb, completion)));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_EOF_ERR as u16));
    assert_eq!(
        loaded.cpu.capture_execution_context().architectural(),
        foreground.architectural()
    );
}

#[test]
fn pb_h_rename_sync_moves_both_forks_and_preserves_open_paths() {
    let pef = synthetic_pef_with_import(b"PBHRenameSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let old_ptr = PPC_DATA_BASE + 0x1000;
    let new_ptr = old_ptr + 0x40;
    loaded.memory.add_region(old_ptr, vec![0; 0x100]);
    write_ppc_pstring(&mut loaded.memory, old_ptr, b"Old Log");
    write_ppc_pstring(&mut loaded.memory, new_ptr, b"New Log");
    let old_path = "System Folder/Preferences/Old Log";
    let new_path = "System Folder/Preferences/New Log";
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: old_path.to_string(),
        data: b"data fork".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: old_path.to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 13,
        raw_data: Some(b"resource fork".to_vec().into()),
        map_attrs: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: old_path.to_string(),
        position: 3,
    });
    let pb = old_ptr + 0x200;
    loaded.memory.add_region(pb, vec![0xa5; 52]);
    loaded.memory.write_u32_be(pb + 18, old_ptr).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 28, new_ptr).unwrap();
    loaded
        .memory
        .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
        .unwrap();
    loaded.cpu.gpr[3] = pb;
    loaded.cpu.gpr[4] = 0x12345678;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
    assert_eq!(loaded.memory.read_u32_be(pb + 12), Some(0xa5a5a5a5));
    assert_eq!(loaded.cpu.gpr[4], 0x12345678);
    assert_eq!(loaded.vfs_files[0].path, new_path);
    assert_eq!(loaded.vfs_resource_files[0].path, new_path);
    assert_eq!(loaded.files[0].path, new_path);
    assert_eq!(loaded.files[0].position, 3);
    assert_eq!(loaded.take_deleted_vfs_file_paths(), vec![old_path]);
    assert_eq!(loaded.take_dirty_vfs_files()[0].data, b"data fork");
    assert_eq!(
        loaded.take_dirty_vfs_resource_forks()[0].data,
        b"resource fork"
    );
}

    #[test]
    fn hrename_moves_both_forks_and_open_paths_without_changing_directory() {
        let pef = synthetic_pef_with_import(b"HRename");
        let mut loaded = load_pef_application(&pef).unwrap();
        let old_ptr = PPC_DATA_BASE + 0x1000;
        let new_ptr = old_ptr + 0x40;
        loaded.memory.add_region(old_ptr, vec![0; 0x100]);
        write_ppc_pstring(&mut loaded.memory, old_ptr, b"Old Log");
        write_ppc_pstring(&mut loaded.memory, new_ptr, b"New Log");
        let old_path = "System Folder/Preferences/Old Log";
        let new_path = "System Folder/Preferences/New Log";
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: old_path.to_string(),
            data: b"data fork".to_vec().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: old_path.to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: 13,
            raw_data: Some(b"resource fork".to_vec().into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.push_test_open_file(PpcFileRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: old_path.to_string(),
            position: 3,
        });
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = old_ptr;
        loaded.cpu.gpr[6] = new_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.vfs_files[0].path, new_path);
        assert_eq!(loaded.vfs_resource_files[0].path, new_path);
        assert_eq!(loaded.files[0].path, new_path);
        assert_eq!(loaded.files[0].position, 3);
        assert_eq!(loaded.take_deleted_vfs_file_paths(), vec![old_path]);
        assert_eq!(loaded.take_dirty_vfs_files()[0].data, b"data fork");
        assert_eq!(
            loaded.take_dirty_vfs_resource_forks()[0].data,
            b"resource fork"
        );
    }

    #[test]
    fn hrename_rejects_missing_and_duplicate_names() {
        let pef = synthetic_pef_with_import(b"HRename");
        let mut loaded = load_pef_application(&pef).unwrap();
        let old_ptr = PPC_DATA_BASE + 0x1000;
        let new_ptr = old_ptr + 0x40;
        loaded.memory.add_region(old_ptr, vec![0; 0x100]);
        write_ppc_pstring(&mut loaded.memory, old_ptr, b"Absent");
        write_ppc_pstring(&mut loaded.memory, new_ptr, b"Other");
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_ROOT_DIR_ID;
        loaded.cpu.gpr[5] = old_ptr;
        loaded.cpu.gpr[6] = new_ptr;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));

        for name in ["Source", "Other"] {
            loaded.push_test_vfs_file(PpcVfsFileRecord {
                path: name.to_string(),
                data: Vec::new().into(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                dirty: false,
            });
        }
        write_ppc_pstring(&mut loaded.memory, old_ptr, b"Source");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DUP_FN_ERR));
        assert!(loaded.vfs_files.iter().all(|file| !file.dirty));
    }

    #[test]
    fn hrename_directory_keeps_child_ids_and_rewrites_descendant_paths() {
        let pef = synthetic_pef_with_import(b"HRename");
        let mut loaded = load_pef_application(&pef).unwrap();
        let old_ptr = PPC_DATA_BASE + 0x1000;
        let new_ptr = old_ptr + 0x40;
        loaded.memory.add_region(old_ptr, vec![0; 0x100]);
        write_ppc_pstring(&mut loaded.memory, old_ptr, b"Hangar");
        write_ppc_pstring(&mut loaded.memory, new_ptr, b"Airfield");
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: 1000,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Hangar".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: 1001,
            parent_dir_id: 1000,
            path: "Hangar/Logs".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, PPC_ROOT_DIR_ID, 1002);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Hangar/Logs/Pilot".to_string(),
            data: b"flight".to_vec().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_ROOT_DIR_ID;
        loaded.cpu.gpr[5] = old_ptr;
        loaded.cpu.gpr[6] = new_ptr;

        loaded.run_with_hle_imports(64);

        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.vfs_directories[4].dir_id, 1000);
        assert_eq!(loaded.vfs_directories[4].path, "Airfield");
        assert_eq!(loaded.vfs_directories[5].dir_id, 1001);
        assert_eq!(loaded.vfs_directories[5].path, "Airfield/Logs");
        assert_eq!(loaded.vfs_files[0].path, "Airfield/Logs/Pilot");
        assert_eq!(
            loaded.take_deleted_vfs_file_paths(),
            vec!["Hangar/Logs/Pilot"]
        );
    }

    #[test]
    fn hle_import_runner_handles_find_folder_preferences_outputs() {
        let pef = synthetic_pef_with_import(b"FindFolder");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = 0xffff_8000; // kOnSystemDisk
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[5] = 1; // createFolder = true
        loaded.cpu.gpr[6] = PPC_DATA_BASE;
        loaded.cpu.gpr[7] = PPC_DATA_BASE + 4;
        loaded.memory.write_u16_be(PPC_DATA_BASE, 0xbeef).unwrap();
        loaded
            .memory
            .write_u32_be(PPC_DATA_BASE + 4, 0xdead_beef)
            .unwrap();

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(PPC_DATA_BASE),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(PPC_DATA_BASE + 4),
            Some(PPC_PREFERENCES_DIR_ID)
        );
    }

    #[test]
    fn hle_import_runner_finds_default_extensions_without_creating_it() {
        let pef = synthetic_pef_with_import(b"FindFolder");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = 0xffff_8000;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"extn");
        loaded.cpu.gpr[5] = 0; // kDontCreateFolder
        loaded.cpu.gpr[6] = PPC_DATA_BASE;
        loaded.cpu.gpr[7] = PPC_DATA_BASE + 4;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(PPC_DATA_BASE),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(PPC_DATA_BASE + 4),
            Some(PPC_EXTENSIONS_DIR_ID)
        );
    }

    #[test]
    fn hle_import_runner_returns_param_err_for_unmapped_find_folder_outputs() {
        let pef = synthetic_pef_with_import(b"FindFolder");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    }

    #[test]
    fn hle_import_runner_find_folder_outputs_are_all_or_nothing() {
        let pef = synthetic_pef_with_import(b"FindFolder");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0x44; 4]);
        loaded.cpu.gpr[3] = 0xffff_8000;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[5] = 1;
        loaded.cpu.gpr[6] = scratch;
        loaded.cpu.gpr[7] = scratch + 2;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        for offset in 0..4 {
            assert_eq!(loaded.memory.read_u8(scratch + offset), Some(0x44));
        }
    }

    fn classic_alias_record_with_full_path(path: &[u8]) -> Vec<u8> {
        assert!(path.len() <= usize::from(u16::MAX));
        let padded_len = (path.len() + 1) & !1;
        let record_size = PPC_CLASSIC_ALIAS_RECORD_HEADER_SIZE + 4 + padded_len + 4;
        assert!(record_size <= usize::from(u16::MAX));

        let mut bytes = vec![0; record_size];
        bytes[4..6].copy_from_slice(&(record_size as u16).to_be_bytes());
        bytes[6..8].copy_from_slice(&PPC_CLASSIC_ALIAS_RECORD_VERSION.to_be_bytes());
        bytes[PPC_CLASSIC_ALIAS_DIR_ID_OFFSET..PPC_CLASSIC_ALIAS_DIR_ID_OFFSET + 4]
            .copy_from_slice(&u32::MAX.to_be_bytes());

        let tag_offset = PPC_CLASSIC_ALIAS_RECORD_HEADER_SIZE;
        bytes[tag_offset..tag_offset + 2]
            .copy_from_slice(&PPC_CLASSIC_ALIAS_FULL_PATH_TAG.to_be_bytes());
        bytes[tag_offset + 2..tag_offset + 4].copy_from_slice(&(path.len() as u16).to_be_bytes());
        bytes[tag_offset + 4..tag_offset + 4 + path.len()].copy_from_slice(path);

        let end_offset = tag_offset + 4 + padded_len;
        bytes[end_offset..end_offset + 2].copy_from_slice(&PPC_CLASSIC_ALIAS_END_TAG.to_be_bytes());
        bytes
    }

    #[test]
    fn classic_alias_uses_current_directory_id_for_saved_full_path() {
        let mut bytes = classic_alias_record_with_full_path(
            b"Old Disk:Applications:Photoshop:Plug-ins",
        );
        bytes[PPC_CLASSIC_ALIAS_DIR_ID_OFFSET..PPC_CLASSIC_ALIAS_DIR_ID_OFFSET + 4]
            .copy_from_slice(&42u32.to_be_bytes());
        let directories = [
            PpcVfsDirectory {
                dir_id: 100,
                parent_dir_id: PPC_ROOT_DIR_ID,
                path: "Applications".to_string(),
                creator: PPC_DIRECTORY_CREATOR,
                file_type: PPC_DIRECTORY_FILE_TYPE,
                finder_flags: 0,
                dirty: false,
            },
            PpcVfsDirectory {
                dir_id: 101,
                parent_dir_id: 100,
                path: "Applications/Photoshop".to_string(),
                creator: PPC_DIRECTORY_CREATOR,
                file_type: PPC_DIRECTORY_FILE_TYPE,
                finder_flags: 0,
                dirty: false,
            },
        ];
        let alias = ppc_classic_alias_record_from_bytes(&bytes, Some(&directories)).unwrap();
        assert_eq!(alias.target_dir_id, 101);
        assert_eq!(alias.target_name, b"Plug-ins");
    }

    #[test]
    fn hle_import_runner_new_alias_allocates_classic_alias_record_handle() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let target_ptr = scratch;
        let alias_out_ptr = scratch + 80;
        let heap_cursor = loaded.heap_cursor();
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded
            .memory
            .write_u32_be(alias_out_ptr, 0xdead_beef)
            .unwrap();
        loaded.cpu.gpr[3] = 0; // fromFile = nil
        loaded.cpu.gpr[4] = target_ptr;
        loaded.cpu.gpr[5] = alias_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        let alias_handle = loaded.memory.read_u32_be(alias_out_ptr).unwrap();
        assert_ne!(alias_handle, 0);
        let expected_heap_advance = ppc_allocation_size(PPC_CLASSIC_ALIAS_RECORD_SIZE as u32)
            .unwrap()
            + ppc_allocation_size(4).unwrap();
        assert_eq!(loaded.heap_cursor(), heap_cursor + expected_heap_advance);
        assert_eq!(test_handle_records!(loaded).len(), 1);
        assert_eq!(test_handle_records!(loaded)[0].handle, alias_handle);
        assert_eq!(
            test_handle_records!(loaded)[0].size,
            PPC_CLASSIC_ALIAS_RECORD_SIZE as u32
        );
        assert_eq!(loaded.aliases.len(), 1);
        assert_eq!(loaded.aliases[0].handle, alias_handle);
        assert_eq!(loaded.aliases[0].target_vref, PPC_BOOT_VOLUME_REF_NUM);
        assert_eq!(loaded.aliases[0].target_dir_id, PPC_PREFERENCES_DIR_ID);
        assert_eq!(loaded.aliases[0].target_name.as_slice(), b"Test App Prefs");
        let alias_data_ptr = loaded.memory.read_u32_be(alias_handle).unwrap();
        assert_eq!(
            loaded.memory.read_u16_be(alias_data_ptr + 4),
            Some(PPC_CLASSIC_ALIAS_RECORD_SIZE as u16)
        );
        assert_eq!(
            loaded.memory.read_u16_be(alias_data_ptr + 6),
            Some(PPC_CLASSIC_ALIAS_RECORD_VERSION)
        );
        assert_eq!(loaded.memory.read_u32_be(alias_data_ptr), Some(0));
        assert_eq!(
            loaded
                .memory
                .read_u32_be(alias_data_ptr + PPC_CLASSIC_ALIAS_DIR_ID_OFFSET as u32),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(
            ppc_read_fixed_pstring_bytes(
                &mut loaded.memory,
                alias_data_ptr + PPC_CLASSIC_ALIAS_FILE_NAME_OFFSET as u32,
                PPC_FSSPEC_MAX_NAME_LEN
            )
            .as_deref(),
            Some(b"Test App Prefs".as_slice())
        );
        assert_eq!(
            loaded
                .memory
                .read_u16_be(alias_data_ptr + PPC_CLASSIC_ALIAS_RECORD_HEADER_SIZE as u32),
            Some(PPC_CLASSIC_ALIAS_TAIL_TAG)
        );
    }

    #[test]
    fn hle_import_runner_new_alias_minimal_from_full_path_preserves_path() {
        let pef = synthetic_pef_with_import(b"NewAliasMinimalFromFullPath");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1200;
        let path = b"Systemless:Game Folder:Data:Level 1";
        let alias_out_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        loaded.memory.write_bytes(scratch, path).unwrap();
        loaded.cpu.gpr[3] = path.len() as u32;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = alias_out_ptr;

        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let handle = loaded.memory.read_u32_be(alias_out_ptr).unwrap();
        assert_ne!(handle, 0);
        let data_ptr = loaded.memory.read_u32_be(handle).unwrap();
        let record_size = loaded.memory.read_u16_be(data_ptr + 4).unwrap() as u32;
        let bytes = ppc_memory_read_bytes(&mut loaded.memory, data_ptr, record_size).unwrap();
        assert_eq!(
            ppc_read_fixed_pstring_bytes(
                &mut loaded.memory,
                data_ptr + PPC_CLASSIC_ALIAS_FILE_NAME_OFFSET as u32,
                PPC_FSSPEC_MAX_NAME_LEN,
            ),
            Some(b"Level 1".to_vec())
        );
        let tag = PPC_CLASSIC_ALIAS_RECORD_HEADER_SIZE;
        assert_eq!(&bytes[tag + 4..tag + 4 + path.len()], path);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[7] = alias_out_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u32_be(alias_out_ptr), Some(0));
    }

    #[test]
    fn hle_import_runner_resolve_alias_returns_tracked_target_fsspec() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let target_ptr = scratch;
        let alias_out_ptr = scratch + 80;
        let resolved_ptr = scratch + 120;
        let was_changed_ptr = scratch + 200;
        loaded.memory.add_region(scratch, vec![0xaa; 256]);
        write_ppc_fsspec(
            &mut loaded.memory,
            target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = target_ptr;
        loaded.cpu.gpr[5] = alias_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let alias_handle = loaded.memory.read_u32_be(alias_out_ptr).unwrap();
        assert_ne!(alias_handle, 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ResolveAlias;
        loaded.cpu.gpr[3] = 0; // fromFile = nil
        loaded.cpu.gpr[4] = alias_handle;
        loaded.cpu.gpr[5] = resolved_ptr;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(resolved_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(resolved_ptr + 2),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, resolved_ptr + 6).as_deref(),
            Some(b"Test App Prefs".as_slice())
        );
        assert_eq!(loaded.memory.read_u8(was_changed_ptr), Some(0));
    }

    #[test]
    fn get_alias_info_reports_the_target_name_and_folders() {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetAliasInfo")).unwrap();
        let out = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(out, vec![0xAA; 64]);
        let aliases = [PpcAliasRecord {
            handle: 0x1234_0000,
            target_vref: -1,
            target_dir_id: 77,
            target_name: b"Pub".to_vec(),
        }];
        let directories = [PpcVfsDirectory {
            dir_id: 77,
            parent_dir_id: 2,
            path: "Disk/Folder".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        }];
        let mut cpu = loaded.cpu.clone();
        cpu.gpr[3] = 0x1234_0000;
        cpu.gpr[5] = out;
        cpu.gpr[4] = 0;
        assert_eq!(ppc_get_alias_info(&cpu, &mut loaded.memory, &directories, &[], &aliases), PPC_NO_ERR);
        assert_eq!(ppc_read_pascal_string(&mut loaded.memory, out).as_deref(), Some(&b"Pub"[..]));
        cpu.gpr[4] = 1;
        assert_eq!(ppc_get_alias_info(&cpu, &mut loaded.memory, &directories, &[], &aliases), PPC_NO_ERR);
        assert_eq!(ppc_read_pascal_string(&mut loaded.memory, out).as_deref(), Some(&b"Folder"[..]));
        cpu.gpr[4] = 5;
        assert_eq!(ppc_get_alias_info(&cpu, &mut loaded.memory, &directories, &[], &aliases), PPC_NO_ERR);
        assert_eq!(ppc_read_pascal_string(&mut loaded.memory, out).as_deref(), Some(&b""[..]));

        // theString is a Str63, even for a longer host folder name.
        let long_name = "F".repeat(80);
        let directories = [PpcVfsDirectory {
            path: format!("Disk/{long_name}"),
            ..directories[0].clone()
        }];
        cpu.gpr[4] = 1;
        assert_eq!(ppc_get_alias_info(&cpu, &mut loaded.memory, &directories, &[], &aliases), PPC_NO_ERR);
        assert_eq!(loaded.memory.read_u8(out), Some(63));
    }

    #[test]
    fn match_alias_returns_one_fsspec_candidate() {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewAlias")).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1200;
        loaded.memory.add_region(scratch, vec![0; 512]);
        write_ppc_fsspec(&mut loaded.memory, scratch, PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID, b"Plug-ins");
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = scratch + 80;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewAlias);
        let alias = loaded.memory.read_u32_be(scratch + 80).unwrap();
        assert_ne!(alias, 0);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0x0100; // kARMSearch
        loaded.cpu.gpr[5] = alias;
        loaded.cpu.gpr[6] = scratch + 84;
        loaded.cpu.gpr[7] = scratch + 96;
        loaded.cpu.gpr[8] = scratch + 200;
        loaded.cpu.gpr[9] = 0;
        loaded.cpu.gpr[10] = 0;
        loaded.memory.write_u16_be(scratch + 84, 1).unwrap();
        run_test_import(&mut loaded, PpcImportDispatcherTarget::MatchAlias);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(scratch + 84), Some(1));
        assert_eq!(ppc_read_pstring_bytes(&mut loaded.memory, scratch + 102).as_deref(),
            Some(b"Plug-ins".as_slice()));
        assert_eq!(loaded.memory.read_u8(scratch + 200), Some(0));
    }

    #[test]
    fn hle_import_runner_resolve_alias_decodes_classic_alias_record() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let target_ptr = scratch;
        let alias_out_ptr = scratch + 80;
        let resolved_ptr = scratch + 120;
        let was_changed_ptr = scratch + 200;
        loaded.memory.add_region(scratch, vec![0xaa; 256]);
        write_ppc_fsspec(
            &mut loaded.memory,
            target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = target_ptr;
        loaded.cpu.gpr[5] = alias_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let alias_handle = loaded.memory.read_u32_be(alias_out_ptr).unwrap();
        assert_ne!(alias_handle, 0);
        loaded.aliases.clear();

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ResolveAlias;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = alias_handle;
        loaded.cpu.gpr[5] = resolved_ptr;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(resolved_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(resolved_ptr + 2),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, resolved_ptr + 6).as_deref(),
            Some(b"Test App Prefs".as_slice())
        );
        assert_eq!(loaded.memory.read_u8(was_changed_ptr), Some(0));
    }

    #[test]
    fn hle_import_runner_resolve_alias_decodes_full_path_tag_with_vfs_directory() {
        let pef = synthetic_pef_with_import(b"ResolveAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let app_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let data_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: app_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Game Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: data_dir_id,
            parent_dir_id: app_dir_id,
            path: "Game Folder/Data".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, app_dir_id, data_dir_id + 1);
        let scratch = PPC_HEAP_BASE + 0x1000;
        let resolved_ptr = scratch;
        let was_changed_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0xaa; 128]);
        let alias_data =
            classic_alias_record_with_full_path(b"Systemless:Game Folder:Data:Level 1");
        let alias_handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &alias_data,
        );
        assert_ne!(alias_handle, 0);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = alias_handle;
        loaded.cpu.gpr[5] = resolved_ptr;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(resolved_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(resolved_ptr + 2),
            Some(data_dir_id)
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, resolved_ptr + 6).as_deref(),
            Some(b"Level 1".as_slice())
        );
        assert_eq!(loaded.memory.read_u8(was_changed_ptr), Some(0));
    }

    #[test]
    fn hle_import_runner_resolve_alias_decodes_legacy_self_describing_alias_record() {
        let pef = synthetic_pef_with_import(b"ResolveAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let resolved_ptr = scratch;
        let was_changed_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0xaa; 128]);
        let alias_data = ppc_legacy_alias_record_bytes(
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        )
        .unwrap();
        let alias_handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &alias_data,
        );
        assert_ne!(alias_handle, 0);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = alias_handle;
        loaded.cpu.gpr[5] = resolved_ptr;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(resolved_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(resolved_ptr + 2),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, resolved_ptr + 6).as_deref(),
            Some(b"Test App Prefs".as_slice())
        );
        assert_eq!(loaded.memory.read_u8(was_changed_ptr), Some(0));
    }

    #[test]
    fn hle_import_runner_resolve_alias_unknown_handle_returns_param_err() {
        let pef = synthetic_pef_with_import(b"ResolveAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let resolved_ptr = scratch;
        let was_changed_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0xaa; 128]);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0x0bad_cafe;
        loaded.cpu.gpr[5] = resolved_ptr;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u8(was_changed_ptr), Some(0xaa));
    }

    #[test]
    fn hle_import_runner_update_alias_rewrites_alias_record_and_side_metadata() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let target_ptr = scratch;
        let updated_target_ptr = scratch + 80;
        let alias_out_ptr = scratch + 160;
        let was_changed_ptr = scratch + 200;
        let resolved_ptr = scratch + 220;
        loaded.memory.add_region(scratch, vec![0xaa; 512]);
        write_ppc_fsspec(
            &mut loaded.memory,
            target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        write_ppc_fsspec(
            &mut loaded.memory,
            updated_target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App HighScores",
        );
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = target_ptr;
        loaded.cpu.gpr[5] = alias_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let alias_handle = loaded.memory.read_u32_be(alias_out_ptr).unwrap();
        assert_ne!(alias_handle, 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateAlias;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = updated_target_ptr;
        loaded.cpu.gpr[5] = alias_handle;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        assert_eq!(loaded.memory.read_u8(was_changed_ptr), Some(1));
        assert_eq!(loaded.aliases.len(), 1);
        assert_eq!(loaded.aliases[0].target_vref, PPC_BOOT_VOLUME_REF_NUM);
        assert_eq!(loaded.aliases[0].target_dir_id, PPC_PREFERENCES_DIR_ID);
        assert_eq!(
            loaded.aliases[0].target_name.as_slice(),
            b"Test App HighScores"
        );
        let decoded = ppc_alias_record_from_handle(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            alias_handle,
            None,
        )
        .expect("updated handle should contain a classic AliasRecord");
        assert_eq!(decoded.target_vref, PPC_BOOT_VOLUME_REF_NUM);
        assert_eq!(decoded.target_dir_id, PPC_PREFERENCES_DIR_ID);
        assert_eq!(decoded.target_name.as_slice(), b"Test App HighScores");

        loaded.aliases.clear();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ResolveAlias;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = alias_handle;
        loaded.cpu.gpr[5] = resolved_ptr;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, resolved_ptr + 6).as_deref(),
            Some(b"Test App HighScores".as_slice())
        );
    }

    #[test]
    fn hle_import_runner_update_alias_same_target_reports_unchanged() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let target_ptr = scratch;
        let alias_out_ptr = scratch + 80;
        let was_changed_ptr = scratch + 120;
        loaded.memory.add_region(scratch, vec![0xaa; 256]);
        write_ppc_fsspec(
            &mut loaded.memory,
            target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = target_ptr;
        loaded.cpu.gpr[5] = alias_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let alias_handle = loaded.memory.read_u32_be(alias_out_ptr).unwrap();
        let heap_cursor = loaded.heap_cursor();
        loaded.memory.write_u8(was_changed_ptr, 0xff).unwrap();

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateAlias;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = target_ptr;
        loaded.cpu.gpr[5] = alias_handle;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u8(was_changed_ptr), Some(0));
        assert_eq!(loaded.heap_cursor(), heap_cursor);
        assert_eq!(
            test_handle_records!(loaded)[0].size,
            PPC_CLASSIC_ALIAS_RECORD_SIZE as u32
        );
        assert_eq!(loaded.aliases[0].target_name.as_slice(), b"Test App Prefs");
    }

    #[test]
    fn hle_import_runner_update_alias_prevalidates_was_changed_output() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let target_ptr = scratch;
        let updated_target_ptr = scratch + 80;
        let alias_out_ptr = scratch + 160;
        loaded.memory.add_region(scratch, vec![0xaa; 256]);
        write_ppc_fsspec(
            &mut loaded.memory,
            target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        write_ppc_fsspec(
            &mut loaded.memory,
            updated_target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App HighScores",
        );
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = target_ptr;
        loaded.cpu.gpr[5] = alias_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let alias_handle = loaded.memory.read_u32_be(alias_out_ptr).unwrap();

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateAlias;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = updated_target_ptr;
        loaded.cpu.gpr[5] = alias_handle;
        loaded.cpu.gpr[6] = 0x06ff_0000;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        assert_eq!(loaded.aliases[0].target_name.as_slice(), b"Test App Prefs");
        let decoded = ppc_alias_record_from_handle(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            alias_handle,
            None,
        )
        .expect("original handle should remain decodable");
        assert_eq!(decoded.target_name.as_slice(), b"Test App Prefs");
    }

    #[test]
    fn hle_import_runner_update_alias_small_legacy_record_returns_mem_full() {
        let pef = synthetic_pef_with_import(b"UpdateAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let target_ptr = scratch;
        let was_changed_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0xaa; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            target_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App HighScores",
        );
        let alias_data = ppc_legacy_alias_record_bytes(
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        )
        .unwrap();
        let alias_handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &alias_data,
        );
        loaded.memory.write_u8(was_changed_ptr, 0xff).unwrap();
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = target_ptr;
        loaded.cpu.gpr[5] = alias_handle;
        loaded.cpu.gpr[6] = was_changed_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_MEM_FULL_ERR));
        assert_eq!(loaded.last_mem_error(), PPC_MEM_FULL_ERR);
        assert_eq!(loaded.memory.read_u8(was_changed_ptr), Some(0xff));
        assert_eq!(
            test_handle_records!(loaded)[0].size,
            PPC_ALIAS_RECORD_SIZE as u32
        );
        let decoded = ppc_alias_record_from_handle(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            alias_handle,
            None,
        )
        .expect("legacy handle should remain unchanged");
        assert_eq!(decoded.target_name.as_slice(), b"Test App Prefs");
    }

    #[test]
    fn hle_import_runner_new_alias_null_output_returns_param_err() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let heap_cursor = loaded.heap_cursor();
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        assert_eq!(loaded.heap_cursor(), heap_cursor);
        assert!(test_handle_records!(loaded).is_empty());
        assert!(loaded.aliases.is_empty());
    }

    #[test]
    fn hle_import_runner_new_alias_unmapped_output_returns_param_err() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let heap_cursor = loaded.heap_cursor();
        loaded.memory.add_region(scratch, vec![0; PPC_FSSPEC_SIZE]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = 0x06ff_0000;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        assert_eq!(loaded.heap_cursor(), heap_cursor);
        assert!(test_handle_records!(loaded).is_empty());
        assert!(loaded.aliases.is_empty());
    }

    #[test]
    fn hle_import_runner_new_alias_heap_full_returns_mem_full() {
        let pef = synthetic_pef_with_import(b"NewAlias");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE + 0x1000;
        let alias_out_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded
            .memory
            .write_u32_be(alias_out_ptr, 0xdead_beef)
            .unwrap();
        loaded.set_heap_limit(loaded.heap_cursor() + 16);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = alias_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_MEM_FULL_ERR));
        assert_eq!(loaded.last_mem_error(), PPC_MEM_FULL_ERR);
        assert_eq!(loaded.memory.read_u32_be(alias_out_ptr), Some(0xdead_beef));
        assert!(test_handle_records!(loaded).is_empty());
        assert!(loaded.aliases.is_empty());
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_non_alias_file_returns_false_flags() {
        let pef = synthetic_pef_with_import(b"ResolveAliasFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        let target_is_folder_ptr = scratch + 80;
        let was_aliased_ptr = scratch + 81;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (Vec::new()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.memory.write_u8(target_is_folder_ptr, 0xff).unwrap();
        loaded.memory.write_u8(was_aliased_ptr, 0xff).unwrap();
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1; // resolveAliasChains
        loaded.cpu.gpr[5] = target_is_folder_ptr;
        loaded.cpu.gpr[6] = was_aliased_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u8(target_is_folder_ptr), Some(0));
        assert_eq!(loaded.memory.read_u8(was_aliased_ptr), Some(0));
        assert_eq!(
            loaded.memory.read_u32_be(scratch + 2),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(loaded.memory.read_u8(scratch + 6), Some(14));
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_resolves_alis_resource_target() {
        let pef = synthetic_pef_with_import(b"ResolveAliasFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        let target_is_folder_ptr = scratch + 80;
        let was_aliased_ptr = scratch + 81;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_ROOT_DIR_ID,
            b"Prefs Alias",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Prefs Alias".to_string(),
            data: (Vec::new()).into(),
            creator: u32::from_be_bytes(*b"MACS"),
            file_type: u32::from_be_bytes(*b"alis"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Prefs Alias".to_string(),
            creator: u32::from_be_bytes(*b"MACS"),
            file_type: u32::from_be_bytes(*b"alis"),
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "Prefs Alias".to_string(),
            res_type: u32::from_be_bytes(*b"alis"),
            res_id: 0,
            name: Vec::new(),
            data: ppc_alias_record_bytes(
                PPC_BOOT_VOLUME_REF_NUM,
                PPC_PREFERENCES_DIR_ID,
                b"Test App Prefs",
            )
            .unwrap().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.memory.write_u8(target_is_folder_ptr, 0xff).unwrap();
        loaded.memory.write_u8(was_aliased_ptr, 0xff).unwrap();
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = target_is_folder_ptr;
        loaded.cpu.gpr[6] = was_aliased_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u8(target_is_folder_ptr), Some(0));
        assert_eq!(loaded.memory.read_u8(was_aliased_ptr), Some(1));
        assert_eq!(
            loaded.memory.read_u16_be(scratch),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(scratch + 2),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, scratch + 6).as_deref(),
            Some(b"Test App Prefs".as_slice())
        );
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_with_mount_flags_follows_chains() {
        assert_eq!(
            dispatcher_target_for_import("CarbonLib", "ResolveAliasFileWithMountFlags"),
            PpcImportDispatcherTarget::ResolveAliasFileWithMountFlags
        );
        let mut loaded = load_pef_application(&synthetic_pef_with_import(
            b"ResolveAliasFileWithMountFlags",
        ))
        .unwrap();
        let spec = PPC_HEAP_BASE;
        let target_is_folder = spec + 80;
        let was_aliased = spec + 81;
        loaded.memory.add_region(spec, vec![0; 128]);
        for (name, target_dir, target_name) in [
            ("First Alias", PPC_ROOT_DIR_ID, b"Second Alias".as_slice()),
            (
                "Second Alias",
                PPC_PREFERENCES_DIR_ID,
                b"Test App Prefs".as_slice(),
            ),
        ] {
            loaded.push_test_vfs_file(PpcVfsFileRecord {
                path: name.to_string(),
                data: Vec::new().into(),
                creator: u32::from_be_bytes(*b"MACS"),
                file_type: PPC_ALIAS_RECORD_MAGIC,
                finder_flags: 0,
                dirty: false,
            });
            loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
                path: name.to_string(),
                creator: u32::from_be_bytes(*b"MACS"),
                file_type: PPC_ALIAS_RECORD_MAGIC,
                finder_flags: 0,
                resource_len: 0,
                raw_data: None,
                map_attrs: 0,
                dirty: false,
            });
            loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
                ref_num: 0,
                path: name.to_string(),
                res_type: PPC_ALIAS_RECORD_MAGIC,
                res_id: 0,
                name: Vec::new(),
                data: ppc_alias_record_bytes(PPC_BOOT_VOLUME_REF_NUM, target_dir, target_name)
                    .unwrap().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
        }
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: b"prefs".to_vec().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });

        for (resolve_chains, mount_flags, expected_dir, expected_name) in [
            (0, 0, PPC_ROOT_DIR_ID, b"Second Alias".as_slice()),
            (1, 1, PPC_PREFERENCES_DIR_ID, b"Test App Prefs".as_slice()),
            (1, 2, PPC_PREFERENCES_DIR_ID, b"Test App Prefs".as_slice()),
        ] {
            write_ppc_fsspec(
                &mut loaded.memory,
                spec,
                PPC_BOOT_VOLUME_REF_NUM,
                PPC_ROOT_DIR_ID,
                b"First Alias",
            );
            loaded.memory.write_u8(target_is_folder, 0xff).unwrap();
            loaded.memory.write_u8(was_aliased, 0xff).unwrap();
            loaded.cpu.gpr[3] = spec;
            loaded.cpu.gpr[4] = resolve_chains;
            loaded.cpu.gpr[5] = target_is_folder;
            loaded.cpu.gpr[6] = was_aliased;
            loaded.cpu.gpr[7] = mount_flags;
            run_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::ResolveAliasFileWithMountFlags,
            );
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
            assert_eq!(loaded.memory.read_u32_be(spec + 2), Some(expected_dir));
            assert_eq!(
                ppc_read_pstring_bytes(&mut loaded.memory, spec + 6).as_deref(),
                Some(expected_name)
            );
            assert_eq!(loaded.memory.read_u8(target_is_folder), Some(0));
            assert_eq!(loaded.memory.read_u8(was_aliased), Some(1));
        }
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_with_mount_flags_preserves_missing_outputs() {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(
            b"ResolveAliasFileWithMountFlags",
        ))
        .unwrap();
        let spec = PPC_HEAP_BASE;
        let target_is_folder = spec + 80;
        let was_aliased = spec + 81;
        loaded.memory.add_region(spec, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Missing Prefs",
        );
        loaded.memory.write_u8(target_is_folder, 0xff).unwrap();
        loaded.memory.write_u8(was_aliased, 0xff).unwrap();
        loaded.cpu.gpr[3] = spec;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = target_is_folder;
        loaded.cpu.gpr[6] = was_aliased;
        loaded.cpu.gpr[7] = 1;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::ResolveAliasFileWithMountFlags,
        );
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u8(target_is_folder), Some(0xff));
        assert_eq!(loaded.memory.read_u8(was_aliased), Some(0xff));
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_decodes_full_path_tag_with_vfs_directory() {
        let pef = synthetic_pef_with_import(b"ResolveAliasFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let app_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let data_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: app_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Game Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: data_dir_id,
            parent_dir_id: app_dir_id,
            path: "Game Folder/Data".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, app_dir_id, data_dir_id + 1);
        let scratch = PPC_HEAP_BASE;
        let target_is_folder_ptr = scratch + 80;
        let was_aliased_ptr = scratch + 81;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_ROOT_DIR_ID,
            b"Level Alias",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Level Alias".to_string(),
            data: (Vec::new()).into(),
            creator: u32::from_be_bytes(*b"MACS"),
            file_type: u32::from_be_bytes(*b"alis"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Level Alias".to_string(),
            creator: u32::from_be_bytes(*b"MACS"),
            file_type: u32::from_be_bytes(*b"alis"),
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "Level Alias".to_string(),
            res_type: u32::from_be_bytes(*b"alis"),
            res_id: 0,
            name: Vec::new(),
            data: classic_alias_record_with_full_path(b"Systemless:Game Folder:Data:Level 1").into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Folder/Data/Level 1".to_string(),
            data: (b"level".to_vec()).into(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"DATA"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.memory.write_u8(target_is_folder_ptr, 0xff).unwrap();
        loaded.memory.write_u8(was_aliased_ptr, 0xff).unwrap();
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = target_is_folder_ptr;
        loaded.cpu.gpr[6] = was_aliased_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u8(target_is_folder_ptr), Some(0));
        assert_eq!(loaded.memory.read_u8(was_aliased_ptr), Some(1));
        assert_eq!(
            loaded.memory.read_u16_be(scratch),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(loaded.memory.read_u32_be(scratch + 2), Some(data_dir_id));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, scratch + 6).as_deref(),
            Some(b"Level 1".as_slice())
        );
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_prevalidates_outputs_before_rewriting_spec() {
        let pef = synthetic_pef_with_import(b"ResolveAliasFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        let target_is_folder_ptr = scratch + 80;
        let was_aliased_ptr = 0x06ff_0000;
        loaded.memory.add_region(scratch, vec![0xaa; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_ROOT_DIR_ID,
            b"Prefs Alias",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Prefs Alias".to_string(),
            data: (Vec::new()).into(),
            creator: u32::from_be_bytes(*b"MACS"),
            file_type: u32::from_be_bytes(*b"alis"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Prefs Alias".to_string(),
            creator: u32::from_be_bytes(*b"MACS"),
            file_type: u32::from_be_bytes(*b"alis"),
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "Prefs Alias".to_string(),
            res_type: u32::from_be_bytes(*b"alis"),
            res_id: 0,
            name: Vec::new(),
            data: ppc_alias_record_bytes(
                PPC_BOOT_VOLUME_REF_NUM,
                PPC_PREFERENCES_DIR_ID,
                b"Test App Prefs",
            )
            .unwrap().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.memory.write_u8(target_is_folder_ptr, 0xff).unwrap();
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = target_is_folder_ptr;
        loaded.cpu.gpr[6] = was_aliased_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u8(target_is_folder_ptr), Some(0xff));
        assert_eq!(
            loaded.memory.read_u16_be(scratch),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(scratch + 2),
            Some(PPC_ROOT_DIR_ID)
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, scratch + 6).as_deref(),
            Some(b"Prefs Alias".as_slice())
        );
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_reports_directory_targets() {
        let pef = synthetic_pef_with_import(b"ResolveAliasFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        let target_is_folder_ptr = scratch + 80;
        let was_aliased_ptr = scratch + 81;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_SYSTEM_FOLDER_DIR_ID,
            b"Preferences",
        );
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = target_is_folder_ptr;
        loaded.cpu.gpr[6] = was_aliased_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u8(target_is_folder_ptr), Some(1));
        assert_eq!(loaded.memory.read_u8(was_aliased_ptr), Some(0));
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_accepts_working_directory_vref() {
        // Powerball: HGetVol's working-directory refnum plus a catalog dirID
        // in the FSSpec; the folder must still report targetIsFolder.
        let pef = synthetic_pef_with_import(b"ResolveAliasFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        let target_is_folder_ptr = scratch + 80;
        let was_aliased_ptr = scratch + 81;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            32,
            PPC_SYSTEM_FOLDER_DIR_ID,
            b"Preferences",
        );
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = target_is_folder_ptr;
        loaded.cpu.gpr[6] = was_aliased_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u8(target_is_folder_ptr), Some(1));
        assert_eq!(loaded.memory.read_u8(was_aliased_ptr), Some(0));
    }

    #[test]
    fn hle_import_runner_resolve_alias_file_missing_target_returns_fnf() {
        let pef = synthetic_pef_with_import(b"ResolveAliasFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        let target_is_folder_ptr = scratch + 80;
        let was_aliased_ptr = scratch + 81;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Missing Prefs",
        );
        loaded.memory.write_u8(target_is_folder_ptr, 0xff).unwrap();
        loaded.memory.write_u8(was_aliased_ptr, 0xff).unwrap();
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = target_is_folder_ptr;
        loaded.cpu.gpr[6] = was_aliased_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u8(target_is_folder_ptr), Some(0xff));
        assert_eq!(loaded.memory.read_u8(was_aliased_ptr), Some(0xff));
    }

    #[test]
    fn hle_import_runner_handles_dir_create_under_preferences() {
        let pef = synthetic_pef_with_import(b"DirCreate");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"Test App");
        let created_dir_id_ptr = scratch + 32;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = created_dir_id_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(created_dir_id_ptr),
            Some(PPC_FIRST_DYNAMIC_DIR_ID)
        );
        assert_eq!(loaded.next_vfs_dir_id, PPC_FIRST_DYNAMIC_DIR_ID + 1);
        assert_eq!(
            ppc_directory_path_for_id(&loaded.vfs_directories, PPC_FIRST_DYNAMIC_DIR_ID),
            Some("System Folder/Preferences/Test App")
        );
    }

    #[test]
    fn hle_import_runner_handles_fsp_dir_create() {
        let pef = synthetic_pef_with_import(b"FSpDirCreate");
        let mut loaded = load_pef_application(&pef).unwrap();
        let spec_ptr = PPC_HEAP_BASE;
        let created_dir_id_ptr = spec_ptr + 80;
        loaded.memory.add_region(spec_ptr, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Gridz",
        );
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = created_dir_id_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(created_dir_id_ptr),
            Some(PPC_FIRST_DYNAMIC_DIR_ID)
        );
        assert_eq!(
            ppc_directory_path_for_id(&loaded.vfs_directories, PPC_FIRST_DYNAMIC_DIR_ID),
            Some("System Folder/Preferences/Gridz")
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = created_dir_id_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DUP_FN_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(created_dir_id_ptr),
            Some(PPC_FIRST_DYNAMIC_DIR_ID)
        );
    }

    #[test]
    fn hle_import_runner_reports_duplicate_dir_create() {
        let pef = synthetic_pef_with_import(b"DirCreate");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"Test App");
        let created_dir_id_ptr = scratch + 32;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = created_dir_id_ptr;
        let first = loaded.run_with_hle_imports(64);
        assert_eq!(first.unsupported_import_index, None);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = created_dir_id_ptr;
        let second = loaded.run_with_hle_imports(64);

        assert_eq!(second.handled_import_count, 1);
        assert_eq!(second.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DUP_FN_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(created_dir_id_ptr),
            Some(PPC_FIRST_DYNAMIC_DIR_ID)
        );
    }

    #[test]
    fn hle_import_runner_reports_missing_parent_for_dir_create() {
        let pef = synthetic_pef_with_import(b"DirCreate");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"Test App");
        loaded.cpu.gpr[4] = 999_999;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = scratch + 32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.next_vfs_dir_id, PPC_FIRST_DYNAMIC_DIR_ID);
    }

    #[test]
    fn hle_import_runner_makes_boot_volume_root_fsspec() {
        // Inside Macintosh: Files, table 2-10: a full pathname overrides
        // vRefNum/dirID. The root directory's parent is fsRtParID (1).
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 256]);
        let volume_name = crate::trap::TrapDispatcher::boot_volume_name();
        write_ppc_pstring(
            &mut loaded.memory,
            scratch,
            format!("{volume_name}:").as_bytes(),
        );
        let spec = scratch + 128;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(spec), Some(PPC_BOOT_VOLUME_REF_NUM as u16));
        assert_eq!(loaded.memory.read_u32_be(spec + 2), Some(1));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, spec + 6),
            Some(encode_mac_roman_lossy(volume_name))
        );
    }

    #[test]
    fn hle_import_runner_resolves_absolute_boot_volume_fsspec() {
        let volume_name = crate::trap::TrapDispatcher::boot_volume_name();
        for (suffix, expected_error, parent, leaf) in [
            ("System Folder:Preferences:", PPC_NO_ERR, PPC_SYSTEM_FOLDER_DIR_ID, "Preferences"),
            ("System Folder:Missing", PPC_FNF_ERR, PPC_SYSTEM_FOLDER_DIR_ID, "Missing"),
            ("Missing:Child", PPC_DIR_NF_ERR, 0, ""),
        ] {
            let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
            let mut loaded = load_pef_application(&pef).unwrap();
            let scratch = PPC_HEAP_BASE;
            loaded.memory.add_region(scratch, vec![0; 256]);
            write_ppc_pstring(
                &mut loaded.memory,
                scratch,
                format!("{volume_name}:{suffix}").as_bytes(),
            );
            let spec = scratch + 128;
            loaded.cpu.gpr[3] = 1234; // Ignored for the full pathname.
            loaded.cpu.gpr[4] = 0xFFFF_FFFF; // Likewise not a starting directory.
            loaded.cpu.gpr[5] = scratch;
            loaded.cpu.gpr[6] = spec;

            loaded.run_with_hle_imports(64);

            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(expected_error), "{suffix}");
            assert_eq!(loaded.memory.read_u32_be(spec + 2), Some(parent), "{suffix}");
            assert_eq!(
                ppc_read_pstring_bytes(&mut loaded.memory, spec + 6),
                Some(leaf.as_bytes().to_vec()),
                "{suffix}"
            );
            if expected_error == PPC_DIR_NF_ERR {
                assert_eq!(loaded.memory.read_u16_be(spec), Some(0));
            } else {
                assert_eq!(loaded.memory.read_u16_be(spec), Some(PPC_BOOT_VOLUME_REF_NUM as u16));
            }
        }
    }

    #[test]
    fn hle_import_runner_canonicalizes_empty_name_directory_fsspecs() {
        // Inside Macintosh: Files, table 2-10: empty/NIL names identify
        // the directory itself. FSSpec still stores its parent and leaf.
        let volume = crate::trap::TrapDispatcher::boot_volume_name();
        for null_name in [false, true] {
            for (vref, dir_id, parent, leaf) in [
                (PPC_BOOT_VOLUME_REF_NUM, PPC_PREFERENCES_DIR_ID,
                    PPC_SYSTEM_FOLDER_DIR_ID, "Preferences"),
                (0, PPC_PREFERENCES_DIR_ID, PPC_SYSTEM_FOLDER_DIR_ID, "Preferences"),
                (0, 0, PPC_SYSTEM_FOLDER_DIR_ID, "Preferences"),
                (PPC_BOOT_VOLUME_REF_NUM, 0, 1, volume),
                (PPC_BOOT_VOLUME_REF_NUM, PPC_ROOT_DIR_ID, 1, volume),
                (77, 0, PPC_SYSTEM_FOLDER_DIR_ID, "Preferences"),
                (77, PPC_SYSTEM_FOLDER_DIR_ID, PPC_ROOT_DIR_ID, "System Folder"),
            ] {
                let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
                let mut loaded = load_pef_application(&pef).unwrap();
                loaded.seed_vfs_directories(
                    initial_ppc_vfs_directories(),
                    PPC_PREFERENCES_DIR_ID,
                    PPC_FIRST_DYNAMIC_DIR_ID,
                );
                loaded.working_directories.with_mut(|directories| {
                    directories.insert(77, ProcessWorkingDirectory {
                        ref_num: 77,
                        volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                        dir_id: PPC_PREFERENCES_DIR_ID,
                        proc_id: 0,
                    });
                });
                let scratch = PPC_HEAP_BASE;
                loaded.memory.add_region(scratch, vec![0; 256]);
                let spec = scratch + 128;
                loaded.cpu.gpr[3] = vref as u16 as u32;
                loaded.cpu.gpr[4] = dir_id;
                loaded.cpu.gpr[5] = if null_name { 0 } else { scratch };
                loaded.cpu.gpr[6] = spec;

                let probe = loaded.run_with_hle_imports(64);

                assert_eq!(probe.unsupported_import_index, None);
                assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
                assert_eq!(loaded.memory.read_u16_be(spec),
                    Some(PPC_BOOT_VOLUME_REF_NUM as u16));
                assert_eq!(loaded.memory.read_u32_be(spec + 2), Some(parent),
                    "vref={vref} dir={dir_id} null={null_name}");
                assert_eq!(ppc_read_pstring_bytes(&mut loaded.memory, spec + 6),
                    Some(encode_mac_roman_lossy(leaf)));
            }
        }
    }

    #[test]
    fn hle_import_runner_makes_existing_directory_fsspec() {
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"Preferences");
        let spec_ptr = scratch + 32;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = PPC_SYSTEM_FOLDER_DIR_ID;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(spec_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(spec_ptr + 2),
            Some(PPC_SYSTEM_FOLDER_DIR_ID)
        );
        assert_eq!(loaded.memory.read_u8(spec_ptr + 6), Some(11));
        for (offset, byte) in b"Preferences".iter().enumerate() {
            assert_eq!(
                loaded.memory.read_u8(spec_ptr + 7 + offset as u32),
                Some(*byte)
            );
        }
    }

    #[test]
    fn ppc_vfs_basename_bytes_returns_mac_roman_bytes() {
        let name_bytes = ppc_vfs_basename_bytes("Gridz Demo ƒ/Gridz™ Data");

        assert_eq!(
            name_bytes,
            [b'G', b'r', b'i', b'd', b'z', 0xAA, b' ', b'D', b'a', b't', b'a']
        );
        assert_eq!(decode_mac_roman(&name_bytes), "Gridz™ Data");
    }

    #[test]
    fn hle_import_runner_resolves_fsspec_relative_to_default_directory() {
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let app_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let data_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: app_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Game Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: data_dir_id,
            parent_dir_id: app_dir_id,
            path: "Game Folder/Data".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, app_dir_id, data_dir_id + 1);
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"Data");
        let spec_ptr = scratch + 32;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u32_be(spec_ptr + 2), Some(app_dir_id));
        assert_eq!(loaded.next_vfs_dir_id, data_dir_id + 1);
    }

    #[test]
    fn hle_import_runner_does_not_fallback_relative_fsspec_to_source_tree() {
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let app_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let source_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1;
        let source_data_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 2;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: app_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Gridz Demo".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: source_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Gridz_ CD".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: source_data_dir_id,
            parent_dir_id: source_dir_id,
            path: "Gridz_ CD/Gridz_ Data".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, app_dir_id, source_data_dir_id + 1);
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b":Gridz_ Data:");
        let spec_ptr = scratch + 32;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u32_be(spec_ptr + 2), Some(app_dir_id));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, spec_ptr + 6).as_deref(),
            Some(b"Gridz_ Data".as_slice())
        );
    }

    #[test]
    fn hle_import_runner_make_fsspec_does_not_search_the_volume_for_a_partial_path() {
        // :audio:song_pangea names a folder under the root that doesn't exist,
        // so FSMakeFSSpec reports it rather than finding Data:Audio:Song_Pangea.
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let data_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let audio_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: data_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Data".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: audio_dir_id,
            parent_dir_id: data_dir_id,
            path: "Data/Audio".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, PPC_ROOT_DIR_ID, audio_dir_id + 1);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Data/Audio/Song_Pangea".to_string(),
            data: (b"aiff".to_vec()).into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"AIFF"),
            finder_flags: 0,
            dirty: false,
        });
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b":audio:song_pangea");
        let spec_ptr = scratch + 32;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_ROOT_DIR_ID;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        // dirNFErr: "directory not found or incomplete pathname".
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DIR_NF_ERR));
        assert_ne!(loaded.memory.read_u32_be(spec_ptr + 2), Some(audio_dir_id));
    }

    #[test]
    fn hle_import_runner_makes_missing_file_fsspec_and_returns_fnf() {
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"Test App Prefs");
        let spec_ptr = scratch + 32;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(spec_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(spec_ptr + 2),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(loaded.memory.read_u8(spec_ptr + 6), Some(14));
        for (offset, byte) in b"Test App Prefs".iter().enumerate() {
            assert_eq!(
                loaded.memory.read_u8(spec_ptr + 7 + offset as u32),
                Some(*byte)
            );
        }
    }

    #[test]
    fn hle_import_runner_resolves_missing_partial_leaf_to_its_existing_parent() {
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let app_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let player_dir_id = app_dir_id + 1;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: app_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Game Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: player_dir_id,
            parent_dir_id: app_dir_id,
            path: "Game Folder/Player".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, app_dir_id, player_dir_id + 1);
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b":Player:New Save");
        let spec_ptr = scratch + 32;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = app_dir_id;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u32_be(spec_ptr + 2), Some(player_dir_id));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, spec_ptr + 6).as_deref(),
            Some(b"New Save".as_slice())
        );
    }

    #[test]
    fn hle_import_runner_zeroes_fsspec_when_partial_parent_is_missing() {
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0xff; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b":Missing:New Save");
        let spec_ptr = scratch + 32;
        loaded.cpu.gpr[4] = PPC_ROOT_DIR_ID;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DIR_NF_ERR));
        for offset in 0..PPC_FSSPEC_SIZE as u32 {
            assert_eq!(loaded.memory.read_u8(spec_ptr + offset), Some(0));
        }
    }

    #[test]
    fn hle_import_runner_makes_fsspec_and_reports_missing_parent() {
        let pef = synthetic_pef_with_import(b"FSMakeFSSpec");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_HEAP_BASE;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"Test App Prefs");
        let spec_ptr = scratch + 32;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = 999_999;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DIR_NF_ERR));
        assert_eq!(loaded.memory.read_u32_be(spec_ptr + 2), Some(0));
        assert_eq!(loaded.memory.read_u8(spec_ptr + 6), Some(0));
    }

    #[test]
    fn hle_import_runner_catalog_info_resolves_working_directory_reference() {
        // A working-directory reference plus dirID zero selects that folder,
        // whereas a volume reference plus zero selects the volume root.
        for (vref, dir_id, expected_dir, expected_name) in [
            (77, 0, PPC_PREFERENCES_DIR_ID, "Preferences"),
            (PPC_BOOT_VOLUME_REF_NUM, 0, PPC_ROOT_DIR_ID,
                crate::trap::TrapDispatcher::boot_volume_name()),
            (77, PPC_SYSTEM_FOLDER_DIR_ID, PPC_SYSTEM_FOLDER_DIR_ID, "System Folder"),
        ] {
            let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
            let mut loaded = load_pef_application(&pef).unwrap();
            loaded.working_directories.with_mut(|directories| {
                directories.insert(77, ProcessWorkingDirectory {
                    ref_num: 77,
                    volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                    dir_id: PPC_PREFERENCES_DIR_ID,
                    proc_id: 0,
                });
            });
            let pb = PPC_DATA_BASE + 0x1000;
            let name = pb + 128;
            loaded.memory.add_region(pb, vec![0; 384]);
            loaded.memory.write_u32_be(pb + 18, name).unwrap();
            loaded.memory.write_u16_be(pb + 22, vref as u16).unwrap();
            loaded.memory.write_u16_be(pb + 28, (-1i16) as u16).unwrap();
            loaded.memory.write_u32_be(pb + 48, dir_id).unwrap();
            loaded.cpu.gpr[3] = pb;

            let probe = loaded.run_with_hle_imports(64);

            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
            assert_eq!(loaded.memory.read_u32_be(pb + 48), Some(expected_dir));
            assert_eq!(
                ppc_read_pstring_bytes(&mut loaded.memory, name),
                Some(encode_mac_roman_lossy(expected_name))
            );
        }
    }

    #[test]
    fn hle_import_runner_pb_get_finfo_uses_default_directory() {
        let pef = synthetic_pef_with_import(b"PBGetFInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded
            .default_dir_id
            .with_mut(|default_dir_id| *default_dir_id = PPC_PREFERENCES_DIR_ID);
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Test App Prefs");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded.memory.write_u16_be(pb + 22, 0).unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded.memory.write_u32_be(pb + 100, 0xdead_beef).unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            dirty: false,
        });
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(
            loaded.memory.read_u16_be(pb + 22),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(loaded.memory.read_u8(pb + 30), Some(0));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 32),
            Some(u32::from_be_bytes(*b"pref"))
        );
        assert_eq!(
            loaded.memory.read_u32_be(pb + 36),
            Some(u32::from_be_bytes(*b"NanO"))
        );
        assert_eq!(loaded.memory.read_u16_be(pb + 40), Some(0x0200));
        assert_eq!(loaded.memory.read_u32_be(pb + 54), Some(5));
        assert_eq!(loaded.memory.read_u32_be(pb + 58), Some(5));
        assert_eq!(loaded.memory.read_u32_be(pb + 100), Some(0xdead_beef));
    }

    #[test]
    fn hle_import_runner_get_finfo_full_pathname_names_its_volume() {
        // Skull Cracker probes "SkullCracker:Data:imain.Mov" for its CD and
        // must not receive the hard-disk copy through a leaf-name match.
        let pef = synthetic_pef_with_import(b"GetFInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let name_ptr = scratch;
        let finfo_ptr = scratch + 0x100;
        loaded.memory.add_region(scratch, vec![0; 0x200]);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Skullcracker Demo/Movies/imain.mov".to_string(),
            data: (b"moov".to_vec()).into(),
            creator: u32::from_be_bytes(*b"TVOD"),
            file_type: u32::from_be_bytes(*b"MooV"),
            finder_flags: 0,
            dirty: false,
        });
        for (name, expected) in [
            (&b"SkullCracker:Data:imain.Mov"[..], PPC_NSV_ERR),
            (&b"MacintoshHD:Skullcracker Demo:Local:imain.Mov"[..], PPC_FNF_ERR),
            (&b"MacintoshHD:Skullcracker Demo:Movies:imain.Mov"[..], PPC_NO_ERR),
            // A bare name is looked up in the default directory only.
            (&b"imain.Mov"[..], PPC_FNF_ERR),
        ] {
            write_ppc_pstring(&mut loaded.memory, name_ptr, name);
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = name_ptr;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = finfo_ptr;

            let probe = loaded.run_with_hle_imports(64);

            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(
                loaded.cpu.gpr[3],
                ppc_i16_result(expected),
                "{}",
                String::from_utf8_lossy(name)
            );
            let expected_type = if expected == PPC_NO_ERR {
                u32::from_be_bytes(*b"MooV")
            } else {
                0
            };
            assert_eq!(
                ppc_read_finfo(&mut loaded.memory, finfo_ptr).map(|info| info.0),
                Some(expected_type)
            );
        }
    }

    #[test]
    fn hle_import_runner_h_get_and_set_finfo_use_explicit_directory() {
        let pef = synthetic_pef_with_import(b"HGetFInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let name_ptr = scratch;
        let finfo_ptr = scratch + 0x100;
        loaded.memory.add_region(scratch, vec![0; 0x200]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Escape Velocity Prefs");
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Escape Velocity Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"EvlT"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0100,
            dirty: false,
        });
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = name_ptr;
        loaded.cpu.gpr[6] = finfo_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            ppc_read_finfo(&mut loaded.memory, finfo_ptr),
            Some((
                u32::from_be_bytes(*b"pref"),
                u32::from_be_bytes(*b"EvlT"),
                0x0100,
            ))
        );

        ppc_write_finfo(
            &mut loaded.memory,
            finfo_ptr,
            u32::from_be_bytes(*b"SAVE"),
            u32::from_be_bytes(*b"EVLT"),
            0x4000,
        )
        .unwrap();
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HSetFInfo;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = name_ptr;
        loaded.cpu.gpr[6] = finfo_ptr;
        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.vfs_files[0].file_type, u32::from_be_bytes(*b"SAVE"));
        assert_eq!(loaded.vfs_files[0].creator, u32::from_be_bytes(*b"EVLT"));
        assert_eq!(loaded.vfs_files[0].finder_flags, 0x4000);
        assert!(loaded.vfs_files[0].dirty);
    }

    #[test]
    fn hle_import_runner_standard_get_file_returns_cancelled_reply() {
        let pef = synthetic_pef_with_import(b"StandardGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(reply, vec![0xff; 88]);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = PPC_DATA_BASE;
        loaded.cpu.gpr[6] = reply;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded.toolbox_startup.standard_file_get_tracking.is_some());
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: u32::from(PPC_KEY_ESCAPE) << 8,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.memory.read_u8(reply), Some(0));
        assert_eq!(
            loaded.memory.read_u8(reply + 1),
            Some(0xff),
            "cancellation must preserve caller-owned reply tail"
        );
    }

    #[test]
    fn hle_import_runner_standard_get_file_keeps_empty_filtered_dialog_open() {
        let pef = synthetic_pef_with_import(b"StandardGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1a00;
        let type_list = PPC_DATA_BASE + 0x1b00;
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.memory.add_region(type_list, vec![0; 4]);
        loaded
            .memory
            .write_u32_be(type_list, u32::from_be_bytes(*b"NONE"))
            .unwrap();
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = type_list;
        loaded.cpu.gpr[6] = reply;

        let probe = loaded.run_with_hle_imports(64);

        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded.toolbox_startup.standard_file_get_tracking.is_some());
        assert_eq!(loaded.memory.read_u8(reply), Some(0xaa));
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: u32::from(PPC_KEY_ESCAPE) << 8,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.memory.read_u8(reply), Some(0));
    }

    #[test]
    fn hle_import_runner_custom_get_file_excludes_true_filter_results_and_resumes_caller() {
        let pef = synthetic_pef_with_import(b"CustomGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let callback = PPC_DATA_BASE + 0x2000;
        let reply = PPC_DATA_BASE + 0x2100;
        loaded.memory.add_region(callback, vec![0; 12]);
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.memory.write_u32_be(callback, 0x8863_001e).unwrap(); // lbz r3, ioFlAttrib(r3)
        loaded.memory.write_u32_be(callback + 4, 0x6863_0010).unwrap(); // xori r3, r3, folder bit
        loaded.memory.write_u32_be(callback + 8, 0x4e80_0020).unwrap(); // blr
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: 42,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Visible Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: 43,
            parent_dir_id: 42,
            path: "Visible Folder/Nested Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Hidden File".to_string(),
            data: b"hidden".to_vec().into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Visible Folder/Hidden Nested File".to_string(),
            data: b"hidden in folder".to_vec().into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = callback;
        loaded.cpu.gpr[4] = u32::MAX; // all types before the callback filters them
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = reply;

        let probe = loaded.run_with_hle_imports(1024);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let tracking = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .expect("CustomGetFile must remain open after the filter callback");
        assert!(tracking.entries.iter().any(|entry| entry.is_directory));
        assert!(tracking.entries.iter().all(|entry| entry.is_directory));
        assert_eq!(loaded.cpu.lr, tracking.call.return_address);
        assert_eq!(loaded.memory.read_u8(reply), Some(0xaa));

        let bounds = tracking.bounds;
        let folder_index = tracking
            .entries
            .iter()
            .position(|entry| entry.dir_id == 42)
            .expect("fixture folder is visible after filtering");
        loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_mut()
            .unwrap()
            .selected = folder_index;
        loaded.set_event_queue([PpcQueuedEvent {
            what: 1,
            message: 0,
            when: 0,
            where_v: bounds.0
                + (PPC_STANDARD_FILE_GET_OPEN_RECT.0 + PPC_STANDARD_FILE_GET_OPEN_RECT.2) / 2,
            where_h: bounds.1
                + (PPC_STANDARD_FILE_GET_OPEN_RECT.1 + PPC_STANDARD_FILE_GET_OPEN_RECT.3) / 2,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(1024);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let tracking = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .expect("CustomGetFile must remain open after filtering the next folder");
        assert_eq!(tracking.current_dir_id, 42);
        assert_eq!(tracking.entries.len(), 1);
        assert!(tracking.entries[0].is_directory);
        assert_eq!(tracking.entries[0].name, b"Nested Folder");
        assert_eq!(loaded.cpu.lr, tracking.call.return_address);

        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: u32::from(PPC_KEY_ESCAPE) << 8,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(1024);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert!(loaded.toolbox_startup.standard_file_get_tracking.is_none());
        assert_eq!(loaded.memory.read_u8(reply), Some(0));
    }

    #[test]
    fn hle_import_runner_custom_get_file_passes_your_data_ptr_to_filter() {
        let pef = synthetic_pef_with_import(b"CustomGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let callback = PPC_DATA_BASE + 0x2200;
        let reply = PPC_DATA_BASE + 0x2300;
        loaded.memory.add_region(callback, vec![0; 8]);
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.memory.write_u32_be(callback, 0x7c83_2378).unwrap(); // mr r3, r4
        loaded.memory.write_u32_be(callback + 4, 0x4e80_0020).unwrap(); // blr
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: 42,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Filtered Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = callback;
        loaded.cpu.gpr[4] = u32::MAX;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = reply;
        loaded.cpu.gpr[1] -= PPC_INITIAL_STACK_FRAME_SIZE;
        let data_slot = ppc_parameter_area_slot_addr(
            loaded.cpu.gpr[1],
            PPC_NATIVE_PARAMETER_GPR_COUNT + 2,
        )
        .unwrap();
        loaded.memory.write_u32_be(data_slot, 0x0000_0001).unwrap();

        let probe = loaded.run_with_hle_imports(1024);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let tracking = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .expect("CustomGetFile remains modal after the filter callback");
        assert!(tracking.entries.is_empty(), "callback receives yourDataPtr");
        assert_eq!(loaded.cpu.lr, tracking.call.return_address);
    }

    #[test]
    fn hle_import_runner_custom_get_file_filters_by_catalog_creator() {
        let pef = synthetic_pef_with_import(b"CustomGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let callback = PPC_DATA_BASE + 0x2400;
        let reply = PPC_DATA_BASE + 0x2500;
        loaded.memory.add_region(callback, vec![0; 8]);
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.memory.write_u32_be(callback, 0x8063_0024).unwrap(); // lwz r3, fdCreator(r3)
        loaded.memory.write_u32_be(callback + 4, 0x4e80_0020).unwrap(); // blr
        for (name, creator) in [("Allowed", 0x4142_4300), ("Rejected", 0x4142_4301)] {
            loaded.push_test_vfs_file(PpcVfsFileRecord {
                path: name.to_string(),
                data: b"data".to_vec().into(),
                creator,
                file_type: u32::from_be_bytes(*b"TEXT"),
                finder_flags: 0,
                dirty: false,
            });
        }
        loaded.cpu.gpr[3] = callback;
        loaded.cpu.gpr[4] = u32::MAX;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = reply;

        let probe = loaded.run_with_hle_imports(1024);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let tracking = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .expect("CustomGetFile remains modal after creator filtering");
        assert!(tracking.entries.iter().any(|entry| entry.name == b"Allowed"));
        assert!(tracking.entries.iter().all(|entry| entry.name != b"Rejected"));
    }

    #[test]
    fn hle_import_runner_standard_get_file_list_draws_folder_and_document_glyphs() {
        // Odyssey's PowerPC Open dialog listed its "Web Links" folder as
        // "Web Links >" with no icon. Standard File rows start with a small
        // folder or document glyph (Mac OS 8.1 shows one per row), as the
        // 68k list already draws; the name follows the glyph.
        let pef = synthetic_pef_with_import(b"StandardGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: 42,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Alpha Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Beta Document".to_string(),
            data: (b"text".to_vec()).into(),
            creator: u32::from_be_bytes(*b"SHWC"),
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = u32::MAX; // numTypes -1: all file types
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = reply;

        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let tracking = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .clone()
            .expect("StandardGetFile must retain its dialog across the import yield");
        let names: Vec<_> = tracking.entries.iter().map(|entry| entry.name.clone()).collect();
        assert_eq!(names[..2], [b"Alpha Folder".to_vec(), b"Beta Document".to_vec()]);
        assert_eq!(tracking.selected, 0);
        let front = tracking.front_buffer;
        let white = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_WHITE).unwrap();
        let black = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_BLACK).unwrap();
        let glyph_left =
            i32::from(tracking.bounds.1 + PPC_STANDARD_FILE_GET_LIST_RECT.1) + 4;
        let row_top = |row: i16| {
            i32::from(
                tracking.bounds.0
                    + PPC_STANDARD_FILE_GET_LIST_RECT.0
                    + 2
                    + row * PPC_STANDARD_FILE_GET_ROW_HEIGHT,
            ) + 1
        };
        let mut pixel = |x: i32, y: i32| {
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (glyph_left + x, y)).unwrap()
        };
        // Selected folder row: inverted, so the folder's tab and body edge
        // are white on the black highlight while its empty top row is black.
        assert_eq!(pixel(0, row_top(0)), black, "folder glyph row 0 is blank");
        assert_eq!(pixel(4, row_top(0) + 1), white, "folder tab must be drawn");
        assert_eq!(pixel(0, row_top(0) + 3), white, "folder body must be drawn");
        assert_eq!(pixel(11, row_top(0) + 9), white, "folder bottom-right corner");
        // Unselected document row: black glyph on the white list.
        assert_eq!(pixel(0, row_top(1)), white, "document glyph column 0 is blank");
        assert_eq!(pixel(1, row_top(1)), black, "document top edge must be drawn");
        assert_eq!(pixel(10, row_top(1) + 9), black, "document bottom edge");
        // The name starts after the glyph; nothing is drawn between them.
        for x in 12..16 {
            for y in row_top(1)..row_top(1) + 11 {
                assert_eq!(pixel(x, y), white, "gap after document glyph at ({x}, {y})");
            }
        }
    }

    #[test]
    fn hle_import_runner_standard_get_file_gui_navigates_and_filters_vfs_entries() {
        let pef = synthetic_pef_with_import(b"StandardGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1000;
        let type_list = PPC_DATA_BASE + 0x1100;
        let fixtures_dir = 42;
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.memory.add_region(type_list, vec![0; 4]);
        loaded
            .memory
            .write_u32_be(type_list, u32::from_be_bytes(*b"TEXT"))
            .unwrap();
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: fixtures_dir,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Standard File Fixtures".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Standard File Fixtures/Text Document".to_string(),
            data: (b"text".to_vec()).into(),
            creator: u32::from_be_bytes(*b"SHWC"),
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0x4000,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Standard File Fixtures/Binary Data".to_string(),
            data: (b"data".to_vec()).into(),
            creator: u32::from_be_bytes(*b"SHWC"),
            file_type: u32::from_be_bytes(*b"DATA"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = type_list;
        loaded.cpu.gpr[6] = reply;

        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let bounds = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .expect("StandardGetFile must retain its dialog across the import yield")
            .bounds;
        loaded.set_event_queue([PpcQueuedEvent {
            what: 1,
            message: 0,
            when: 0,
            where_v: bounds.0
                + (PPC_STANDARD_FILE_GET_OPEN_RECT.0 + PPC_STANDARD_FILE_GET_OPEN_RECT.2) / 2,
            where_h: bounds.1
                + (PPC_STANDARD_FILE_GET_OPEN_RECT.1 + PPC_STANDARD_FILE_GET_OPEN_RECT.3) / 2,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(
            loaded
                .toolbox_startup
                .standard_file_get_tracking
                .as_ref()
                .map(|tracking| tracking.entries.len()),
            Some(1),
            "TEXT filter must hide the DATA fixture after entering its folder"
        );
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: (u32::from(PPC_KEY_RETURN) << 8) | 0x0d,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert!(loaded.toolbox_startup.standard_file_get_tracking.is_none());
        assert_eq!(loaded.memory.read_u8(reply), Some(1));
        assert_eq!(
            loaded.memory.read_u32_be(reply + 2),
            Some(u32::from_be_bytes(*b"TEXT"))
        );
        assert_eq!(
            loaded.memory.read_u16_be(reply + 6),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(loaded.memory.read_u32_be(reply + 8), Some(fixtures_dir));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, reply + 12),
            Some(b"Text Document".to_vec())
        );
    }

    fn standard_get_file_in_nested_folders() -> (PpcLoadedApp, (i16, i16, i16, i16)) {
        let pef = synthetic_pef_with_import(b"StandardGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        for (dir_id, parent_dir_id, path) in [
            (42, PPC_ROOT_DIR_ID, "Outer"),
            (43, 42, "Outer/Inner"),
        ] {
            loaded.vfs_directories.push(PpcVfsDirectory {
                dir_id,
                parent_dir_id,
                path: path.to_string(),
                creator: PPC_DIRECTORY_CREATOR,
                file_type: PPC_DIRECTORY_FILE_TYPE,
                finder_flags: 0,
                dirty: false,
            });
        }
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0xffff;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = reply;
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let bounds = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .unwrap()
            .bounds;
        (loaded, bounds)
    }

    fn standard_get_file_mouse(
        loaded: &mut PpcLoadedApp,
        what: u16,
        when: u32,
        where_v: i16,
        where_h: i16,
    ) {
        loaded.set_event_queue([PpcQueuedEvent {
            what,
            message: 0,
            when,
            where_v,
            where_h,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    }

    fn standard_get_file_dir(loaded: &PpcLoadedApp) -> u32 {
        loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .unwrap()
            .current_dir_id
    }

    #[test]
    fn standard_get_file_double_click_opens_only_within_double_time() {
        let (mut loaded, bounds) = standard_get_file_in_nested_folders();
        let v = bounds.0 + PPC_STANDARD_FILE_GET_LIST_RECT.0 + 5;
        let h = bounds.1 + PPC_STANDARD_FILE_GET_LIST_RECT.1 + 10;
        let slow = PPC_DEFAULT_DOUBLE_TIME_TICKS + 1;

        standard_get_file_mouse(&mut loaded, 1, 100, v, h);
        standard_get_file_mouse(&mut loaded, 1, 100 + slow, v, h);
        assert_eq!(standard_get_file_dir(&loaded), PPC_ROOT_DIR_ID);

        standard_get_file_mouse(&mut loaded, 1, 100 + slow + 5, v, h);
        assert_eq!(standard_get_file_dir(&loaded), 42);
    }

    fn standard_get_file_reopen(loaded: &mut PpcLoadedApp) {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0xffff;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = PPC_DATA_BASE + 0x1000;
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
    }

    fn standard_get_file_cancel(loaded: &mut PpcLoadedApp) {
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: (0x35 << 8) | 0x1b,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert!(loaded.toolbox_startup.standard_file_get_tracking.is_none());
    }

    #[test]
    fn standard_get_file_dims_application_menu_titles_while_open() {
        // Mac OS 8.1 dims the application's menu titles while a Standard
        // File dialog is up and redraws them enabled once it closes
        // (tests/toolbox-showcase/reference/sheepshaver-ppc/
        // overview-12-open.png). Odyssey left its menus live behind Open Game.
        let pef = synthetic_pef_with_import(b"StandardGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        super::menu_manager::install_test_menu(
            &mut loaded,
            PPC_DATA_BASE + 0x2000,
            128,
            b"File",
            b"Open",
        );
        let menu_list = ppc_current_menu_list(&mut loaded.memory);
        let region = ppc_menu_list_definition(&mut loaded.memory, menu_list)
            .unwrap()
            .regular_title_regions()[0];
        let title_has_black_ink = |loaded: &mut PpcLoadedApp| {
            let front = ppc_live_front_buffer_for_gworld(
                &mut loaded.memory,
                &loaded.gworlds,
                PPC_MAIN_GWORLD,
            )
            .unwrap();
            let black =
                ppc_physical_screen_color_pixel(front, PPC_RGB_BLACK, &loaded.screen_clut).unwrap();
            let (top, left, bottom, right) = region.highlighted_rect(20);
            (i32::from(top) + 1..i32::from(bottom) - 1).any(|y| {
                (i32::from(left)..i32::from(right)).any(|x| {
                    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == Some(black)
                })
            })
        };

        let reply = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0xffff;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = reply;
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded.toolbox_startup.standard_file_get_tracking.is_some());
        assert!(
            !title_has_black_ink(&mut loaded),
            "File title stayed enabled under the Standard File dialog",
        );

        standard_get_file_cancel(&mut loaded);
        assert!(
            title_has_black_ink(&mut loaded),
            "File title was not redrawn enabled after the dialog closed",
        );
    }

    #[test]
    fn standard_get_file_reopens_in_the_folder_it_last_showed() {
        // Inside Macintosh: Files (1992), p. 3-65: Standard File records the
        // directory it displayed in CurDirStore, so the next dialog opens in
        // the same folder (RoboWar's Open Robot... reopened at its root).
        let (mut loaded, bounds) = standard_get_file_in_nested_folders();
        let v = bounds.0 + PPC_STANDARD_FILE_GET_LIST_RECT.0 + 5;
        let h = bounds.1 + PPC_STANDARD_FILE_GET_LIST_RECT.1 + 10;
        standard_get_file_mouse(&mut loaded, 1, 100, v, h);
        standard_get_file_mouse(&mut loaded, 1, 105, v, h);
        assert_eq!(standard_get_file_dir(&loaded), 42);
        standard_get_file_cancel(&mut loaded);
        let default_dir = loaded
            .memory
            .read_u32_be(crate::memory::globals::addr::CUR_DIR_STORE)
            .unwrap();
        assert_ne!(default_dir, 42, "the File Manager default directory is unchanged");

        standard_get_file_reopen(&mut loaded);
        assert_eq!(standard_get_file_dir(&loaded), 42);
        let entries = &loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .unwrap()
            .entries;
        assert_eq!(entries.len(), 1, "Outer lists only Inner");
        standard_get_file_cancel(&mut loaded);

        // An application that points CurDirStore elsewhere wins.
        loaded
            .memory
            .write_u32_be(crate::memory::globals::addr::CUR_DIR_STORE, 43)
            .unwrap();
        standard_get_file_reopen(&mut loaded);
        assert_eq!(standard_get_file_dir(&loaded), 43);
    }

    #[test]
    fn standard_get_file_double_click_ignores_a_click_before_a_key_press() {
        let (mut loaded, bounds) = standard_get_file_in_nested_folders();
        let v = bounds.0 + PPC_STANDARD_FILE_GET_LIST_RECT.0 + 5;
        let h = bounds.1 + PPC_STANDARD_FILE_GET_LIST_RECT.1 + 10;

        standard_get_file_mouse(&mut loaded, 1, 100, v, h);
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: 0x7d << 8,
            when: 101,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        standard_get_file_mouse(&mut loaded, 1, 102, v, h);
        assert_eq!(standard_get_file_dir(&loaded), PPC_ROOT_DIR_ID);
    }

    #[test]
    fn standard_get_file_double_click_in_a_scrolled_list_opens_the_first_selection() {
        let (mut loaded, _) = standard_get_file_in_nested_folders();
        for n in 0..12u32 {
            loaded.vfs_directories.push(PpcVfsDirectory {
                dir_id: 100 + n,
                parent_dir_id: PPC_ROOT_DIR_ID,
                path: format!("Folder {n:02}"),
                creator: PPC_DIRECTORY_CREATOR,
                file_type: PPC_DIRECTORY_FILE_TYPE,
                finder_flags: 0,
                dirty: false,
            });
        }
        // Reopen the dialog so it lists the new folders.
        let reply = PPC_DATA_BASE + 0x1000;
        let tracking = loaded.toolbox_startup.standard_file_get_tracking.take();
        let bounds = tracking.unwrap().bounds;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0xffff;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = reply;
        loaded.run_with_hle_imports(64);
        let tracking = loaded.toolbox_startup.standard_file_get_tracking.as_mut();
        let tracking = tracking.unwrap();
        // Selecting index 9 scrolls the list so row 0 shows index 2.
        tracking.selected = 9;
        let expected = tracking.entries[7].dir_id;
        let v = bounds.0
            + PPC_STANDARD_FILE_GET_LIST_RECT.0
            + 2
            + 5 * PPC_STANDARD_FILE_GET_ROW_HEIGHT
            + 4;
        let h = bounds.1 + PPC_STANDARD_FILE_GET_LIST_RECT.1 + 10;

        standard_get_file_mouse(&mut loaded, 1, 100, v, h);
        standard_get_file_mouse(&mut loaded, 1, 105, v, h);

        assert_eq!(standard_get_file_dir(&loaded), expected);
    }

    #[test]
    fn standard_get_file_type_select_picks_the_first_name_at_or_after_the_typed_prefix() {
        // Inside Macintosh: Files (1992), p. 3-8: typing selects by name, and a
        // pause starts a new search (RoboWar's long robot lists).
        let (mut loaded, _) = standard_get_file_in_nested_folders();
        for (n, name) in ["Alpha", "Bravo", "Brute", "Charlie", "Delta"].iter().enumerate() {
            loaded.vfs_directories.push(PpcVfsDirectory {
                dir_id: 200 + n as u32,
                parent_dir_id: PPC_ROOT_DIR_ID,
                path: (*name).to_string(),
                creator: PPC_DIRECTORY_CREATOR,
                file_type: PPC_DIRECTORY_FILE_TYPE,
                finder_flags: 0,
                dirty: false,
            });
        }
        let reply = PPC_DATA_BASE + 0x1000;
        loaded.toolbox_startup.standard_file_get_tracking.take();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0xffff;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = reply;
        loaded.run_with_hle_imports(64);
        let type_key = |loaded: &mut PpcLoadedApp, character: u8, when: u32| {
            loaded.set_event_queue([PpcQueuedEvent {
                what: 3,
                message: u32::from(character),
                when,
                where_v: 0,
                where_h: 0,
                modifiers: 0,
            }]);
            loaded.run_with_hle_imports(64);
            let tracking = loaded.toolbox_startup.standard_file_get_tracking.as_ref().unwrap();
            tracking.entries[tracking.selected].name.clone()
        };
        assert_eq!(type_key(&mut loaded, b'b', 1000), b"Bravo");
        assert_eq!(type_key(&mut loaded, b'r', 1005), b"Bravo");
        assert_eq!(type_key(&mut loaded, b'u', 1010), b"Brute");
        assert_eq!(type_key(&mut loaded, b'x', 1015), b"Charlie", "brux sorts after Brute");
        // After a pause the prefix restarts.
        assert_eq!(type_key(&mut loaded, b'd', 1200), b"Delta");
        assert_eq!(type_key(&mut loaded, b'a', 1400), b"Alpha");
    }

    #[test]
    fn standard_get_file_folder_popup_navigates_to_enclosing_folders() {
        let (mut loaded, bounds) = standard_get_file_in_nested_folders();
        let list_v = bounds.0 + PPC_STANDARD_FILE_GET_LIST_RECT.0 + 5;
        let list_h = bounds.1 + PPC_STANDARD_FILE_GET_LIST_RECT.1 + 10;
        for when in [100, 105, 200, 205] {
            standard_get_file_mouse(&mut loaded, 1, when, list_v, list_h);
        }
        assert_eq!(standard_get_file_dir(&loaded), 43);
        let tracking = loaded.toolbox_startup.standard_file_get_tracking.as_ref();
        let chain = &tracking.unwrap().folder_chain;
        assert_eq!(
            chain.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            [43, 42, PPC_ROOT_DIR_ID]
        );
        assert_eq!(chain[0].1, b"Inner".to_vec());

        let button_v = bounds.0 + PPC_STANDARD_FILE_GET_VOLUME_RECT.0 + 5;
        let button_h = bounds.1 + PPC_STANDARD_FILE_GET_VOLUME_RECT.1 + 5;
        let row_v = |row: i16| {
            bounds.0
                + PPC_STANDARD_FILE_GET_FOLDER_MENU_RECT.0
                + row * PPC_STANDARD_FILE_GET_FOLDER_MENU_ROW_HEIGHT
                + 4
        };
        let menu_h = bounds.1 + PPC_STANDARD_FILE_GET_FOLDER_MENU_RECT.1 + 10;

        // A release left over from an earlier click must not close the menu.
        let event = |what, where_v, where_h| PpcQueuedEvent {
            what,
            message: 0,
            when: 300,
            where_v,
            where_h,
            modifiers: 0,
        };
        loaded.set_event_queue([event(2, list_v, list_h), event(1, button_v, button_h)]);
        loaded.run_with_hle_imports(64);
        loaded.run_with_hle_imports(64);
        let tracking = loaded.toolbox_startup.standard_file_get_tracking.as_ref();
        assert!(tracking.unwrap().folder_popup_open);

        // Release on the button, then click a row.
        standard_get_file_mouse(&mut loaded, 2, 301, button_v, button_h);
        standard_get_file_mouse(&mut loaded, 1, 302, row_v(1), menu_h);
        assert_eq!(standard_get_file_dir(&loaded), 42);

        // Press on the button and release over a row.
        standard_get_file_mouse(&mut loaded, 1, 400, button_v, button_h);
        standard_get_file_mouse(&mut loaded, 2, 401, row_v(1), menu_h);
        assert_eq!(standard_get_file_dir(&loaded), PPC_ROOT_DIR_ID);

        // A click outside the menu closes it without navigating.
        standard_get_file_mouse(&mut loaded, 1, 500, button_v, button_h);
        standard_get_file_mouse(&mut loaded, 1, 501, list_v + 100, list_h + 300);
        let tracking = loaded.toolbox_startup.standard_file_get_tracking.as_ref();
        assert!(!tracking.unwrap().folder_popup_open);
        assert_eq!(standard_get_file_dir(&loaded), PPC_ROOT_DIR_ID);
    }

    #[test]
    fn standard_get_file_folder_menu_inverts_the_row_under_the_pointer() {
        let (mut loaded, bounds) = standard_get_file_in_nested_folders();
        let list_v = bounds.0 + PPC_STANDARD_FILE_GET_LIST_RECT.0 + 5;
        let list_h = bounds.1 + PPC_STANDARD_FILE_GET_LIST_RECT.1 + 10;
        for when in [100, 105, 200, 205] {
            standard_get_file_mouse(&mut loaded, 1, when, list_v, list_h);
        }
        assert_eq!(standard_get_file_dir(&loaded), 43);
        let button_v = bounds.0 + PPC_STANDARD_FILE_GET_VOLUME_RECT.0 + 5;
        let button_h = bounds.1 + PPC_STANDARD_FILE_GET_VOLUME_RECT.1 + 5;
        let menu_left = bounds.1 + PPC_STANDARD_FILE_GET_FOLDER_MENU_RECT.1;
        let row_top = |row: i16| {
            bounds.0
                + PPC_STANDARD_FILE_GET_FOLDER_MENU_RECT.0
                + row * PPC_STANDARD_FILE_GET_FOLDER_MENU_ROW_HEIGHT
        };
        // The pointer reaches the dialog through low-memory Mouse, which the
        // input snapshot mirrors.
        let set_mouse = |loaded: &mut PpcLoadedApp, mouse_v: i16, mouse_h: i16| {
            loaded.set_input_snapshot(PpcInputSnapshot {
                mouse_button: true,
                mouse_v,
                mouse_h,
                ..PpcInputSnapshot::default()
            });
        };
        // Press the popup button and keep the button down.
        set_mouse(&mut loaded, button_v, button_h);
        standard_get_file_mouse(&mut loaded, 1, 300, button_v, button_h);
        let tracking = loaded.toolbox_startup.standard_file_get_tracking.clone().unwrap();
        assert!(tracking.folder_popup_open);
        let front = tracking.front_buffer;
        let white = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_WHITE).unwrap();
        let black = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_BLACK).unwrap();
        // Each row's top scan line, just under the row edge and above its
        // label: black across the row when highlighted, white otherwise.
        let row_fill = |loaded: &mut PpcLoadedApp, row: i16| {
            let y = i32::from(row_top(row)) + 1;
            let pixels: Vec<_> = (i32::from(menu_left) + 8..i32::from(menu_left) + 40)
                .map(|x| ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)).unwrap())
                .collect();
            assert!(pixels.iter().all(|pixel| *pixel == pixels[0]), "{pixels:?}");
            pixels[0]
        };
        assert_eq!(row_fill(&mut loaded, 0), white, "no row is under the pointer yet");
        assert_eq!(row_fill(&mut loaded, 1), white);

        // Drag down onto the second row: only it is inverted.
        set_mouse(&mut loaded, row_top(1) + 4, menu_left + 10);
        loaded.run_with_hle_imports(64);
        assert_eq!(row_fill(&mut loaded, 0), white);
        assert_eq!(row_fill(&mut loaded, 1), black, "the row under the pointer is inverted");

        // Moving to the first row moves the highlight with it.
        set_mouse(&mut loaded, row_top(0) + 4, menu_left + 10);
        loaded.run_with_hle_imports(64);
        assert_eq!(row_fill(&mut loaded, 0), black);
        assert_eq!(row_fill(&mut loaded, 1), white);
    }

    #[test]
    fn hle_import_runner_sf_get_file_gui_cancel_uses_legacy_reply_abi() {
        let pef = synthetic_pef_with_import(b"SFGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1200;
        let type_list = PPC_DATA_BASE + 0x1300;
        loaded.memory.add_region(reply, vec![0xaa; 75]);
        loaded.memory.add_region(type_list, vec![0; 4]);
        loaded
            .memory
            .write_u32_be(type_list, u32::from_be_bytes(*b"TEXT"))
            .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Text Document".to_string(),
            data: (b"text".to_vec()).into(),
            creator: u32::from_be_bytes(*b"SHWC"),
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = type_list;
        loaded.cpu.gpr[9] = reply;
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let tracking = loaded.toolbox_startup.standard_file_get_tracking.as_ref().unwrap();
        let front = tracking.front_buffer;
        let (top, left, bottom, right) = tracking.bounds;
        assert_eq!(top, (front.height as i16 - PPC_STANDARD_FILE_GET_DIALOG_HEIGHT) / 2);
        assert_eq!(left, (front.width as i16 - PPC_STANDARD_FILE_GET_DIALOG_WIDTH) / 2);
        // The outer frame extends one pixel beyond the dialog on every side.
        assert!(top > 0 && left > 0);
        assert!(bottom < front.height as i16 && right < front.width as i16);
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: u32::from(PPC_KEY_ESCAPE) << 8,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.memory.read_u8(reply), Some(0));
        assert_eq!(loaded.memory.read_u8(reply + 1), Some(0xaa));
    }

    #[test]
    fn hle_import_runner_sf_get_file_returns_resolvable_parent_working_directory() {
        let pef = synthetic_pef_with_import(b"SFGetFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1800;
        let type_list = PPC_DATA_BASE + 0x1900;
        let fixtures_dir = 42;
        loaded.memory.add_region(reply, vec![0xaa; 75]);
        loaded.memory.add_region(type_list, vec![0; 4]);
        loaded
            .memory
            .write_u32_be(type_list, u32::from_be_bytes(*b"TEXT"))
            .unwrap();
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: fixtures_dir,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Standard File Fixtures".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Standard File Fixtures/Text Document".to_string(),
            data: (b"text".to_vec()).into(),
            creator: u32::from_be_bytes(*b"SHWC"),
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = type_list;
        loaded.cpu.gpr[9] = reply;

        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        let bounds = loaded
            .toolbox_startup
            .standard_file_get_tracking
            .as_ref()
            .expect("SFGetFile must retain its dialog across the import yield")
            .bounds;
        loaded.set_event_queue([PpcQueuedEvent {
            what: 1,
            message: 0,
            when: 0,
            where_v: bounds.0
                + (PPC_STANDARD_FILE_GET_OPEN_RECT.0 + PPC_STANDARD_FILE_GET_OPEN_RECT.2) / 2,
            where_h: bounds.1
                + (PPC_STANDARD_FILE_GET_OPEN_RECT.1 + PPC_STANDARD_FILE_GET_OPEN_RECT.3) / 2,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: (u32::from(PPC_KEY_RETURN) << 8) | 0x0d,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.memory.read_u8(reply), Some(1));
        assert_eq!(
            loaded.memory.read_u16_be(reply + 6),
            Some(32),
            "legacy SFReply must return a working-directory reference"
        );
        let wd_ref = loaded.memory.read_u16_be(reply + 6).unwrap() as i16;
        assert_eq!(
            loaded.working_directories.get(&wd_ref),
            Some(&ProcessWorkingDirectory {
                ref_num: wd_ref,
                volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                dir_id: fixtures_dir,
                proc_id: 0,
            })
        );
        assert_eq!(loaded.memory.read_u16_be(reply + 8), Some(0));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, reply + 10),
            Some(b"Text Document".to_vec())
        );
    }

    /// Starts StandardPutFile("Untitled") over a root folder named "Saves"
    /// (dirID 42) and returns the reply pointer.
    fn start_put_dialog_with_saves_folder(loaded: &mut PpcLoadedApp) -> u32 {
        let reply = PPC_DATA_BASE + 0x1400;
        let default_name = PPC_DATA_BASE + 0x1500;
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.memory.add_region(default_name, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, default_name, b"Untitled");
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: 42,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Saves".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = default_name;
        loaded.cpu.gpr[5] = reply;
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        reply
    }

    fn put_dialog_event(loaded: &mut PpcLoadedApp, event: PpcQueuedEvent) -> PpcRunResult {
        loaded.set_event_queue([event]);
        loaded.run_with_hle_imports(64).result
    }

    fn put_dialog_click(loaded: &mut PpcLoadedApp, local: (i16, i16)) -> PpcRunResult {
        let bounds = loaded
            .toolbox_startup
            .standard_file_put_tracking
            .as_ref()
            .expect("the put dialog stays up across import yields")
            .bounds;
        put_dialog_event(
            loaded,
            PpcQueuedEvent {
                what: 1,
                message: 0,
                when: 0,
                where_v: bounds.0 + local.0,
                where_h: bounds.1 + local.1,
                modifiers: 0,
            },
        )
    }

    fn put_dialog_command_key(loaded: &mut PpcLoadedApp, key_code: u8, character: u8) {
        let result = put_dialog_event(
            loaded,
            PpcQueuedEvent {
                what: 3,
                message: (u32::from(key_code) << 8) | u32::from(character),
                when: 0,
                where_v: 0,
                where_h: 0,
                modifiers: 0x0100,
            },
        );
        assert!(matches!(result, PpcRunResult::CycleLimit { .. }));
    }

    fn put_dialog_dir_id(loaded: &PpcLoadedApp) -> u32 {
        loaded
            .toolbox_startup
            .standard_file_put_tracking
            .as_ref()
            .unwrap()
            .dir_id
    }

    /// Clicks the list row showing "Saves" until the folder opens.
    fn put_dialog_open_saves_folder(loaded: &mut PpcLoadedApp) {
        let index = loaded
            .toolbox_startup
            .standard_file_put_tracking
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .position(|entry| entry.name == b"Saves" && entry.is_directory)
            .expect("the put list shows the folders in the folder it browses");
        assert!(index < 8, "row {index} is scrolled out of view");
        let row = (
            PPC_STANDARD_FILE_PUT_LIST_RECT.0 + 2 + index as i16 * PPC_STANDARD_FILE_GET_ROW_HEIGHT + 4,
            PPC_STANDARD_FILE_PUT_LIST_RECT.1 + 30,
        );
        // The first click selects the folder; a click on the selection opens it.
        put_dialog_click(loaded, row);
        assert_eq!(
            loaded
                .toolbox_startup
                .standard_file_put_tracking
                .as_ref()
                .unwrap()
                .selected,
            Some(index)
        );
        put_dialog_click(loaded, row);
        assert_eq!(put_dialog_dir_id(loaded), 42);
    }

    #[test]
    fn idle_put_dialog_passes_leave_the_drawn_dialog_alone() {
        // RoboWar's New Robot SFPutFile: repainting the whole dialog on every
        // idle import pass made each tick with it open ~400 times slower than
        // an idle application. Only an event redraws it.
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        start_put_dialog_with_saves_folder(&mut loaded);
        let tracking = loaded.toolbox_startup.standard_file_put_tracking.clone().unwrap();
        let front = tracking.front_buffer;
        let probe = (
            i32::from(tracking.bounds.1 + PPC_STANDARD_FILE_PUT_LIST_RECT.1 + 60),
            i32::from(tracking.bounds.0 + PPC_STANDARD_FILE_PUT_LIST_RECT.2 - 4),
        );
        let drawn = ppc_quickdraw_read_pixel(&mut loaded.memory, front, probe).unwrap();
        let black = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_BLACK).unwrap();
        assert_ne!(drawn, black, "the list's empty bottom row is white");
        ppc_quickdraw_write_pixel(&mut loaded.memory, front, probe, PPC_RGB_BLACK);

        loaded.set_event_queue(std::iter::empty());
        let probe_result = loaded.run_with_hle_imports(64);
        assert!(matches!(probe_result.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded.toolbox_startup.standard_file_put_tracking.is_some());
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, probe),
            Some(black),
            "an idle pass must not repaint the dialog"
        );

        // Typing into the name field redraws the dialog.
        let result = put_dialog_event(
            &mut loaded,
            PpcQueuedEvent {
                what: 3,
                message: (0x00 << 8) | u32::from(b'a'),
                when: 0,
                where_v: 0,
                where_h: 0,
                modifiers: 0,
            },
        );
        assert!(matches!(result, PpcRunResult::CycleLimit { .. }));
        assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, probe), Some(drawn));
    }

    #[test]
    fn put_dialog_folder_menu_follows_the_pointer_while_idle() {
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        start_put_dialog_with_saves_folder(&mut loaded);
        put_dialog_open_saves_folder(&mut loaded);
        let tracking = loaded.toolbox_startup.standard_file_put_tracking.clone().unwrap();
        assert_eq!(tracking.folder_chain.len(), 2);
        let bounds = tracking.bounds;
        let front = tracking.front_buffer;
        let popup = ppc_standard_file_folder_popup_rect(
            PPC_STANDARD_FILE_PUT_VOLUME_RECT,
            PPC_STANDARD_FILE_PUT_LIST_RECT,
            &tracking.folder_chain,
        );
        let set_mouse = |loaded: &mut PpcLoadedApp, mouse_v: i16, mouse_h: i16| {
            loaded.set_input_snapshot(PpcInputSnapshot {
                mouse_button: true,
                mouse_v,
                mouse_h,
                ..PpcInputSnapshot::default()
            });
        };
        let button = (popup.0 + 5, popup.1 + 5);
        set_mouse(&mut loaded, bounds.0 + button.0, bounds.1 + button.1);
        put_dialog_click(&mut loaded, button);
        assert!(loaded.toolbox_startup.standard_file_put_tracking.as_ref().unwrap().folder_popup_open);
        let menu_left = bounds.1 + popup.1;
        let row_top = |row: i16| bounds.0 + popup.2 + row * PPC_STANDARD_FILE_GET_FOLDER_MENU_ROW_HEIGHT;
        let white = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_WHITE).unwrap();
        let black = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_BLACK).unwrap();
        let row_fill = |loaded: &mut PpcLoadedApp, row: i16| {
            let y = i32::from(row_top(row)) + 1;
            let x = i32::from(menu_left) + 3;
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)).unwrap()
        };

        loaded.set_event_queue(std::iter::empty());
        set_mouse(&mut loaded, row_top(1) + 4, menu_left + 10);
        loaded.run_with_hle_imports(64);
        assert_eq!(row_fill(&mut loaded, 0), white);
        assert_eq!(row_fill(&mut loaded, 1), black, "the row under the pointer is inverted");

        set_mouse(&mut loaded, row_top(0) + 4, menu_left + 10);
        loaded.run_with_hle_imports(64);
        assert_eq!(row_fill(&mut loaded, 0), black);
        assert_eq!(row_fill(&mut loaded, 1), white);
    }

    #[test]
    fn save_list_clips_wide_folder_names() {
        fn outside_list(name: &[u8]) -> Vec<Option<u16>> {
            let pef = synthetic_pef_with_import(b"StandardPutFile");
            let mut loaded = load_pef_application(&pef).unwrap();
            loaded.set_ui_theme(UiThemeId::ClassicSystem7);
            start_put_dialog_with_saves_folder(&mut loaded);
            let mut tracking = loaded.toolbox_startup.standard_file_put_tracking.clone().unwrap();
            tracking.entries.truncate(1);
            tracking.entries[0].name = name.to_vec();
            ppc_standard_file_draw_put_dialog(&mut loaded.memory, &loaded.gworlds, &tracking);
            let (top, left, _, _) = tracking.bounds;
            let mut pixels = Vec::new();
            for y in 40..54 {
                for x in 252..340 {
                    pixels.push(ppc_quickdraw_read_pixel(
                        &mut loaded.memory, tracking.front_buffer,
                        (i32::from(left + x), i32::from(top + y)),
                    ));
                }
            }
            pixels
        }
        let short = outside_list(b"W");
        let wide = outside_list(&[b'W'; 31]);
        assert_eq!(short.iter().zip(wide).filter(|(a,b)| **a != *b).count(), 0);
    }

    #[test]
    fn save_list_dims_documents_and_keeps_them_unselectable() {
        // The put list shows existing documents dimmed so the user can see
        // what a name would replace; only folders can be chosen (Mac OS 8.1
        // reference capture sheepshaver-ppc/overview-12-save.png).
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_ui_theme(UiThemeId::ClassicSystem7);
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: 43,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Archive".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Notes".to_string(),
            data: b"saved".to_vec().into(),
            creator: u32::from_be_bytes(*b"ttxt"),
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        start_put_dialog_with_saves_folder(&mut loaded);
        put_dialog_command_key(&mut loaded, 0x02, b'd');
        let tracking = loaded.toolbox_startup.standard_file_put_tracking.clone().unwrap();
        let index_of = |name: &[u8]| {
            tracking
                .entries
                .iter()
                .position(|entry| entry.name == name)
                .unwrap_or_else(|| panic!("{} is listed", String::from_utf8_lossy(name)))
        };
        let (archive, notes, saves) = (index_of(b"Archive"), index_of(b"Notes"), index_of(b"Saves"));
        assert_eq!((notes, saves), (archive + 1, archive + 2), "sorted by name");
        assert!(saves < 8, "all three rows are visible");

        // The document's glyph and name are gray; a folder's are black.
        ppc_standard_file_draw_put_dialog(&mut loaded.memory, &loaded.gworlds, &tracking);
        let front = tracking.front_buffer;
        let black = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_BLACK);
        let white = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_WHITE);
        let list = PPC_STANDARD_FILE_PUT_LIST_RECT;
        let (list_top, list_left, list_right) = (
            tracking.bounds.0 + list.0,
            tracking.bounds.1 + list.1,
            tracking.bounds.1 + list.3,
        );
        let mut row_inks = |index: usize| {
            let top = list_top + 2 + index as i16 * PPC_STANDARD_FILE_GET_ROW_HEIGHT;
            let mut inks = std::collections::BTreeSet::new();
            for y in top..top + PPC_STANDARD_FILE_GET_ROW_HEIGHT {
                for x in list_left + 2..list_right - 2 {
                    inks.insert(ppc_quickdraw_read_pixel(
                        &mut loaded.memory,
                        front,
                        (i32::from(x), i32::from(y)),
                    ));
                }
            }
            inks.remove(&white);
            inks
        };
        let folder_inks = row_inks(archive);
        let document_inks = row_inks(notes);
        assert_eq!(folder_inks, std::collections::BTreeSet::from([black]));
        assert_eq!(document_inks.len(), 1, "one gray ink: {document_inks:?}");
        assert!(!document_inks.contains(&black));

        // A click on the document leaves the selection alone.
        let row = |index: usize| {
            (
                PPC_STANDARD_FILE_PUT_LIST_RECT.0 + 2 + index as i16 * PPC_STANDARD_FILE_GET_ROW_HEIGHT + 4,
                PPC_STANDARD_FILE_PUT_LIST_RECT.1 + 30,
            )
        };
        let selected = |loaded: &PpcLoadedApp| {
            loaded.toolbox_startup.standard_file_put_tracking.as_ref().unwrap().selected
        };
        put_dialog_click(&mut loaded, row(archive));
        assert_eq!(selected(&loaded), Some(archive));
        put_dialog_click(&mut loaded, row(notes));
        assert_eq!(selected(&loaded), Some(archive));

        // The arrows step over the document between the two folders.
        let arrow = |loaded: &mut PpcLoadedApp, key_code: u8, character: u8| {
            let result = put_dialog_event(
                loaded,
                PpcQueuedEvent {
                    what: 3,
                    message: (u32::from(key_code) << 8) | u32::from(character),
                    when: 0,
                    where_v: 0,
                    where_h: 0,
                    modifiers: 0,
                },
            );
            assert!(matches!(result, PpcRunResult::CycleLimit { .. }));
        };
        arrow(&mut loaded, 0x7d, 0x1f);
        assert_eq!(selected(&loaded), Some(saves));
        arrow(&mut loaded, 0x7e, 0x1e);
        assert_eq!(selected(&loaded), Some(archive));
    }

    #[test]
    fn classic_put_dialog_draws_the_68k_package_geometry() {
        // The PowerPC put dialog draws as the 68K Standard File package does:
        // plainDBox's frame one pixel outside the dialog, the name field's
        // frame three pixels outside its item, and the default button's
        // three-pixel ring four pixels outside the button.
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_ui_theme(UiThemeId::ClassicSystem7);
        start_put_dialog_with_saves_folder(&mut loaded);
        let tracking = loaded
            .toolbox_startup
            .standard_file_put_tracking
            .clone()
            .unwrap();
        ppc_standard_file_draw_put_dialog(&mut loaded.memory, &loaded.gworlds, &tracking);
        let front = tracking.front_buffer;
        let (top, left, bottom, _) = tracking.bounds;
        let black = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_BLACK);
        let white = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_WHITE);
        let mut pixel = |local: (i16, i16)| {
            ppc_quickdraw_read_pixel(
                &mut loaded.memory,
                front,
                (i32::from(left + local.1), i32::from(top + local.0)),
            )
        };
        // Dialog frame: just outside the content, which is white to its edge.
        assert_eq!(pixel((-1, 100)), black);
        assert_eq!(pixel((0, 100)), white);
        assert_eq!(pixel((bottom - top, 100)), black);
        // Name field: framed at the item rect outset by three.
        let name = PPC_STANDARD_FILE_PUT_NAME_RECT;
        assert_eq!(pixel((name.0 - 3, 100)), black);
        assert_eq!(pixel((name.0 - 2, 100)), white);
        assert_eq!(pixel((name.2 + 2, 100)), black);
        // Default ring around Save: outset by four, three pixels thick.
        let save = PPC_STANDARD_FILE_PUT_SAVE_RECT;
        let middle = (save.1 + save.3) / 2;
        for v in save.0 - 4..save.0 - 1 {
            assert_eq!(pixel((v, middle)), black, "ring row {v}");
        }
        assert_eq!(pixel((save.0 - 1, middle)), white);
        // Save's own outline is the classic button's rounded rectangle.
        assert_eq!(pixel((save.0, middle)), black);
        assert_eq!(pixel((save.0, save.1)), white, "rounded corner");
    }

    #[test]
    fn classic_put_dialog_draws_folder_and_disk_glyphs_beside_locations() {
        // Mac OS 8.1's Standard File shows the current folder's small icon in
        // the folder popup (the disk's at the volume root) and the disk's icon
        // before the volume name (SheepShaver capture
        // tests/toolbox-showcase/reference/sheepshaver-ppc/overview-12-legacy-open.png).
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_ui_theme(UiThemeId::ClassicSystem7);
        start_put_dialog_with_saves_folder(&mut loaded);
        let black_at = |loaded: &mut PpcLoadedApp, local: (i16, i16)| {
            let tracking = loaded
                .toolbox_startup
                .standard_file_put_tracking
                .clone()
                .unwrap();
            ppc_standard_file_draw_put_dialog(&mut loaded.memory, &loaded.gworlds, &tracking);
            let front = tracking.front_buffer;
            let black = ppc_front_rgb_pixel(&mut loaded.memory, front, PPC_RGB_BLACK);
            let (top, left, _, _) = tracking.bounds;
            ppc_quickdraw_read_pixel(
                &mut loaded.memory,
                front,
                (i32::from(left + local.1), i32::from(top + local.0)),
            ) == black
        };
        let icon_origin = |loaded: &PpcLoadedApp| {
            let popup = ppc_standard_file_put_popup_rect(
                loaded.toolbox_startup.standard_file_put_tracking.as_ref().unwrap(),
            );
            (popup.0 + (popup.2 - popup.0 - 11) / 2, popup.1 + 5)
        };
        // At the volume root the popup shows the disk glyph: a box whose top
        // (row 2) and bottom (row 8) edges are solid.
        assert_eq!(put_dialog_dir_id(&loaded), PPC_ROOT_DIR_ID);
        let (v, h) = icon_origin(&loaded);
        assert!(black_at(&mut loaded, (v + 2, h + 9)));
        assert!(black_at(&mut loaded, (v + 8, h + 9)));
        assert!(!black_at(&mut loaded, (v + 3, h + 5)));
        // The volume name is preceded by the same disk glyph.
        let label = PPC_STANDARD_FILE_PUT_VOLUME_LABEL_RECT;
        assert!(black_at(&mut loaded, (label.0 + 4, label.1 - 10)));
        assert!(black_at(&mut loaded, (label.0 + 10, label.1 - 10)));

        // Inside the "Saves" folder: the folder glyph, whose lid row (row 3)
        // is solid and whose row 2 has only the tab's two sides.
        put_dialog_open_saves_folder(&mut loaded);
        let (v, h) = icon_origin(&loaded);
        assert!(black_at(&mut loaded, (v + 3, h + 5)));
        assert!(black_at(&mut loaded, (v + 2, h + 1)));
        assert!(!black_at(&mut loaded, (v + 2, h + 9)));
    }

    #[test]
    fn standard_file_folder_popup_fits_the_folder_name() {
        // A short name keeps the dialog's popup item; a long one widens the
        // popup about the list's centre, up to the list's width.
        let base = PPC_STANDARD_FILE_PUT_VOLUME_RECT;
        let list = PPC_STANDARD_FILE_PUT_LIST_RECT;
        let short = ppc_standard_file_folder_popup_rect(base, list, &[(2, b"HD".to_vec())]);
        assert_eq!(short, base);
        let long = ppc_standard_file_folder_popup_rect(
            base,
            list,
            &[(42, b"Civilization II PPC Demo".to_vec())],
        );
        assert!(long.3 - long.1 > base.3 - base.1);
        assert!(long.1 >= list.1 && long.3 <= list.3);
        let (left_gap, right_gap) = (long.1 - list.1, list.3 - long.3);
        assert!(matches!(right_gap - left_gap, 0 | 1), "centred over the list");
        let huge = ppc_standard_file_folder_popup_rect(base, list, &[(42, vec![b'W'; 63])]);
        assert_eq!((huge.1, huge.3), (list.1, list.3));
    }

    #[test]
    fn standard_put_file_lists_the_resource_only_file_once_while_its_fork_is_open() {
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let path = "Showcase";
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: path.to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        let backing = format!("{PPC_OPEN_RESOURCE_FORK_PREFIX}{path}");
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: backing.clone(),
            data: Vec::new().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        start_put_dialog_with_saves_folder(&mut loaded);
        put_dialog_command_key(&mut loaded, 0x02, b'd');
        let entries = &loaded
            .toolbox_startup
            .standard_file_put_tracking
            .as_ref()
            .unwrap()
            .entries;
        assert_eq!(entries.iter().filter(|entry| entry.path == path).count(), 1);
        assert!(!entries.iter().any(|entry| entry.path == backing));
    }

    #[test]
    fn standard_put_file_saves_into_the_folder_opened_from_its_list() {
        // The put dialog browses folders like the get dialog; the reply names
        // the folder shown when Save is clicked. Inside Macintosh: Files
        // (1992), pp. 3-8--3-12.
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = start_put_dialog_with_saves_folder(&mut loaded);
        // Command-D shows the desktop (the volume's root folder).
        put_dialog_command_key(&mut loaded, 0x02, b'd');
        assert_eq!(put_dialog_dir_id(&loaded), PPC_ROOT_DIR_ID);
        put_dialog_open_saves_folder(&mut loaded);
        let tracking = loaded.toolbox_startup.standard_file_put_tracking.as_ref().unwrap();
        assert_eq!(tracking.folder_chain.first().map(|(dir_id, _)| *dir_id), Some(42));
        assert_eq!(tracking.selected, None);

        let save = (
            (PPC_STANDARD_FILE_PUT_SAVE_RECT.0 + PPC_STANDARD_FILE_PUT_SAVE_RECT.2) / 2,
            (PPC_STANDARD_FILE_PUT_SAVE_RECT.1 + PPC_STANDARD_FILE_PUT_SAVE_RECT.3) / 2,
        );
        assert!(matches!(
            put_dialog_click(&mut loaded, save),
            PpcRunResult::Halted { .. }
        ));
        assert_eq!(loaded.memory.read_u8(reply), Some(1));
        assert_eq!(loaded.memory.read_u32_be(reply + 8), Some(42));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, reply + 12),
            Some(b"Untitled".to_vec())
        );
    }

    #[test]
    fn standard_put_file_folder_popup_and_command_up_show_enclosing_folders() {
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        start_put_dialog_with_saves_folder(&mut loaded);
        let desktop = (
            (PPC_STANDARD_FILE_PUT_DESKTOP_RECT.0 + PPC_STANDARD_FILE_PUT_DESKTOP_RECT.2) / 2,
            (PPC_STANDARD_FILE_PUT_DESKTOP_RECT.1 + PPC_STANDARD_FILE_PUT_DESKTOP_RECT.3) / 2,
        );
        put_dialog_click(&mut loaded, desktop);
        assert_eq!(put_dialog_dir_id(&loaded), PPC_ROOT_DIR_ID);
        put_dialog_open_saves_folder(&mut loaded);

        // The popup lists the folder, then the volume; choosing the volume
        // shows its root.
        let popup = (
            (PPC_STANDARD_FILE_PUT_VOLUME_RECT.0 + PPC_STANDARD_FILE_PUT_VOLUME_RECT.2) / 2,
            (PPC_STANDARD_FILE_PUT_VOLUME_RECT.1 + PPC_STANDARD_FILE_PUT_VOLUME_RECT.3) / 2,
        );
        put_dialog_click(&mut loaded, popup);
        assert!(loaded
            .toolbox_startup
            .standard_file_put_tracking
            .as_ref()
            .unwrap()
            .folder_popup_open);
        put_dialog_click(
            &mut loaded,
            (
                PPC_STANDARD_FILE_GET_FOLDER_MENU_RECT.0
                    + PPC_STANDARD_FILE_GET_FOLDER_MENU_ROW_HEIGHT
                    + PPC_STANDARD_FILE_GET_FOLDER_MENU_ROW_HEIGHT / 2,
                PPC_STANDARD_FILE_GET_FOLDER_MENU_RECT.1 + 20,
            ),
        );
        assert_eq!(put_dialog_dir_id(&loaded), PPC_ROOT_DIR_ID);

        put_dialog_open_saves_folder(&mut loaded);
        // Command-Up Arrow shows the enclosing folder.
        put_dialog_command_key(&mut loaded, 0x7e, 0x1e);
        assert_eq!(put_dialog_dir_id(&loaded), PPC_ROOT_DIR_ID);
    }

    #[test]
    fn hle_import_runner_standard_put_file_gui_edits_name_and_accepts() {
        let pef = synthetic_pef_with_import(b"StandardPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1400;
        let default_name = PPC_DATA_BASE + 0x1500;
        loaded.memory.add_region(reply, vec![0xaa; 88]);
        loaded.memory.add_region(default_name, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, default_name, b"Untitled");
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = default_name;
        loaded.cpu.gpr[5] = reply;
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded.toolbox_startup.standard_file_put_tracking.is_some());
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: 0x0000_0061,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0x0100,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: u32::from(b'S'),
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: (u32::from(PPC_KEY_RETURN) << 8) | 0x0d,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.memory.read_u8(reply), Some(1));
        assert_eq!(loaded.memory.read_u8(reply + 1), Some(0));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, reply + 12),
            Some(b"S".to_vec())
        );
        assert!(loaded.toolbox_startup.standard_file_put_tracking.is_none());
    }

    #[test]
    fn hle_import_runner_sf_put_file_gui_cancel_uses_legacy_reply_abi() {
        let pef = synthetic_pef_with_import(b"SFPutFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let reply = PPC_DATA_BASE + 0x1600;
        let default_name = PPC_DATA_BASE + 0x1700;
        loaded.memory.add_region(reply, vec![0xaa; 75]);
        loaded.memory.add_region(default_name, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, default_name, b"Untitled");
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = default_name;
        loaded.cpu.gpr[7] = reply;
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::CycleLimit { .. }));
        assert!(loaded.toolbox_startup.standard_file_put_tracking.is_some());
        loaded.set_event_queue([PpcQueuedEvent {
            what: 3,
            message: u32::from(PPC_KEY_ESCAPE) << 8,
            when: 0,
            where_v: 0,
            where_h: 0,
            modifiers: 0,
        }]);
        let probe = loaded.run_with_hle_imports(64);
        assert!(matches!(probe.result, PpcRunResult::Halted { .. }));
        assert_eq!(loaded.memory.read_u8(reply), Some(0));
        assert_eq!(loaded.memory.read_u8(reply + 1), Some(0xaa));
    }

    #[test]
    fn standard_file_name_edit_at_maximum_length_is_safe() {
        let mut tracking = PpcStandardFilePutTrackingState {
            call: PpcStandardFileCall {
                mode: PpcStandardFileMode::PutModern,
                reply: 0,
                return_address: 0,
                c_strings: false,
            },
            vref: PPC_BOOT_VOLUME_REF_NUM,
            dir_id: PPC_ROOT_DIR_ID,
            entries: Vec::new(),
            selected: None,
            folder_chain: Vec::new(),
            folder_popup_open: false,
            folder_menu_hover: None,
            prompt: Vec::new(),
            name: vec![b'x'; 63],
            sel_start: 63,
            sel_end: 63,
            bounds: (0, 0, 0, 0),
            front_buffer: PpcFrontBuffer {
                base_addr: 0,
                row_bytes: 0,
                width: 0,
                height: 0,
                depth: 16,
            },
            saved_pixels: Vec::new().into(),
        };

        ppc_standard_file_insert_name_character(&mut tracking, b'y');
        assert_eq!(tracking.name.len(), 63);
        assert_eq!(tracking.sel_start, 63);
        assert_eq!(tracking.sel_end, 63);

        ppc_standard_file_backspace_name(&mut tracking);
        assert_eq!(tracking.name.len(), 62);
        assert_eq!(tracking.sel_start, 62);
        assert_eq!(tracking.sel_end, 62);
    }

    #[test]
    fn import_bindings_classify_all_standard_file_entry_points() {
        for (symbol, operation) in [
            ("CustomGetFile", PpcStandardFileOperation::CustomGetFile),
            ("CustomPutFile", PpcStandardFileOperation::CustomPutFile),
            ("SFGetFile", PpcStandardFileOperation::SfGetFile),
            ("SFPGetFile", PpcStandardFileOperation::SfpGetFile),
            ("SFPPutFile", PpcStandardFileOperation::SfpPutFile),
            ("SFPutFile", PpcStandardFileOperation::SfPutFile),
            ("StandardPutFile", PpcStandardFileOperation::StandardPutFile),
        ] {
            assert_eq!(
                dispatcher_target_for_import("InterfaceLib", symbol),
                PpcImportDispatcherTarget::StandardFileCompatibility(operation),
                "{symbol} must use the Standard File compatibility ABI"
            );
        }
    }

    #[test]
    fn hle_import_runner_pbh_get_finfo_returns_resource_backed_metadata() {
        let pef = synthetic_pef_with_import(b"PBHGetFInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        loaded.memory.write_u32_be(pb + 100, 0xdead_beef).unwrap();
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Test App HighScores");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0400,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            res_type: u32::from_be_bytes(*b"pref"),
            res_id: 200,
            name: b"Scores".to_vec(),
            data: b"score".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 32),
            Some(u32::from_be_bytes(*b"pref"))
        );
        assert_eq!(
            loaded.memory.read_u32_be(pb + 36),
            Some(u32::from_be_bytes(*b"NanO"))
        );
        assert_eq!(loaded.memory.read_u16_be(pb + 40), Some(0x0400));
        assert_eq!(loaded.memory.read_u32_be(pb + 54), Some(0));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 64).unwrap(),
            serialize_resource_fork(&[ResourceForkEntry {
                res_type: *b"pref",
                id: 200,
                name: b"Scores".to_vec(),
                data: b"score".to_vec(),
                attrs: 0,
            }])
            .unwrap()
            .len() as u32
        );
        assert_eq!(
            loaded.memory.read_u32_be(pb + 48),
            Some(ppc_synthetic_file_id("System Folder/Preferences/Test App HighScores"))
        );
        assert_eq!(loaded.memory.read_u32_be(pb + 100), Some(0xdead_beef));
    }

    #[test]
    fn hle_import_runner_pbh_set_finfo_updates_file_and_resource_metadata() {
        let pef = synthetic_pef_with_import(b"PBHSetFInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Test App HighScores");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 32, u32::from_be_bytes(*b"pref"))
            .unwrap();
        loaded
            .memory
            .write_u32_be(pb + 36, u32::from_be_bytes(*b"NanO"))
            .unwrap();
        loaded.memory.write_u16_be(pb + 40, 0x0400).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            data: (Vec::new()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(loaded.vfs_files[0].file_type, u32::from_be_bytes(*b"pref"));
        assert_eq!(loaded.vfs_files[0].creator, u32::from_be_bytes(*b"NanO"));
        assert_eq!(loaded.vfs_files[0].finder_flags, 0x0400);
        assert!(loaded.vfs_files[0].dirty);
        assert_eq!(
            loaded.vfs_resource_files[0].file_type,
            u32::from_be_bytes(*b"pref")
        );
        assert_eq!(
            loaded.vfs_resource_files[0].creator,
            u32::from_be_bytes(*b"NanO")
        );
        assert_eq!(loaded.vfs_resource_files[0].finder_flags, 0x0400);
        assert!(loaded.vfs_resource_files[0].dirty);
    }

    #[test]
    fn hle_import_runner_pb_set_finfo_missing_target_returns_fnf() {
        let pef = synthetic_pef_with_import(b"PBSetFInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded
            .default_dir_id
            .with_mut(|default_dir_id| *default_dir_id = PPC_PREFERENCES_DIR_ID);
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Missing Prefs");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded.memory.write_u16_be(pb + 22, 0).unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 32, u32::from_be_bytes(*b"pref"))
            .unwrap();
        loaded
            .memory
            .write_u32_be(pb + 36, u32::from_be_bytes(*b"NanO"))
            .unwrap();
        loaded.memory.write_u16_be(pb + 40, 0x0400).unwrap();
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_FNF_ERR as u16));
    }

    #[test]
    fn hle_import_runner_pb_get_cat_info_returns_file_metadata() {
        let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Test App Prefs");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            resource_len: 321,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(
            loaded.memory.read_u16_be(pb + 22),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(loaded.memory.read_u8(pb + 30), Some(0));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 32),
            Some(u32::from_be_bytes(*b"pref"))
        );
        assert_eq!(
            loaded.memory.read_u32_be(pb + 36),
            Some(u32::from_be_bytes(*b"NanO"))
        );
        assert_eq!(loaded.memory.read_u16_be(pb + 40), Some(0x0200));
        assert_eq!(loaded.memory.read_u32_be(pb + 54), Some(5));
        assert_eq!(loaded.memory.read_u32_be(pb + 58), Some(5));
        assert_eq!(loaded.memory.read_u32_be(pb + 64), Some(321));
        assert_eq!(loaded.memory.read_u32_be(pb + 68), Some(321));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 100),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(loaded.memory.read_u8(name_ptr), Some(14));
        for (offset, byte) in b"Test App Prefs".iter().enumerate() {
            assert_eq!(
                loaded.memory.read_u8(name_ptr + 1 + offset as u32),
                Some(*byte)
            );
        }
    }

    #[test]
    fn catalog_and_finfo_calls_report_the_file_catalog_dates() {
        // Inside Macintosh: Files (1992), pp. 2-194 and 2-212: ioFlCrDat and
        // ioFlMdDat come from the file's catalog record. Monkey Shines 2
        // compares ioFlMdDat with its shipped world's date before playing it.
        let path = "System Folder/Preferences/Test World";
        for symbol in [&b"PBGetCatInfoSync"[..], &b"PBHGetFInfoSync"[..]] {
            let pef = synthetic_pef_with_import(symbol);
            let mut loaded = load_pef_application(&pef).unwrap();
            let pb = PPC_DATA_BASE + 0x1000;
            let name_ptr = pb + 128;
            loaded.memory.add_region(pb, vec![0; 256]);
            write_ppc_pstring(&mut loaded.memory, name_ptr, b"Test World");
            loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
            loaded
                .memory
                .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
                .unwrap();
            loaded
                .memory
                .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
                .unwrap();
            loaded.memory.write_u32_be(pb + 72, 0xFFFF_FFFF).unwrap();
            loaded.memory.write_u32_be(pb + 76, 0xFFFF_FFFF).unwrap();
            loaded.push_test_vfs_file(PpcVfsFileRecord {
                path: path.to_string(),
                data: (b"world".to_vec()).into(),
                creator: u32::from_be_bytes(*b"bNzD"),
                file_type: u32::from_be_bytes(*b"wRlD"),
                finder_flags: 0,
                dirty: false,
            });
            loaded
                .process_file_system
                .classic_vfs_metadata
                .with_mut(|metadata| {
                    metadata.insert(
                        path.to_string(),
                        crate::process_context::ProcessVfsMetadata {
                            finder_location_and_folder: [0; 6],
                            backup_date: 0,
                            extended_finder_info: [0; 16],
                            file_id: 40,
                            parent_dir_id: PPC_PREFERENCES_DIR_ID,
                            file_type: u32::from_be_bytes(*b"wRlD"),
                            creator: u32::from_be_bytes(*b"bNzD"),
                            finder_flags: 0,
                            created_date: 0xB173_9443,
                            modified_date: 0xB69F_7611,
                        },
                    );
                });
            loaded.cpu.gpr[3] = pb;

            let probe = loaded.run_with_hle_imports(64);

            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
            assert_eq!(loaded.memory.read_u32_be(pb + 72), Some(0xB173_9443));
            assert_eq!(loaded.memory.read_u32_be(pb + 76), Some(0xB69F_7611));
        }
    }

    #[test]
    fn pb_get_cat_info_searches_a_working_directory_and_keeps_its_ref() {
        let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let wd_ref = -32000i16;
        loaded.working_directories.with_mut(|directories| {
            directories.insert(
                wd_ref,
                ProcessWorkingDirectory {
                    ref_num: wd_ref,
                    volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                    dir_id: PPC_PREFERENCES_DIR_ID,
                    proc_id: 0,
                },
            );
        });
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Test App Prefs");
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded.memory.write_u16_be(pb + 22, wd_ref as u16).unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = pb;

        loaded.run_with_hle_imports(64);

        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(loaded.memory.read_u16_be(pb + 22), Some(wd_ref as u16));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 100),
            Some(PPC_PREFERENCES_DIR_ID)
        );
    }

    #[test]
    fn pb_get_cat_info_resolves_a_full_path_on_a_mounted_volume() {
        let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
            ref_num: -2,
            name: "Gridz™ CD".to_string(),
            root_dir_id: 42,
            attributes: 0x8080,
            file_count: 1,
            allocation_block_count: 100,
            allocation_block_size: 2048,
            clump_size: 2048,
            free_blocks: 0,
            bitmap_start: 3,
            allocation_pointer: 4,
            allocation_start: 5,
            next_catalog_id: 44,
            created_date: 0,
            modified_date: 0,
        }]);
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: 42,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Gridz™ CD".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Gridz™ CD/ToolBot Power Supply".to_string(),
            data: (b"license".to_vec()).into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"TEXT"),
            finder_flags: 0,
            dirty: false,
        });
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            b"Gridz\xaa CD:ToolBot Power Supply",
        );
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded.memory.write_u16_be(pb + 22, 0).unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded.memory.write_u32_be(pb + 48, 164).unwrap();
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 22), Some((-2i16) as u16));
        // A file at a mounted volume's root has parent fsRtDirID on that
        // volume. Inside Macintosh: Files (1992), pp. 1-27 and 2-85.
        assert_eq!(loaded.memory.read_u32_be(pb + 100), Some(PPC_ROOT_DIR_ID));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, name_ptr),
            Some(b"Gridz\xaa CD:ToolBot Power Supply".to_vec())
        );
    }

    #[test]
    fn hle_import_runner_handles_get_vol() {
        let pef = synthetic_pef_with_import(b"GetVol");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        let vref_ptr = PPC_DATA_BASE + 0x1100;
        loaded.memory.add_region(name_ptr, vec![0xcc; 32]);
        loaded.memory.add_region(vref_ptr, vec![0xcc; 2]);
        loaded.cpu.gpr[3] = name_ptr;
        loaded.cpu.gpr[4] = vref_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(),
            Some(crate::trap::TrapDispatcher::boot_volume_name().as_bytes())
        );
        assert_eq!(
            loaded.memory.read_u16_be(vref_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
    }

    #[test]
    fn hle_import_runner_opens_and_reuses_working_directories() {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", "OpenWD"),
            PpcImportDispatcherTarget::OpenWD
        );
        let pef = synthetic_pef_with_import(b"OpenWD");
        let mut loaded = load_pef_application(&pef).unwrap();
        let out = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(out, vec![0xcc; 2]);
        let proc_id = 0x1234_5678;

        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = proc_id;
        loaded.cpu.gpr[6] = out;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let wd_ref_num = loaded.memory.read_u16_be(out).unwrap() as i16;
        assert_ne!(wd_ref_num, PPC_BOOT_VOLUME_REF_NUM);
        assert_eq!(
            loaded.working_directories.get(&wd_ref_num),
            Some(&ProcessWorkingDirectory {
                ref_num: wd_ref_num,
                volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                dir_id: PPC_PREFERENCES_DIR_ID,
                proc_id,
            })
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = loaded.halt_pc;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(out), Some(wd_ref_num as u16));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = loaded.halt_pc;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[5] = proc_id + 1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_ne!(loaded.memory.read_u16_be(out), Some(wd_ref_num as u16));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = loaded.halt_pc;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_ROOT_DIR_ID;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(out),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = loaded.halt_pc;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = u32::MAX;
        loaded.memory.write_u16_be(out, 0xCCCC).unwrap();
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u16_be(out), Some(0xCCCC));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = loaded.halt_pc;
        loaded.cpu.gpr[3] = 0xFFF5;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));
        assert_eq!(loaded.memory.read_u16_be(out), Some(0xCCCC));
    }

    #[test]
    fn hle_import_runner_sets_default_working_directory() {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", "SetVol"),
            PpcImportDispatcherTarget::SetVol
        );
        let pef = synthetic_pef_with_import(b"SetVol");
        let mut loaded = load_pef_application(&pef).unwrap();
        let wd_ref_num = 77;
        loaded.working_directories.with_mut(|directories| {
            directories.insert(
                wd_ref_num,
                ProcessWorkingDirectory {
                    ref_num: wd_ref_num,
                    volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                    dir_id: PPC_PREFERENCES_DIR_ID,
                    proc_id: 0x1234_5678,
                },
            );
        });
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = wd_ref_num as u32;

        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        loaded
            .application_working_directory_ref_num
            .with_mut(|ref_num| assert_eq!(*ref_num, wd_ref_num));
        assert_eq!(
            loaded
                .memory
                .read_u32_be(crate::memory::globals::addr::CUR_DIR_STORE),
            Some(PPC_PREFERENCES_DIR_ID)
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = loaded.halt_pc;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded
                .memory
                .read_u32_be(crate::memory::globals::addr::CUR_DIR_STORE),
            Some(PPC_ROOT_DIR_ID)
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = loaded.halt_pc;
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = u16::MAX as u32 - 10;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));
    }

    #[test]
    fn hle_import_runner_handles_get_wd_info() {
        let pef = synthetic_pef_with_import(b"GetWDInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let vref_ptr = PPC_DATA_BASE + 0x1000;
        let dir_id_ptr = PPC_DATA_BASE + 0x1100;
        let proc_id_ptr = PPC_DATA_BASE + 0x1200;
        loaded.memory.add_region(vref_ptr, vec![0xcc; 2]);
        loaded.memory.add_region(dir_id_ptr, vec![0xcc; 4]);
        loaded.memory.add_region(proc_id_ptr, vec![0xcc; 4]);
        loaded
            .default_dir_id
            .with_mut(|default_dir_id| *default_dir_id = PPC_PREFERENCES_DIR_ID);
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = vref_ptr;
        loaded.cpu.gpr[5] = dir_id_ptr;
        loaded.cpu.gpr[6] = proc_id_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(vref_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(dir_id_ptr),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(loaded.memory.read_u32_be(proc_id_ptr), Some(0));
    }

    #[test]
    fn hle_import_runner_handles_hget_vol() {
        let pef = synthetic_pef_with_import(b"HGetVol");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        let vref_ptr = PPC_DATA_BASE + 0x1100;
        let dir_id_ptr = PPC_DATA_BASE + 0x1200;
        loaded.memory.add_region(name_ptr, vec![0xcc; 32]);
        loaded.memory.add_region(vref_ptr, vec![0xcc; 2]);
        loaded.memory.add_region(dir_id_ptr, vec![0xcc; 4]);
        loaded
            .default_dir_id
            .with_mut(|default_dir_id| *default_dir_id = PPC_PREFERENCES_DIR_ID);
        loaded.cpu.gpr[3] = name_ptr;
        loaded.cpu.gpr[4] = vref_ptr;
        loaded.cpu.gpr[5] = dir_id_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(),
            Some(crate::trap::TrapDispatcher::boot_volume_name().as_bytes())
        );
        assert_eq!(
            loaded.memory.read_u16_be(vref_ptr),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(
            loaded.memory.read_u32_be(dir_id_ptr),
            Some(PPC_PREFERENCES_DIR_ID)
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = name_ptr;
        loaded.cpu.gpr[4] = vref_ptr;
        loaded.cpu.gpr[5] = PPC_DATA_BASE + 0x5000;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(dir_id_ptr),
            Some(PPC_PREFERENCES_DIR_ID)
        );
    }

    #[test]
    fn hle_import_runner_hset_vol_updates_default_directory() {
        let pef = synthetic_pef_with_import(b"HSetVol");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[5] = PPC_PREFERENCES_DIR_ID;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.default_dir_id, PPC_PREFERENCES_DIR_ID);
        assert_eq!(
            loaded
                .memory
                .read_u32_be(crate::memory::globals::addr::CUR_DIR_STORE),
            Some(PPC_PREFERENCES_DIR_ID)
        );
    }

    #[test]
    fn hle_import_runner_handles_flush_vol() {
        let pef = synthetic_pef_with_import(b"FlushVol");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 32]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            crate::trap::TrapDispatcher::boot_volume_name().as_bytes(),
        );
        loaded.cpu.gpr[3] = name_ptr;
        loaded.cpu.gpr[4] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = PPC_DATA_BASE + 0x5000;
        loaded.cpu.gpr[4] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    }

    #[test]
    fn hle_import_runner_pb_get_cat_info_returns_directory_metadata() {
        let pef = synthetic_pef_with_import(b"PBGetCatInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"MacintoshHD:System Folder:Preferences");
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_SYSTEM_FOLDER_DIR_ID)
            .unwrap();
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(loaded.memory.read_u8(pb + 30), Some(0x10));
        // Preferences has no saved Finder window bounds.
        assert_eq!(loaded.memory.read_u32_be(pb + 32), Some(0));
        assert_eq!(loaded.memory.read_u32_be(pb + 36), Some(0));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 48),
            Some(PPC_PREFERENCES_DIR_ID)
        );
        assert_eq!(
            loaded.memory.read_u32_be(pb + 100),
            Some(PPC_SYSTEM_FOLDER_DIR_ID)
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(),
            Some(b"MacintoshHD:System Folder:Preferences".as_slice())
        );
    }

    #[test]
    fn hle_import_runner_pb_get_cat_info_single_colon_names_current_directory() {
        let pef = synthetic_pef_with_import(b"PBGetCatInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b":");
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(loaded.memory.read_u8(pb + 30), Some(0x10));
        assert_eq!(loaded.memory.read_u32_be(pb + 48), Some(PPC_PREFERENCES_DIR_ID));
        assert_eq!(loaded.memory.read_u32_be(pb + 100), Some(PPC_SYSTEM_FOLDER_DIR_ID));
    }

    #[test]
    fn pb_get_cat_info_absolute_boot_path_ignores_current_directory() {
        let directories = initial_ppc_vfs_directories();
        let entry = ppc_catalog_entry_for_lookup(
            &[],
            &directories,
            &[],
            &[],
            PPC_PREFERENCES_DIR_ID,
            b"MacintoshHD:System Folder:Preferences",
            0,
        )
        .expect("absolute boot-volume pathname");
        assert_eq!(entry.path, "System Folder/Preferences");
        assert!(entry.is_directory);
    }

    #[test]
    fn hle_import_runner_pb_get_cat_info_enumerates_children_by_index() {
        let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"");
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 1).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            dirty: false,
        });
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(loaded.memory.read_u8(name_ptr), Some(14));
        for (offset, byte) in b"Test App Prefs".iter().enumerate() {
            assert_eq!(
                loaded.memory.read_u8(name_ptr + 1 + offset as u32),
                Some(*byte)
            );
        }
        assert_eq!(
            loaded.memory.read_u32_be(pb + 100),
            Some(PPC_PREFERENCES_DIR_ID)
        );
    }

    #[test]
    fn native_partition_growth_charges_data_but_not_launch_cfm_code() {
        // PowerPC System Software (1994), pp. 1-53--1-60: the application's
        // data section is part of its partition even though Systemless maps
        // it outside the native heap; CFM code and the container copies
        // handed to initializers are not.
        let pef = synthetic_pef_with_initializer();
        let mut loaded = load_pef_application(&pef).unwrap();
        let storage = loaded.launch_partition_storage;
        assert_eq!(storage.outside_partition, pef.len() as u32);
        assert_eq!(storage.application_data, 8);

        let outside_partition = 2 * 1024 * 1024;
        let application_data = 256 * 1024;
        loaded.launch_partition_storage.outside_partition = outside_partition;
        loaded.launch_partition_storage.application_data = application_data;
        let partition = 64 * 1024 * 1024;
        loaded.grow_application_partition(partition);
        assert_eq!(
            ppc_heap_free_capacity(&loaded.memory, loaded.heap_base(), loaded.heap_limit()).0,
            partition - loaded.stack_size - application_data + outside_partition
        );
    }

    #[test]
    fn native_partition_growth_skips_stack_display_and_system_reservations() {
        let pef = synthetic_pef_with_import(b"NewPtrClear");
        let mut loaded = load_pef_application(&pef).unwrap();
        let old_limit = loaded.heap_limit();
        let sp = loaded.cpu.gpr[1];
        loaded.memory.write_u32_be(sp, 0xdecafbad).unwrap();
        loaded
            .memory
            .write_u8(PPC_DSP_BACK_SCREEN_BASE, 0x7b)
            .unwrap();
        loaded
            .memory
            .add_readonly_allocation_exclusion(PPC_STACK_TOP + 8 * 1024 * 1024, 4096)
            .unwrap();
        let partition = 96 * 1024 * 1024;
        loaded.grow_application_partition(partition);
        assert_eq!(
            ppc_heap_free_capacity(&loaded.memory, loaded.heap_base(), loaded.heap_limit()).0,
            (partition - loaded.stack_size - loaded.launch_partition_storage.application_data)
                & !(PPC_HEAP_ALIGNMENT - 1)
        );
        loaded.set_heap_cursor(old_limit - 16);
        loaded.cpu.gpr[3] = 128;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert!(loaded.cpu.gpr[3] >= PPC_DSP_BACK_SCREEN_BASE + ppc_main_screen_buffer_size());
        assert_eq!(loaded.memory.read_u32_be(sp), Some(0xdecafbad));
        assert_eq!(loaded.memory.read_u8(PPC_DSP_BACK_SCREEN_BASE), Some(0x7b));
        assert_eq!(loaded.memory.read_u32_be(loaded.cpu.gpr[3]), Some(0));
    }

    #[test]
    fn hle_import_runner_pb_get_cat_info_negative_index_returns_directory_name_without_reading_buffer() {
        let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        // The output buffer need not contain a readable input Pascal string.
        loaded.memory.write_u8(name_ptr, 255).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, (-1i16) as u16).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Settings".to_string(),
            data: (Vec::new()).into(),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(loaded.memory.read_u16_be(pb + 52), Some(1));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(),
            Some(b"Preferences".as_slice())
        );
        assert_eq!(
            loaded.memory.read_u32_be(pb + 100),
            Some(PPC_SYSTEM_FOLDER_DIR_ID)
        );
    }

    #[test]
    fn hle_import_runner_pb_get_cat_info_missing_target_returns_fnf() {
        let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Missing Prefs");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_FNF_ERR as u16));
    }

    #[test]
    fn hle_import_runner_pb_set_cat_info_updates_file_and_resource_metadata() {
        let pef = synthetic_pef_with_import(b"PBSetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Test App Prefs");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 32, u32::from_be_bytes(*b"TEXT"))
            .unwrap();
        loaded
            .memory
            .write_u32_be(pb + 36, u32::from_be_bytes(*b"ttxt"))
            .unwrap();
        loaded.memory.write_bytes(pb + 42, &[0, 42, 0, 75, 0, 3]).unwrap();
        loaded.memory.write_u16_be(pb + 40, 0x4000).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.memory.write_u32_be(pb + 80, 0x3456789a).unwrap();
        loaded.memory.write_bytes(pb + 84, b"abcdefghijklmnop").unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            resource_len: 321,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(
            loaded.memory.read_u16_be(pb + 22),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
        assert_eq!(loaded.vfs_files[0].file_type, u32::from_be_bytes(*b"TEXT"));
        assert_eq!(loaded.vfs_files[0].creator, u32::from_be_bytes(*b"ttxt"));
        assert_eq!(loaded.vfs_files[0].finder_flags, 0x4000);
        assert!(loaded.vfs_files[0].dirty);
        assert_eq!(
            loaded.vfs_resource_files[0].file_type,
            u32::from_be_bytes(*b"TEXT")
        );
        assert_eq!(
            loaded.vfs_resource_files[0].creator,
            u32::from_be_bytes(*b"ttxt")
        );
        assert_eq!(loaded.vfs_resource_files[0].finder_flags, 0x4000);
        assert!(loaded.vfs_resource_files[0].dirty);
        loaded.memory.write_bytes(pb + 80, &[0xcc; 20]).unwrap();
        loaded.memory.write_bytes(pb + 42, &[0; 6]).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::PBGetCatInfo;
        loaded.cpu.gpr[3] = pb;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u32_be(pb + 42), Some(0x002a_004b));
        assert_eq!(loaded.memory.read_u16_be(pb + 46), Some(3));
        assert_eq!(loaded.memory.read_u32_be(pb + 80), Some(0x3456789a));
        let mut extended = [0; 16];
        loaded.memory.read_bytes_into(pb + 84, &mut extended).unwrap();
        assert_eq!(&extended, b"abcdefghijklmnop");
    }

    #[test]
    fn hle_import_runner_pb_set_cat_info_updates_directory_metadata() {
        let pef = synthetic_pef_with_import(b"PBSetCatInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Preferences");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 32, 0x0064_0078)
            .unwrap();
        loaded
            .memory
            .write_u32_be(pb + 36, 0x012c_01a4)
            .unwrap();
        loaded.memory.write_bytes(pb + 42, &[0, 42, 0, 75, 0, 3]).unwrap();
        loaded.memory.write_bytes(pb + 84, &[0xa5; 16]).unwrap();
        loaded.memory.write_u16_be(pb + 40, 0x0010).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_SYSTEM_FOLDER_DIR_ID)
            .unwrap();
        loaded.memory.write_bytes(pb + 72, b"abcdefghijkl").unwrap();
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert!(loaded.vfs_files.is_empty());
        assert!(loaded.vfs_resource_files.is_empty());
        let directory = loaded
            .vfs_directories
            .iter()
            .find(|directory| directory.path == "System Folder/Preferences")
            .unwrap();
        assert_eq!(directory.file_type, PPC_DIRECTORY_FILE_TYPE);
        assert_eq!(directory.creator, PPC_DIRECTORY_CREATOR);
        assert_eq!(directory.finder_flags, 0x0010);
        assert!(directory.dirty);

        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 32, 0).unwrap();
        loaded.memory.write_u32_be(pb + 36, 0).unwrap();
        loaded.memory.write_bytes(pb + 40, &[0; 8]).unwrap();
        loaded.memory.write_bytes(pb + 72, &[0xcc; 12]).unwrap();
        loaded.memory.write_bytes(pb + 84, &[0; 16]).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::PBGetCatInfo;
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(loaded.memory.read_u8(pb + 30), Some(0x10));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 32),
            Some(0x0064_0078)
        );
        assert_eq!(
            loaded.memory.read_u32_be(pb + 36),
            Some(0x012c_01a4)
        );
        assert_eq!(loaded.memory.read_u16_be(pb + 40), Some(0x0010));
        let mut extended = [0; 16];
        loaded.memory.read_bytes_into(pb + 84, &mut extended).unwrap();
        let mut dates = [0; 12];
        loaded.memory.read_bytes_into(pb + 72, &mut dates).unwrap();
        assert_eq!(&dates, b"abcdefghijkl");
        assert_eq!(extended, [0xa5; 16]);
        assert_eq!(loaded.memory.read_u32_be(pb + 42), Some(0x002a_004b));
        assert_eq!(loaded.memory.read_u16_be(pb + 46), Some(3));
        let exports = loaded.take_dirty_vfs_directories();
        assert_eq!(exports.len(), 1);
        assert_eq!(exports[0].path, "System Folder/Preferences");
        assert_eq!(exports[0].file_type, PPC_DIRECTORY_FILE_TYPE);
        assert_eq!(exports[0].creator, PPC_DIRECTORY_CREATOR);
        assert_eq!(exports[0].finder_flags, 0x0010);
        assert!(loaded.take_dirty_vfs_directories().is_empty());
    }

    #[test]
    fn hle_import_runner_pb_set_cat_info_missing_target_returns_fnf() {
        let pef = synthetic_pef_with_import(b"PBSetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Missing Prefs");
        loaded.memory.write_u16_be(pb + 16, 0x3fff).unwrap();
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 0).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 32, u32::from_be_bytes(*b"TEXT"))
            .unwrap();
        loaded
            .memory
            .write_u32_be(pb + 36, u32::from_be_bytes(*b"ttxt"))
            .unwrap();
        loaded.memory.write_u16_be(pb + 40, 0x4000).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_FNF_ERR as u16));
    }

    #[test]
    fn hle_import_runner_pb_set_cat_info_prevalidates_result_writeback() {
        let pef = synthetic_pef_with_import(b"PBSetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(pb, vec![0; 17]);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            dirty: false,
        });
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.vfs_files[0].file_type, u32::from_be_bytes(*b"pref"));
        assert_eq!(loaded.vfs_files[0].creator, u32::from_be_bytes(*b"NanO"));
        assert_eq!(loaded.vfs_files[0].finder_flags, 0x0200);
        assert!(!loaded.vfs_files[0].dirty);
    }

    #[test]
    fn hle_import_runner_h_open_resolves_working_directory_refnum() {
        let pef = synthetic_pef_with_import(b"HOpen");
        let mut loaded = load_pef_application(&pef).unwrap();
        let app_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let wd_ref_num = 32;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: app_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Game Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, app_dir_id, app_dir_id + 1);
        loaded.working_directories.with_mut(|directories| {
            directories.insert(
                wd_ref_num,
                ProcessWorkingDirectory {
                    ref_num: wd_ref_num,
                    volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                    dir_id: app_dir_id,
                    proc_id: 0,
                },
            );
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Folder/High.Scores".to_string(),
            data: (b"scores".to_vec()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        let scratch = PPC_DATA_BASE + 0x1000;
        let ref_num_out_ptr = scratch + 64;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"High.Scores");
        loaded.cpu.gpr[3] = wd_ref_num as u16 as u32;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = ref_num_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(ref_num_out_ptr),
            Some(PPC_FIRST_FILE_REF_NUM as u16)
        );
        assert_eq!(loaded.files.len(), 1);
        assert_eq!(loaded.files[0].path, "Game Folder/High.Scores");
    }

    #[test]
    fn hle_import_runner_pb_open_sync_uses_current_working_directory() {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", "PBOpenSync"),
            PpcImportDispatcherTarget::PBOpen
        );
        let pef = synthetic_pef_with_import(b"PBOpenSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let app_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let wd_ref_num = 32;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: app_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Game Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, app_dir_id, app_dir_id + 1);
        loaded.working_directories.with_mut(|directories| {
            directories.insert(
                wd_ref_num,
                ProcessWorkingDirectory {
                    ref_num: wd_ref_num,
                    volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                    dir_id: app_dir_id,
                    proc_id: 0,
                },
            );
        });
        loaded
            .application_working_directory_ref_num
            .with_mut(|ref_num| *ref_num = wd_ref_num);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Folder/Scores".to_string(),
            data: (b"scores".to_vec()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 64;
        loaded.memory.add_region(pb, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Scores");
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded.memory.write_u16_be(pb + 22, 0).unwrap();
        loaded.memory.write_u16_be(pb + 24, 0xcafe).unwrap();
        loaded.memory.write_u8(pb + 27, 1).unwrap();
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_eq!(
            loaded.memory.read_u16_be(pb + 24),
            Some(PPC_FIRST_FILE_REF_NUM as u16)
        );
        assert_eq!(loaded.files.len(), 1);
        assert_eq!(loaded.files[0].path, "Game Folder/Scores");
    }

    #[test]
    fn pbh_open_deny_sync_reads_access_bits_from_io_deny_modes() {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBHOpenDenySync")).unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Document".to_string(),
            data: b"test".to_vec().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        let pb = PPC_DATA_BASE + 0x1000;
        let name = pb + 64;
        loaded.memory.add_region(pb, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, name, b"Document");
        loaded.memory.write_u32_be(pb + 18, name).unwrap();
        loaded.memory.write_u32_be(pb + 48, PPC_ROOT_DIR_ID).unwrap();
        loaded.memory.write_u16_be(pb + 26, 0x0023).unwrap();
        loaded.cpu.gpr[3] = pb;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PBHOpenDeny);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let ref_num = loaded.memory.read_u16_be(pb + 24).unwrap();
        assert!(loaded.writable_refnums.contains(&ref_num));
    }

    #[test]
    fn hle_import_runner_handles_fsp_open_df() {
        let pef = synthetic_pef_with_import(b"FSpOpenDF");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let ref_num_out_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            dirty: false,
        });
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1; // fsRdPerm
        loaded.cpu.gpr[5] = ref_num_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(ref_num_out_ptr),
            Some(PPC_FIRST_FILE_REF_NUM as u16)
        );
        assert_eq!(loaded.files.len(), 1);
        assert_eq!(loaded.files[0].ref_num, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(
            loaded.files[0].path,
            "System Folder/Preferences/Test App Prefs"
        );
        assert_eq!(loaded.vfs_files.len(), 1);
        assert_eq!(
            loaded.vfs_files[0].path,
            "System Folder/Preferences/Test App Prefs"
        );
        assert_eq!(loaded.vfs_files[0].data, b"prefs");
        assert!(!loaded.vfs_files[0].dirty);
        assert_eq!(loaded.next_file_ref_num, PPC_FIRST_FILE_REF_NUM + 1);
        assert!(!loaded
            .process_file_system
            .writable_refnums
            .contains(&(PPC_FIRST_FILE_REF_NUM as u16)));

        let count_ptr = scratch + 84;
        let buffer_ptr = scratch + 88;
        loaded.memory.write_u32_be(count_ptr, 1).unwrap();
        loaded.memory.write_u8(buffer_ptr, b'x').unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSWrite;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = count_ptr;
        loaded.cpu.gpr[5] = buffer_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_WR_PERM_ERR));
        assert_eq!(loaded.memory.read_u32_be(count_ptr), Some(1));
        assert_eq!(loaded.vfs_files[0].data, b"prefs");
    }

    #[test]
    fn hle_import_runner_fsp_open_df_does_not_search_the_volume_for_a_partial_path() {
        // :audio:song_pangea names a folder under the root that doesn't exist;
        // the file under Data is not found by searching the volume.
        let pef = synthetic_pef_with_import(b"FSpOpenDF");
        let mut loaded = load_pef_application(&pef).unwrap();
        let data_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let audio_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: data_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Data".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: audio_dir_id,
            parent_dir_id: data_dir_id,
            path: "Data/Audio".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, PPC_ROOT_DIR_ID, audio_dir_id + 1);
        let scratch = PPC_DATA_BASE + 0x1000;
        let ref_num_out_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_ROOT_DIR_ID,
            b":audio:song_pangea",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Data/Audio/Song_Pangea".to_string(),
            data: (b"aiff".to_vec()).into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"AIFF"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = ref_num_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert!(loaded.files.is_empty());
    }

    #[test]
    fn hle_import_runner_fsp_open_df_opens_the_named_file_not_a_namesake_elsewhere() {
        // The FSSpec names a file in the application folder; that file opens,
        // even when it is empty and a namesake elsewhere has data.
        let pef = synthetic_pef_with_import(b"FSpOpenDF");
        let mut loaded = load_pef_application(&pef).unwrap();
        let app_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
        let data_dir_id = PPC_FIRST_DYNAMIC_DIR_ID + 1;
        let mut directories = initial_ppc_vfs_directories();
        directories.push(PpcVfsDirectory {
            dir_id: app_dir_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Gridz Demo".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        directories.push(PpcVfsDirectory {
            dir_id: data_dir_id,
            parent_dir_id: app_dir_id,
            path: "Gridz Demo/Gridz Data".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.seed_vfs_directories(directories, app_dir_id, data_dir_id + 1);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Gridz Demo/Gridz Demo Bits".to_string(),
            data: (Vec::new()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Gridz Demo/Gridz Data/Gridz Demo Bits".to_string(),
            data: (b"packed-bits".to_vec()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        let scratch = PPC_DATA_BASE + 0x1000;
        let ref_num_out_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            app_dir_id,
            b"Gridz Demo Bits",
        );
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 3;
        loaded.cpu.gpr[5] = ref_num_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.files.len(), 1);
        assert_eq!(loaded.files[0].path, "Gridz Demo/Gridz Demo Bits");
    }

    #[test]
    fn hle_import_runner_fsp_open_df_missing_file_returns_fnf() {
        let pef = synthetic_pef_with_import(b"FSpOpenDF");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let ref_num_out_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Missing Prefs",
        );
        loaded.memory.write_u16_be(ref_num_out_ptr, 0xcafe).unwrap();
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = ref_num_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u16_be(ref_num_out_ptr), Some(0xcafe));
        assert!(loaded.files.is_empty());
        assert!(loaded.vfs_files.is_empty());
        assert_eq!(loaded.next_file_ref_num, PPC_FIRST_FILE_REF_NUM);
    }

    #[test]
    fn hle_import_runner_file_open_and_position_outputs_are_all_or_nothing() {
        let pef = synthetic_pef_with_import(b"FSpOpenDF");
        let mut loaded = load_pef_application(&pef).unwrap();
        let spec_ptr = PPC_DATA_BASE + 0x1000;
        let ref_num_out_ptr = PPC_DATA_BASE + 0x1100;
        loaded.memory.add_region(spec_ptr, vec![0; 70]);
        loaded.memory.add_region(ref_num_out_ptr, vec![0xee; 1]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = ref_num_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u8(ref_num_out_ptr), Some(0xee));
        assert!(loaded.files.is_empty());
        assert!(loaded.vfs_files.is_empty());
        assert_eq!(loaded.next_file_ref_num, PPC_FIRST_FILE_REF_NUM);

        let pef = synthetic_pef_with_import(b"GetEOF");
        let mut loaded = load_pef_application(&pef).unwrap();
        let out_ptr = PPC_DATA_BASE + 0x1200;
        loaded.memory.add_region(out_ptr, vec![0xab; 2]);
        loaded.push_test_open_file(PpcFileRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            position: 3,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u16_be(out_ptr), Some(0xabab));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetFPos;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u16_be(out_ptr), Some(0xabab));
        assert_eq!(loaded.files[0].position, 3);
    }

    #[test]
    fn hle_import_runner_gets_and_sets_ppc_finder_info_for_data_fork() {
        let pef = synthetic_pef_with_import(b"FSpGetFInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let finfo_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"old".to_vec()).into(),
            creator: u32::from_be_bytes(*b"NanO"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            dirty: false,
        });
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = finfo_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(finfo_ptr),
            Some(u32::from_be_bytes(*b"pref"))
        );
        assert_eq!(
            loaded.memory.read_u32_be(finfo_ptr + 4),
            Some(u32::from_be_bytes(*b"NanO"))
        );
        assert_eq!(loaded.memory.read_u16_be(finfo_ptr + 8), Some(0x0200));

        loaded
            .memory
            .write_u32_be(finfo_ptr, u32::from_be_bytes(*b"TEXT"))
            .unwrap();
        loaded
            .memory
            .write_u32_be(finfo_ptr + 4, u32::from_be_bytes(*b"ttxt"))
            .unwrap();
        loaded.memory.write_u16_be(finfo_ptr + 8, 0x4000).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpSetFInfo;
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = finfo_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.vfs_files[0].file_type, u32::from_be_bytes(*b"TEXT"));
        assert_eq!(loaded.vfs_files[0].creator, u32::from_be_bytes(*b"ttxt"));
        assert_eq!(loaded.vfs_files[0].finder_flags, 0x4000);
        assert!(loaded.vfs_files[0].dirty);
        let exports = loaded.take_dirty_vfs_files();
        assert_eq!(exports.len(), 1);
        assert_eq!(exports[0].file_type, u32::from_be_bytes(*b"TEXT"));
        assert_eq!(exports[0].creator, u32::from_be_bytes(*b"ttxt"));
        assert_eq!(exports[0].finder_flags, 0x4000);
    }

    #[test]
    fn hle_import_runner_gets_and_sets_ppc_finder_info_for_directory() {
        let pef = synthetic_pef_with_import(b"FSpGetFInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let finfo_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_SYSTEM_FOLDER_DIR_ID,
            b"Preferences",
        );
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = finfo_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(finfo_ptr),
            Some(PPC_DIRECTORY_FILE_TYPE)
        );
        assert_eq!(
            loaded.memory.read_u32_be(finfo_ptr + 4),
            Some(PPC_DIRECTORY_CREATOR)
        );
        assert_eq!(loaded.memory.read_u16_be(finfo_ptr + 8), Some(0));

        loaded
            .memory
            .write_u32_be(finfo_ptr, u32::from_be_bytes(*b"dir "))
            .unwrap();
        loaded
            .memory
            .write_u32_be(finfo_ptr + 4, u32::from_be_bytes(*b"Nano"))
            .unwrap();
        loaded.memory.write_u16_be(finfo_ptr + 8, 0x0080).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpSetFInfo;
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = finfo_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let directory = loaded
            .vfs_directories
            .iter()
            .find(|directory| directory.path == "System Folder/Preferences")
            .unwrap();
        assert_eq!(directory.file_type, u32::from_be_bytes(*b"dir "));
        assert_eq!(directory.creator, u32::from_be_bytes(*b"Nano"));
        assert_eq!(directory.finder_flags, 0x0080);
        assert!(directory.dirty);

        loaded.memory.write_u32_be(finfo_ptr, 0).unwrap();
        loaded.memory.write_u32_be(finfo_ptr + 4, 0).unwrap();
        loaded.memory.write_u16_be(finfo_ptr + 8, 0).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpGetFInfo;
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = finfo_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u32_be(finfo_ptr),
            Some(u32::from_be_bytes(*b"dir "))
        );
        assert_eq!(
            loaded.memory.read_u32_be(finfo_ptr + 4),
            Some(u32::from_be_bytes(*b"Nano"))
        );
        assert_eq!(loaded.memory.read_u16_be(finfo_ptr + 8), Some(0x0080));
        let exports = loaded.take_dirty_vfs_directories();
        assert_eq!(exports.len(), 1);
        assert_eq!(exports[0].path, "System Folder/Preferences");
        assert_eq!(exports[0].file_type, u32::from_be_bytes(*b"dir "));
        assert_eq!(exports[0].creator, u32::from_be_bytes(*b"Nano"));
        assert_eq!(exports[0].finder_flags, 0x0080);
    }

    #[test]
    fn hle_import_runner_sets_ppc_finder_info_for_path_backed_resource_file() {
        let pef = synthetic_pef_with_import(b"FSpSetFInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let finfo_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App HighScores",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            data: (Vec::new()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            res_type: u32::from_be_bytes(*b"pref"),
            res_id: 200,
            name: b"Scores".to_vec(),
            data: b"score".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded
            .memory
            .write_u32_be(finfo_ptr, u32::from_be_bytes(*b"pref"))
            .unwrap();
        loaded
            .memory
            .write_u32_be(finfo_ptr + 4, u32::from_be_bytes(*b"NanO"))
            .unwrap();
        loaded.memory.write_u16_be(finfo_ptr + 8, 0x0400).unwrap();
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = finfo_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.vfs_files[0].file_type, u32::from_be_bytes(*b"pref"));
        assert_eq!(loaded.vfs_files[0].creator, u32::from_be_bytes(*b"NanO"));
        assert_eq!(loaded.vfs_files[0].finder_flags, 0x0400);
        assert!(loaded.vfs_files[0].dirty);
        assert_eq!(
            loaded.vfs_resource_files[0].file_type,
            u32::from_be_bytes(*b"pref")
        );
        assert_eq!(
            loaded.vfs_resource_files[0].creator,
            u32::from_be_bytes(*b"NanO")
        );
        assert_eq!(loaded.vfs_resource_files[0].finder_flags, 0x0400);
        assert!(loaded.vfs_resource_files[0].dirty);
        assert_eq!(loaded.take_dirty_vfs_files()[0].finder_flags, 0x0400);
        assert_eq!(
            loaded.take_dirty_vfs_resource_forks()[0].finder_flags,
            0x0400
        );
    }

    #[test]
    fn hle_import_runner_fsp_get_finfo_missing_file_returns_fnf() {
        let pef = synthetic_pef_with_import(b"FSpGetFInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let finfo_ptr = scratch + 80;
        loaded.memory.add_region(scratch, vec![0xff; 128]);
        write_ppc_fsspec(
            &mut loaded.memory,
            scratch,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Missing Prefs",
        );
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = finfo_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
        assert_eq!(loaded.memory.read_u32_be(finfo_ptr), Some(0));
        assert_eq!(loaded.memory.read_u32_be(finfo_ptr + 4), Some(0));
        assert_eq!(loaded.memory.read_u16_be(finfo_ptr + 8), Some(0));
    }

    #[test]
    fn hle_import_runner_handles_fsp_open_res_file() {
        let pef = synthetic_pef_with_import(b"FSpOpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let spec_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(spec_ptr, vec![0; 70]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (Vec::new()).into(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.set_test_resource_error(PPC_RES_NOT_FOUND_ERR);
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 1; // fsRdPerm

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FIRST_FILE_REF_NUM));
        assert_eq!(*loaded.process_file_system.current_resource_file, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.resource_files.len(), 1);
        assert_eq!(
            loaded.resource_files[0].path,
            "System Folder/Preferences/Test App Prefs"
        );
        assert_eq!(loaded.vfs_resource_files.len(), 1);
        assert_eq!(loaded.next_file_ref_num, PPC_FIRST_FILE_REF_NUM + 1);
    }

    #[test]
    fn open_res_file_full_path_strips_the_boot_volume_among_duplicates() {
        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"MacintoshHD:A:RSRC:ITEM.RSL");
        for path in ["A/RSRC/item.rsl", "B/RSRC/item.rsl"] {
            loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
                path: path.to_string(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                resource_len: 0,
                raw_data: None,
                map_attrs: 0,
                dirty: false,
            });
        }
        loaded.cpu.gpr[3] = name_ptr;

        loaded.run_with_hle_imports(64);

        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.resource_files[0].path, "A/RSRC/item.rsl");
    }

    #[test]
    fn pb_open_wd_resolves_the_directory_named_by_io_name_ptr() {
        let pef = synthetic_pef_with_import(b"PBOpenWDSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"System Folder");
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded.memory.write_u32_be(pb + 48, PPC_ROOT_DIR_ID).unwrap();
        loaded.cpu.gpr[3] = pb;

        loaded.run_with_hle_imports(64);

        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
        assert_ne!(loaded.memory.read_u32_be(pb + 48), Some(PPC_ROOT_DIR_ID));

        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Missing");
        loaded.memory.write_u32_be(pb + 48, PPC_ROOT_DIR_ID).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = loaded.halt_pc;
        loaded.cpu.gpr[3] = pb;

        loaded.run_with_hle_imports(64);

        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_DIR_NF_ERR as u16));
    }

    #[test]
    fn pb_open_wd_resolves_vref_zero_to_the_hset_vol_default_directory() {
        // Bubble Trouble HSetVols into its music folder, then calls PBOpenWD
        // with ioVRefNum 0, ioWDDirID 0, and ioNamePtr ":" to obtain a
        // working directory for that folder.
        let pef = synthetic_pef_with_import(b"PBOpenWDSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let default_wd = 77;
        loaded.working_directories.with_mut(|directories| {
            directories.insert(
                default_wd,
                ProcessWorkingDirectory {
                    ref_num: default_wd,
                    volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                    dir_id: PPC_PREFERENCES_DIR_ID,
                    proc_id: 0,
                },
            );
        });
        loaded
            .application_working_directory_ref_num
            .with_mut(|ref_num| *ref_num = default_wd);
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);

        for name in [&b":"[..], &b""[..]] {
            write_ppc_pstring(&mut loaded.memory, name_ptr, name);
            loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
            loaded.memory.write_u16_be(pb + 22, 0).unwrap();
            loaded.memory.write_u32_be(pb + 48, 0).unwrap();
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = loaded.halt_pc;
            loaded.cpu.gpr[3] = pb;

            loaded.run_with_hle_imports(64);

            assert_eq!(
                loaded.memory.read_u16_be(pb + 16),
                Some(PPC_NO_ERR as u16),
                "name {name:?}"
            );
            assert_eq!(
                loaded.memory.read_u32_be(pb + 48),
                Some(PPC_PREFERENCES_DIR_ID),
                "name {name:?}"
            );
            assert_eq!(
                loaded.memory.read_u16_be(pb + 32),
                Some(PPC_BOOT_VOLUME_REF_NUM as u16),
                "name {name:?}"
            );
        }
    }

    #[test]
    fn hle_import_runner_open_res_file_opens_in_the_default_directory() {
        // OpenResFile opens the named file "in the application's default
        // directory" (Inside Macintosh: More Macintosh Toolbox (1993),
        // p. 1-66); a reopen returns the same reference.
        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        // CurDirStore is the default directory every call reads back.
        loaded
            .memory
            .write_u32_be(crate::memory::globals::addr::CUR_DIR_STORE, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded
            .default_dir_id
            .with_mut(|default_dir_id| *default_dir_id = PPC_PREFERENCES_DIR_ID);
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Test App Prefs");
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (Vec::new()).into(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_FIRST_FILE_REF_NUM as u16 as u32);
        assert_eq!(*loaded.process_file_system.current_resource_file, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.resource_files.len(), 1);
        assert_eq!(
            loaded.resource_files[0].path,
            "System Folder/Preferences/Test App Prefs"
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_FIRST_FILE_REF_NUM as u16 as u32);
        assert_eq!(loaded.resource_files.len(), 1);
    }

    #[test]
    fn hle_import_runner_open_res_file_ignores_a_namesake_outside_the_default_directory() {
        // OpenResFile looks only in the default directory (More Macintosh
        // Toolbox, p. 1-66). An application that keeps its art in a folder
        // makes that folder the default first; a file of the same name
        // elsewhere on the volume is never chosen, and without the folder
        // selected the open fails.
        for (default_folder, expected) in [
            (Some("Demo Install/Game Folder/Game Data/Graphics"), Some(1usize)),
            (None, None),
        ] {
            let pef = synthetic_pef_with_import(b"OpenResFile");
            let mut loaded = load_pef_application(&pef).unwrap();
            let name_ptr = PPC_DATA_BASE + 0x1000;
            loaded.memory.add_region(name_ptr, vec![0; 64]);
            write_ppc_pstring(&mut loaded.memory, name_ptr, b"Board.Map");
            let paths = [
                "Full Install/Game Data/Graphics/Board.Map",
                "Demo Install/Game Folder/Game Data/Graphics/Board.Map",
            ];
            let mut directories = initial_ppc_vfs_directories();
            let mut next_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
            for path in paths {
                let mut parent = PPC_ROOT_DIR_ID;
                let mut prefix = String::new();
                let components: Vec<_> = path.split('/').collect();
                for component in &components[..components.len() - 1] {
                    if !prefix.is_empty() {
                        prefix.push('/');
                    }
                    prefix.push_str(component);
                    if let Some(existing) = directories.iter().find(|dir| dir.path == prefix) {
                        parent = existing.dir_id;
                        continue;
                    }
                    directories.push(PpcVfsDirectory {
                        dir_id: next_dir_id,
                        parent_dir_id: parent,
                        path: prefix.clone(),
                        creator: PPC_DIRECTORY_CREATOR,
                        file_type: PPC_DIRECTORY_FILE_TYPE,
                        finder_flags: 0,
                        dirty: false,
                    });
                    parent = next_dir_id;
                    next_dir_id += 1;
                }
                loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
                    path: path.to_string(),
                    creator: u32::from_be_bytes(*b"BABL"),
                    file_type: u32::from_be_bytes(*b"PICT"),
                    finder_flags: 0,
                    resource_len: 0,
                    raw_data: None,
                    map_attrs: 0,
                    dirty: false,
                });
            }
            let default_dir_id = default_folder
                .and_then(|folder| directories.iter().find(|dir| dir.path == folder))
                .map_or(PPC_ROOT_DIR_ID, |dir| dir.dir_id);
            loaded.seed_vfs_directories(directories, default_dir_id, next_dir_id);
            loaded
                .memory
                .write_u32_be(crate::memory::globals::addr::CUR_DIR_STORE, default_dir_id)
                .unwrap();
            loaded.cpu.gpr[3] = name_ptr;

            let probe = loaded.run_with_hle_imports(64);

            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            match expected {
                Some(index) => {
                    assert_eq!(loaded.cpu.gpr[3], PPC_FIRST_FILE_REF_NUM as u16 as u32);
                    assert_eq!(loaded.resource_files.len(), 1);
                    assert_eq!(loaded.resource_files[0].path, paths[index]);
                }
                None => {
                    assert_eq!(loaded.cpu.gpr[3], u32::from(u16::MAX));
                    assert!(loaded.resource_files.is_empty());
                }
            }
        }
    }

    #[test]
    fn hle_import_runner_open_res_file_materializes_unique_named_archive_resource() {
        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            b":Game Data:Graphics:Common:ColorSwatches.PICR",
        );
        let raw_fork = serialize_resource_fork(&[
            ResourceForkEntry {
                res_type: *b"#Img",
                id: 31999,
                name: b"ColorSwatches.PICR".to_vec(),
                data: b"image-metadata".to_vec(),
                attrs: 0,
            },
            ResourceForkEntry {
                res_type: *b"PICT",
                id: 32000,
                name: b"ColorSwatches.PICR".to_vec(),
                data: b"packed-picture".to_vec(),
                attrs: 0x20,
            },
        ])
        .unwrap();
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_FIRST_FILE_REF_NUM as u16 as u32);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.resource_files.len(), 1);
        assert_eq!(
            loaded.resource_files[0].path,
            "Game Data/Graphics/Common/ColorSwatches.PICR"
        );
        assert_eq!(loaded.process_file_system.vfs_resources.len(), 2);
        assert_eq!(
            loaded.process_file_system.vfs_resources[0].path,
            "Game Data/Graphics/Common/ColorSwatches.PICR"
        );
        assert_eq!(
            loaded.process_file_system.vfs_resources[0].res_type,
            u32::from_be_bytes(*b"#Img")
        );
        assert_eq!(loaded.process_file_system.vfs_resources[0].res_id, 31999);
        assert_eq!(loaded.process_file_system.vfs_resources[0].data, b"image-metadata");
        assert_eq!(
            loaded.process_file_system.vfs_resources[1].path,
            "Game Data/Graphics/Common/ColorSwatches.PICR"
        );
        assert_eq!(
            loaded.process_file_system.vfs_resources[1].res_type,
            u32::from_be_bytes(*b"PICT")
        );
        assert_eq!(loaded.process_file_system.vfs_resources[1].res_id, 32000);
        assert_eq!(loaded.process_file_system.vfs_resources[1].data, b"packed-picture");
    }

    #[test]
    fn hle_import_runner_open_res_file_materializes_quilt_qdir_entries() {
        fn qdir_record(
            res_type: &[u8; 4],
            id: u32,
            len: u32,
            offset: u32,
            name: &[u8],
        ) -> [u8; 60] {
            let mut record = [0u8; 60];
            record[0..4].copy_from_slice(res_type);
            record[4..8].copy_from_slice(&id.to_be_bytes());
            record[8..12].copy_from_slice(&len.to_be_bytes());
            record[12..16].copy_from_slice(&offset.to_be_bytes());
            record[24..26].copy_from_slice(&1u16.to_be_bytes());
            record[26..28].copy_from_slice(&(name.len() as u16).to_be_bytes());
            record[28..28 + name.len()].copy_from_slice(name);
            record
        }

        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            b":Game Data:Graphics:Common:ColorSwatches.PICR",
        );
        let mut data = vec![0u8; 128];
        data[16..21].copy_from_slice(b"#data");
        data[64..72].copy_from_slice(b"pictdata");
        let name = b"ColorSwatches.PICR";
        let mut qdir = Vec::new();
        qdir.extend_from_slice(&qdir_record(b"#Img", 1000, 5, 16, name));
        qdir.extend_from_slice(&qdir_record(b"PICT", 1000, 8, 64, name));
        let raw_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir,
            attrs: 0,
        }])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            data: data.into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_FIRST_FILE_REF_NUM as u16 as u32);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.resource_files.len(), 1);
        assert_eq!(
            loaded.resource_files[0].path,
            "Game Data/Graphics/Common/ColorSwatches.PICR"
        );
        assert_eq!(loaded.process_file_system.vfs_resources.len(), 2);
        assert_eq!(
            loaded.process_file_system.vfs_resources[0].res_type,
            u32::from_be_bytes(*b"#Img")
        );
        assert_eq!(loaded.process_file_system.vfs_resources[0].data, b"#data");
        assert_eq!(
            loaded.process_file_system.vfs_resources[1].res_type,
            u32::from_be_bytes(*b"PICT")
        );
        assert_eq!(loaded.process_file_system.vfs_resources[1].data, b"pictdata");
    }

    #[test]
    fn prepare_vfs_resource_forks_for_native_export_combines_base_and_quilt_resources() {
        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let mut bits = vec![0u8; 64];
        bits[16..21].copy_from_slice(b"state");

        let mut qdir = [0u8; 60];
        qdir[0..4].copy_from_slice(b"Stbl");
        qdir[4..8].copy_from_slice(&1003u32.to_be_bytes());
        qdir[8..12].copy_from_slice(&5u32.to_be_bytes());
        qdir[12..16].copy_from_slice(&16u32.to_be_bytes());
        qdir[24..26].copy_from_slice(&1u16.to_be_bytes());
        qdir[26..28].copy_from_slice(&12u16.to_be_bytes());
        qdir[28..40].copy_from_slice(b"Game Control");
        let bits_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir.to_vec(),
            attrs: 0,
        }])
        .unwrap();
        let target_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"PICT",
            id: 1000,
            name: b"Game Control 2".to_vec(),
            data: b"picture".to_vec(),
            attrs: 0,
        }])
        .unwrap();

        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Gridz Data/Gridz Demo Bits".to_string(),
            data: (bits).into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Gridz Data/Gridz Demo Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: bits_fork.len() as u32,
            raw_data: Some(bits_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Gridz Data/Control Files/Game Control 2".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"ctrl"),
            finder_flags: 0,
            resource_len: target_fork.len() as u32,
            raw_data: Some(target_fork.into()),
            map_attrs: 0,
            dirty: false,
        });

        assert_eq!(loaded.prepare_vfs_resource_forks_for_native_export(), 2);
        let exports = loaded.take_dirty_vfs_resource_forks();
        let target_export = exports
            .iter()
            .find(|export| export.path == "Gridz Data/Control Files/Game Control 2")
            .unwrap();
        let fork = ResourceFork::parse(&target_export.data).unwrap();
        assert_eq!(fork.get(*b"PICT", 1000).unwrap().data, b"picture");
        assert_eq!(fork.get(*b"Stbl", 1003).unwrap().data, b"state");
    }

    #[test]
    fn hle_import_runner_open_res_file_keeps_path_qualified_quilt_lookup() {
        fn qdir_record(
            res_type: &[u8; 4],
            id: u32,
            len: u32,
            offset: u32,
            name: &[u8],
        ) -> [u8; 60] {
            let mut record = [0u8; 60];
            record[0..4].copy_from_slice(res_type);
            record[4..8].copy_from_slice(&id.to_be_bytes());
            record[8..12].copy_from_slice(&len.to_be_bytes());
            record[12..16].copy_from_slice(&offset.to_be_bytes());
            record[24..26].copy_from_slice(&1u16.to_be_bytes());
            record[26..28].copy_from_slice(&(name.len() as u16).to_be_bytes());
            record[28..28 + name.len()].copy_from_slice(name);
            record
        }

        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            b":Game Data:Graphics:Common:Options Button Control",
        );
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Control Files/Options Button Control".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"ctrl"),
            finder_flags: 0,
            resource_len: 4,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "Game Data/Control Files/Options Button Control".to_string(),
            res_type: u32::from_be_bytes(*b"Alst"),
            res_id: 1000,
            name: b"Options Button Control".to_vec(),
            data: b"control".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        let mut data = vec![0u8; 128];
        data[16..21].copy_from_slice(b"#data");
        data[64..72].copy_from_slice(b"pictdata");
        let name = b"Options Button Control";
        let mut qdir = Vec::new();
        qdir.extend_from_slice(&qdir_record(b"#Img", 1000, 5, 16, name));
        qdir.extend_from_slice(&qdir_record(b"PICT", 1000, 8, 64, name));
        let raw_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir,
            attrs: 0,
        }])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            data: data.into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.resource_files.len(), 1);
        assert_eq!(
            loaded.resource_files[0].path,
            "Game Data/Graphics/Common/Options Button Control"
        );
        assert!(loaded.process_file_system.vfs_resources.iter().any(|resource| {
            resource.path == "Game Data/Graphics/Common/Options Button Control"
                && resource.res_type == u32::from_be_bytes(*b"PICT")
                && resource.data == b"pictdata"
        }));
    }

    #[test]
    fn hle_import_runner_open_res_file_adds_quilt_anam_picture_resources() {
        fn qdir_record(
            res_type: &[u8; 4],
            id: u32,
            len: u32,
            offset: u32,
            name: &[u8],
        ) -> [u8; 60] {
            let mut record = [0u8; 60];
            record[0..4].copy_from_slice(res_type);
            record[4..8].copy_from_slice(&id.to_be_bytes());
            record[8..12].copy_from_slice(&len.to_be_bytes());
            record[12..16].copy_from_slice(&offset.to_be_bytes());
            record[24..26].copy_from_slice(&1u16.to_be_bytes());
            record[26..28].copy_from_slice(&(name.len() as u16).to_be_bytes());
            record[28..28 + name.len()].copy_from_slice(name);
            record
        }

        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            b":Game Data:Graphics:Common:Options Button Control",
        );
        let control_name = b"Options Button Control";
        let picture_name = b"MMOptions Button.PICR";
        let mut data = vec![0u8; 128];
        data[8..15].copy_from_slice(b"control");
        data[16..39].copy_from_slice(b"MMOptions Button.PICR\0x");
        data[48..53].copy_from_slice(b"#data");
        data[64..72].copy_from_slice(b"pictdata");
        let mut qdir = Vec::new();
        qdir.extend_from_slice(&qdir_record(b"Alst", 1000, 7, 8, control_name));
        qdir.extend_from_slice(&qdir_record(b"ANAM", 1000, 23, 16, control_name));
        qdir.extend_from_slice(&qdir_record(b"#Img", 1000, 5, 48, picture_name));
        qdir.extend_from_slice(&qdir_record(b"PICT", 1000, 8, 64, picture_name));
        let raw_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir,
            attrs: 0,
        }])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            data: data.into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.resource_files.len(), 1);
        assert_eq!(
            loaded.resource_files[0].path,
            "Game Data/Graphics/Common/Options Button Control"
        );
        assert!(loaded.process_file_system.vfs_resources.iter().any(|resource| {
            resource.path == "Game Data/Graphics/Common/Options Button Control"
                && resource.res_type == u32::from_be_bytes(*b"Alst")
                && resource.data == b"control"
        }));
        assert!(loaded.process_file_system.vfs_resources.iter().any(|resource| {
            resource.path == "Game Data/Graphics/Common/Options Button Control"
                && resource.res_type == u32::from_be_bytes(*b"PICT")
                && resource.data == b"pictdata"
        }));
    }

    #[test]
    fn hle_import_runner_open_res_file_uses_quilt_when_named_matches_are_ambiguous() {
        fn qdir_record(
            res_type: &[u8; 4],
            id: u32,
            len: u32,
            offset: u32,
            name: &[u8],
        ) -> [u8; 60] {
            let mut record = [0u8; 60];
            record[0..4].copy_from_slice(res_type);
            record[4..8].copy_from_slice(&id.to_be_bytes());
            record[8..12].copy_from_slice(&len.to_be_bytes());
            record[12..16].copy_from_slice(&offset.to_be_bytes());
            record[24..26].copy_from_slice(&1u16.to_be_bytes());
            record[26..28].copy_from_slice(&(name.len() as u16).to_be_bytes());
            record[28..28 + name.len()].copy_from_slice(name);
            record
        }

        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            b":Game Data:Control Files:Options Button Control",
        );
        let ambiguous = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"STR#",
            id: 1000,
            name: b"Options Button Control".to_vec(),
            data: b"wrong".to_vec(),
            attrs: 0,
        }])
        .unwrap();
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Other One".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: ambiguous.len() as u32,
            raw_data: Some(ambiguous.clone().into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Other Two".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: ambiguous.len() as u32,
            raw_data: Some(ambiguous.into()),
            map_attrs: 0,
            dirty: false,
        });
        let control_name = b"Options Button Control";
        let mut data = vec![0u8; 64];
        data[8..15].copy_from_slice(b"control");
        let raw_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir_record(b"Alst", 1000, 7, 8, control_name).to_vec(),
            attrs: 0,
        }])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            data: data.into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            loaded.resource_files[0].path,
            "Game Data/Control Files/Options Button Control"
        );
        assert!(loaded.process_file_system.vfs_resources.iter().any(|resource| {
            resource.path == "Game Data/Control Files/Options Button Control"
                && resource.res_type == u32::from_be_bytes(*b"Alst")
                && resource.data == b"control"
        }));
    }

    #[test]
    fn hle_import_runner_open_res_file_splits_compact_quilt_frames() {
        fn qdir_record(
            res_type: &[u8; 4],
            id: u32,
            len: u32,
            offset: u32,
            name: &[u8],
        ) -> [u8; 60] {
            let mut record = [0u8; 60];
            record[0..4].copy_from_slice(res_type);
            record[4..8].copy_from_slice(&id.to_be_bytes());
            record[8..12].copy_from_slice(&len.to_be_bytes());
            record[12..16].copy_from_slice(&offset.to_be_bytes());
            record[24..26].copy_from_slice(&1u16.to_be_bytes());
            record[26..28].copy_from_slice(&(name.len() as u16).to_be_bytes());
            record[28..28 + name.len()].copy_from_slice(name);
            record
        }

        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b":Game Data:Sprite.PICR");
        let mut data = vec![0u8; 128];
        data[8..26].copy_from_slice(&[0, 1, 0, 1, 0, 1, 0, 2, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0]);
        data[32..48].copy_from_slice(&[0, 0, 0, 0, 0, 4, 0, 4, 0, 0, 0, 0, 0, 4, 0, 4]);
        data[64..72].copy_from_slice(b"aaaabbbb");
        let name = b"Sprite.PICR";
        let mut qdir = Vec::new();
        qdir.extend_from_slice(&qdir_record(b"#Img", 1000, 18, 8, name));
        qdir.extend_from_slice(&qdir_record(b"frms", 1000, 16, 32, name));
        qdir.extend_from_slice(&qdir_record(b"PICT", 1000, 8, 64, name));
        let raw_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir,
            attrs: 0,
        }])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            data: data.into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_FIRST_FILE_REF_NUM as u16 as u32);
        let pict_type = u32::from_be_bytes(*b"PICT");
        let picts = loaded
            .vfs_resources
            .iter()
            .filter(|resource| resource.res_type == pict_type)
            .collect::<Vec<_>>();
        assert_eq!(picts.len(), 2);
        assert_eq!(picts[0].res_id, 1000);
        assert_eq!(u16::from_be_bytes([picts[0].data[0], picts[0].data[1]]), 28);
        assert_eq!(&picts[0].data[2..10], &[0, 0, 0, 0, 0, 4, 0, 4]);
        assert_eq!(&picts[0].data[10..24], &[0; 14]);
        assert_eq!(&picts[0].data[24..], b"aaaa");
        assert_eq!(picts[1].res_id, 1001);
        assert_eq!(u16::from_be_bytes([picts[1].data[0], picts[1].data[1]]), 28);
        assert_eq!(&picts[1].data[2..10], &[0, 0, 0, 0, 0, 4, 0, 4]);
        assert_eq!(&picts[1].data[10..24], &[0; 14]);
        assert_eq!(&picts[1].data[24..], b"bbbb");
    }

    #[test]
    fn hle_import_runner_open_res_file_infers_compact_quilt_frames_from_payload_pair() {
        fn qdir_record(
            res_type: &[u8; 4],
            id: u32,
            len: u32,
            offset: u32,
            name: &[u8],
        ) -> [u8; 60] {
            let mut record = [0u8; 60];
            record[0..4].copy_from_slice(res_type);
            record[4..8].copy_from_slice(&id.to_be_bytes());
            record[8..12].copy_from_slice(&len.to_be_bytes());
            record[12..16].copy_from_slice(&offset.to_be_bytes());
            record[24..26].copy_from_slice(&1u16.to_be_bytes());
            record[26..28].copy_from_slice(&(name.len() as u16).to_be_bytes());
            record[28..28 + name.len()].copy_from_slice(name);
            record
        }

        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            b":Game Data:Graphics:Common:ColorSwatches.PICR",
        );

        let frame_count = 30usize;
        let mut data = vec![0u8; 16 + 18 + frame_count * 8 + frame_count * 23040];
        let img_offset = 16;
        let mut img_header = [0u8; 18];
        img_header[..7].copy_from_slice(b"r1.PICR");
        data[img_offset..img_offset + 18].copy_from_slice(&img_header);
        let frms_offset = img_offset + 18;
        let pict_offset = frms_offset + frame_count * 8;
        for frame in 0..frame_count {
            let frame_base = frms_offset + frame * 8;
            let top = (frame as i16) * 2;
            let bottom = top + 2;
            data[frame_base..frame_base + 8].copy_from_slice(&[
                0,
                top as u8,
                0,
                0,
                0,
                bottom as u8,
                0,
                0,
            ]);
            let pict_base = pict_offset + frame * 23040;
            data[pict_base..pict_base + 2].copy_from_slice(&(23040u16).to_be_bytes());
            data[pict_base + 2..pict_base + 24].fill(frame as u8);
        }

        let mut qdir = Vec::new();
        qdir.extend_from_slice(&qdir_record(
            b"#Img",
            1000,
            18,
            img_offset as u32,
            b"ColorSwatches.PICR",
        ));
        qdir.extend_from_slice(&qdir_record(
            b"frms",
            1000,
            (frame_count * 8) as u32,
            frms_offset as u32,
            b"ColorSwatches.PICR",
        ));
        qdir.extend_from_slice(&qdir_record(
            b"PICT",
            1000,
            (frame_count * 23040) as u32,
            pict_offset as u32,
            b"ColorSwatches.PICR",
        ));
        let raw_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir,
            attrs: 0,
        }])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            data: data.into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_FIRST_FILE_REF_NUM as u16 as u32);
        let pict_type = u32::from_be_bytes(*b"PICT");
        let picts = loaded
            .vfs_resources
            .iter()
            .filter(|resource| resource.res_type == pict_type)
            .collect::<Vec<_>>();
        assert_eq!(picts.len(), frame_count);
        assert_eq!(picts[0].res_id, 1000);
        assert_eq!(
            picts[frame_count - 1].res_id,
            1000 + (frame_count as i16 - 1)
        );
    }

    #[test]
    fn hle_import_runner_open_res_file_infers_compact_quilt_frames_without_img_header() {
        fn qdir_record(
            res_type: &[u8; 4],
            id: u32,
            len: u32,
            offset: u32,
            name: &[u8],
        ) -> [u8; 60] {
            let mut record = [0u8; 60];
            record[0..4].copy_from_slice(res_type);
            record[4..8].copy_from_slice(&id.to_be_bytes());
            record[8..12].copy_from_slice(&len.to_be_bytes());
            record[12..16].copy_from_slice(&offset.to_be_bytes());
            record[24..26].copy_from_slice(&1u16.to_be_bytes());
            record[26..28].copy_from_slice(&(name.len() as u16).to_be_bytes());
            record[28..28 + name.len()].copy_from_slice(name);
            record
        }

        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b":Game Data:BaseGuage.PICR");

        let frame_count = 5usize;
        let height = 16usize;
        let width = 76usize;
        let row_bytes = 80usize;
        let frms_offset = 16;
        let pict_offset = frms_offset + frame_count * 8;
        let mut data = vec![0u8; pict_offset + frame_count * height * row_bytes];
        for frame in 0..frame_count {
            let frame_base = frms_offset + frame * 8;
            data[frame_base..frame_base + 8]
                .copy_from_slice(&[0, 0, 0, 0, 0, height as u8, 0, width as u8]);
            let pict_base = pict_offset + frame * height * row_bytes;
            for row in 0..height {
                let row_start = pict_base + row * row_bytes;
                data[row_start..row_start + width]
                    .fill((frame * height + row + 1) as u8);
                data[row_start + width..row_start + row_bytes].fill(0xa0 + frame as u8);
            }
            data[pict_base] = 0;
        }

        let mut qdir = Vec::new();
        qdir.extend_from_slice(&qdir_record(
            b"frms",
            1000,
            (frame_count * 8) as u32,
            frms_offset as u32,
            b"BaseGuage.PICR",
        ));
        qdir.extend_from_slice(&qdir_record(
            b"PICT",
            1000,
            (frame_count * height * row_bytes) as u32,
            pict_offset as u32,
            b"BaseGuage.PICR",
        ));
        let raw_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir,
            attrs: 0,
        }])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            data: data.into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_FIRST_FILE_REF_NUM as u16 as u32);
        let pixels = loaded.heap_cursor().saturating_add(0x10000);
        let pict_type = u32::from_be_bytes(*b"PICT");
        let picts = loaded
            .vfs_resources
            .iter()
            .filter(|resource| resource.res_type == pict_type)
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!(picts.len(), frame_count);
        let frame_rects = loaded
            .vfs_resources
            .iter()
            .filter(|resource| resource.res_type == u32::from_be_bytes(*b"frms"))
            .collect::<Vec<_>>();
        assert_eq!(frame_rects.len(), frame_count);
        for (frame, frame_rect) in frame_rects.into_iter().enumerate() {
            assert_eq!(frame_rect.res_id, 1000 + frame as i16);
            assert_eq!(
                frame_rect.data,
                [0, 0, 0, 0, 0, height as u8, 0, width as u8]
            );
        }
        for (frame, pict) in picts.iter().enumerate() {
            assert_eq!(pict.res_id, 1000 + frame as i16);
            assert_eq!(pict.data.len(), 24 + height * row_bytes);
            assert_eq!(u16::from_be_bytes([pict.data[0], pict.data[1]]), 1304);
            assert_eq!(
                &pict.data[2..10],
                &[0, 0, 0, 0, 0, height as u8, 0, width as u8]
            );
            assert_eq!(&pict.data[10..24], &[0; 14]);
            for row in 0..height {
                let row_start = 24 + row * row_bytes;
                let mut expected = vec![(frame * height + row + 1) as u8; width];
                if row == 0 {
                    expected[0] = 0;
                }
                assert_eq!(
                    &pict.data[row_start..row_start + width],
                    expected
                );
                assert_eq!(
                    &pict.data[row_start + width..row_start + row_bytes],
                    &[0xa0 + frame as u8; 4]
                );
            }
        }
        let img = loaded
            .vfs_resources
            .iter()
            .find(|resource| resource.res_type == u32::from_be_bytes(*b"#Img"))
            .expect("synthesized image header");
        assert_eq!(u16::from_be_bytes([img.data[6], img.data[7]]), 5);
        assert_eq!(u16::from_be_bytes([img.data[10], img.data[11]]), 1);

        let front_buffer = PpcFrontBuffer {
            base_addr: pixels,
            row_bytes: row_bytes as u32,
            width: row_bytes as u32,
            height: height as u32,
            depth: 8,
        };
        for (frame, pict) in picts.into_iter().enumerate() {
            let zero_is_opaque = ppc_quilt_picture_zero_is_opaque(
                &loaded.vfs_resources,
                pict.handle,
            );
            assert!(!zero_is_opaque);
            for offset in 0..height * row_bytes {
                assert!(loaded
                    .memory
                    .write_u8(pixels + offset as u32, 0xee)
                    .is_some());
            }
            assert!(ppc_draw_pict_bytes_to_16bpp(
                &mut loaded.memory,
                front_buffer,
                &pict.data,
                (0, 0, height as i16, width as i16),
                &loaded.screen_clut,
                0,
                zero_is_opaque,
            ));
            assert_eq!(loaded.memory.read_u8(pixels), Some(0));
            for row in 0..height {
                for column in 0..width {
                    let expected = if row == 0 && column == 0 {
                        0
                    } else {
                        (frame * height + row + 1) as u8
                    };
                    assert_eq!(
                        loaded
                            .memory
                            .read_u8(pixels + (row * row_bytes + column) as u32),
                        Some(expected)
                    );
                }
                for padding in width..row_bytes {
                    assert_eq!(
                        loaded
                            .memory
                            .read_u8(pixels + (row * row_bytes + padding) as u32),
                        Some(0xee)
                    );
                }
            }
        }
    }

    #[test]
    fn hle_import_runner_open_res_file_synthesizes_missing_quilt_img_header() {
        fn qdir_record(
            res_type: &[u8; 4],
            id: u32,
            len: u32,
            offset: u32,
            name: &[u8],
        ) -> [u8; 60] {
            let mut record = [0u8; 60];
            record[0..4].copy_from_slice(res_type);
            record[4..8].copy_from_slice(&id.to_be_bytes());
            record[8..12].copy_from_slice(&len.to_be_bytes());
            record[12..16].copy_from_slice(&offset.to_be_bytes());
            record[24..26].copy_from_slice(&1u16.to_be_bytes());
            record[26..28].copy_from_slice(&(name.len() as u16).to_be_bytes());
            record[28..28 + name.len()].copy_from_slice(name);
            record
        }

        let pef = synthetic_pef_with_import(b"OpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 128]);
        write_ppc_pstring(
            &mut loaded.memory,
            name_ptr,
            b":Game Data:Graphics:Common:Choices Background.PICR",
        );
        let mut data = vec![0u8; 128];
        data[16..26].copy_from_slice(b"background");
        let raw_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"qDir",
            id: 1000,
            name: b"Quilt Patchwork".to_vec(),
            data: qdir_record(b"PICT", 1000, 8, 16, b"Choices Background.PICR").to_vec(),
            attrs: 0,
        }])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            data: data.into(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "Game Data/Packed Bits".to_string(),
            creator: u32::from_be_bytes(*b"Game"),
            file_type: u32::from_be_bytes(*b"bits"),
            finder_flags: 0,
            resource_len: raw_fork.len() as u32,
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.resource_files.len(), 1);
        assert!(loaded.process_file_system.vfs_resources.iter().any(|resource| {
            resource.path == "Game Data/Graphics/Common/Choices Background.PICR"
                && resource.res_type == u32::from_be_bytes(*b"#Img")
                && resource.res_id == 1000
                && resource.data.len() == 18
        }));
    }

    #[test]
    fn hle_import_runner_open_res_file_wraps_large_raw_quilt_pict_payloads() {
        let height = 460usize;
        let row_bytes = 656usize;
        let mut resources = vec![
            PpcVfsResourceRecord {
                ref_num: 0,
                path: "Game Data/Graphics/Common/New Game Options.PICR".to_string(),
                res_type: u32::from_be_bytes(*b"frms"),
                res_id: 1000,
                name: b"New Game Options.PICR".to_vec(),
                data: [0u8, 0, 0, 0, 1, 204, 2, 128].to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
            PpcVfsResourceRecord {
                ref_num: 0,
                path: "Game Data/Graphics/Common/New Game Options.PICR".to_string(),
                res_type: u32::from_be_bytes(*b"PICT"),
                res_id: 1000,
                name: b"New Game Options.PICR".to_vec(),
                data: {
                    let mut data = vec![0u8; height * row_bytes];
                    data[0] = 0x11;
                    data[1] = 0x22;
                    data[row_bytes + 1] = 0x33;
                    data[row_bytes + 2] = 0x44;
                    data
                }.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
        ];

        ppc_wrap_quilt_raw_pict_frames(&mut resources);

        let pict = resources
            .iter()
            .find(|resource| resource.res_type == u32::from_be_bytes(*b"PICT"))
            .expect("wrapped PICT resource");
        assert_eq!(pict.data.len(), 24 + height * row_bytes);
        assert_eq!(pict.data[0..2], u16::MAX.to_be_bytes());
        assert_eq!(&pict.data[2..10], &[0, 0, 0, 0, 1, 204, 2, 128]);
        assert_eq!(&pict.data[10..24], &[0; 14]);
        assert_eq!(pict.data[24], 0x11);
        assert_eq!(pict.data[25], 0x22);
        assert_eq!(pict.data[24 + row_bytes + 1], 0x33);
        assert_eq!(pict.data[24 + row_bytes + 2], 0x44);
    }

    #[test]
    fn ppc_vfs_resource_index_ignores_closed_path_backed_resources() {
        let img_type = u32::from_be_bytes(*b"#Img");
        let resources = vec![
            PpcVfsResourceRecord {
                ref_num: PPC_CLOSED_RESOURCE_REF_NUM,
                path: "Closed/Sprite.PICR".to_string(),
                res_type: img_type,
                res_id: 1000,
                name: Vec::new(),
                data: b"closed".to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
            PpcVfsResourceRecord {
                ref_num: 0,
                path: "Application".to_string(),
                res_type: img_type,
                res_id: 1000,
                name: Vec::new(),
                data: b"app".to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
        ];

        let index = ppc_vfs_resource_index(&resources, 200, img_type, 1000, false).unwrap();
        assert_eq!(index, 1);
        assert_eq!(
            ppc_vfs_resource_index(&resources[0..1], 200, img_type, 1000, false),
            None
        );
    }

    #[test]
    fn ppc_vfs_resource_index_searches_down_from_the_current_file() {
        let pict = u32::from_be_bytes(*b"PICT");
        let record = |ref_num: i16, res_id: i16| PpcVfsResourceRecord {
            ref_num,
            path: format!("File {ref_num}"),
            res_type: pict,
            res_id,
            name: Vec::new(),
            data: Vec::new().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        };
        let resources = vec![
            record(133, 207),
            record(139, 207),
            record(140, 1),
            record(141, 208),
        ];

        // The most recently opened file below the current one wins.
        assert_eq!(ppc_vfs_resource_index(&resources, 140, pict, 207, false), Some(1));
        // The current file still wins over everything else.
        assert_eq!(ppc_vfs_resource_index(&resources, 133, pict, 207, false), Some(0));
        // A file below the current one is preferred to one opened later.
        assert_eq!(ppc_vfs_resource_index(&resources, 135, pict, 207, false), Some(0));
        // Nothing lower in the chain: an open file is still found.
        assert_eq!(ppc_vfs_resource_index(&resources, 140, pict, 208, false), Some(3));
        assert_eq!(ppc_vfs_resource_index(&resources, 140, pict, 999, false), None);
    }

    #[test]
    fn ppc_vfs_resource_index_cached_matches_linear_and_tracks_mutations() {
        let pict = u32::from_be_bytes(*b"PICT");
        let wctb = u32::from_be_bytes(*b"wctb");
        let record = |ref_num: i16, path: &str, res_type: u32, res_id: i16| PpcVfsResourceRecord {
            ref_num,
            path: path.to_string(),
            res_type,
            res_id,
            name: Vec::new(),
            data: Vec::new().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        };
        let mut resources = ProcessVfsResourceRecords::from(vec![
            record(PPC_CLOSED_RESOURCE_REF_NUM, "Closed", pict, 207),
            record(133, "File 133", pict, 207),
            record(139, "File 139", pict, 207),
            record(141, "File 141", pict, 208),
            record(0, "__system__/wctb", wctb, 0),
        ]);

        assert!(!resources.has_type_id_index());
        for current_ref in [0, 133, 135, 139, 140, 141, 145] {
            for current_only in [false, true] {
                for (res_type, res_id) in [(pict, 207), (pict, 208), (pict, 999), (wctb, 0)] {
                    assert_eq!(
                        ppc_vfs_resource_index_cached(
                            &resources,
                            current_ref,
                            res_type,
                            res_id,
                            current_only
                        ),
                        ppc_vfs_resource_index(
                            &resources,
                            current_ref,
                            res_type,
                            res_id,
                            current_only
                        ),
                        "mismatch for ref={current_ref} current_only={current_only} type={res_type:#x} id={res_id}"
                    );
                }
            }
        }
        assert!(resources.has_type_id_index());

        // Handle updates and incremental pushes keep the cached index warm.
        resources.set_handle(2, 0x1234_5678);
        assert!(resources.has_type_id_index());
        resources.clear_handle(0x1234_5678);
        assert!(resources.has_type_id_index());
        assert_eq!(resources[2].handle, 0);

        resources.push(record(140, "File 140", wctb, 0));
        assert!(resources.has_type_id_index());
        // An actual open resource now shadows the cached System fallback.
        assert_eq!(
            ppc_vfs_resource_index_cached(&resources, 140, wctb, 0, false),
            Some(5)
        );
        assert_eq!(
            ppc_vfs_resource_index_cached(&resources, 140, wctb, 0, true),
            Some(5)
        );

        // Mutating through DerefMut invalidates the index and updates results.
        resources[2].ref_num = PPC_CLOSED_RESOURCE_REF_NUM;
        assert!(!resources.has_type_id_index());
        assert_eq!(
            ppc_vfs_resource_index_cached(&resources, 140, pict, 207, false),
            Some(1)
        );
        assert!(resources.has_type_id_index());

        resources.remove(1);
        assert!(!resources.has_type_id_index());
        assert_eq!(
            ppc_vfs_resource_index_cached(&resources, 140, pict, 207, false),
            None
        );
    }

    #[test]
    fn hle_get_and_release_resource_preserve_vfs_resource_index() {
        let pef = synthetic_pef_with_import(b"GetResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_current_resource_refnum(PPC_FIRST_FILE_REF_NUM);
        let res_type = u32::from_be_bytes(*b"STR#");
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "Strings".to_string(),
            res_type,
            res_id: 128,
            name: Vec::new(),
            data: vec![0, 1, 2, b'O', b'K'].into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });

        loaded.cpu.gpr[3] = res_type;
        loaded.cpu.gpr[4] = 128;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        let handle = loaded.cpu.gpr[3];
        assert_ne!(handle, 0);
        assert!(
            loaded
                .process_file_system
                .vfs_resources
                .has_type_id_index(),
            "GetResource must leave the VFS resource index warm across HLE dispatch"
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ReleaseResource;
        loaded.cpu.gpr[3] = handle;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert!(
            loaded
                .process_file_system
                .vfs_resources
                .has_type_id_index(),
            "ReleaseResource must leave the VFS resource index warm"
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResource;
        loaded.cpu.gpr[3] = res_type;
        loaded.cpu.gpr[4] = 128;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        let reloaded = loaded.cpu.gpr[3];
        assert_ne!(reloaded, 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RemoveResource;
        loaded.cpu.gpr[3] = reloaded;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert!(
            !loaded
                .process_file_system
                .vfs_resources
                .has_type_id_index(),
            "RemoveResource mutates the resource list and must invalidate the index"
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResource;
        loaded.cpu.gpr[3] = res_type;
        loaded.cpu.gpr[4] = 128;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], 0);
    }

    #[test]
    fn hle_import_runner_handles_get1_ind_resource() {
        let pef = synthetic_pef_with_import(b"Get1IndResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_current_resource_refnum(PPC_FIRST_FILE_REF_NUM);
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "Game Control".to_string(),
            res_type: u32::from_be_bytes(*b"GCtl"),
            res_id: 10,
            name: Vec::new(),
            data: b"first".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM + 1,
            path: "Other".to_string(),
            res_type: u32::from_be_bytes(*b"GCtl"),
            res_id: 20,
            name: Vec::new(),
            data: b"other".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "Game Control".to_string(),
            res_type: u32::from_be_bytes(*b"GCtl"),
            res_id: 30,
            name: Vec::new(),
            data: b"second".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"GCtl");
        loaded.cpu.gpr[4] = 2;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let handle = loaded.cpu.gpr[3];
        assert_ne!(handle, 0);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[2].handle, handle);
        assert_eq!(
            loaded.memory.read_u32_be(handle),
            Some(PPC_HEAP_BASE + PPC_HEAP_ALIGNMENT)
        );
        assert_eq!(
            loaded.memory.read_u8(PPC_HEAP_BASE + PPC_HEAP_ALIGNMENT),
            Some(b's')
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"GCtl");
        loaded.cpu.gpr[4] = 3;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetIndResource;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"GCtl");
        loaded.cpu.gpr[4] = 2;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_ne!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.process_file_system.vfs_resources[1].handle, loaded.cpu.gpr[3]);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    }

    #[test]
    fn hle_import_runner_fsp_open_res_file_materializes_raw_resource_fork() {
        let pef = synthetic_pef_with_import(b"FSpOpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let spec_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(spec_ptr, vec![0; 70]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_ROOT_DIR_ID,
            b"rex.skeleton",
        );
        let alias_data =
            ppc_alias_record_bytes(PPC_BOOT_VOLUME_REF_NUM, 13720, b"rex.3df").unwrap();
        let raw_fork = serialize_resource_fork(&[
            ResourceForkEntry {
                res_type: *b"alis",
                id: 1000,
                name: Vec::new(),
                data: alias_data.clone(),
                attrs: 0,
            },
            ResourceForkEntry {
                res_type: *b"Hedr",
                id: 1000,
                name: Vec::new(),
                data: b"header".to_vec(),
                attrs: 0,
            },
        ])
        .unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "rex.skeleton".to_string(),
            data: (Vec::new()).into(),
            creator: u32::from_be_bytes(*b"BIOp"),
            file_type: u32::from_be_bytes(*b"SkeP"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "rex.skeleton".to_string(),
            creator: u32::from_be_bytes(*b"BIOp"),
            file_type: u32::from_be_bytes(*b"SkeP"),
            finder_flags: 0,
            resource_len: u32::try_from(raw_fork.len()).unwrap(),
            raw_data: Some(raw_fork.into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "rex.skeleton".to_string(),
            res_type: u32::from_be_bytes(*b"alis"),
            res_id: 1000,
            name: Vec::new(),
            data: alias_data.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 1;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FIRST_FILE_REF_NUM));
        assert_eq!(*loaded.process_file_system.current_resource_file, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(loaded.resource_files[0].path, "rex.skeleton");
        assert_eq!(loaded.process_file_system.vfs_resources.len(), 2);
        assert_eq!(loaded.process_file_system.vfs_resources[0].ref_num, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(loaded.process_file_system.vfs_resources[1].ref_num, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(
            loaded.process_file_system.vfs_resources[1].res_type,
            u32::from_be_bytes(*b"Hedr")
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Get1Resource;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"Hedr");
        loaded.cpu.gpr[4] = 1000;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_ne!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    }

    #[test]
    fn hle_import_runner_reopens_path_backed_ppc_resource_forks() {
        let pef = synthetic_pef_with_import(b"FSpCreateResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let spec_ptr = PPC_DATA_BASE + 0x1000;
        let data_ptr = PPC_DATA_BASE + 0x1100;
        let handle = PPC_DATA_BASE + 0x1140;
        let name_ptr = PPC_DATA_BASE + 0x1150;
        loaded.memory.add_region(spec_ptr, vec![0; 0x200]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App HighScores",
        );
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"Nano");
        loaded.cpu.gpr[5] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[6] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.vfs_resource_files.len(), 1);
        assert_eq!(
            loaded.vfs_resource_files[0].path,
            "System Folder/Preferences/Test App HighScores"
        );
        assert_eq!(
            loaded.vfs_resource_files[0].creator,
            u32::from_be_bytes(*b"Nano")
        );
        assert_eq!(
            loaded.vfs_resource_files[0].file_type,
            u32::from_be_bytes(*b"pref")
        );
        assert_eq!(loaded.vfs_files.len(), 1);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpOpenResFile;
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 3; // fsRdWrPerm

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FIRST_FILE_REF_NUM));
        assert_eq!(*loaded.process_file_system.current_resource_file, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(loaded.resource_files.len(), 1);

        for (offset, byte) in b"score".iter().copied().enumerate() {
            loaded
                .memory
                .write_u8(data_ptr + offset as u32, byte)
                .unwrap();
        }
        loaded.memory.write_u32_be(handle, data_ptr).unwrap();
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Scores");
        test_handles!(loaded).push(PpcHandleRecord {
            handle,
            ptr: data_ptr,
            size: 5,
            capacity: 5,
        });
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::AddResource;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[5] = 200;
        loaded.cpu.gpr[6] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources.len(), 1);
        assert_eq!(loaded.process_file_system.vfs_resources[0].ref_num, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(
            loaded.process_file_system.vfs_resources[0].path,
            "System Folder/Preferences/Test App HighScores"
        );
        assert_eq!(loaded.process_file_system.vfs_resources[0].data, b"score");

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::CloseResFile;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert!(loaded.resource_files.is_empty());
        assert_eq!(*loaded.process_file_system.current_resource_file, 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpOpenResFile;
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 1;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(
            loaded.cpu.gpr[3],
            ppc_i16_result(PPC_FIRST_FILE_REF_NUM + 1)
        );
        assert_eq!(*loaded.process_file_system.current_resource_file, PPC_FIRST_FILE_REF_NUM + 1);
        assert_eq!(loaded.process_file_system.vfs_resources[0].ref_num, PPC_FIRST_FILE_REF_NUM + 1);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Get1Resource;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[4] = 200;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], handle);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    }

    #[test]
    fn read_only_reopen_gets_closable_refnum_without_closing_first_map() {
        // Technote 1120: FSpOpenResFile with fsRdPerm on a fork the process
        // already has open adds a new read-only map with its own refnum.
        // Diablo II's Storm library reopens the application that way and
        // closes the refnum; the application's own map (and its cicn dialog
        // icons) must stay open.
        let pef = synthetic_pef_with_import(b"FSpCreateResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let spec_ptr = PPC_DATA_BASE + 0x1000;
        let data_ptr = PPC_DATA_BASE + 0x1100;
        let handle = PPC_DATA_BASE + 0x1140;
        let name_ptr = PPC_DATA_BASE + 0x1150;
        loaded.memory.add_region(spec_ptr, vec![0; 0x200]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Shared Fork",
        );
        let call = |loaded: &mut PpcLoadedApp,
                        target: PpcImportDispatcherTarget,
                        args: &[u32]| {
            loaded.cpu.pc = loaded.entry_pc;
            loaded.imports[0].dispatcher_target = target;
            for (index, arg) in args.iter().enumerate() {
                loaded.cpu.gpr[3 + index] = *arg;
            }
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        };
        call(
            &mut loaded,
            PpcImportDispatcherTarget::FSpCreateResFile,
            &[spec_ptr, u32::from_be_bytes(*b"Nano"), u32::from_be_bytes(*b"pref"), 0],
        );
        call(&mut loaded, PpcImportDispatcherTarget::FSpOpenResFile, &[spec_ptr, 3]);
        let first = PPC_FIRST_FILE_REF_NUM;
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(first));
        for (offset, byte) in b"icon".iter().copied().enumerate() {
            loaded.memory.write_u8(data_ptr + offset as u32, byte).unwrap();
        }
        loaded.memory.write_u32_be(handle, data_ptr).unwrap();
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Icon");
        test_handles!(loaded).push(PpcHandleRecord {
            handle,
            ptr: data_ptr,
            size: 4,
            capacity: 4,
        });
        call(
            &mut loaded,
            PpcImportDispatcherTarget::AddResource,
            &[handle, u32::from_be_bytes(*b"cicn"), 3200, name_ptr],
        );

        // fsRdPerm reopen: a distinct refnum on top of the chain.
        call(&mut loaded, PpcImportDispatcherTarget::FSpOpenResFile, &[spec_ptr, 1]);
        let second = first + 1;
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(second));
        assert_eq!(*loaded.process_file_system.current_resource_file, second);
        assert_eq!(loaded.resource_files.len(), 2);

        call(&mut loaded, PpcImportDispatcherTarget::CloseResFile, &[second as u16 as u32]);
        assert_eq!(loaded.resource_files.len(), 1);
        assert_eq!(loaded.process_file_system.vfs_resources[0].ref_num, first);

        call(&mut loaded, PpcImportDispatcherTarget::UseResFile, &[first as u16 as u32]);
        call(
            &mut loaded,
            PpcImportDispatcherTarget::Get1Resource,
            &[u32::from_be_bytes(*b"cicn"), 3200],
        );
        assert_eq!(loaded.cpu.gpr[3], handle);
    }

    #[test]
    fn hle_import_runner_updates_open_empty_path_backed_resource_file() {
        let pef = synthetic_pef_with_import(b"FSpOpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let first_spec_ptr = PPC_DATA_BASE + 0x1000;
        let second_spec_ptr = PPC_DATA_BASE + 0x1080;
        loaded.memory.add_region(first_spec_ptr, vec![0; 0x120]);
        write_ppc_fsspec(
            &mut loaded.memory,
            first_spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        write_ppc_fsspec(
            &mut loaded.memory,
            second_spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App HighScores",
        );
        loaded.cpu.gpr[3] = first_spec_ptr;
        loaded.cpu.gpr[4] = 3;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-1));
        assert_eq!(loaded.test_resource_error(), PPC_FNF_ERR);
        assert!(loaded.resource_files.is_empty());
        assert!(loaded.vfs_resource_files.is_empty());

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpCreateResFile;
        loaded.cpu.gpr[3] = first_spec_ptr;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"Nano");
        loaded.cpu.gpr[5] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[6] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.vfs_resource_files.len(), 1);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpOpenResFile;
        loaded.cpu.gpr[3] = first_spec_ptr;
        loaded.cpu.gpr[4] = 3;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FIRST_FILE_REF_NUM));
        assert_eq!(*loaded.process_file_system.current_resource_file, PPC_FIRST_FILE_REF_NUM);
        assert_eq!(loaded.resource_files.len(), 1);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpCreateResFile;
        loaded.cpu.gpr[3] = second_spec_ptr;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"Nano");
        loaded.cpu.gpr[5] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[6] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpOpenResFile;
        loaded.cpu.gpr[3] = second_spec_ptr;
        loaded.cpu.gpr[4] = 3;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(
            loaded.cpu.gpr[3],
            ppc_i16_result(PPC_FIRST_FILE_REF_NUM + 1)
        );
        assert_eq!(*loaded.process_file_system.current_resource_file, PPC_FIRST_FILE_REF_NUM + 1);
        assert_eq!(loaded.resource_files.len(), 2);
        assert!(loaded.process_file_system.vfs_resources.is_empty());

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateResFile;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.set_test_resource_error(PPC_RES_F_NOT_FOUND_ERR);

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(*loaded.process_file_system.current_resource_file, PPC_FIRST_FILE_REF_NUM + 1);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = (PPC_FIRST_FILE_REF_NUM + 2) as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_RES_F_NOT_FOUND_ERR);
    }

    #[test]
    fn hle_import_runner_open_res_file_rejects_existing_data_file_without_resource_fork() {
        let pef = synthetic_pef_with_import(b"FSpOpenResFile");
        let mut loaded = load_pef_application(&pef).unwrap();
        let spec_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(spec_ptr, vec![0; 0x80]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Gridz Preferences",
        );
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Gridz Preferences".to_string(),
            data: (Vec::new()).into(),
            creator: u32::from_be_bytes(*b"Grid"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0400,
            dirty: false,
        });
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 3;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-1));
        assert_eq!(loaded.test_resource_error(), PPC_RES_F_NOT_FOUND_ERR);
        assert!(loaded.resource_files.is_empty());
        assert!(loaded.vfs_resource_files.is_empty());
    }

    #[test]
    fn hle_import_runner_handles_fs_read_zero_backed_file() {
        let pef = synthetic_pef_with_import(b"FSRead");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let count_ptr = scratch;
        let buffer_ptr = scratch + 4;
        loaded.memory.add_region(scratch, vec![0xaa; 16]);
        loaded.push_test_open_file(PpcFileRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            position: 0,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (vec![0, 1, 2, 3]).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.memory.write_u32_be(count_ptr, 4).unwrap();
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = count_ptr;
        loaded.cpu.gpr[5] = buffer_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u32_be(count_ptr), Some(4));
        for offset in 0..4 {
            assert_eq!(
                loaded.memory.read_u8(buffer_ptr + offset),
                Some(offset as u8)
            );
        }
        assert_eq!(loaded.files[0].position, 4);
    }

    #[test]
    fn hle_import_runner_fs_read_output_is_all_or_nothing() {
        let pef = synthetic_pef_with_import(b"FSRead");
        let mut loaded = load_pef_application(&pef).unwrap();
        let count_ptr = PPC_DATA_BASE + 0x1000;
        let buffer_ptr = PPC_DATA_BASE + 0x1100;
        loaded.memory.add_region(count_ptr, vec![0; 4]);
        loaded.memory.add_region(buffer_ptr, vec![0xbb; 2]);
        loaded.push_test_open_file(PpcFileRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            position: 0,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"data".to_vec()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.memory.write_u32_be(count_ptr, 4).unwrap();
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = count_ptr;
        loaded.cpu.gpr[5] = buffer_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u32_be(count_ptr), Some(4));
        assert_eq!(loaded.memory.read_u16_be(buffer_ptr), Some(0xbbbb));
        assert_eq!(loaded.files[0].position, 0);
    }

    #[test]
    fn hle_import_runner_tracks_ppc_file_position_and_set_eof() {
        let pef = synthetic_pef_with_import(b"SetFPos");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let pos_out_ptr = scratch;
        loaded.memory.add_region(scratch, vec![0xaa; 16]);
        loaded.push_test_open_file(PpcFileRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            position: 0,
        });
        loaded
            .process_file_system
            .writable_refnums
            .insert(PPC_FIRST_FILE_REF_NUM as u16);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"abcdef".to_vec()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = 1; // fsFromStart
        loaded.cpu.gpr[5] = 2;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.files[0].position, 2);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetFPos;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = pos_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u32_be(pos_out_ptr), Some(2));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetFPos;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = 2; // fsFromLEOF
        loaded.cpu.gpr[5] = (-1i32) as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.files[0].position, 5);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = 3; // fsFromMark
        loaded.cpu.gpr[5] = (-2i32) as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.files[0].position, 3);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetEOF;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = 2;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.vfs_files[0].data, b"ab");
        assert!(loaded.vfs_files[0].dirty);
        assert_eq!(loaded.files[0].position, 2);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = 5;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.vfs_files[0].data, b"ab\0\0\0");
        assert_eq!(loaded.files[0].position, 2);
        let exports = loaded.take_dirty_vfs_files();
        assert_eq!(exports.len(), 1);
        assert_eq!(exports[0].data, b"ab\0\0\0");
    }

    #[test]
    fn hle_import_runner_reports_bad_refnum_for_ppc_file_position_calls() {
        let pef = synthetic_pef_with_import(b"GetFPos");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0xaa; 16]);
        loaded.memory.write_u32_be(scratch, 0xdead_beef).unwrap();
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = scratch;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_RF_NUM_ERR));
        assert_eq!(loaded.memory.read_u32_be(scratch), Some(0xdead_beef));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetFPos;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_RF_NUM_ERR));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetEOF;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_RF_NUM_ERR));
    }

    #[test]
    fn hle_import_runner_fs_write_source_is_all_or_nothing() {
        let pef = synthetic_pef_with_import(b"FSWrite");
        let mut loaded = load_pef_application(&pef).unwrap();
        let count_ptr = PPC_DATA_BASE + 0x1000;
        let buffer_ptr = PPC_DATA_BASE + 0x1100;
        loaded.memory.add_region(count_ptr, vec![0; 4]);
        loaded.memory.add_region(buffer_ptr, vec![b'x', b'y']);
        loaded.push_test_open_file(PpcFileRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            position: 1,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"old".to_vec()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.memory.write_u32_be(count_ptr, 4).unwrap();
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = count_ptr;
        loaded.cpu.gpr[5] = buffer_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.memory.read_u32_be(count_ptr), Some(4));
        assert_eq!(loaded.vfs_files[0].data, b"old");
        assert!(!loaded.vfs_files[0].dirty);
        assert_eq!(loaded.files[0].position, 1);
    }

    #[test]
    fn hle_import_runner_persists_ppc_data_fork_writes_for_prefs_files() {
        let pef = synthetic_pef_with_import(b"FSpCreate");
        let mut loaded = load_pef_application(&pef).unwrap();
        let spec_ptr = PPC_DATA_BASE + 0x1000;
        let ref_num_out_ptr = PPC_DATA_BASE + 0x1080;
        let count_ptr = PPC_DATA_BASE + 0x1084;
        let buffer_ptr = PPC_DATA_BASE + 0x1090;
        loaded.memory.add_region(spec_ptr, vec![0; 0x120]);
        write_ppc_fsspec(
            &mut loaded.memory,
            spec_ptr,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_PREFERENCES_DIR_ID,
            b"Test App Prefs",
        );
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"Nano");
        loaded.cpu.gpr[5] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[6] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.vfs_files.len(), 1);
        assert_eq!(loaded.vfs_files[0].creator, u32::from_be_bytes(*b"Nano"));
        assert_eq!(loaded.vfs_files[0].file_type, u32::from_be_bytes(*b"pref"));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSMakeFSSpec;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = spec_ptr + 6;
        loaded.cpu.gpr[6] = spec_ptr + 0x40;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpOpenDF;
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 3; // fsRdWrPerm
        loaded.cpu.gpr[5] = ref_num_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let ref_num = loaded.memory.read_u16_be(ref_num_out_ptr).unwrap() as i16;
        assert!(loaded
            .process_file_system
            .writable_refnums
            .contains(&(ref_num as u16)));

        for (offset, byte) in b"prefs".iter().copied().enumerate() {
            loaded
                .memory
                .write_u8(buffer_ptr + offset as u32, byte)
                .unwrap();
        }
        loaded.memory.write_u32_be(count_ptr, 5).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSWrite;
        loaded.cpu.gpr[3] = ref_num as u16 as u32;
        loaded.cpu.gpr[4] = count_ptr;
        loaded.cpu.gpr[5] = buffer_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u32_be(count_ptr), Some(5));
        assert_eq!(loaded.vfs_files[0].data, b"prefs");

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetEOF;
        loaded.cpu.gpr[3] = ref_num as u16 as u32;
        loaded.cpu.gpr[4] = count_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u32_be(count_ptr), Some(5));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSClose;
        loaded.cpu.gpr[3] = ref_num as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.files.len(), 0);
        assert!(!loaded
            .process_file_system
            .writable_refnums
            .contains(&(ref_num as u16)));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpOpenDF;
        loaded.cpu.gpr[3] = spec_ptr;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = ref_num_out_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let read_ref_num = loaded.memory.read_u16_be(ref_num_out_ptr).unwrap() as i16;
        loaded.memory.write_u32_be(count_ptr, 5).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSRead;
        loaded.cpu.gpr[3] = read_ref_num as u16 as u32;
        loaded.cpu.gpr[4] = count_ptr;
        loaded.cpu.gpr[5] = buffer_ptr + 16;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        for (offset, byte) in b"prefs".iter().copied().enumerate() {
            assert_eq!(
                loaded.memory.read_u8(buffer_ptr + 16 + offset as u32),
                Some(byte)
            );
        }

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpDelete;
        loaded.cpu.gpr[3] = spec_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_F_BSY_ERR));
        assert_eq!(loaded.vfs_files.len(), 1);
        assert_eq!(loaded.files.len(), 1);
        assert!(loaded.take_deleted_vfs_file_paths().is_empty());

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSClose;
        loaded.cpu.gpr[3] = read_ref_num as u16 as u32;
        loaded.run_with_hle_imports(64);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSpDelete;
        loaded.cpu.gpr[3] = spec_ptr;
        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert!(loaded.vfs_files.is_empty());
        assert!(loaded.files.is_empty());
        assert_eq!(
            loaded.take_deleted_vfs_file_paths(),
            vec!["System Folder/Preferences/Test App Prefs".to_string()]
        );
        assert!(loaded.take_deleted_vfs_file_paths().is_empty());
    }

    #[test]
    fn hle_import_runner_persists_ppc_resource_writes_for_pref_resources() {
        let pef = synthetic_pef_with_import(b"AddResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x2000;
        let data_ptr = scratch;
        let handle = scratch + 0x40;
        let name_ptr = scratch + 0x50;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        for (offset, byte) in b"old".iter().copied().enumerate() {
            loaded
                .memory
                .write_u8(data_ptr + offset as u32, byte)
                .unwrap();
        }
        loaded.memory.write_u32_be(handle, data_ptr).unwrap();
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Scores");
        test_handles!(loaded).push(PpcHandleRecord {
            handle,
            ptr: data_ptr,
            size: 3,
            capacity: 3,
        });
        loaded.set_current_resource_refnum(PPC_FIRST_FILE_REF_NUM);
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[5] = 100;
        loaded.cpu.gpr[6] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            loaded.process_file_system.vfs_resources,
            vec![PpcVfsResourceRecord {
                ref_num: PPC_FIRST_FILE_REF_NUM,
                path: String::new(),
                res_type: u32::from_be_bytes(*b"pref"),
                res_id: 100,
                name: b"Scores".to_vec(),
                data: b"old".to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: PPC_RES_CHANGED_ATTR,
                handle,
            }]
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::WriteResource;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].data, b"old");
        assert_eq!(loaded.process_file_system.vfs_resources[0].attrs & PPC_RES_CHANGED_ATTR, 0);

        for (offset, byte) in b"new!".iter().copied().enumerate() {
            loaded
                .memory
                .write_u8(data_ptr + offset as u32, byte)
                .unwrap();
        }
        test_handles!(loaded)[0].size = 4;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ChangedResource;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_ne!(loaded.process_file_system.vfs_resources[0].attrs & PPC_RES_CHANGED_ATTR, 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::WriteResource;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].data, b"new!");
        assert_eq!(loaded.process_file_system.vfs_resources[0].attrs & PPC_RES_CHANGED_ATTR, 0);

        for (offset, byte) in b"sync".iter().copied().enumerate() {
            loaded
                .memory
                .write_u8(data_ptr + offset as u32, byte)
                .unwrap();
        }
        test_handles!(loaded)[0].size = 4;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ChangedResource;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_ne!(loaded.process_file_system.vfs_resources[0].attrs & PPC_RES_CHANGED_ATTR, 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateResFile;
        loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].data, b"sync");
        assert_eq!(loaded.process_file_system.vfs_resources[0].attrs & PPC_RES_CHANGED_ATTR, 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RemoveResource;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert!(loaded.process_file_system.vfs_resources.is_empty());
    }

    #[test]
    fn hle_import_runner_reads_back_ppc_vfs_resources() {
        let pef = synthetic_pef_with_import(b"GetResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x2100;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        let current_handle = scratch + 0x40;
        let fallback_handle = scratch + 0x50;
        loaded.set_current_resource_refnum(5);
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 7,
            path: String::new(),
            res_type: u32::from_be_bytes(*b"pref"),
            res_id: 100,
            name: b"Fallback".to_vec(),
            data: b"other".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: fallback_handle,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: String::new(),
            res_type: u32::from_be_bytes(*b"pref"),
            res_id: 100,
            name: b"Scores".to_vec(),
            data: b"current".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: PPC_RES_CHANGED_ATTR,
            handle: current_handle,
        });
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[4] = 100;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], current_handle);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Get1Resource;
        loaded.set_current_resource_refnum(9);
        loaded.set_test_resource_error(PPC_RES_NOT_FOUND_ERR);
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[4] = 100;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResource;
        loaded.set_current_resource_refnum(9);
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[4] = 100;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], fallback_handle);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResAttrs;
        loaded.cpu.gpr[3] = current_handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_RES_CHANGED_ATTR as u32);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HomeResFile;
        loaded.cpu.gpr[3] = current_handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 5);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResInfo;
        let id_ptr = scratch;
        let type_ptr = scratch + 4;
        let name_ptr = scratch + 8;
        loaded.cpu.gpr[3] = current_handle;
        loaded.cpu.gpr[4] = id_ptr;
        loaded.cpu.gpr[5] = type_ptr;
        loaded.cpu.gpr[6] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.memory.read_u16_be(id_ptr), Some(100));
        assert_eq!(
            loaded.memory.read_u32_be(type_ptr),
            Some(u32::from_be_bytes(*b"pref"))
        );
        assert_eq!(loaded.memory.read_u8(name_ptr), Some(6));
        for (offset, byte) in b"Scores".iter().copied().enumerate() {
            assert_eq!(
                loaded.memory.read_u8(name_ptr + 1 + offset as u32),
                Some(byte)
            );
        }
    }

    #[test]
    fn hle_import_runner_handles_get_ind_string() {
        let pef = synthetic_pef_with_import(b"GetIndString");
        let mut loaded = load_pef_application(&pef).unwrap();
        let output = PPC_DATA_BASE + 0x2100;
        loaded.memory.add_region(output, vec![0xcc; 0x200]);
        loaded.set_current_resource_refnum(5);
        loaded.set_test_resource_error(PPC_RES_NOT_FOUND_ERR);
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 7,
            path: "fallback".to_string(),
            res_type: u32::from_be_bytes(*b"STR#"),
            res_id: 128,
            name: Vec::new(),
            data: [0, 1, 8, b'f', b'a', b'l', b'l', b'b', b'a', b'c', b'k'].to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: "current".to_string(),
            res_type: u32::from_be_bytes(*b"STR#"),
            res_id: 128,
            name: Vec::new(),
            data: [0, 2, 3, b'o', b'n', b'e', 3, b't', b'w', b'o'].to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = output;
        loaded.cpu.gpr[4] = 128;
        loaded.cpu.gpr[5] = 2;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, output).as_deref(),
            Some(&b"two"[..])
        );
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_ne!(loaded.process_file_system.vfs_resources[1].handle, 0);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.set_test_resource_error(PPC_RES_ATTR_ERR);
        loaded.cpu.gpr[3] = output;
        loaded.cpu.gpr[4] = 128;
        loaded.cpu.gpr[5] = 3;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.memory.read_u8(output), Some(0));
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.set_test_resource_error(PPC_RES_ATTR_ERR);
        loaded.cpu.gpr[3] = output;
        loaded.cpu.gpr[4] = 404;
        loaded.cpu.gpr[5] = 1;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.memory.read_u8(output), Some(0));
        assert_eq!(loaded.test_resource_error(), PPC_RES_ATTR_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.set_test_resource_error(PPC_NO_ERR);
        loaded.cpu.gpr[3] = PPC_DATA_BASE + 0x5000;
        loaded.cpu.gpr[4] = 128;
        loaded.cpu.gpr[5] = 1;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_PARAM_ERR);
    }

    #[test]
    fn hle_import_runner_get_string_returns_str_resource_handle() {
        let pef = synthetic_pef_with_import(b"GetString");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_current_resource_refnum(5);
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: "Application".to_string(),
            res_type: u32::from_be_bytes(*b"STR "),
            res_id: 128,
            name: Vec::new(),
            data: [5, b'H', b'e', b'l', b'l', b'o'].to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = 128;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let handle = loaded.cpu.gpr[3];
        assert_ne!(handle, 0);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, handle);
        let pointer = loaded.memory.read_u32_be(handle).unwrap();
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, pointer).as_deref(),
            Some(&b"Hello"[..])
        );
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    }

    #[test]
    fn hle_import_runner_get_string_synthesizes_system_owner_name() {
        let pef = synthetic_pef_with_import(b"GetString");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_current_resource_refnum(5);
        loaded.cpu.gpr[3] = (-16096i16) as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let handle = loaded.cpu.gpr[3];
        assert_ne!(handle, 0);
        let pointer = loaded.memory.read_u32_be(handle).unwrap();
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, pointer).as_deref(),
            Some(&b"Macintosh User"[..])
        );
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources.len(), 1);
        assert_eq!(
            loaded.process_file_system.vfs_resources[0].path,
            "__system__/STR "
        );
        assert_eq!(loaded.process_file_system.vfs_resources[0].data.len(), 32);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Get1Resource;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
        loaded.cpu.gpr[4] = (-16413i16) as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.process_file_system.vfs_resources.len(), 1);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    }

    #[test]
    fn hle_import_runner_get_res_info_outputs_are_all_or_nothing() {
        let pef = synthetic_pef_with_import(b"GetResInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x2100;
        let handle = scratch + 0x40;
        let id_ptr = scratch;
        let type_ptr = scratch + 4;
        let name_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0xcc; 12]);
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: String::new(),
            res_type: u32::from_be_bytes(*b"pref"),
            res_id: 100,
            name: b"Scores".to_vec(),
            data: b"current".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: PPC_RES_CHANGED_ATTR,
            handle,
        });
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = id_ptr;
        loaded.cpu.gpr[5] = type_ptr;
        loaded.cpu.gpr[6] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_PARAM_ERR);
        assert_eq!(loaded.memory.read_u16_be(id_ptr), Some(0xcccc));
        assert_eq!(loaded.memory.read_u32_be(type_ptr), Some(0xcccc_cccc));
        assert_eq!(loaded.memory.read_u32_be(name_ptr), Some(0xcccc_cccc));
    }

    #[test]
    fn hle_import_runner_materializes_seeded_ppc_resource_bytes_lazily() {
        let pef = synthetic_pef_with_import(b"GetResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_last_mem_error(PPC_MEM_FULL_ERR);
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "Test App".to_string(),
            res_type: u32::from_be_bytes(*b"pref"),
            res_id: 42,
            name: b"Prefs".to_vec(),
            data: b"seeded".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[4] = 42;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let handle = loaded.cpu.gpr[3];
        assert_ne!(handle, 0);
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, handle);
        assert_eq!(test_handle_records!(loaded).len(), 1);
        let ptr = loaded.memory.read_u32_be(handle).unwrap();
        for (offset, byte) in b"seeded".iter().copied().enumerate() {
            assert_eq!(loaded.memory.read_u8(ptr + offset as u32), Some(byte));
        }

        let heap_cursor = loaded.heap_cursor();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[4] = 42;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], handle);
        assert_eq!(test_handle_records!(loaded).len(), 1);
        assert_eq!(loaded.heap_cursor(), heap_cursor);
    }

    #[test]
    fn hle_import_runner_close_res_file_recycles_loaded_resource_handles() {
        let pef = synthetic_pef_with_import(b"Get1Resource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let ref_num = PPC_FIRST_FILE_REF_NUM;
        loaded.set_current_resource_refnum(ref_num);
        loaded.push_resource_file(PpcResourceFileRecord {
            writable: None,
            ref_num,
            path: "Frame.PICR".to_string(),
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num,
            path: "Frame.PICR".to_string(),
            res_type: u32::from_be_bytes(*b"PICT"),
            res_id: 1016,
            name: Vec::new(),
            data: vec![0x5a; 11_160].into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"PICT");
        loaded.cpu.gpr[4] = 1016;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        let resource_handle = loaded.cpu.gpr[3];
        let allocated_heap_cursor = loaded.heap_cursor();
        assert_ne!(resource_handle, 0);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, resource_handle);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::CloseResFile;
        loaded.cpu.gpr[3] = ref_num as u16 as u32;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert!(loaded.resource_files.is_empty());
        assert_eq!(*loaded.process_file_system.current_resource_file, 0);
        assert_eq!(loaded.process_file_system.vfs_resources[0].ref_num, PPC_CLOSED_RESOURCE_REF_NUM);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, 0);
        assert_eq!(loaded.memory.read_u32_be(resource_handle), Some(0));
        assert!(!loaded
            .handles()
            .iter()
            .any(|record| record.handle == resource_handle));
        assert!(loaded
            .free_handle_blocks()
            .iter()
            .any(|record| record.handle == resource_handle));
        assert!(!loaded
            .handle_states()
            .iter()
            .any(|record| record.handle == resource_handle));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::NewHandle { clear: false };
        loaded.cpu.gpr[3] = 11_000;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], resource_handle);
        // The released resource data rejoined the heap tail, so the new block
        // takes only what it needs from the same space.
        let data = loaded.memory.read_u32_be(resource_handle).unwrap();
        assert_eq!(
            loaded.heap_cursor(),
            data + ppc_allocation_size(11_000).unwrap()
        );
        assert!(loaded.heap_cursor() <= allocated_heap_cursor);
    }

    #[test]
    fn hle_import_runner_release_resource_invalidates_clean_resource_handle() {
        let pef = synthetic_pef_with_import(b"GetResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "Test App".to_string(),
            res_type: u32::from_be_bytes(*b"PICT"),
            res_id: 128,
            name: b"Title".to_vec(),
            data: b"seeded".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"PICT");
        loaded.cpu.gpr[4] = 128;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let released_handle = loaded.cpu.gpr[3];
        let released_ptr = loaded.memory.read_u32_be(released_handle).unwrap();
        let allocated_heap_cursor = loaded.heap_cursor();
        assert_ne!(released_handle, 0);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, released_handle);
        assert_eq!(test_handle_records!(loaded).len(), 1);
        loaded.replace_handle_states(vec![PpcHandleStateRecord {
            handle: released_handle,
            locked: true,
            high_locked: true,
            no_purge: true,
            resource: false,
        }]);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ReleaseResource;
        loaded.cpu.gpr[3] = released_handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], released_handle);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, 0);
        assert!(loaded
            .handles()
            .iter()
            .all(|record| record.handle != released_handle));
        assert!(loaded.handle_states().is_empty());
        assert_eq!(loaded.memory.read_u32_be(released_handle), Some(0));
        assert_eq!(loaded.free_handle_blocks().len(), 1);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResource;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"PICT");
        loaded.cpu.gpr[4] = 128;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        let new_handle = loaded.cpu.gpr[3];
        assert_ne!(new_handle, 0);
        assert_eq!(new_handle, released_handle);
        assert_eq!(
            loaded.handle_states(),
            vec![PpcHandleStateRecord {
                handle: new_handle,
                locked: false,
                high_locked: false,
                no_purge: true,
                resource: true,
            }]
        );
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, new_handle);
        assert_eq!(test_handle_records!(loaded).len(), 1);
        assert!(loaded.free_handle_blocks().is_empty());
        assert_eq!(loaded.heap_cursor(), allocated_heap_cursor);
        let new_ptr = loaded.memory.read_u32_be(new_handle).unwrap();
        assert_eq!(new_ptr, released_ptr);
        for (offset, byte) in b"seeded".iter().copied().enumerate() {
            assert_eq!(loaded.memory.read_u8(new_ptr + offset as u32), Some(byte));
        }
    }

    #[test]
    fn hle_import_runner_release_resource_preserves_changed_resource() {
        let pef = synthetic_pef_with_import(b"ReleaseResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            b"changed",
        );
        assert_ne!(handle, 0);
        let ptr = loaded.memory.read_u32_be(handle).unwrap();
        loaded.replace_handle_states(vec![PpcHandleStateRecord {
            handle,
            locked: true,
            high_locked: true,
            no_purge: true,
            resource: false,
        }]);
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "Test App".to_string(),
            res_type: u32::from_be_bytes(*b"PICT"),
            res_id: 128,
            name: b"Title".to_vec(),
            data: b"seeded".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: PPC_RES_CHANGED_ATTR,
            handle,
        });
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, handle);
        assert_eq!(loaded.memory.read_u32_be(handle), Some(ptr));
        assert!(test_handle_records!(loaded)
            .iter()
            .any(|record| record.handle == handle));
        assert_eq!(
            loaded.handle_states(),
            vec![PpcHandleStateRecord {
                handle,
                locked: true,
                high_locked: true,
                no_purge: true,
                resource: false,
            }]
        );
    }

    #[test]
    fn hle_import_runner_detach_resource_keeps_handle_but_removes_resource_binding() {
        let pef = synthetic_pef_with_import(b"DetachResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            b"detached",
        );
        assert_ne!(handle, 0);
        let ptr = loaded.memory.read_u32_be(handle).unwrap();
        loaded
            .process_memory_manager
            .0
            .borrow_mut()
            .set_process_handle_resource(handle, true);
        loaded
            .process_memory_manager
            .0
            .borrow_mut()
            .set_process_handle_purgeable(handle, false);
        assert_eq!(
            loaded
                .process_memory_manager
                .0
                .borrow()
                .state_for_handle(handle),
            Some(0x20)
        );
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "Test App".to_string(),
            res_type: u32::from_be_bytes(*b"PICT"),
            res_id: 128,
            name: b"Title".to_vec(),
            data: b"seeded".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle,
        });
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, 0);
        assert_eq!(loaded.memory.read_u32_be(handle), Some(ptr));
        assert!(test_handle_records!(loaded)
            .iter()
            .any(|record| record.handle == handle));
        assert_eq!(
            loaded
                .process_memory_manager
                .0
                .borrow()
                .state_for_handle(handle),
            Some(0)
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HGetState;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResAttrs;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
        assert_eq!(loaded.cpu.gpr[3], PPC_RES_CHANGED_ATTR as u32);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetHandleSize;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 8);
    }

    #[test]
    fn hle_import_runner_dispose_ctable_invalidates_tracked_handle() {
        let pef = synthetic_pef_with_import(b"DisposeCTable");
        let mut loaded = load_pef_application(&pef).unwrap();
        let handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &[0, 0, 0, 1, 0, 0, 0, 0],
        );
        assert_ne!(handle, 0);
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], handle);
        assert!(test_handle_records!(loaded)
            .iter()
            .all(|record| record.handle != handle));
        assert_eq!(loaded.memory.read_u32_be(handle), Some(0));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = PPC_HEAP_BASE + 0x8000;
        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert!(test_handle_records!(loaded).is_empty());
    }

    #[test]
    fn hle_import_runner_resource_lifetime_calls_report_invalid_or_changed_handles() {
        let pef = synthetic_pef_with_import(b"ReleaseResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_HEAP_BASE + 0x4000;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);

        let handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            b"changed",
        );
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 0,
            path: "Test App".to_string(),
            res_type: u32::from_be_bytes(*b"PICT"),
            res_id: 128,
            name: b"Title".to_vec(),
            data: b"seeded".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: PPC_RES_CHANGED_ATTR,
            handle,
        });
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DetachResource;
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, handle);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = PPC_HEAP_BASE + 0x8000;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].handle, handle);
    }

    #[test]
    fn ppc_dirty_resource_fork_export_serializes_and_clears_dirty_state() {
        let pef = synthetic_pef();
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0x8000,
            dirty: true,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "System Folder/Preferences/Test App HighScores".to_string(),
            res_type: u32::from_be_bytes(*b"pref"),
            res_id: 200,
            name: b"Scores".to_vec(),
            data: b"score".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });

        loaded
            .process_file_system
            .resource_manager
            .with_mut(|resource_manager| {
                ppc_publish_resource_fork_bytes(
                    &mut resource_manager.vfs_resource_files,
                    &resource_manager.vfs_resources,
                    true,
                );
            });
        let published = loaded
            .vfs_resource_files
            .fork("System Folder/Preferences/Test App HighScores")
            .expect("dirty parsed resource fork should publish before host export");
        let published_fork = crate::managers::resource::ResourceFork::parse(published).unwrap();
        assert_eq!(published_fork.get(*b"pref", 200).unwrap().data, b"score");
        assert!(loaded.vfs_resource_files[0].dirty);

        let exports = loaded.take_dirty_vfs_resource_forks();

        assert_eq!(exports.len(), 1);
        assert_eq!(
            exports[0].path,
            "System Folder/Preferences/Test App HighScores"
        );
        assert_eq!(exports[0].creator, u32::from_be_bytes(*b"Nano"));
        assert_eq!(exports[0].file_type, u32::from_be_bytes(*b"pref"));
        assert_eq!(exports[0].finder_flags, 0x0200);
        let fork = crate::managers::resource::ResourceFork::parse(&exports[0].data).unwrap();
        assert_eq!(fork.map_attrs(), 0x8000);
        let resource = fork.get(*b"pref", 200).unwrap();
        assert_eq!(resource.name.as_deref(), Some("Scores"));
        assert_eq!(resource.data, b"score");
        assert_eq!(
            loaded.vfs_resource_files[0].resource_len,
            u32::try_from(exports[0].data.len()).unwrap()
        );
        assert!(!loaded.vfs_resource_files[0].dirty);
        assert!(loaded.take_dirty_vfs_resource_forks().is_empty());
    }

    #[test]
    fn ppc_dirty_resource_fork_export_preserves_raw_archive_resource_bytes() {
        let pef = synthetic_pef();
        let mut loaded = load_pef_application(&pef).unwrap();
        let path = "System Folder/Preferences/Test App HighScores";
        let compressed_data = compressed_resource_bytes(4, &[0x02, b'A', b'B', b'C', b'D', 0xff]);
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: path.to_string(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0x8000,
            dirty: true,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: path.to_string(),
            res_type: u32::from_be_bytes(*b"DATA"),
            res_id: 128,
            name: b"Packed".to_vec(),
            data: b"ABCD".to_vec().into(),
            raw_data: Some(compressed_data.clone().into()),
            raw_attrs: Some(0x21),
            attrs: 0x20,
            handle: 0,
        });

        let exports = loaded.take_dirty_vfs_resource_forks();

        assert_eq!(exports.len(), 1);
        let fork = crate::managers::resource::ResourceFork::parse(&exports[0].data).unwrap();
        assert_eq!(fork.map_attrs(), 0x8000);
        let resource = fork.get(*b"DATA", 128).unwrap();
        assert_eq!(resource.data, b"ABCD");
        assert_eq!(
            resource.raw_data.as_deref(),
            Some(compressed_data.as_slice())
        );
        assert_eq!(resource.raw_attrs, Some(0x21));
        assert_eq!(resource.attrs, 0x20);
    }

    #[test]
    fn ppc_dirty_resource_fork_metadata_export_preserves_raw_fork_bytes() {
        let pef = synthetic_pef();
        let mut loaded = load_pef_application(&pef).unwrap();
        let path = "System Folder/Preferences/Test App HighScores";
        let raw_fork = noncanonical_single_resource_fork_bytes(*b"DATA", 128, b"raw", 0x20, 0x4000);
        assert!(crate::managers::resource::ResourceFork::parse(&raw_fork).is_some());
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: path.to_string(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0220,
            resource_len: u32::try_from(raw_fork.len()).unwrap(),
            raw_data: Some(raw_fork.clone().into()),
            map_attrs: 0x4000,
            dirty: true,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: path.to_string(),
            res_type: u32::from_be_bytes(*b"DATA"),
            res_id: 128,
            name: Vec::new(),
            data: b"raw".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0x20,
            handle: 0,
        });

        let exports = loaded.take_dirty_vfs_resource_forks();

        assert_eq!(exports.len(), 1);
        assert_eq!(exports[0].data, raw_fork);
        assert_eq!(exports[0].finder_flags, 0x0220);
        assert_eq!(
            loaded.vfs_resource_files[0].resource_len,
            u32::try_from(raw_fork.len()).unwrap()
        );
        assert!(!loaded.vfs_resource_files[0].dirty);
    }

    #[test]
    fn ppc_resource_fork_len_prefers_raw_archive_fork_bytes() {
        let path = "System Folder/Preferences/Test App HighScores";
        let raw_fork = noncanonical_single_resource_fork_bytes(*b"DATA", 128, b"raw", 0x20, 0x4000);
        let deterministic_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"DATA",
            id: 128,
            name: Vec::new(),
            data: b"raw".to_vec(),
            attrs: 0x20,
        }])
        .unwrap();
        assert_ne!(raw_fork.len(), deterministic_fork.len());
        let resource_files = vec![PpcVfsResourceFileRecord {
            path: path.to_string(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            resource_len: u32::try_from(raw_fork.len()).unwrap(),
            raw_data: Some(raw_fork.clone().into()),
            map_attrs: 0x4000,
            dirty: false,
        }];
        let resources = vec![PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: path.to_string(),
            res_type: u32::from_be_bytes(*b"DATA"),
            res_id: 128,
            name: Vec::new(),
            data: b"raw".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0x20,
            handle: 0,
        }];

        assert_eq!(
            ppc_resource_fork_len_for_path(&resource_files, &resources, path),
            u32::try_from(raw_fork.len()).unwrap()
        );
    }

    #[test]
    fn ppc_resource_fork_len_uses_raw_archive_resource_bytes() {
        let path = "System Folder/Preferences/Test App HighScores";
        let compressed_data = compressed_resource_bytes(4, &[0x02, b'A', b'B', b'C', b'D', 0xff]);
        let raw_resource_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"DATA",
            id: 128,
            name: b"Packed".to_vec(),
            data: compressed_data.clone(),
            attrs: 0x21,
        }])
        .unwrap();
        let decompressed_resource_fork = serialize_resource_fork(&[ResourceForkEntry {
            res_type: *b"DATA",
            id: 128,
            name: b"Packed".to_vec(),
            data: b"ABCD".to_vec(),
            attrs: 0x20,
        }])
        .unwrap();
        assert_ne!(raw_resource_fork.len(), decompressed_resource_fork.len());
        let resource_files = vec![PpcVfsResourceFileRecord {
            path: path.to_string(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        }];
        let resources = vec![PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: path.to_string(),
            res_type: u32::from_be_bytes(*b"DATA"),
            res_id: 128,
            name: b"Packed".to_vec(),
            data: b"ABCD".to_vec().into(),
            raw_data: Some(compressed_data.into()),
            raw_attrs: Some(0x21),
            attrs: 0x20,
            handle: 0,
        }];

        assert_eq!(
            ppc_resource_fork_len_for_path(&resource_files, &resources, path),
            u32::try_from(raw_resource_fork.len()).unwrap()
        );
    }

    #[test]
    fn hle_import_runner_set_res_attrs_drops_raw_archive_resource_bytes() {
        let pef = synthetic_pef_with_import(b"SetResAttrs");
        let mut loaded = load_pef_application(&pef).unwrap();
        let path = "System Folder/Preferences/Test App HighScores";
        let handle = 0x2000;
        let compressed_data = compressed_resource_bytes(4, &[0x02, b'A', b'B', b'C', b'D', 0xff]);
        let raw_fork =
            noncanonical_single_resource_fork_bytes(*b"DATA", 128, b"ABCD", 0x21, 0x0000);
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: path.to_string(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x0200,
            resource_len: u32::try_from(raw_fork.len()).unwrap(),
            raw_data: Some(raw_fork.clone().into()),
            map_attrs: 0,
            dirty: false,
        });
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: path.to_string(),
            res_type: u32::from_be_bytes(*b"DATA"),
            res_id: 128,
            name: b"Packed".to_vec(),
            data: b"ABCD".to_vec().into(),
            raw_data: Some(compressed_data.into()),
            raw_attrs: Some(0x21),
            attrs: 0x20,
            handle,
        });
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = 0x40;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].attrs, 0x40);
        assert_eq!(loaded.process_file_system.vfs_resources[0].raw_data, None);
        assert_eq!(loaded.process_file_system.vfs_resources[0].raw_attrs, None);
        assert_eq!(loaded.vfs_resource_files[0].raw_data, None);
        assert!(loaded.vfs_resource_files[0].dirty);

        let exports = loaded.take_dirty_vfs_resource_forks();
        assert_ne!(exports[0].data, raw_fork);
        let fork = crate::managers::resource::ResourceFork::parse(&exports[0].data).unwrap();
        let resource = fork.get(*b"DATA", 128).unwrap();

        assert_eq!(resource.data, b"ABCD");
        assert_eq!(resource.raw_data, None);
        assert_eq!(resource.raw_attrs, None);
        assert_eq!(resource.attrs, 0x40);
    }

    #[test]
    fn ppc_dirty_data_fork_export_and_deleted_paths_are_taken() {
        let pef = synthetic_pef();
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Test App Prefs".to_string(),
            data: (b"prefs".to_vec()).into(),
            creator: u32::from_be_bytes(*b"Nano"),
            file_type: u32::from_be_bytes(*b"pref"),
            finder_flags: 0x4000,
            dirty: true,
        });
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Clean Prefs".to_string(),
            data: (b"clean".to_vec()).into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_deleted_vfs_file_path("System Folder/Preferences/Old Prefs".to_string());

        let exports = loaded.take_dirty_vfs_files();

        assert_eq!(exports.len(), 1);
        assert_eq!(exports[0].path, "System Folder/Preferences/Test App Prefs");
        assert_eq!(exports[0].data, b"prefs");
        assert_eq!(exports[0].creator, u32::from_be_bytes(*b"Nano"));
        assert_eq!(exports[0].file_type, u32::from_be_bytes(*b"pref"));
        assert_eq!(exports[0].finder_flags, 0x4000);
        assert!(!loaded.vfs_files[0].dirty);
        assert!(loaded.take_dirty_vfs_files().is_empty());
        assert_eq!(
            loaded.take_deleted_vfs_file_paths(),
            vec!["System Folder/Preferences/Old Prefs".to_string()]
        );
        assert!(loaded.take_deleted_vfs_file_paths().is_empty());
    }

    #[test]
    fn hle_import_runner_counts_uniques_and_updates_ppc_vfs_resources() {
        let pef = synthetic_pef_with_import(b"CountResources");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.set_current_resource_refnum(5);
        for (ref_num, res_id, handle) in [(5, 128, 0x1000), (7, 129, 0x1004), (5, 130, 0x1008)] {
            loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
                ref_num,
                path: String::new(),
                res_type: u32::from_be_bytes(*b"pref"),
                res_id,
                name: Vec::new(),
                data: Vec::new().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: PPC_RES_CHANGED_ATTR,
                handle,
            });
        }
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: String::new(),
            res_type: u32::from_be_bytes(*b"misc"),
            res_id: 128,
            name: Vec::new(),
            data: Vec::new().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: PPC_RES_CHANGED_ATTR,
            handle: 0x100c,
        });
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 3);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Count1Resources;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 2);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UniqueID;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 131);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Unique1ID;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 129);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateResFile;
        loaded.cpu.gpr[3] = 5;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            loaded
                .vfs_resources
                .iter()
                .find(|record| record.ref_num == 5 && record.res_id == 128)
                .unwrap()
                .attrs
                & PPC_RES_CHANGED_ATTR,
            0
        );
        assert_ne!(
            loaded
                .vfs_resources
                .iter()
                .find(|record| record.ref_num == 7)
                .unwrap()
                .attrs
                & PPC_RES_CHANGED_ATTR,
            0
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateResFile;
        loaded.cpu.gpr[3] = 99;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_RES_F_NOT_FOUND_ERR);
    }

    #[test]
    fn hle_import_runner_mutates_ppc_vfs_resource_metadata() {
        let pef = synthetic_pef_with_import(b"SetResInfo");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x2200;
        let handle = scratch + 0x40;
        loaded.memory.add_region(scratch, vec![0; 0x100]);
        write_ppc_pstring(&mut loaded.memory, scratch, b"NewName");
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: String::new(),
            res_type: u32::from_be_bytes(*b"pref"),
            res_id: 100,
            name: b"OldName".to_vec(),
            data: b"payload".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle,
        });
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = 101;
        loaded.cpu.gpr[5] = scratch;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].res_id, 101);
        assert_eq!(loaded.process_file_system.vfs_resources[0].name, b"NewName");

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetResAttrs;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = u32::from(PPC_RES_PROTECTED_ATTR | PPC_RES_CHANGED_ATTR);

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            loaded.process_file_system.vfs_resources[0].attrs,
            PPC_RES_PROTECTED_ATTR | PPC_RES_CHANGED_ATTR
        );

        write_ppc_pstring(&mut loaded.memory, scratch, b"Blocked");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetResInfo;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = 102;
        loaded.cpu.gpr[5] = scratch;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_RES_ATTR_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].res_id, 101);
        assert_eq!(loaded.process_file_system.vfs_resources[0].name, b"NewName");
    }

    #[test]
    fn named_resource_lookups_follow_current_map_and_case_insensitive_names() {
        let pef = synthetic_pef_with_import(b"GetNamedResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Splash");
        let res_type = u32::from_be_bytes(*b"DATA");
        loaded.process_file_system.extend_vfs_resources([
            PpcVfsResourceRecord {
                ref_num: 7,
                path: "Earlier".to_string(),
                res_type,
                res_id: 100,
                name: b"Splash".to_vec(),
                data: b"earlier".to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
            PpcVfsResourceRecord {
                ref_num: 9,
                path: "Current".to_string(),
                res_type,
                res_id: 101,
                name: b"sPLASH".to_vec(),
                data: b"current".to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
        ]);
        loaded.set_current_resource_refnum(9);
        loaded.cpu.gpr[3] = res_type;
        loaded.cpu.gpr[4] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        let handle = loaded.cpu.gpr[3];
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle),
            Some(b"current".to_vec())
        );

        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Missing");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Get1NamedResource;
        loaded.cpu.gpr[3] = res_type;
        loaded.cpu.gpr[4] = name_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
    }

    #[test]
    fn get1_named_resource_reports_not_found_for_empty_current_map() {
        let pef = synthetic_pef_with_import(b"Get1NamedResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"First Run");
        loaded.set_current_resource_refnum(128);
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"pref");
        loaded.cpu.gpr[4] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
    }

    #[test]
    fn get1_named_resource_reports_not_found_for_absent_type_in_populated_map() {
        let pef = synthetic_pef_with_import(b"Get1NamedResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let name_ptr = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name_ptr, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Missing Type");
        loaded.process_file_system.extend_vfs_resources([PpcVfsResourceRecord {
            ref_num: 128,
            path: "Current".to_string(),
            res_type: u32::from_be_bytes(*b"CODE"),
            res_id: 1,
            name: b"Existing".to_vec(),
            data: vec![1].into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        }]);
        loaded.set_current_resource_refnum(128);
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"zzzz");
        loaded.cpu.gpr[4] = name_ptr;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
    }

    #[test]
    fn get_icon_suite_loads_only_selected_family_members() {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", "GetIconSuite"),
            PpcImportDispatcherTarget::GetIconSuite
        );
        let pef = synthetic_pef_with_import(b"GetIconSuite");
        let mut loaded = load_pef_application(&pef).unwrap();
        let output = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(output, vec![0; 4]);
        let ref_num = *loaded.process_file_system.current_resource_file;
        loaded.process_file_system.extend_vfs_resources([
            PpcVfsResourceRecord {
                ref_num,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"ICN#"),
                res_id: 128,
                name: Vec::new(),
                data: vec![0x11; 256].into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
            PpcVfsResourceRecord {
                ref_num,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"ics#"),
                res_id: 128,
                name: Vec::new(),
                data: vec![0x22; 64].into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
            PpcVfsResourceRecord {
                ref_num,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"ics4"),
                res_id: 128,
                name: Vec::new(),
                data: vec![0x33; 128].into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
            PpcVfsResourceRecord {
                ref_num,
                path: "Test App".to_string(),
                res_type: u32::from_be_bytes(*b"ics8"),
                res_id: 128,
                name: Vec::new(),
                data: vec![0x44; 256].into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            },
        ]);
        loaded.cpu.gpr[3] = output;
        loaded.cpu.gpr[4] = 128;
        loaded.cpu.gpr[5] = 0x0000_ff00;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let suite = loaded.memory.read_u32_be(output).unwrap();
        assert_ne!(suite, 0);
        let entries = ppc_icon_suite_entries(&mut loaded.memory, suite).unwrap();
        assert_eq!(
            entries.iter().map(|entry| entry.0).collect::<Vec<_>>(),
            [
                u32::from_be_bytes(*b"ics#"),
                u32::from_be_bytes(*b"ics4"),
                u32::from_be_bytes(*b"ics8"),
            ]
        );
        assert!(entries.iter().all(|entry| entry.1 != 0));
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    }

    #[test]
    fn partial_resource_mutations_update_backing_without_changing_loaded_handle() {
        let mut memory = PpcSectionMem::new();
        memory.add_region(0x1000, vec![0; 64]);
        memory.write_u32_be(0x1000, 0x1010).unwrap();
        memory.write_bytes(0x1010, b"original").unwrap();
        memory.write_bytes(0x1020, b"XY").unwrap();
        let mut resources = vec![PpcVfsResourceRecord {
            ref_num: 1,
            path: "Game".to_string(),
            res_type: u32::from_be_bytes(*b"DATA"),
            res_id: 128,
            name: Vec::new(),
            data: b"abcdefgh".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0x1000,
        }];
        let mut files = vec![PpcVfsResourceFileRecord {
            path: "Game".to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: 8,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        }];
        let mut cpu = PpcCpu::new();
        let mut error = 0;
        cpu.gpr[3] = 0x1000;
        cpu.gpr[4] = 2;
        cpu.gpr[5] = 0x1020;
        cpu.gpr[6] = 2;
        ppc_mutate_partial_resource(
            &cpu,
            &mut memory,
            &mut files,
            &mut resources,
            &mut error,
            true,
        );
        assert_eq!(error, PPC_RESOURCE_IN_MEMORY_ERR);
        assert_eq!(resources[0].data.as_slice(), b"abXYefgh");
        assert!(files[0].dirty);
        assert_eq!(
            ppc_memory_read_bytes(&mut memory, 0x1010, 8).unwrap(),
            b"original"
        );
        cpu.gpr[4] = 8;
        ppc_mutate_partial_resource(
            &cpu,
            &mut memory,
            &mut files,
            &mut resources,
            &mut error,
            true,
        );
        assert_eq!(error, PPC_WRITING_PAST_END_ERR);
        assert_eq!(resources[0].data.as_slice(), b"abXYefghXY");
        cpu.gpr[4] = 4;
        ppc_mutate_partial_resource(
            &cpu,
            &mut memory,
            &mut files,
            &mut resources,
            &mut error,
            false,
        );
        assert_eq!(error, PPC_RESOURCE_IN_MEMORY_ERR);
        assert_eq!(resources[0].data.as_slice(), b"abXY");
        memory.write_u32_be(0x1000, 0).unwrap();
        cpu.gpr[4] = 6;
        ppc_mutate_partial_resource(
            &cpu,
            &mut memory,
            &mut files,
            &mut resources,
            &mut error,
            false,
        );
        assert_eq!(error, PPC_NO_ERR);
        assert_eq!(resources[0].data.as_slice(), b"abXY\0\0");
        cpu.gpr[4] = u32::MAX;
        ppc_mutate_partial_resource(
            &cpu,
            &mut memory,
            &mut files,
            &mut resources,
            &mut error,
            true,
        );
        assert_eq!(error, PPC_INPUT_OUT_OF_BOUNDS_ERR);
        assert_eq!(resources[0].data.as_slice(), b"abXY\0\0");
        cpu.gpr[4] = 0;
        cpu.gpr[5] = 0xffff_fffe;
        cpu.gpr[6] = 4;
        ppc_mutate_partial_resource(
            &cpu,
            &mut memory,
            &mut files,
            &mut resources,
            &mut error,
            true,
        );
        assert_eq!(error, PPC_PARAM_ERR);
        assert_eq!(resources[0].data.as_slice(), b"abXY\0\0");
        cpu.gpr[4] = 100;
        cpu.gpr[6] = 0;
        ppc_mutate_partial_resource(
            &cpu,
            &mut memory,
            &mut files,
            &mut resources,
            &mut error,
            true,
        );
        assert_eq!(error, PPC_NO_ERR);
        assert_eq!(resources[0].data.as_slice(), b"abXY\0\0");
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", "WritePartialResource"),
            PpcImportDispatcherTarget::WritePartialResource
        );
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", "SetResourceSize"),
            PpcImportDispatcherTarget::SetResourceSize
        );
    }

    #[test]
    fn partial_resource_mutations_reject_read_only_files() {
        let mut loaded =
            load_pef_application(&synthetic_pef_with_import(b"WritePartialResource")).unwrap();
        let handle = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(handle, vec![0; 32]);
        loaded.push_resource_file(PpcResourceFileRecord {
            ref_num: 5,
            path: "Game".to_string(),
            writable: Some(false),
        });
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: 5,
                path: "Game".to_string(),
                res_type: u32::from_be_bytes(*b"DATA"),
                res_id: 128,
                name: Vec::new(),
                data: b"original".to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle,
            });
        for target in [
            PpcImportDispatcherTarget::WritePartialResource,
            PpcImportDispatcherTarget::SetResourceSize,
        ] {
            loaded.cpu.pc = loaded.entry_pc;
            loaded.imports[0].dispatcher_target = target;
            loaded.cpu.gpr[3] = handle;
            loaded.cpu.gpr[4] = 2;
            loaded.cpu.gpr[5] = handle + 8;
            loaded.cpu.gpr[6] = 1;
            assert_eq!(
                loaded.run_with_hle_imports(64).unsupported_import_index,
                None
            );
            assert_eq!(loaded.test_resource_error(), PPC_WR_PERM_ERR);
            assert_eq!(
                loaded.process_file_system.vfs_resources[0].data.as_slice(),
                b"original"
            );
        }
        let mut unloaded = loaded.process_file_system.vfs_resources[0].clone();
        unloaded.handle = 0;
        loaded.process_file_system.push_vfs_resource(unloaded);
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = 0;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
    }

    #[test]
    fn read_partial_resource_streams_empty_handles_and_reports_loaded_handles() {
        let pef = synthetic_pef_with_import(b"GetResource");
        let mut loaded = load_pef_application(&pef).unwrap();
        let buffer = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(buffer, vec![0; 16]);
        loaded.policy.set_res_load(false);
        let current_resource_refnum = *loaded.process_file_system.current_resource_file;
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: current_resource_refnum,
            path: "Game".to_string(),
            res_type: u32::from_be_bytes(*b"DATA"),
            res_id: 128,
            name: Vec::new(),
            data: b"abcdefgh".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"DATA");
        loaded.cpu.gpr[4] = 128;
        loaded.run_with_hle_imports(64);
        let handle = loaded.cpu.gpr[3];
        assert_ne!(handle, 0);
        assert_eq!(loaded.memory.read_u32_be(handle), Some(0));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ReadPartialResource;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = 2;
        loaded.cpu.gpr[5] = buffer;
        loaded.cpu.gpr[6] = 4;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, buffer, 4),
            Some(b"cdef".to_vec())
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LoadResource;
        loaded.cpu.gpr[3] = handle;
        loaded.run_with_hle_imports(64);
        assert_ne!(loaded.memory.read_u32_be(handle), Some(0));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ReadPartialResource;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = buffer + 8;
        loaded.cpu.gpr[6] = 2;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.test_resource_error(), PPC_RESOURCE_IN_MEMORY_ERR);
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, buffer + 8, 2),
            Some(b"ab".to_vec())
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[4] = 7;
        loaded.cpu.gpr[6] = 2;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.test_resource_error(), PPC_INPUT_OUT_OF_BOUNDS_ERR);
    }

    #[test]
    fn classic_resource_convenience_calls_and_hcreate_use_the_vfs() {
        let pef = synthetic_pef_with_import(b"GetIcon");
        let mut loaded = load_pef_application(&pef).unwrap();
        for (res_type, res_id, data) in [
            (*b"ICON", 128, b"icon".as_slice()),
            (*b"PAT ", 129, b"pattern".as_slice()),
        ] {
            let current_resource_refnum = *loaded.process_file_system.current_resource_file;
            loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
                ref_num: current_resource_refnum,
                path: "Game".to_string(),
                res_type: u32::from_be_bytes(res_type),
                res_id,
                name: Vec::new(),
                data: data.to_vec().into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
        }
        loaded.cpu.gpr[3] = 128;
        loaded.run_with_hle_imports(64);
        assert_eq!(
            ppc_handle_bytes(
                &mut loaded.memory,
                &test_handle_records!(loaded),
                loaded.cpu.gpr[3]
            ),
            Some(b"icon".to_vec())
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetPattern;
        loaded.cpu.gpr[3] = 129;
        loaded.run_with_hle_imports(64);
        assert_eq!(
            ppc_handle_bytes(
                &mut loaded.memory,
                &test_handle_records!(loaded),
                loaded.cpu.gpr[3]
            ),
            Some(b"pattern".to_vec())
        );

        let name_ptr = PPC_DATA_BASE + 0x1100;
        loaded.memory.add_region(name_ptr, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"Preferences");
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HCreateResFile;
        loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
        loaded.cpu.gpr[4] = PPC_ROOT_DIR_ID;
        loaded.cpu.gpr[5] = name_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.vfs_files[0].path, "Preferences");
        assert_eq!(loaded.vfs_resource_files[0].path, "Preferences");
        assert!(loaded.vfs_resource_files[0].dirty);
    }

    #[test]
    fn classic_resource_query_and_count_imports_use_the_vfs() {
        let pef = synthetic_pef_with_import(b"CountResources");
        let mut loaded = load_pef_application(&pef).unwrap();
        let current_refnum = *loaded.process_file_system.current_resource_file;
        let other_refnum = current_refnum + 1;

        // Resource in current file
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: current_refnum,
            path: "App".to_string(),
            res_type: u32::from_be_bytes(*b"STR "),
            res_id: 128,
            name: b"First".to_vec(),
            data: b"hello".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
        // Resource in another file
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: other_refnum,
            path: "Other".to_string(),
            res_type: u32::from_be_bytes(*b"STR "),
            res_id: 129,
            name: b"Second".to_vec(),
            data: b"world".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });

        // CountResources (all files): should be 2
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as i16, 2);

        // Count1Resources (current file only): should be 1
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Count1Resources;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as i16, 1);

        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: other_refnum,
            path: "Other".to_string(),
            res_type: u32::from_be_bytes(*b"PICT"),
            res_id: 128,
            name: b"Picture".to_vec(),
            data: Vec::new().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });

        // CountTypes sees the two distinct types of the open files and the
        // System file's font families; Count1Types sees only STR in the
        // current file, even though STR also occurs in another file.
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::CountTypes;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as i16, 3);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Count1Types;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as i16, 1);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        let type_output = PPC_DATA_BASE + 0x1100;
        loaded.memory.add_region(type_output, vec![0xff; 4]);
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetIndType;
        loaded.cpu.gpr[3] = type_output;
        loaded.cpu.gpr[4] = 2;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(
            loaded.memory.read_u32_be(type_output),
            Some(u32::from_be_bytes(*b"PICT"))
        );
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Get1IndType;
        loaded.cpu.gpr[3] = type_output;
        loaded.cpu.gpr[4] = 1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(
            loaded.memory.read_u32_be(type_output),
            Some(u32::from_be_bytes(*b"STR "))
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[4] = 2;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.memory.read_u32_be(type_output), Some(0));
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        // Unique1ID: candidate should be 129 (since 128 exists in current file)
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Unique1ID;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as i16, 129);

        // UniqueID: candidate should be 130 (since 128 and 129 exist across files)
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UniqueID;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as i16, 130);

        // GetIndResource: 1-based index 1 -> res_id 128
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetIndResource;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
        loaded.cpu.gpr[4] = 1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        let handle1 = loaded.cpu.gpr[3];
        assert_ne!(handle1, 0);
        assert_eq!(
            ppc_handle_bytes(
                &mut loaded.memory,
                &test_handle_records!(loaded),
                handle1
            ),
            Some(b"hello".to_vec())
        );

        // Get1IndResource: 1-based index 1 -> res_id 128
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Get1IndResource;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
        loaded.cpu.gpr[4] = 1;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], handle1);

        // Get1IndResource: index 2 should not exist in current file
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Get1IndResource;
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"STR ");
        loaded.cpu.gpr[4] = 2;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
    }

    #[test]
    fn classic_resource_metadata_and_mutation_imports_use_the_vfs() {
        let pef = synthetic_pef_with_import(b"GetResourceSizeOnDisk");
        let mut loaded = load_pef_application(&pef).unwrap();
        let current_refnum = *loaded.process_file_system.current_resource_file;
        let scratch = PPC_DATA_BASE + 0x2400;
        loaded.memory.add_region(scratch, vec![0; 0x200]);

        let handle = scratch + 0x20;
        loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
            ref_num: current_refnum,
            path: "App".to_string(),
            res_type: u32::from_be_bytes(*b"TEST"),
            res_id: 128,
            name: b"Sample".to_vec(),
            data: b"hello world payload".to_vec().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle,
        });

        // GetResourceSizeOnDisk: reports on-disk size
        loaded.cpu.gpr[3] = handle;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 19);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

        // GetResAttrs: retrieves resource attributes
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResAttrs;
        loaded.cpu.gpr[3] = handle;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as i16, 0);

        // SetResAttrs: mutates resource attributes
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetResAttrs;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = 0x20;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].attrs, 0x20);

        // HomeResFile: queries owning resource file refnum
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HomeResFile;
        loaded.cpu.gpr[3] = handle;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as i16, current_refnum);

        // GetResInfo: retrieves resource metadata
        let id_ptr = scratch + 0x80;
        let type_ptr = scratch + 0x84;
        let name_ptr = scratch + 0x88;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetResInfo;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = id_ptr;
        loaded.cpu.gpr[5] = type_ptr;
        loaded.cpu.gpr[6] = name_ptr;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.memory.read_u16_be(id_ptr), Some(128));
        assert_eq!(
            loaded.memory.read_u32_be(type_ptr),
            Some(u32::from_be_bytes(*b"TEST"))
        );
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(),
            Some(&b"Sample"[..])
        );

        // ReadPartialResource: reads chunk from offset into buffer
        let buf_ptr = scratch + 0xc0;
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ReadPartialResource;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = 6;
        loaded.cpu.gpr[5] = buf_ptr;
        loaded.cpu.gpr[6] = 5;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, buf_ptr, 5),
            Some(b"world".to_vec())
        );

        // ChangedResource: marks changed attribute
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ChangedResource;
        loaded.cpu.gpr[3] = handle;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            loaded.process_file_system.vfs_resources[0].attrs & PPC_RES_CHANGED_ATTR,
            PPC_RES_CHANGED_ATTR
        );

        // RemoveResource: removes from vfs_resources
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RemoveResource;
        loaded.cpu.gpr[3] = handle;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert!(loaded.process_file_system.vfs_resources.is_empty());

        // AddResource: adds new resource record
        let new_handle = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            b"new resource data",
        );
        assert_ne!(new_handle, 0);
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::AddResource;
        loaded.cpu.gpr[3] = new_handle;
        loaded.cpu.gpr[4] = u32::from_be_bytes(*b"NEW_");
        loaded.cpu.gpr[5] = 200;
        loaded.cpu.gpr[6] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources.len(), 1);
        assert_eq!(loaded.process_file_system.vfs_resources[0].res_id, 200);

        // SetResInfo: update ID and name
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetResInfo;
        loaded.cpu.gpr[3] = new_handle;
        loaded.cpu.gpr[4] = 201;
        loaded.cpu.gpr[5] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.process_file_system.vfs_resources[0].res_id, 201);

        // WriteResource: clears changed attribute
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::WriteResource;
        loaded.cpu.gpr[3] = new_handle;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(
            loaded.process_file_system.vfs_resources[0].attrs & PPC_RES_CHANGED_ATTR,
            0
        );

        // UpdateResFile: flushes dirty resources
        loaded.cpu.pc = loaded.entry_pc;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateResFile;
        loaded.cpu.gpr[3] = current_refnum as u32;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    }

#[test]
fn ppc_pb_get_fcb_info_reports_open_data_and_application_resource_forks() {
    let pb = 0x2000;
    let name = 0x2100;
    let mut memory = PpcSectionMem::new();
    memory.add_region(pb, vec![0; 0x200]);
    let directories = initial_ppc_vfs_directories();
    let path = "System Folder/Preferences/Test File";
    let files = vec![PpcFileRecord {
        ref_num: 130,
        path: path.to_string(),
        position: 2,
    }];
    let vfs_files = vec![PpcVfsFileRecord {
        path: path.to_string(),
        data: (b"data".to_vec()).into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    }];
    memory.write_u32_be(pb + 18, name).unwrap();
    memory.write_u16_be(pb + 22, 0x1234).unwrap();
    memory.write_u16_be(pb + 24, 130).unwrap();
    memory.write_u16_be(pb + 28, 0).unwrap();
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = pb;

    assert_eq!(
        ppc_pb_get_fcb_info(
            &cpu,
            &mut memory,
            &files,
            &[],
            &directories,
            &vfs_files,
            &[],
            &[],
            Some("Escape Velocity"),
            &[],
        ),
        PPC_NO_ERR
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut memory, name),
        Some(b"Test File".to_vec())
    );
    assert_eq!(memory.read_u16_be(pb + 36), Some(0x0100));
    assert_eq!(memory.read_u32_be(pb + 40), Some(4));
    assert_eq!(memory.read_u32_be(pb + 48), Some(2));
    assert_eq!(memory.read_u32_be(pb + 58), Some(PPC_PREFERENCES_DIR_ID));

    let resource_path = "Escape Velocity";
    let resource_forks = vec![PpcVfsResourceFileRecord {
        path: resource_path.to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 3,
        raw_data: Some(b"fork".to_vec().into()),
        map_attrs: 0,
        dirty: false,
    }];
    memory.write_u16_be(pb + 24, 0).unwrap();
    assert_eq!(
        ppc_pb_get_fcb_info(
            &cpu,
            &mut memory,
            &files,
            &[],
            &directories,
            &vfs_files,
            &resource_forks,
            &[],
            Some(resource_path),
            &[],
        ),
        PPC_NO_ERR
    );
    assert_eq!(memory.read_u16_be(pb + 36), Some(0x0200));
    assert_eq!(memory.read_u32_be(pb + 40), Some(4));
    assert_eq!(memory.read_u32_be(pb + 58), Some(PPC_ROOT_DIR_ID));
}

#[test]
fn get_v_info_reports_default_volume_and_rejects_missing_drive() {
    let pef = synthetic_pef_with_import(b"GetVInfo");
    let mut loaded = load_pef_application(&pef).unwrap();
    let output = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(output, vec![0; 0x100]);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = output;
    loaded.cpu.gpr[5] = output + 0x40;
    loaded.cpu.gpr[6] = output + 0x44;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, output),
        Some(encode_mac_roman_lossy(
            crate::trap::TrapDispatcher::boot_volume_name()
        ))
    );
    assert_eq!(
        loaded.memory.read_u16_be(output + 0x40),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(loaded.memory.read_u32_be(output + 0x44), Some(0x0800_0000));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u32;
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(output + 0x44), Some(0x0800_0000));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 2;
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));
}

#[test]
fn get_v_ref_num_uses_open_file_references() {
    let pef = synthetic_pef_with_import(b"GetVRefNum");
    let mut loaded = load_pef_application(&pef).unwrap();
    let output = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(output, vec![0; 4]);
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: 130,
        path: "Data File".to_string(),
        position: 0,
    });
    loaded.push_resource_file(PpcResourceFileRecord {
        writable: None,
        ref_num: 131,
        path: "Resource File".to_string(),
    });

    for ref_num in [130, 131] {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = ref_num;
        loaded.cpu.gpr[4] = output;
        loaded.memory.write_u16_be(output, 0).unwrap();
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.memory.read_u16_be(output),
            Some(PPC_BOOT_VOLUME_REF_NUM as u16)
        );
    }

    for ref_num in [0, 132] {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = ref_num;
        loaded.cpu.gpr[4] = output;
        loaded.memory.write_u16_be(output, 0x1234).unwrap();
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_RF_NUM_ERR));
        assert_eq!(loaded.memory.read_u16_be(output), Some(0x1234));
    }

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 130;
    loaded.cpu.gpr[4] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn pbh_get_v_info_enumerates_and_selects_mounted_volumes() {
    let pef = synthetic_pef_with_import(b"PBGetVInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
        ref_num: -2,
        name: "Gridz™ CD".to_string(),
        root_dir_id: 42,
        attributes: 0x8080,
        file_count: 38,
        allocation_block_count: 400,
        allocation_block_size: 2048,
        clump_size: 4096,
        free_blocks: 12,
        bitmap_start: 3,
        allocation_pointer: 4,
        allocation_start: 5,
        next_catalog_id: 81,
        created_date: 0x1234_5678,
        modified_date: 0x2345_6789,
    }]);
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = pb + 0x100;
    loaded.memory.add_region(pb, vec![0; 0x200]);
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    loaded.memory.write_u16_be(pb + 28, 2).unwrap();
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(pb + 22), Some((-2i16) as u16));
    assert_eq!(loaded.memory.read_u16_be(pb + 38), Some(0x8080));
    assert_eq!(loaded.memory.read_u16_be(pb + 40), Some(38));
    assert_eq!(loaded.memory.read_u32_be(pb + 48), Some(2048));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, name_ptr),
        Some(encode_mac_roman_lossy("Gridz™ CD"))
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = pb;
    loaded.memory.write_u16_be(pb + 28, 3).unwrap();
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = pb;
    loaded.memory.write_u16_be(pb + 22, 0).unwrap();
    loaded.memory.write_u16_be(pb + 28, (-1i16) as u16).unwrap();
    assert!(ppc_write_pstring_bytes(
        &mut loaded.memory,
        name_ptr,
        &encode_mac_roman_lossy("Gridz™ CD:ToolBot Power Supply"),
    ));
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(pb + 22), Some((-2i16) as u16));
}

#[test]
fn pbh_get_v_info_keeps_relative_paths_on_the_default_volume() {
    let pef = synthetic_pef_with_import(b"PBHGetVInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = pb + 0x100;
    loaded.memory.add_region(pb, vec![0; 0x200]);
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    loaded.memory.write_u16_be(pb + 22, 0).unwrap();
    loaded.memory.write_u16_be(pb + 28, (-1i16) as u16).unwrap();
    assert!(ppc_write_pstring_bytes(
        &mut loaded.memory,
        name_ptr,
        b":data:title.phd",
    ));
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(pb + 22),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(),
        Some(crate::trap::TrapDispatcher::boot_volume_name().as_bytes())
    );
}

#[test]
fn pbh_get_v_info_reports_default_directory_valence() {
    let pef = synthetic_pef_with_import(b"PBHGetVInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut directories = initial_ppc_vfs_directories();
    directories.push(PpcVfsDirectory {
        dir_id: PPC_FIRST_DYNAMIC_DIR_ID,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Game".to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    directories.push(PpcVfsDirectory {
        dir_id: PPC_FIRST_DYNAMIC_DIR_ID + 1,
        parent_dir_id: PPC_FIRST_DYNAMIC_DIR_ID,
        path: "Game/Levels".to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.seed_vfs_directories(
        directories,
        PPC_FIRST_DYNAMIC_DIR_ID,
        PPC_FIRST_DYNAMIC_DIR_ID + 2,
    );
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Game/Data".to_string(),
        data: b"data".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "Game/Data".to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 4,
        raw_data: None,
        map_attrs: 0,
        dirty: false,
    });
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "Game/Resources".to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 4,
        raw_data: None,
        map_attrs: 0,
        dirty: false,
    });
    let pb = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(pb, vec![0; 0x200]);
    loaded.cpu.gpr[3] = pb;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 40), Some(3));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = pb;
    loaded.memory.write_u16_be(pb + 28, 1).unwrap();
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 40), Some(2));

    let wd_ref_num = -5;
    loaded.working_directories.with_mut(|directories| {
        directories.insert(
            wd_ref_num,
            ProcessWorkingDirectory {
                ref_num: wd_ref_num,
                volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                dir_id: PPC_FIRST_DYNAMIC_DIR_ID,
                proc_id: 0,
            },
        );
    });
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = pb;
    loaded.memory.write_u16_be(pb + 22, wd_ref_num as u16).unwrap();
    loaded.memory.write_u16_be(pb + 28, 0).unwrap();
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 40), Some(3));
}

#[test]
fn hle_import_runner_gets_and_sets_cur_dir_store_low_memory_global() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMSetCurDirStore"),
        PpcImportDispatcherTarget::LMSetCurDirStore
    );

    let pef = synthetic_pef_with_import(b"LMSetCurDirStore");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.seed_vfs_directories(initial_ppc_vfs_directories(), 0x1122_3344, 18);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(crate::memory::globals::addr::CUR_DIR_STORE),
        Some(0x1122_3344)
    );

    loaded.cpu.gpr[3] = 0x5566_7788;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(crate::memory::globals::addr::CUR_DIR_STORE),
        Some(0x5566_7788)
    );

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LMGetCurDirStore;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x5566_7788);
}

#[test]
fn hle_import_runner_gets_and_sets_sf_save_disk_low_memory_global() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMSetSFSaveDisk"),
        PpcImportDispatcherTarget::LMSetSFSaveDisk
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMGetSFSaveDisk"),
        PpcImportDispatcherTarget::LMGetSFSaveDisk
    );

    let pef = synthetic_pef_with_import(b"LMSetSFSaveDisk");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = (-7_i16) as u16 as u32;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(crate::memory::globals::addr::SF_SAVE_DISK),
        Some((-7_i16) as u16)
    );

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LMGetSFSaveDisk;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], (-7_i16) as u32);
}

#[test]
fn import_bindings_classify_file_manager_imports() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpOpenRF"),
        PpcImportDispatcherTarget::FSpOpenRF
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpOpenDF"),
        PpcImportDispatcherTarget::FSpOpenDF
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpOpenResFile"),
        PpcImportDispatcherTarget::FSpOpenResFile
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpCreateResFile"),
        PpcImportDispatcherTarget::FSpCreateResFile
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpDirCreate"),
        PpcImportDispatcherTarget::FSpDirCreate
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBGetFInfoSync"),
        PpcImportDispatcherTarget::PBGetFInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBHGetFInfo"),
        PpcImportDispatcherTarget::PBHGetFInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBSetFInfoAsync"),
        PpcImportDispatcherTarget::PBSetFInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBHSetFInfoSync"),
        PpcImportDispatcherTarget::PBHSetFInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HGetFInfo"),
        PpcImportDispatcherTarget::HGetFInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HSetFInfo"),
        PpcImportDispatcherTarget::HSetFInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "StandardGetFile"),
        PpcImportDispatcherTarget::StandardGetFile
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetWDInfo"),
        PpcImportDispatcherTarget::GetWDInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBGetCatInfoSync"),
        PpcImportDispatcherTarget::PBGetCatInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBGetCatInfo"),
        PpcImportDispatcherTarget::PBGetCatInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBGetFCBInfoSync"),
        PpcImportDispatcherTarget::PBGetFCBInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetVRefNum"),
        PpcImportDispatcherTarget::GetVRefNum
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetVol"),
        PpcImportDispatcherTarget::GetVol
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HSetVol"),
        PpcImportDispatcherTarget::HSetVol
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HGetVol"),
        PpcImportDispatcherTarget::HGetVol
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FlushVol"),
        PpcImportDispatcherTarget::FlushVol
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBFlushVolSync"),
        PpcImportDispatcherTarget::PBFlushVol
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBSetCatInfoSync"),
        PpcImportDispatcherTarget::PBSetCatInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBSetCatInfo"),
        PpcImportDispatcherTarget::PBSetCatInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpGetFInfo"),
        PpcImportDispatcherTarget::FSpGetFInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpSetFInfo"),
        PpcImportDispatcherTarget::FSpSetFInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "NewAlias"),
        PpcImportDispatcherTarget::NewAlias
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "UpdateAlias"),
        PpcImportDispatcherTarget::UpdateAlias
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ResolveAlias"),
        PpcImportDispatcherTarget::ResolveAlias
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ResolveAliasFile"),
        PpcImportDispatcherTarget::ResolveAliasFile
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSClose"),
        PpcImportDispatcherTarget::FSClose
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBFlushFileSync"),
        PpcImportDispatcherTarget::PBFlushFile
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSRead"),
        PpcImportDispatcherTarget::FSRead
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSWrite"),
        PpcImportDispatcherTarget::FSWrite
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetEOF"),
        PpcImportDispatcherTarget::GetEOF
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetEOF"),
        PpcImportDispatcherTarget::SetEOF
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetFPos"),
        PpcImportDispatcherTarget::GetFPos
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetFPos"),
        PpcImportDispatcherTarget::SetFPos
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpCreate"),
        PpcImportDispatcherTarget::FSpCreate
    );
    for symbol in ["PBHCreate", "PBHCreateSync", "PBHCreateAsync"] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::PBCreate(
                PpcParameterBlockCreateOperation::Hierarchical
            ),
            "{symbol}"
        );
    }
    for symbol in ["PBCreate", "PBCreateSync", "PBCreateAsync"] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::PBCreate(PpcParameterBlockCreateOperation::Legacy),
            "{symbol}"
        );
    }
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSpDelete"),
        PpcImportDispatcherTarget::FSpDelete
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HDelete"),
        PpcImportDispatcherTarget::DeleteByName(
            PpcDeleteByNameOperation::HierarchicalHighLevel
        )
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FSDelete"),
        PpcImportDispatcherTarget::DeleteByName(PpcDeleteByNameOperation::LegacyHighLevel)
    );
    for symbol in ["PBHDelete", "PBHDeleteSync", "PBHDeleteAsync"] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::DeleteByName(
                PpcDeleteByNameOperation::HierarchicalParameterBlock
            ),
            "{symbol}"
        );
    }
    for symbol in ["PBDelete", "PBDeleteSync", "PBDeleteAsync"] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::DeleteByName(
                PpcDeleteByNameOperation::LegacyParameterBlock
            ),
            "{symbol}"
        );
    }
}

#[test]
fn fsp_open_rf_writes_raw_resource_fork_without_changing_data_fork() {
    exercise_resource_fork_write(true);
}

#[test]
fn fsp_open_rf_persists_first_write_to_empty_resource_fork() {
    exercise_resource_fork_write(false);
}

fn exercise_resource_fork_write(existing_fork: bool) {
    let pef = synthetic_pef_with_import(b"FSpOpenRF");
    let mut loaded = load_pef_application(&pef).unwrap();
    let path = "Test Fork";
    let scratch = PPC_DATA_BASE + 0x1000;
    let spec_ptr = scratch;
    let ref_num_out_ptr = scratch + 0x80;
    let count_ptr = scratch + 0x84;
    let buffer_ptr = scratch + 0x88;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    write_ppc_fsspec(
        &mut loaded.memory,
        spec_ptr,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        path.as_bytes(),
    );
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: path.to_string(),
        data: b"data".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    if existing_fork {
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: path.to_string(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: 4,
            raw_data: Some(b"fork".to_vec().into()),
            map_attrs: 0,
            dirty: false,
        });
    }
    loaded.cpu.gpr[3] = spec_ptr;
    loaded.cpu.gpr[4] = 3;
    loaded.cpu.gpr[5] = ref_num_out_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let ref_num = loaded.memory.read_u16_be(ref_num_out_ptr).unwrap();
    assert_eq!(loaded.vfs_files.len(), 2);

    loaded.memory.write_u32_be(count_ptr, 2).unwrap();
    loaded.memory.write_u8(buffer_ptr, b'X').unwrap();
    loaded.memory.write_u8(buffer_ptr + 1, b'Y').unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSWrite;
    loaded.cpu.gpr[3] = u32::from(ref_num);
    loaded.cpu.gpr[4] = count_ptr;
    loaded.cpu.gpr[5] = buffer_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSClose;
    loaded.cpu.gpr[3] = u32::from(ref_num);
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.vfs_files.len(), 1);
    assert_eq!(loaded.vfs_files[0].data, b"data");
    let expected: &[u8] = if existing_fork { b"XYrk" } else { b"XY" };
    assert_eq!(&loaded.vfs_resource_files[0].raw_data.as_ref().unwrap()[..], expected);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = dispatcher_target_for_import("InterfaceLib", "FSpOpenRF");
    loaded.cpu.gpr[3] = spec_ptr;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = ref_num_out_ptr;
    assert_eq!(loaded.run_with_hle_imports(64).handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let reopened = loaded.memory.read_u16_be(ref_num_out_ptr).unwrap();
    loaded.memory.write_u32_be(count_ptr, expected.len() as u32).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FSRead;
    loaded.cpu.gpr[3] = u32::from(reopened);
    loaded.cpu.gpr[4] = count_ptr;
    loaded.cpu.gpr[5] = buffer_ptr;
    loaded.memory.write_u32_be(buffer_ptr, 0).unwrap();
    assert_eq!(loaded.run_with_hle_imports(64).handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    for (offset, byte) in expected.iter().enumerate() {
        assert_eq!(loaded.memory.read_u8(buffer_ptr + offset as u32), Some(*byte));
    }
}

#[test]
fn fsp_open_res_file_rejects_malformed_resource_map() {
    let pef = synthetic_pef_with_import(b"FSpOpenResFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let spec_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(spec_ptr, vec![0; 0x80]);
    write_ppc_fsspec(
        &mut loaded.memory,
        spec_ptr,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"Broken Fork",
    );
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "Broken Fork".to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 4,
        raw_data: Some(b"junk".to_vec().into()),
        map_attrs: 0,
        dirty: false,
    });
    loaded.cpu.gpr[3] = spec_ptr;
    loaded.cpu.gpr[4] = 1;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-1));
    assert_eq!(loaded.test_resource_error(), PPC_MAP_READ_ERR);
    assert!(loaded.resource_files.is_empty());
}

#[test]
fn hle_import_runner_uses_typed_parameter_block_create_operation() {
    let pef = synthetic_pef_with_import(b"PBHCreate");
    let mut loaded = load_pef_application(&pef).unwrap();
    let folder_id = PPC_FIRST_DYNAMIC_DIR_ID;
    loaded.vfs_directories.push(PpcVfsDirectory {
        dir_id: folder_id,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Typed Folder".to_string(),
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        finder_flags: 0,
        dirty: false,
    });
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(pb, vec![0; 64]);
    loaded.memory.add_region(name_ptr, vec![0; 64]);
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 48, folder_id).unwrap();
    loaded.cpu.gpr[3] = pb;

    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::PBCreate(PpcParameterBlockCreateOperation::Hierarchical)
    );
    loaded.imports[0].symbol_name = "PBCreate".to_string();
    write_ppc_pstring(&mut loaded.memory, name_ptr, b"Hierarchical File");
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Typed Folder/Hierarchical File"));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target =
        PpcImportDispatcherTarget::PBCreate(PpcParameterBlockCreateOperation::Legacy);
    loaded.imports[0].symbol_name = "PBHCreate".to_string();
    write_ppc_pstring(&mut loaded.memory, name_ptr, b"Legacy File");
    loaded.cpu.gpr[3] = pb;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.vfs_files.iter().any(|file| file.path == "Legacy File"));
    assert!(!loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Typed Folder/Legacy File"));
}

#[test]
fn fs_delete_resolves_full_pathname_before_create() {
    // Skull Cracker saves scores with FSDelete then Create on
    // "MacintoshHD:Skullcracker Demo:Skull.sco" (GetVol vRefNum). A full
    // pathname names its own volume (Inside Macintosh: Files (1992),
    // pp. 2-27--2-30); when Delete missed it, Create hit dupFNErr.
    let pef = synthetic_pef_with_import(b"FSDelete");
    let mut loaded = load_pef_application(&pef).unwrap();
    let folder_id = PPC_FIRST_DYNAMIC_DIR_ID;
    loaded.vfs_directories.push(PpcVfsDirectory {
        dir_id: folder_id,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Game Folder".to_string(),
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        finder_flags: 0,
        dirty: false,
    });
    for path in ["Game Folder/Scores", "Game Folder/Keep"] {
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: path.to_string(),
            data: vec![1, 2, 3].into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
    }
    let name_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(name_ptr, vec![0; 64]);
    write_ppc_pstring(&mut loaded.memory, name_ptr, b"MacintoshHD:Game Folder:Scores");

    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::DeleteByName(PpcDeleteByNameOperation::LegacyHighLevel)
    );
    loaded.cpu.gpr[3] = name_ptr;
    loaded.cpu.gpr[4] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(!loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Game Folder/Scores"));
    assert!(loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Game Folder/Keep"));

    // A second delete of the same full pathname reports fnfErr.
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = name_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));

    // Create of the same full pathname now succeeds in the named folder.
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::Create;
    loaded.imports[0].symbol_name = "Create".to_string();
    loaded.cpu.gpr[3] = name_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"SKUL");
    loaded.cpu.gpr[6] = u32::from_be_bytes(*b"SCOR");
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Game Folder/Scores" && file.file_type == u32::from_be_bytes(*b"SCOR")));
}

#[test]
fn hle_import_runner_uses_typed_delete_by_name_operation() {
    let pef = synthetic_pef_with_import(b"PBHDelete");
    let mut loaded = load_pef_application(&pef).unwrap();
    let folder_id = PPC_FIRST_DYNAMIC_DIR_ID;
    loaded.vfs_directories.push(PpcVfsDirectory {
        dir_id: folder_id,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Typed Folder".to_string(),
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        finder_flags: 0,
        dirty: false,
    });
    for path in ["Victim", "Typed Folder/Victim"] {
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: path.to_string(),
            data: Vec::new().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
    }
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Typed Folder/Victim".to_string(),
        position: 0,
    });
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(pb, vec![0; 64]);
    loaded.memory.add_region(name_ptr, vec![0; 64]);
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 48, folder_id).unwrap();
    write_ppc_pstring(&mut loaded.memory, name_ptr, b"Victim");
    loaded.cpu.gpr[3] = pb;

    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::DeleteByName(
            PpcDeleteByNameOperation::HierarchicalParameterBlock
        )
    );
    loaded.imports[0].symbol_name = "PBDelete".to_string();
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_F_BSY_ERR));
    assert!(loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Typed Folder/Victim"));

    loaded
        .process_file_system
        .with_mut(|file_system| file_system.files.with_mut(|files| files.clear()));
    loaded.push_resource_file(PpcResourceFileRecord {
        writable: None,
        ref_num: PPC_FIRST_FILE_REF_NUM + 1,
        path: "Typed Folder/Victim".to_string(),
    });
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = pb;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_F_BSY_ERR));
    assert!(loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Typed Folder/Victim"));

    loaded
        .process_file_system
        .with_resource_manager_mut(|manager| manager.resource_files.clear());
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = pb;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.vfs_files.iter().any(|file| file.path == "Victim"));
    assert!(!loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Typed Folder/Victim"));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DeleteByName(
        PpcDeleteByNameOperation::LegacyParameterBlock,
    );
    loaded.imports[0].symbol_name = "PBHDelete".to_string();
    loaded.cpu.gpr[3] = pb;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(!loaded.vfs_files.iter().any(|file| file.path == "Victim"));
}

#[test]
fn file_compatibility_imports_pre_resolve_to_typed_operations() {
    for (symbol, operation) in [
        ("OpenDF", PpcFileCompatibilityOperation::OpenDf),
        ("OpenRF", PpcFileCompatibilityOperation::OpenRf),
        ("PBCatSearchSync", PpcFileCompatibilityOperation::PbCatSearchSync),
        ("PBCloseWDSync", PpcFileCompatibilityOperation::PbCloseWdSync),
        ("PBDirCreateSync", PpcFileCompatibilityOperation::PbDirCreateSync),
        ("PBGetFPosSync", PpcFileCompatibilityOperation::PbGetFPosSync),
        ("PBGetWDInfoSync", PpcFileCompatibilityOperation::PbGetWdInfoSync),
        ("PBHGetVolParmsSync", PpcFileCompatibilityOperation::PbHGetVolParmsSync),
        ("PBHGetVolSync", PpcFileCompatibilityOperation::PbHGetVolSync),
        ("PBHSetVolSync", PpcFileCompatibilityOperation::PbHSetVolSync),
        ("PBSetVolSync", PpcFileCompatibilityOperation::PbSetVolSync),
        ("PBOpenWDSync", PpcFileCompatibilityOperation::PbOpenWdSync),
        ("create", PpcFileCompatibilityOperation::Create),
        ("fsopen", PpcFileCompatibilityOperation::FsOpen),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::FileCompatibility(operation),
        );
    }
}

#[test]
fn pbsetvolsync_sets_volume_and_reports_errors_in_ioresult() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBSetVolSync")).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(pb, vec![0; 64]);
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::FileCompatibility(PpcFileCompatibilityOperation::PbSetVolSync),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));

    loaded.memory.write_u16_be(pb + 22, 0x7fff).unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::FileCompatibility(PpcFileCompatibilityOperation::PbSetVolSync),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NSV_ERR as u16));
}


#[test]
fn pbhgetvolparmssync_copies_the_shared_attributes_buffer() {
    // Inside Macintosh: Files (1992), pp. 2-147 and following.
    let mut loaded =
        load_pef_application(&synthetic_pef_with_import(b"PBHGetVolParmsSync")).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let buffer = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(pb, vec![0; 64]);
    loaded.memory.add_region(buffer, vec![0; 64]);
    let info = crate::systems::macintosh::file_manager::vol_parms_info();
    for (vref, req_count, result, copied, destination) in [
        (0i16, 64u32, PPC_NO_ERR, 20usize, buffer),
        (PPC_BOOT_VOLUME_REF_NUM, 6, PPC_NO_ERR, 6, buffer),
        (0x7fff, 64, PPC_NSV_ERR, 0, buffer),
        (0, u32::MAX, -50, 0, buffer),
        (0, 6, -50, 0, 0),
        (0, 0, 0, 0, 0),
    ] {
        for offset in 0..32 {
            loaded.memory.write_u8(buffer + offset, 0xEE).unwrap();
        }
        loaded.memory.write_u32_be(pb + 40, 0xDEAD_BEEF).unwrap();
        loaded.memory.write_u16_be(pb + 22, vref as u16).unwrap();
        loaded.memory.write_u32_be(pb + 32, destination).unwrap();
        loaded.memory.write_u32_be(pb + 36, req_count).unwrap();
        loaded.cpu.gpr[3] = pb;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::FileCompatibility(
                PpcFileCompatibilityOperation::PbHGetVolParmsSync,
            ),
        );
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(result));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(result as u16));
        let bytes: Vec<u8> = (0..32)
            .map(|offset| loaded.memory.read_u8(buffer + offset).unwrap())
            .collect();
        assert_eq!(&bytes[..copied], &info[..copied]);
        assert!(bytes[copied..].iter().all(|&byte| byte == 0xEE));
        if result == PPC_NO_ERR {
            assert_eq!(loaded.memory.read_u32_be(pb + 40), Some(copied as u32));
        }
    }
}

#[test]
fn pbhgetvolsync_returns_working_directory_fields_at_wdpb_offsets() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBHGetVolSync"),
        PpcImportDispatcherTarget::FileCompatibility(
            PpcFileCompatibilityOperation::PbHGetVolSync,
        )
    );
    let pef = synthetic_pef_with_import(b"PBHGetVolSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let parameter_block = PPC_DATA_BASE + 0x1000;
    let volume_name = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(parameter_block, vec![0xaa; 64]);
    loaded.memory.add_region(volume_name, vec![0; 64]);
    loaded
        .memory
        .write_u32_be(parameter_block + 18, volume_name)
        .unwrap();
    loaded
        .default_dir_id
        .with_mut(|default_dir_id| *default_dir_id = 0x1234_5678);
    loaded.cpu.gpr[3] = parameter_block;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(parameter_block + 22),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(
        loaded.memory.read_u16_be(parameter_block + 32),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(
        loaded.memory.read_u32_be(parameter_block + 48),
        Some(0x1234_5678)
    );
    assert_eq!(
        loaded.memory.read_u32_be(parameter_block + 28),
        Some(0),
        "ioWDProcID is cleared for the current process"
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, volume_name),
        Some(TrapDispatcher::boot_volume_name().as_bytes().to_vec())
    );
}

#[test]
fn native_parameter_block_working_directory_lifecycle_uses_process_registry() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PBCloseWDSync"),
        PpcImportDispatcherTarget::FileCompatibility(
            PpcFileCompatibilityOperation::PbCloseWdSync,
        )
    );
    let pef = synthetic_pef_with_import(b"PBOpenWDSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let parameter_block = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(parameter_block, vec![0; 64]);
    loaded
        .memory
        .write_u16_be(parameter_block + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded
        .memory
        .write_u32_be(parameter_block + 28, 0x1234_5678)
        .unwrap();
    loaded
        .memory
        .write_u32_be(parameter_block + 48, PPC_PREFERENCES_DIR_ID)
        .unwrap();
    loaded.cpu.gpr[3] = parameter_block;

    let open_probe = loaded.run_with_hle_imports(64);

    assert_eq!(open_probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let wd_ref_num = loaded.memory.read_u16_be(parameter_block + 22).unwrap() as i16;
    assert_ne!(wd_ref_num, PPC_BOOT_VOLUME_REF_NUM);
    assert_eq!(
        loaded.working_directories.get(&wd_ref_num),
        Some(&ProcessWorkingDirectory {
            ref_num: wd_ref_num,
            volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
            dir_id: PPC_PREFERENCES_DIR_ID,
            proc_id: 0x1234_5678,
        })
    );

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FileCompatibility(
        PpcFileCompatibilityOperation::PbGetWdInfoSync,
    );
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = loaded.halt_pc;
    loaded.cpu.gpr[3] = parameter_block;
    loaded
        .memory
        .write_u16_be(parameter_block + 22, wd_ref_num as u16)
        .unwrap();
    loaded.memory.write_u16_be(parameter_block + 26, 0).unwrap();

    let info_probe = loaded.run_with_hle_imports(64);

    assert_eq!(info_probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(parameter_block + 32),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(
        loaded.memory.read_u32_be(parameter_block + 48),
        Some(PPC_PREFERENCES_DIR_ID)
    );
    assert_eq!(
        loaded.memory.read_u32_be(parameter_block + 28),
        Some(0x1234_5678)
    );

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FileCompatibility(
        PpcFileCompatibilityOperation::PbCloseWdSync,
    );
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = loaded.halt_pc;
    loaded.cpu.gpr[3] = parameter_block;
    loaded
        .memory
        .write_u16_be(parameter_block + 22, wd_ref_num as u16)
        .unwrap();

    let close_probe = loaded.run_with_hle_imports(64);

    assert_eq!(close_probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(!loaded.working_directories.contains_key(&wd_ref_num));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = loaded.halt_pc;
    loaded.cpu.gpr[3] = parameter_block;
    loaded
        .memory
        .write_u16_be(parameter_block + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();

    let volume_close_probe = loaded.run_with_hle_imports(64);

    assert_eq!(volume_close_probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
}

#[test]
fn hle_import_runner_gets_desktop_database_path_for_boot_volume() {
    let pef = synthetic_pef_with_import(b"PBDTGetPath");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(pb, vec![0; 26]);
    let _ = loaded.memory.write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16);
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NO_ERR as u16));
    assert_eq!(loaded.memory.read_u16_be(pb + 24), Some(0x7f00));
}

#[test]
fn hle_import_runner_reports_missing_desktop_comment() {
    let pef = synthetic_pef_with_import(b"PBDTGetCommentSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(pb, vec![0; 44]);
    let _ = loaded.memory.write_u16_be(pb + 24, 0x7f00);
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-5012));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some((-5012i16) as u16));
    assert_eq!(loaded.memory.read_u32_be(pb + 40), Some(0));
}

#[test]
fn pbh_get_v_info_uses_reference_for_bare_names_and_zero_index() {
    for (index, reference, name, expected) in [
        (-1i16, 0i16, b"UnrealTournament.ini".as_slice(), PPC_NO_ERR),
        (-1, i16::MIN, b"UnrealTournament.ini".as_slice(), PPC_NSV_ERR),
        (0, 0, b"Unknown Volume:File".as_slice(), PPC_NO_ERR),
        (0, i16::MIN, b"Macintosh HD:File".as_slice(), PPC_NSV_ERR),
        (-1, 0, b"Unknown Volume:File".as_slice(), PPC_NSV_ERR),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBHGetVInfoSync")).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 0x100;
        loaded.memory.add_region(pb, vec![0; 0x200]);
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded.memory.write_u16_be(pb + 22, reference as u16).unwrap();
        loaded.memory.write_u16_be(pb + 28, index as u16).unwrap();
        assert!(ppc_write_pstring_bytes(&mut loaded.memory, name_ptr, name));
        loaded.cpu.gpr[3] = pb;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(expected));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(expected as u16));
        if expected == PPC_NO_ERR {
            assert_eq!(loaded.memory.read_u16_be(pb + 22), Some(PPC_BOOT_VOLUME_REF_NUM as u16));
            assert_eq!(ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(),
                Some(crate::trap::TrapDispatcher::boot_volume_name().as_bytes()));
        } else {
            assert_eq!(ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).as_deref(), Some(name));
        }
    }
}
#[test]
fn pb_h_rename_sync_reports_errors_without_mutating_files() {
    let pef = synthetic_pef_with_import(b"PBHRenameSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let old_ptr = pb + 0x100;
    let new_ptr = pb + 0x200;
    loaded.memory.add_region(pb, vec![0; 0x300]);
    loaded.memory.write_u32_be(pb + 18, old_ptr).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 28, new_ptr).unwrap();
    loaded
        .memory
        .write_u32_be(pb + 48, PPC_ROOT_DIR_ID)
        .unwrap();
    for name in ["Source", "Other"] {
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: name.to_string(),
            data: b"unchanged".to_vec().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
    }
    for (old, new, expected) in [
        ("Absent", "New", PPC_FNF_ERR),
        ("Source", "Other", PPC_DUP_FN_ERR),
        ("Source", "Folder:Moved", PPC_BD_NAM_ERR),
    ] {
        write_ppc_pstring(&mut loaded.memory, old_ptr, old.as_bytes());
        write_ppc_pstring(&mut loaded.memory, new_ptr, new.as_bytes());
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = pb;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(expected));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(expected as u16));
        assert!(loaded.vfs_files.iter().all(|file| !file.dirty));
        assert_eq!(loaded.vfs_files[0].path, "Source");
        assert!(loaded.take_deleted_vfs_file_paths().is_empty());
    }
    write_ppc_pstring(&mut loaded.memory, old_ptr, b"Source");
    write_ppc_pstring(&mut loaded.memory, new_ptr, b"Fresh");
    loaded.memory.add_readonly_region(pb + 16, vec![0x12, 0x34]);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = pb;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(0x1234));
    assert_eq!(loaded.vfs_files[0].path, "Source");
    assert!(loaded.vfs_files.iter().all(|file| !file.dirty));
    assert!(loaded.take_deleted_vfs_file_paths().is_empty());
    for invalid_pb in [0, u32::MAX - 16] {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = invalid_pb;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        assert_eq!(loaded.vfs_files[0].path, "Source");
    }
}

#[test]
fn pb_rename_sync_uses_basic_block_and_default_directory() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBRenameSync")).unwrap();
    loaded
        .default_dir_id
        .with_mut(|dir| *dir = PPC_PREFERENCES_DIR_ID);
    let pb = PPC_DATA_BASE + 0x5000;
    let old_ptr = pb + 0x100;
    let new_ptr = pb + 0x200;
    loaded.memory.add_region(pb, vec![0; 32]);
    loaded.memory.add_region(old_ptr, vec![0; 64]);
    loaded.memory.add_region(new_ptr, vec![0; 64]);
    write_ppc_pstring(&mut loaded.memory, old_ptr, b"Old Log");
    write_ppc_pstring(&mut loaded.memory, new_ptr, b"New Log");
    loaded.memory.write_u32_be(pb + 18, old_ptr).unwrap();
    loaded.memory.write_u32_be(pb + 28, new_ptr).unwrap();
    assert_eq!(loaded.memory.read_u32_be(pb + 48), None);
    let original_path = "System Folder/Preferences/Old Log";
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: original_path.into(),
        data: b"data fork".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: original_path.into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 13,
        raw_data: Some(b"resource fork".to_vec().into()),
        map_attrs: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: original_path.into(),
        position: 3,
    });
    loaded.cpu.gpr[3] = pb;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(0));
    assert_eq!(
        loaded.vfs_files[0].path,
        "System Folder/Preferences/New Log"
    );
    assert_eq!(loaded.vfs_resource_files[0].path, loaded.vfs_files[0].path);
    assert_eq!(loaded.files[0].path, loaded.vfs_files[0].path);
    assert_eq!(loaded.files[0].position, 3);
    assert_eq!(loaded.take_dirty_vfs_files()[0].data, b"data fork");
    assert_eq!(
        loaded.take_dirty_vfs_resource_forks()[0].data,
        b"resource fork"
    );
    assert_eq!(loaded.take_deleted_vfs_file_paths(), vec![original_path]);
}

#[test]
fn pb_rename_sync_validates_pathnames_and_result_before_mutation() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBRenameSync")).unwrap();
    let pb = PPC_DATA_BASE + 0x5000;
    let old_ptr = pb + 0x100;
    let new_ptr = pb + 0x200;
    loaded.memory.add_region(pb, vec![0; 32]);
    loaded.memory.add_region(old_ptr, vec![0; 128]);
    loaded.memory.add_region(new_ptr, vec![0; 128]);
    loaded.memory.write_u32_be(pb + 18, old_ptr).unwrap();
    loaded.memory.write_u32_be(pb + 28, new_ptr).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "System Folder/Preferences/Source".into(),
        data: b"unchanged".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    for (old, new, error) in [
        (":System Folder:Preferences:Source", "New", PPC_BD_NAM_ERR),
        (
            ":System Folder:Preferences:Source",
            ":System Folder:Moved",
            PPC_BD_NAM_ERR,
        ),
        (
            ":System Folder:Preferences:Absent",
            ":System Folder:Preferences:New",
            PPC_FNF_ERR,
        ),
    ] {
        write_ppc_pstring(&mut loaded.memory, old_ptr, old.as_bytes());
        write_ppc_pstring(&mut loaded.memory, new_ptr, new.as_bytes());
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = pb;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(error));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(error as u16));
        assert_eq!(loaded.vfs_files[0].path, "System Folder/Preferences/Source");
        assert!(!loaded.vfs_files[0].dirty);
        assert!(loaded.take_deleted_vfs_file_paths().is_empty());
    }
    write_ppc_pstring(
        &mut loaded.memory,
        old_ptr,
        b":System Folder:Preferences:Source",
    );
    write_ppc_pstring(
        &mut loaded.memory,
        new_ptr,
        b":System Folder:Preferences:New",
    );
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = pb;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.vfs_files[0].path, "System Folder/Preferences/New");

    write_ppc_pstring(
        &mut loaded.memory,
        old_ptr,
        b":System Folder:Preferences:New",
    );
    write_ppc_pstring(
        &mut loaded.memory,
        new_ptr,
        b":System Folder:Preferences:Forbidden",
    );
    loaded.take_deleted_vfs_file_paths();
    loaded.memory.add_readonly_region(pb + 16, vec![0x12, 0x34]);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = pb;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(0x1234));
    assert_eq!(loaded.vfs_files[0].path, "System Folder/Preferences/New");
    assert!(loaded.take_deleted_vfs_file_paths().is_empty());
}

#[test]
fn pb_resolve_file_id_ref_sync_round_trips_catalogue_id_and_preserves_inputs_on_error() {
    let pef = synthetic_pef_with_import(b"PBResolveFileIDRefSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let name = pb + 128;
    let path = "System Folder/Preferences/File ID Test";
    loaded.memory.add_region(pb, vec![0; 512]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: path.to_string(),
        data: b"data".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    write_ppc_pstring(&mut loaded.memory, name, b"File ID Test");
    loaded.memory.write_u32_be(pb + 18, name).unwrap();
    loaded
        .memory
        .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
        .unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBGetCatInfo);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let id = loaded.memory.read_u32_be(pb + 48).unwrap();
    loaded.memory.write_u32_be(pb + 54, id).unwrap();
    loaded.memory.write_u32_be(pb + 48, 0x1234).unwrap();
    write_ppc_pstring(&mut loaded.memory, name, b"");
    loaded.cpu.gpr[3] = pb;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBResolveFileIDRef);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, name),
        Some(b"File ID Test".to_vec())
    );
    assert_eq!(
        loaded.memory.read_u32_be(pb + 48),
        Some(PPC_PREFERENCES_DIR_ID)
    );

    loaded.memory.write_u32_be(pb + 54, 0xdead_beef).unwrap();
    loaded.memory.write_u32_be(pb + 48, 0x1234).unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBResolveFileIDRef);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_FNF_ERR as u16));
    assert_eq!(loaded.memory.read_u32_be(pb + 48), Some(0x1234));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, name),
        Some(b"File ID Test".to_vec())
    );

    loaded.memory.write_u32_be(pb + 54, id).unwrap();
    loaded.memory.write_u32_be(pb + 18, 0).unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBResolveFileIDRef);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(pb + 48),
        Some(PPC_PREFERENCES_DIR_ID)
    );
}

#[test]
fn pb_resolve_file_id_ref_sync_handles_resource_only_files_and_rejects_short_output() {
    let pef = synthetic_pef_with_import(b"PBResolveFileIDRefSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let short_name = PPC_DATA_BASE + 0x3000;
    let path = "System Folder/Preferences/Resource Only";
    loaded.memory.add_region(pb, vec![0; 128]);
    loaded.memory.add_region(short_name, vec![0]);
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: path.to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 0,
        raw_data: None,
        map_attrs: 0,
        dirty: false,
    });
    loaded
        .memory
        .write_u32_be(pb + 54, ppc_synthetic_file_id(path))
        .unwrap();
    loaded.memory.write_u32_be(pb + 18, short_name).unwrap();
    loaded.memory.write_u32_be(pb + 48, 0x1234).unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBResolveFileIDRef);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.memory.read_u32_be(pb + 48), Some(0x1234));
    assert_eq!(loaded.memory.read_u8(short_name), Some(0));

    loaded.memory.write_u32_be(pb + 18, 0).unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBResolveFileIDRef);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(pb + 48),
        Some(PPC_PREFERENCES_DIR_ID)
    );

    loaded
        .memory
        .write_u16_be(pb + 22, (-99i16) as u16)
        .unwrap();
    loaded.memory.write_u32_be(pb + 48, 0x1234).unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBResolveFileIDRef);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NSV_ERR as u16));
    assert_eq!(loaded.memory.read_u32_be(pb + 48), Some(0x1234));
}

#[test]
fn open_rf_perm_resolves_current_directory_and_preserves_current_on_reopen() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"OpenRFPerm")).unwrap();
    loaded
        .default_dir_id
        .with_mut(|dir| *dir = PPC_PREFERENCES_DIR_ID);
    loaded
        .memory
        .write_u32_be(
            crate::memory::globals::addr::CUR_DIR_STORE,
            PPC_PREFERENCES_DIR_ID,
        )
        .unwrap();
    let name = PPC_DATA_BASE + 0x6000;
    loaded.memory.add_region(name, vec![0; 64]);
    write_ppc_pstring(&mut loaded.memory, name, b"Prefs");
    for path in ["Prefs", "System Folder/Preferences/Prefs"] {
        loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
            path: path.into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            resource_len: 0,
            raw_data: None,
            map_attrs: 0,
            dirty: false,
        });
    }
    loaded.cpu.gpr[3] = name;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 1;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    let reference = loaded.cpu.gpr[3] as u16 as i16;
    assert_eq!(loaded.resource_files.len(), 1);
    assert_eq!(
        loaded.resource_files[0].path,
        "System Folder/Preferences/Prefs"
    );
    assert_eq!(*loaded.process_file_system.current_resource_file, reference);
    loaded
        .process_file_system
        .current_resource_file
        .with_mut(|current| *current = 0);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = name;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 1;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR, "reopen ResError");
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(reference));
    assert_eq!(*loaded.process_file_system.current_resource_file, 0);
    assert_eq!(loaded.resource_files.len(), 1);
}

#[test]
fn open_rf_perm_failure_does_not_create_a_resource_fork() {
    for (volume, permission, expected) in [
        (0u32, 1u32, PPC_FNF_ERR),
        (0x1234, 1, PPC_NSV_ERR),
        (0, 255, PPC_PARAM_ERR),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"OpenRFPerm")).unwrap();
        let name = PPC_DATA_BASE + 0x6000;
        loaded.memory.add_region(name, vec![0; 64]);
        write_ppc_pstring(&mut loaded.memory, name, b"Missing");
        loaded.cpu.gpr[3] = name;
        loaded.cpu.gpr[4] = volume;
        loaded.cpu.gpr[5] = permission;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-1));
        assert_eq!(loaded.test_resource_error(), expected);
        assert!(loaded.resource_files.is_empty());
        assert!(loaded.vfs_resource_files.is_empty());
    }
}

#[test]
fn open_rf_perm_read_only_blocks_updates_and_keeps_first_open_mode() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"OpenRFPerm")).unwrap();
    loaded
        .default_dir_id
        .with_mut(|directory| *directory = PPC_ROOT_DIR_ID);
    loaded
        .memory
        .write_u32_be(crate::memory::globals::addr::CUR_DIR_STORE, PPC_ROOT_DIR_ID)
        .unwrap();
    let name = PPC_DATA_BASE + 0x6000;
    loaded.memory.add_region(name, vec![0; 64]);
    write_ppc_pstring(&mut loaded.memory, name, b"Read Only");
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "Read Only".into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 0,
        raw_data: None,
        map_attrs: 0,
        dirty: false,
    });
    loaded.cpu.gpr[3] = name;
    loaded.cpu.gpr[4] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
    loaded.cpu.gpr[5] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenRFPerm);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    let reference = loaded.cpu.gpr[3];
    assert_eq!(loaded.resource_files[0].writable, Some(false));
    loaded.cpu.gpr[3] = reference;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateResFile);
    assert_eq!(loaded.test_resource_error(), PPC_RES_ATTR_ERR);
    assert!(!loaded.vfs_resource_files[0].dirty);
    loaded.cpu.gpr[3] = name;
    loaded.cpu.gpr[4] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
    loaded.cpu.gpr[5] = 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenRFPerm);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    assert_eq!(loaded.cpu.gpr[3], reference);
    assert_eq!(loaded.resource_files.len(), 1);
    assert_eq!(loaded.resource_files[0].writable, Some(false));
    loaded.cpu.gpr[3] = reference;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseResFile);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    assert!(loaded.resource_files.is_empty());
    assert!(!loaded.vfs_resource_files[0].dirty);
}

#[test]
fn pb_get_cat_info_preserves_literal_slash_and_macroman_basename() {
    for resource_only in [false, true] {
        let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 256]);
        write_ppc_pstring(&mut loaded.memory, name_ptr, b"");
        loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u16_be(pb + 28, 1).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        let encoded = crate::trap::TrapDispatcher::encode_hfs_component_for_vfs("Café/Level");
        let path = format!("System Folder/Preferences/{encoded}");
        if resource_only {
            loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
                path: path.clone(),
                creator: u32::from_be_bytes(*b"TEST"),
                file_type: u32::from_be_bytes(*b"TEXT"),
                finder_flags: 0,
                resource_len: 9,
                raw_data: Some(b"unchanged".to_vec().into()),
                map_attrs: 0,
                dirty: false,
            });
        } else {
            loaded.push_test_vfs_file(PpcVfsFileRecord {
                path: path.clone(),
                data: b"unchanged".to_vec().into(),
                creator: u32::from_be_bytes(*b"TEST"),
                file_type: u32::from_be_bytes(*b"TEXT"),
                finder_flags: 0,
                dirty: false,
            });
        }
        loaded.cpu.gpr[3] = pb;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).unwrap(),
            b"Caf\x8e/Level"
        );
        let entry = ppc_catalog_entry_for_lookup(
            &[],
            &loaded.vfs_directories,
            &loaded.vfs_files,
            &loaded.vfs_resource_files,
            PPC_PREFERENCES_DIR_ID,
            b"Caf\x8e/Level",
            0,
        )
        .expect("enumerated guest basename must resolve to the same file");
        assert_eq!(entry.path, path);
        assert_eq!(entry.name, b"Caf\x8e/Level");
        let spec_ptr = pb + 0x200;
        loaded
            .memory
            .add_region(spec_ptr, vec![0; PPC_FSSPEC_SIZE as usize]);
        loaded.cpu.gpr[3] = ppc_i16_result(PPC_BOOT_VOLUME_REF_NUM);
        loaded.cpu.gpr[4] = PPC_PREFERENCES_DIR_ID;
        loaded.cpu.gpr[5] = name_ptr;
        loaded.cpu.gpr[6] = spec_ptr;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::FSMakeFSSpec);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, spec_ptr + 6).unwrap(),
            b"Caf\x8e/Level"
        );
        let directories = loaded.vfs_directories.clone();
        let files = loaded.vfs_files.clone();
        let resources = loaded.vfs_resource_files.clone();
        assert_eq!(
            ppc_path_for_fsspec(&mut loaded.memory, &directories, spec_ptr, &[]),
            Ok(path.clone())
        );
        assert_eq!(
            ppc_existing_path_for_fsspec(
                &mut loaded.memory,
                &directories,
                &files,
                &resources,
                spec_ptr,
                &[],
            ),
            Ok(path.clone())
        );
        if !resource_only {
            assert_eq!(
                ppc_existing_data_path_for_fsspec(
                    &mut loaded.memory,
                    &directories,
                    &files,
                    spec_ptr,
                    &[],
                ),
                Ok(path.clone())
            );
        }
    }
}


#[test]
fn hierarchical_create_resolves_registered_working_directory_and_preserves_exclusive_errors() {
    for (requested_dir, expected_path) in
        [(0, "Lock Folder/Player.0"), (PPC_ROOT_DIR_ID, "Player.0")]
    {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"HCreate")).unwrap();
        let folder_id = PPC_FIRST_DYNAMIC_DIR_ID;
        loaded.vfs_directories.push(PpcVfsDirectory {
            dir_id: folder_id,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: "Lock Folder".to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
        loaded.working_directories.with_mut(|directories| {
            directories.insert(
                32,
                ProcessWorkingDirectory {
                    ref_num: 32,
                    volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                    dir_id: folder_id,
                    proc_id: 0,
                },
            );
        });
        let name = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(name, b"\x08Player.0".to_vec());
        loaded.cpu.gpr[3] = 32;
        loaded.cpu.gpr[4] = requested_dir;
        loaded.cpu.gpr[5] = name;
        loaded.cpu.gpr[6] = u32::from_be_bytes(*b"nhck");
        loaded.cpu.gpr[7] = u32::from_be_bytes(*b"LEVL");
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HCreate);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        let file = loaded
            .vfs_files
            .iter()
            .find(|file| file.path == expected_path)
            .unwrap();
        assert_eq!(file.creator, u32::from_be_bytes(*b"nhck"));
        assert_eq!(file.file_type, u32::from_be_bytes(*b"LEVL"));
        assert!(file.data.is_empty());
        assert!(file.dirty);
        let count = loaded.vfs_files.len();
        loaded.cpu.gpr[3] = 32;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HCreate);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DUP_FN_ERR));
        assert_eq!(loaded.vfs_files.len(), count);
        loaded.cpu.gpr[3] = 33;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HCreate);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));
        assert_eq!(loaded.vfs_files.len(), count);
        loaded.cpu.gpr[3] = 32;
        loaded.cpu.gpr[4] = 0x7fff_ffff;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HCreate);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DIR_NF_ERR));
        assert_eq!(loaded.vfs_files.len(), count);
    }
}

#[test]
fn pb_get_volume_info_enumerates_the_boot_volume_then_ends() {
    let pef = synthetic_pef_with_import(b"PBGetVolumeInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let info = pb + 0x100;
    let name = pb + 0x200;
    let root = pb + 0x300;
    loaded.memory.add_region(pb, vec![0; 0x400]);
    loaded.memory.write_u32_be(pb + 24, 1).unwrap();
    loaded.memory.write_u32_be(pb + 32, info).unwrap();
    loaded.memory.write_u32_be(pb + 36, name).unwrap();
    loaded.memory.write_u32_be(pb + 40, root).unwrap();
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(pb + 22),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(loaded.memory.read_u32_be(info + 56), Some(4096));
    let volume_name = crate::trap::TrapDispatcher::boot_volume_name();
    assert_eq!(
        loaded.memory.read_u16_be(name),
        Some(volume_name.encode_utf16().count() as u16)
    );
    assert_eq!(
        loaded.memory.read_u16_be(name + 2),
        volume_name.encode_utf16().next()
    );
    // The root directory FSRef names the volume inside fsRtParID.
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, root, 4).as_deref(),
        Some(&b"SyFR"[..])
    );
    assert_eq!(
        loaded.memory.read_u16_be(root + 4),
        Some(PPC_BOOT_VOLUME_REF_NUM as u16)
    );
    assert_eq!(loaded.memory.read_u32_be(root + 6), Some(1));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, root + 10),
        Some(encode_mac_roman_lossy(volume_name))
    );

    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(pb, vec![0; 0x400]);
    loaded.memory.write_u32_be(pb + 24, 99).unwrap();
    loaded.cpu.gpr[3] = pb;

    loaded.run_with_hle_imports(64);

    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_NSV_ERR as u16));
}

#[test]
fn pb_get_cat_info_names_the_root_directory_after_its_volume() {
    let pef = synthetic_pef_with_import(b"PBGetCatInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let name = pb + 0x100;
    loaded.memory.add_region(pb, vec![0; 0x200]);
    loaded.memory.write_u32_be(pb + 18, name).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u16_be(pb + 28, (-1i16) as u16).unwrap();
    loaded.memory.write_u32_be(pb + 48, PPC_ROOT_DIR_ID).unwrap();
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, name).as_deref(),
        Some(crate::trap::TrapDispatcher::boot_volume_name().as_bytes())
    );
}

#[test]
fn rename_and_c_string_finfo_glue_use_the_default_directory() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"Rename")).unwrap();
    // The runner re-reads the default directory from CurDirStore after each
    // call.
    loaded
        .memory
        .write_u32_be(
            crate::memory::globals::addr::CUR_DIR_STORE,
            PPC_PREFERENCES_DIR_ID,
        )
        .unwrap();
    loaded
        .default_dir_id
        .with_mut(|dir| *dir = PPC_PREFERENCES_DIR_ID);
    let base = PPC_DATA_BASE + 0x5000;
    let (old_ptr, new_ptr, finfo) = (base, base + 0x40, base + 0x80);
    loaded.memory.add_region(base, vec![0; 0x100]);
    write_ppc_pstring(&mut loaded.memory, old_ptr, b"Old Log");
    write_ppc_pstring(&mut loaded.memory, new_ptr, b"New Log");
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "System Folder/Preferences/Old Log".into(),
        data: b"data fork".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.cpu.gpr[3] = old_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = new_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::Rename);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.vfs_files[0].path,
        "System Folder/Preferences/New Log"
    );

    // setfinfo and getfinfo take C strings and leave them as C strings.
    loaded.memory.write_bytes(new_ptr, b"New Log\0").unwrap();
    loaded
        .memory
        .write_u32_be(finfo, u32::from_be_bytes(*b"TEXT"))
        .unwrap();
    loaded
        .memory
        .write_u32_be(finfo + 4, u32::from_be_bytes(*b"ttxt"))
        .unwrap();
    loaded.cpu.gpr[3] = new_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = finfo;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::SetFInfo { c_string: true },
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.vfs_files[0].file_type, u32::from_be_bytes(*b"TEXT"));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, new_ptr, 8),
        Some(b"New Log\0".to_vec())
    );

    loaded.memory.write_u32_be(finfo, 0).unwrap();
    loaded.cpu.gpr[3] = new_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = finfo;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetFInfoCString);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(finfo + 4),
        Some(u32::from_be_bytes(*b"ttxt"))
    );
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, new_ptr, 8),
        Some(b"New Log\0".to_vec())
    );
}

#[test]
fn pb_write_preserves_unwritten_tail_and_extends_only_past_eof() {
    for (offset, count, expected) in [
        (0u32, 2u32, b"XYcdefghij".as_slice()),
        (4, 2, b"abcdXYghij".as_slice()),
        (4, 0, b"abcdefghij".as_slice()),
        (12, 2, b"abcdefghij\0\0XY".as_slice()),
    ] {
        let pef = synthetic_pef_with_import(b"PBWriteSync");
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let buffer = pb + 0x80;
        loaded.memory.add_region(pb, vec![0; 0x100]);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Data/record".to_string(),
            data: b"abcdefghij".to_vec().into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        loaded.push_test_open_file(PpcFileRecord {
            ref_num: PPC_FIRST_FILE_REF_NUM,
            path: "Data/record".to_string(),
            position: 0,
        });
        loaded
            .writable_refnums
            .insert(PPC_FIRST_FILE_REF_NUM as u16);
        loaded.memory.write_u8(buffer, b'X').unwrap();
        loaded.memory.write_u8(buffer + 1, b'Y').unwrap();
        loaded
            .memory
            .write_u16_be(pb + 24, PPC_FIRST_FILE_REF_NUM as u16)
            .unwrap();
        loaded.memory.write_u32_be(pb + 32, buffer).unwrap();
        loaded.memory.write_u32_be(pb + 36, count).unwrap();
        loaded.memory.write_u16_be(pb + 44, 1).unwrap();
        loaded.memory.write_u32_be(pb + 46, offset).unwrap();
        loaded.cpu.gpr[3] = pb;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(
            loaded.vfs_files[0].data.as_slice(),
            expected,
            "offset={offset}, count={count}"
        );
        assert_eq!(loaded.memory.read_u32_be(pb + 40), Some(count));
        assert_eq!(loaded.memory.read_u32_be(pb + 46), Some(offset + count));
        assert_eq!(loaded.files[0].position, offset + count);
    }
}

#[test]
fn ppc_pb_get_fcb_info_reports_file_manager_resource_fork_under_its_own_folder() {
    let pb = 0x2000;
    let name = 0x2100;
    let mut memory = PpcSectionMem::new();
    memory.add_region(pb, vec![0; 0x200]);
    let directories = initial_ppc_vfs_directories();
    let path = "System Folder/Preferences/Test File";
    let files = vec![PpcFileRecord {
        ref_num: 2,
        path: format!("{PPC_OPEN_RESOURCE_FORK_PREFIX}{path}"),
        position: 0,
    }];
    let resource_forks = vec![PpcVfsResourceFileRecord {
        path: path.to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 3,
        raw_data: Some(b"fork".to_vec().into()),
        map_attrs: 0,
        dirty: false,
    }];
    memory.write_u32_be(pb + 18, name).unwrap();
    memory.write_u16_be(pb + 24, 2).unwrap();
    memory.write_u16_be(pb + 28, 0).unwrap();
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = pb;

    assert_eq!(
        ppc_pb_get_fcb_info(
            &cpu,
            &mut memory,
            &files,
            &[],
            &directories,
            &[],
            &resource_forks,
            &[],
            Some(path),
            &[],
        ),
        PPC_NO_ERR
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut memory, name),
        Some(b"Test File".to_vec())
    );
    assert_eq!(memory.read_u16_be(pb + 24), Some(2));
    assert_eq!(memory.read_u16_be(pb + 36), Some(0x0200));
    assert_eq!(memory.read_u32_be(pb + 40), Some(4));
    assert_eq!(memory.read_u32_be(pb + 58), Some(PPC_PREFERENCES_DIR_ID));
}

#[test]
fn h_open_res_file_accepts_hgetvol_working_directory_and_explicit_directory_override() {
    for (requested_vref, requested_dir, expected_path) in [
        (32, 0, "Game Folder/Data/Sounds"),
        (32, PPC_FIRST_DYNAMIC_DIR_ID, "Game Folder/Data/Sounds"),
        (32, PPC_ROOT_DIR_ID, "Data/Sounds"),
        (0, 0, "Game Folder/Data/Sounds"),
        (PPC_BOOT_VOLUME_REF_NUM, 0, "Data/Sounds"),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"HGetVol")).unwrap();
        let app_dir = PPC_FIRST_DYNAMIC_DIR_ID;
        let mut directories = initial_ppc_vfs_directories();
        for (dir_id, parent_dir_id, path) in [
            (app_dir, PPC_ROOT_DIR_ID, "Game Folder"),
            (app_dir + 1, app_dir, "Game Folder/Data"),
            (app_dir + 2, PPC_ROOT_DIR_ID, "Data"),
        ] {
            directories.push(PpcVfsDirectory {
                dir_id,
                parent_dir_id,
                path: path.into(),
                creator: PPC_DIRECTORY_CREATOR,
                file_type: PPC_DIRECTORY_FILE_TYPE,
                finder_flags: 0,
                dirty: false,
            });
        }
        loaded.seed_vfs_directories(directories, app_dir, app_dir + 3);
        loaded.working_directories.with_mut(|directories| {
            directories.insert(
                32,
                ProcessWorkingDirectory {
                    ref_num: 32,
                    volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                    dir_id: app_dir,
                    proc_id: 0,
                },
            );
        });
        loaded
            .application_working_directory_ref_num
            .with_mut(|reference| *reference = 32);
        for path in ["Game Folder/Data/Sounds", "Data/Sounds"] {
            loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
                path: path.into(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                resource_len: 0,
                raw_data: None,
                map_attrs: 0,
                dirty: false,
            });
        }
        let scratch = PPC_DATA_BASE + 0x6000;
        loaded.memory.add_region(scratch, vec![0; 128]);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = scratch;
        loaded.cpu.gpr[5] = scratch + 4;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HGetVol);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.memory.read_u16_be(scratch), Some(32));
        assert_eq!(loaded.memory.read_u32_be(scratch + 4), Some(app_dir));
        write_ppc_pstring(&mut loaded.memory, scratch + 16, b":Data:Sounds");
        loaded.cpu.gpr[3] = requested_vref as u16 as u32;
        loaded.cpu.gpr[4] = requested_dir;
        loaded.cpu.gpr[5] = scratch + 16;
        loaded.cpu.gpr[6] = 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HOpenResFile);
        assert_eq!(
            loaded.test_resource_error(),
            PPC_NO_ERR,
            "vref={requested_vref}, dir={requested_dir}"
        );
        let reference = loaded.cpu.gpr[3] as u16 as i16;
        assert_ne!(reference, -1);
        assert_eq!(loaded.resource_files.len(), 1);
        assert_eq!(loaded.resource_files[0].path, expected_path);
        assert_eq!(*loaded.process_file_system.current_resource_file, reference);

        for (vref, dir, name, error) in [
            (33, 0, b":Data:Sounds".as_slice(), PPC_NSV_ERR),
            (32, 0x7fff_ffff, b":Data:Sounds".as_slice(), PPC_DIR_NF_ERR),
            (32, app_dir, b":Data:Missing".as_slice(), PPC_FNF_ERR),
        ] {
            write_ppc_pstring(&mut loaded.memory, scratch + 16, name);
            loaded.cpu.gpr[3] = vref;
            loaded.cpu.gpr[4] = dir;
            loaded.cpu.gpr[5] = scratch + 16;
            loaded.cpu.gpr[6] = 1;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::HOpenResFile);
            assert_eq!(loaded.cpu.gpr[3] as u16 as i16, -1);
            assert_eq!(loaded.test_resource_error(), error);
            assert_eq!(loaded.resource_files.len(), 1);
            assert_eq!(*loaded.process_file_system.current_resource_file, reference);
            assert_eq!(loaded.vfs_resource_files.len(), 2);
        }
    }
}

#[test]
fn pbdircreatesync_creates_nested_directory_and_returns_catalog_id() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBDirCreateSync")).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let name = pb + 80;
    loaded.memory.add_region(pb, vec![0; 512]);
    write_ppc_pstring(&mut loaded.memory, name, b":Preferences:Temp:");
    loaded.memory.write_u32_be(pb + 18, name).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded
        .memory
        .write_u32_be(pb + 48, PPC_SYSTEM_FOLDER_DIR_ID)
        .unwrap();
    loaded.cpu.gpr[3] = pb;
    let expected_id = *loaded.next_vfs_dir_id;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::FileCompatibility(
            PpcFileCompatibilityOperation::PbDirCreateSync,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(0));
    assert_eq!(loaded.memory.read_u32_be(pb + 48), Some(expected_id));
    let directory = loaded
        .vfs_directories
        .iter()
        .find(|dir| dir.dir_id == expected_id)
        .unwrap();
    assert_eq!(directory.path, "System Folder/Preferences/Temp");
    assert_eq!(directory.parent_dir_id, PPC_PREFERENCES_DIR_ID);
    assert!(directory.dirty);
    assert_eq!(loaded.next_vfs_dir_id, expected_id + 1);

    // A duplicate must not allocate another ID or overwrite the input parent.
    loaded
        .memory
        .write_u32_be(pb + 48, PPC_SYSTEM_FOLDER_DIR_ID)
        .unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::FileCompatibility(
            PpcFileCompatibilityOperation::PbDirCreateSync,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_DUP_FN_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(pb + 16),
        Some(PPC_DUP_FN_ERR as u16)
    );
    assert_eq!(
        loaded.memory.read_u32_be(pb + 48),
        Some(PPC_SYSTEM_FOLDER_DIR_ID)
    );
    assert_eq!(loaded.next_vfs_dir_id, expected_id + 1);
}

#[test]
fn pbdircreatesync_resolves_a_full_pathname_from_its_volume_as_68k_does() {
    // A name that starts with a character other than a colon and contains
    // one is a full pathname: its volume name overrides ioVRefNum and
    // ioDirID (Inside Macintosh: Files (1992), p. 2-29).
    let boot = crate::systems::macintosh::file_manager::BOOT_VOLUME_NAME;
    let full = format!("{boot}:System Folder:Full");
    for (path, expected) in [
        (full.as_bytes(), "System Folder/Full"),
        (&b":Partial"[..], "System Folder/Preferences/Partial"),
    ] {
        let mut loaded =
            load_pef_application(&synthetic_pef_with_import(b"PBDirCreateSync")).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        let name = pb + 80;
        loaded.memory.add_region(pb, vec![0; 512]);
        write_ppc_pstring(&mut loaded.memory, name, path);
        loaded.memory.write_u32_be(pb + 18, name).unwrap();
        loaded
            .memory
            .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
            .unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_PREFERENCES_DIR_ID)
            .unwrap();
        loaded.cpu.gpr[3] = pb;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::FileCompatibility(
                PpcFileCompatibilityOperation::PbDirCreateSync,
            ),
        );
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR), "{expected}");
        let created = loaded.memory.read_u32_be(pb + 48).unwrap();
        let directory = loaded
            .vfs_directories
            .iter()
            .find(|dir| dir.dir_id == created)
            .unwrap();
        assert_eq!(directory.path, expected);
    }
}

#[test]
fn pbdircreatesync_reports_missing_parent_bad_volume_and_bad_parameter() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PBDirCreateSync")).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    let name = pb + 80;
    loaded.memory.add_region(pb, vec![0; 512]);
    let initial_dirs = loaded.vfs_directories.len();
    let initial_id = *loaded.next_vfs_dir_id;
    for (path, vref, expected) in [
        (
            &b":Absent:Temp:"[..],
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_DIR_NF_ERR,
        ),
        (&b"Temp"[..], 1234, PPC_NSV_ERR),
        (&b""[..], PPC_BOOT_VOLUME_REF_NUM, PPC_BD_NAM_ERR),
    ] {
        write_ppc_pstring(&mut loaded.memory, name, path);
        loaded.memory.write_u32_be(pb + 18, name).unwrap();
        loaded.memory.write_u16_be(pb + 22, vref as u16).unwrap();
        loaded
            .memory
            .write_u32_be(pb + 48, PPC_SYSTEM_FOLDER_DIR_ID)
            .unwrap();
        loaded.cpu.gpr[3] = pb;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::FileCompatibility(
                PpcFileCompatibilityOperation::PbDirCreateSync,
            ),
        );
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(expected));
        assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(expected as u16));
        assert_eq!(
            loaded.memory.read_u32_be(pb + 48),
            Some(PPC_SYSTEM_FOLDER_DIR_ID)
        );
        assert_eq!(loaded.vfs_directories.len(), initial_dirs);
        assert_eq!(loaded.next_vfs_dir_id, initial_id);
    }
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::FileCompatibility(
            PpcFileCompatibilityOperation::PbDirCreateSync,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn pb_get_v_info_fills_only_the_64_byte_volume_param() {
    for (symbol, hfs) in [(&b"PBGetVInfoSync"[..], false), (&b"PBHGetVInfoSync"[..], true)] {
        let pef = synthetic_pef_with_import(symbol);
        let mut loaded = load_pef_application(&pef).unwrap();
        let pb = PPC_DATA_BASE + 0x1000;
        // Bytes after the block stand for the caller's neighbouring data.
        loaded.memory.add_region(pb, vec![0xa5; 0x100]);
        for offset in 0..30 {
            loaded.memory.write_u8(pb + offset, 0).unwrap();
        }
        loaded.cpu.gpr[3] = pb;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR), "hfs={hfs}");
        let tail: Vec<u8> = (64..122).filter_map(|offset| loaded.memory.read_u8(pb + offset)).collect();
        if hfs {
            assert_eq!(&tail[..2], &[0x42, 0x44], "HVolumeParam carries ioVSigWord");
        } else {
            assert_eq!(tail, vec![0xa5; 58], "VolumeParam ends at offset 64");
        }
    }

    // A caller that maps only the 64-byte block is served.
    let pef = synthetic_pef_with_import(b"PBGetVInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pb = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(pb, vec![0; 64]);
    loaded.cpu.gpr[3] = pb;
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
}

#[test]
fn pb_get_finfo_reports_the_open_fork_reference_number_or_zero() {
    let pef = synthetic_pef_with_import(b"PBGetFInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    // CurDirStore is the default directory every call reads back.
    loaded
        .memory
        .write_u32_be(
            crate::memory::globals::addr::CUR_DIR_STORE,
            PPC_PREFERENCES_DIR_ID,
        )
        .unwrap();
    loaded
        .default_dir_id
        .with_mut(|default_dir_id| *default_dir_id = PPC_PREFERENCES_DIR_ID);
    let path = "System Folder/Preferences/Boot Data";
    loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Boot Data".to_string(),
            data: b"boot".to_vec().into(),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"DATA"),
            finder_flags: 0,
            dirty: false,
        });
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = pb + 128;
    loaded.memory.add_region(pb, vec![0; 256]);
    assert!(ppc_write_pstring_bytes(&mut loaded.memory, name_ptr, b"Boot Data"));
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    // The caller's block still holds a value from an earlier call.
    loaded.memory.write_u16_be(pb + 24, 0x1234).unwrap();
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 24), Some(0), "the file is not open");

    loaded.push_test_open_file(PpcFileRecord { ref_num: 7, path: path.to_string(), position: 0 });
    loaded.memory.write_u16_be(pb + 24, 0x1234).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    // GetFInfo returned the volume in ioVRefNum; ask the default directory
    // again rather than the root of that volume.
    loaded.memory.write_u16_be(pb + 22, 0).unwrap();
    loaded.cpu.gpr[3] = pb;
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 24), Some(7), "the data fork is open");
    // An open file's name is returned as well.
    assert!(ppc_write_pstring_bytes(&mut loaded.memory, name_ptr, b"BOOT DATA"));
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    // GetFInfo returned the volume in ioVRefNum; ask the default directory
    // again rather than the root of that volume.
    loaded.memory.write_u16_be(pb + 22, 0).unwrap();
    loaded.cpu.gpr[3] = pb;
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, name_ptr),
        Some(b"Boot Data".to_vec())
    );
}

#[test]
fn pb_get_finfo_by_name_leaves_the_callers_name_unchanged() {
    let pef = synthetic_pef_with_import(b"PBGetFInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .default_dir_id
        .with_mut(|default_dir_id| *default_dir_id = PPC_PREFERENCES_DIR_ID);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "System Folder/Preferences/Boot Data".to_string(),
            data: b"boot".to_vec().into(),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"DATA"),
            finder_flags: 0,
            dirty: false,
        });
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = pb + 128;
    loaded.memory.add_region(pb, vec![0; 256]);
    // A lookup by name (ioFDirIndex zero) of a file that is not open: the
    // name is input only, so its spelling, here a full pathname in another
    // case, must survive.
    let given = b"macintoshhd:system folder:preferences:BOOT DATA";
    assert!(ppc_write_pstring_bytes(&mut loaded.memory, name_ptr, given));
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    loaded.memory.write_u16_be(pb + 28, 0).unwrap();
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(pb + 54), Some(4));
    assert_eq!(ppc_read_pstring_bytes(&mut loaded.memory, name_ptr), Some(given.to_vec()));
}

#[test]
fn pb_get_finfo_of_an_open_file_leaves_the_callers_pathname_unchanged() {
    let pef = synthetic_pef_with_import(b"PBGetFInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let path = "System Folder/Preferences/Boot Data";
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: path.to_string(),
        data: b"boot".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: 7,
        path: path.to_string(),
        position: 0,
    });
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = pb + 128;
    loaded.memory.add_region(pb, vec![0; 256]);
    // The caller builds a full pathname, asks about the file while it has
    // the file open, and goes on using the same string for later calls.
    let given = format!(
        "{}:System Folder:Preferences:Boot Data",
        crate::trap::TrapDispatcher::boot_volume_name()
    );
    assert!(ppc_write_pstring_bytes(
        &mut loaded.memory,
        name_ptr,
        given.as_bytes()
    ));
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    loaded.memory.write_u16_be(pb + 28, 0).unwrap();
    loaded.cpu.gpr[3] = pb;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(pb + 24),
        Some(7),
        "the data fork is open"
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, name_ptr),
        Some(given.into_bytes())
    );
}

#[test]
fn full_pathnames_select_the_named_file_among_equal_leaf_names() {
    // Three files share a leaf name, so only the directories in the full
    // pathname can tell them apart.
    let pef = synthetic_pef_with_import(b"FSOpen");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Disc/A/BOOT".to_string(),
        data: b"a".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Disc/B/BOOT".to_string(),
        data: b"bb".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Disc/C/BOOT".to_string(),
        data: b"ccc".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0,
        dirty: false,
    });
    let scratch = PPC_DATA_BASE + 0x1000;
    let name_ptr = scratch + 16;
    loaded.memory.add_region(scratch, vec![0; 128]);
    assert!(ppc_write_pstring_bytes(
        &mut loaded.memory,
        name_ptr,
        format!(
            "{}:Disc:B:BOOT",
            crate::trap::TrapDispatcher::boot_volume_name()
        )
        .as_bytes()
    ));
    loaded.cpu.gpr[3] = name_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = scratch;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.files.len(), 1);
    assert_eq!(loaded.files[0].path, "Disc/B/BOOT");

    let pef = synthetic_pef_with_import(b"PBGetFInfoSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Disc/A/BOOT".to_string(),
        data: b"a".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Disc/B/BOOT".to_string(),
        data: b"bb".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Disc/C/BOOT".to_string(),
        data: b"ccc".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0,
        dirty: false,
    });
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = pb + 128;
    loaded.memory.add_region(pb, vec![0; 256]);
    assert!(ppc_write_pstring_bytes(
        &mut loaded.memory,
        name_ptr,
        format!(
            "{}:Disc:C:BOOT",
            crate::trap::TrapDispatcher::boot_volume_name()
        )
        .as_bytes()
    ));
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    loaded.cpu.gpr[3] = pb;

    let _ = loaded.run_with_hle_imports(64);

    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(pb + 54),
        Some(3),
        "the file in folder C"
    );
}

#[test]
fn full_pathnames_are_authoritative_for_open_get_and_set_finfo() {
    let boot = crate::trap::TrapDispatcher::boot_volume_name();
    for import in [b"FSOpen".as_slice(), b"PBGetFInfoSync", b"PBSetFInfoSync"] {
        for (name, expected, selected) in [
            (format!("{boot}:Target:BOOT"), PPC_NO_ERR, true),
            (format!("{boot}:Missing:BOOT"), PPC_FNF_ERR, false),
            ("MissingVolume:Target:BOOT".to_string(), PPC_NSV_ERR, false),
        ] {
            let mut loaded = load_pef_application(&synthetic_pef_with_import(import)).unwrap();
            for (path, length) in [
                ("Target/BOOT".to_string(), 3),
                (format!("Shadow/{boot}/Target/BOOT"), 9),
                ("Other/BOOT".to_string(), 5),
            ] {
                loaded.push_test_vfs_file(PpcVfsFileRecord {
                    path,
                    data: vec![0; length].into(),
                    creator: u32::from_be_bytes(*b"TEST"),
                    file_type: u32::from_be_bytes(*b"DATA"),
                    finder_flags: 0,
                    dirty: false,
                });
            }
            let shadow_id = PPC_FIRST_DYNAMIC_DIR_ID;
            let mut directories = initial_ppc_vfs_directories();
            directories.push(PpcVfsDirectory {
                dir_id: shadow_id, parent_dir_id: PPC_ROOT_DIR_ID, path: "Shadow".into(),
                creator: 0, file_type: 0, finder_flags: 0, dirty: false,
            });
            loaded.seed_vfs_directories(directories, PPC_ROOT_DIR_ID, shadow_id + 1);
            loaded.default_dir_id.with_mut(|id| *id = shadow_id);
            let pb = PPC_DATA_BASE + 0x1000;
            let name_ptr = pb + 128;
            loaded.memory.add_region(pb, vec![0; 512]);
            assert!(ppc_write_pstring_bytes(
                &mut loaded.memory,
                name_ptr,
                name.as_bytes()
            ));
            if import == b"FSOpen" {
                loaded.cpu.gpr[3] = name_ptr;
                loaded.cpu.gpr[4] = 0;
                loaded.cpu.gpr[5] = pb;
            } else {
                loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
                loaded
                    .memory
                    .write_u32_be(pb + 32, u32::from_be_bytes(*b"NEW!"))
                    .unwrap();
                loaded.cpu.gpr[3] = pb;
            }
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(
                loaded.cpu.gpr[3],
                ppc_i16_result(expected),
                "{import:?}: {name}"
            );
            if import == b"FSOpen" {
                assert_eq!(loaded.files.len(), usize::from(selected));
                if selected {
                    assert_eq!(loaded.files[0].path, "Target/BOOT");
                }
            } else if import == b"PBGetFInfoSync" && selected {
                assert_eq!(loaded.memory.read_u32_be(pb + 54), Some(3));
            } else if import == b"PBSetFInfoSync" {
                for file in loaded.vfs_files.iter() {
                    let changed = selected && file.path == "Target/BOOT";
                    assert_eq!(
                        file.file_type,
                        u32::from_be_bytes(if changed { *b"NEW!" } else { *b"DATA" }),
                        "{}",
                        file.path
                    );
                }
            }
        }
    }
}

#[test]
fn full_pathnames_use_the_named_mounted_volume_and_ignore_current_directory() {
    for import in [b"FSOpen".as_slice(), b"PBGetFInfoSync"] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(import)).unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Mounted/Folder/BOOT".into(),
            data: vec![1, 2, 3, 4].into(),
            creator: 0,
            file_type: 0,
            finder_flags: 0,
            dirty: false,
        });
        let root_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
            let mut directories = initial_ppc_vfs_directories();
            directories.push(PpcVfsDirectory {
                dir_id: root_dir_id, parent_dir_id: PPC_ROOT_DIR_ID, path: "Mounted".into(),
                creator: 0, file_type: 0, finder_flags: 0, dirty: false,
            });
            loaded.seed_vfs_directories(directories, PPC_ROOT_DIR_ID, root_dir_id + 1);
        loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
            ref_num: -2,
            name: "Disc Two".into(),
            root_dir_id,
            attributes: 0,
            file_count: 1,
            allocation_block_count: 1,
            allocation_block_size: 512,
            clump_size: 512,
            free_blocks: 0,
            bitmap_start: 0,
            allocation_pointer: 0,
            allocation_start: 0,
            next_catalog_id: 100,
            created_date: 0,
            modified_date: 0,
        }]);
        loaded.default_dir_id.with_mut(|id| *id = 0xFFFF_FFFE);
        let pb = PPC_DATA_BASE + 0x1000;
        let name_ptr = pb + 128;
        loaded.memory.add_region(pb, vec![0; 512]);
        assert!(ppc_write_pstring_bytes(
            &mut loaded.memory,
            name_ptr,
            b"disc two:Folder:BOOT"
        ));
        if import == b"FSOpen" {
            loaded.cpu.gpr[3] = name_ptr;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = pb;
        } else {
            loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
            loaded.cpu.gpr[3] = pb;
        }
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR), "{import:?}");
        if import == b"FSOpen" {
            assert_eq!(loaded.files[0].path, "Mounted/Folder/BOOT");
        } else {
            assert_eq!(loaded.memory.read_u32_be(pb + 54), Some(4));
            assert_eq!(loaded.memory.read_u16_be(pb + 22), Some((-2i16) as u16));
        }
    }
}

const SPARE_VREF: i16 = -3;
const SPARE_ROOT_DIR_ID: u32 = PPC_FIRST_DYNAMIC_DIR_ID;
const SPARE_GAME_DIR_ID: u32 = PPC_FIRST_DYNAMIC_DIR_ID + 1;

/// A mounted volume laid out as `mount_vfs_volume` lays it out: a top-level
/// VFS directory named after the volume, holding a root-level game folder.
fn load_with_spare_volume(import: &[u8]) -> PpcLoadedApp {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(import)).unwrap();
    let mut directories = initial_ppc_vfs_directories();
    for (dir_id, parent_dir_id, path) in [
        (SPARE_ROOT_DIR_ID, PPC_ROOT_DIR_ID, "Spare"),
        (SPARE_GAME_DIR_ID, SPARE_ROOT_DIR_ID, "Spare/Titanic"),
        (SPARE_GAME_DIR_ID + 1, PPC_ROOT_DIR_ID, "Boot Folder"),
    ] {
        directories.push(PpcVfsDirectory {
            dir_id,
            parent_dir_id,
            path: path.into(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
    }
    loaded.seed_vfs_directories(directories, PPC_ROOT_DIR_ID, SPARE_GAME_DIR_ID + 2);
    loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
        ref_num: SPARE_VREF,
        name: "Spare".into(),
        root_dir_id: SPARE_ROOT_DIR_ID,
        attributes: 0,
        file_count: 1,
        allocation_block_count: 1,
        allocation_block_size: 512,
        clump_size: 512,
        free_blocks: 0,
        bitmap_start: 0,
        allocation_pointer: 0,
        allocation_start: 0,
        next_catalog_id: 100,
        created_date: 0,
        modified_date: 0,
    }]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Spare/Titanic/BOOTFILE".into(),
        data: vec![1, 2, 3, 4].into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded
        .memory
        .add_region(PPC_DATA_BASE + 0x1000, vec![0; 0x400]);
    loaded
}

/// Runs PBGetCatInfo and returns (result, name, ioVRefNum, ioDirID, parent).
fn spare_pb_get_cat_info(
    loaded: &mut PpcLoadedApp,
    vref: i16,
    dir_id: u32,
    index: i16,
    name: &[u8],
) -> (i16, Vec<u8>, i16, u32, u32) {
    let pb = PPC_DATA_BASE + 0x1000;
    let name_ptr = pb + 0x200;
    loaded.memory.write_u32_be(pb + 18, name_ptr).unwrap();
    write_ppc_pstring(&mut loaded.memory, name_ptr, name);
    loaded.memory.write_u16_be(pb + 22, vref as u16).unwrap();
    loaded.memory.write_u16_be(pb + 28, index as u16).unwrap();
    loaded.memory.write_u32_be(pb + 48, dir_id).unwrap();
    loaded.memory.write_u32_be(pb + 100, 0xDEAD_BEEF).unwrap();
    loaded.cpu.gpr[3] = pb;
    run_test_import(loaded, PpcImportDispatcherTarget::PBGetCatInfo);
    (
        loaded.cpu.gpr[3] as i32 as i16,
        ppc_read_pstring_bytes(&mut loaded.memory, name_ptr).unwrap(),
        loaded.memory.read_u16_be(pb + 22).unwrap() as i16,
        loaded.memory.read_u32_be(pb + 48).unwrap(),
        loaded.memory.read_u32_be(pb + 100).unwrap(),
    )
}

/// Runs FSMakeFSSpec and returns (result, vRefNum, parID, name).
fn spare_fs_make_fsspec(
    loaded: &mut PpcLoadedApp,
    vref: i16,
    dir_id: u32,
    name: &[u8],
) -> (i16, i16, u32, Vec<u8>) {
    let name_ptr = PPC_DATA_BASE + 0x1300;
    let spec = PPC_DATA_BASE + 0x1380;
    write_ppc_pstring(&mut loaded.memory, name_ptr, name);
    loaded.cpu.gpr[3] = vref as u16 as u32;
    loaded.cpu.gpr[4] = dir_id;
    loaded.cpu.gpr[5] = name_ptr;
    loaded.cpu.gpr[6] = spec;
    run_test_import(loaded, PpcImportDispatcherTarget::FSMakeFSSpec);
    (
        loaded.cpu.gpr[3] as i32 as i16,
        loaded.memory.read_u16_be(spec).unwrap() as i16,
        loaded.memory.read_u32_be(spec + 2).unwrap(),
        ppc_read_pstring_bytes(&mut loaded.memory, spec + 6).unwrap(),
    )
}

#[test]
fn pb_get_cat_info_walks_from_a_mounted_folder_to_its_volume_root() {
    // Inside Macintosh: Files (1992), pp. 1-27 and 2-85: every volume's root
    // directory has dirID 2 (fsRtDirID), parent dirID 1 (fsRtParID) and the
    // volume's name, so walking up from a root-level folder names the volume
    // once. Titanic builds "Spare:Titanic:bootfile" this way (#6042).
    let mut loaded = load_with_spare_volume(b"PBGetCatInfoSync");
    let mut path = Vec::new();
    let (mut vref, mut dir_id) = (SPARE_VREF, SPARE_GAME_DIR_ID);
    let mut steps = Vec::new();
    while dir_id != 1 {
        let (result, name, out_vref, out_dir_id, parent) =
            spare_pb_get_cat_info(&mut loaded, vref, dir_id, -1, b"");
        assert_eq!(result, PPC_NO_ERR, "dir {dir_id}");
        assert_eq!(
            out_vref, SPARE_VREF,
            "dir {dir_id} is on the mounted volume"
        );
        steps.push((out_dir_id, parent));
        path.insert(0, decode_mac_roman(&name));
        (vref, dir_id) = (out_vref, parent);
        assert!(steps.len() <= 3, "walk did not reach fsRtParID: {steps:?}");
    }
    assert_eq!(steps, [(SPARE_GAME_DIR_ID, 2), (2, 1)]);
    assert_eq!(path.join(":"), "Spare:Titanic");

    // Named lookups relative to the mounted root use that volume's root.
    let (result, name, out_vref, out_dir_id, parent) =
        spare_pb_get_cat_info(&mut loaded, SPARE_VREF, 2, 0, b"Titanic");
    assert_eq!(result, PPC_NO_ERR);
    assert_eq!(name, b"Titanic");
    assert_eq!(
        (out_vref, out_dir_id, parent),
        (SPARE_VREF, SPARE_GAME_DIR_ID, 2)
    );

    // The boot volume is unchanged.
    let (result, name, out_vref, out_dir_id, parent) =
        spare_pb_get_cat_info(&mut loaded, PPC_BOOT_VOLUME_REF_NUM, 2, -1, b"");
    assert_eq!(result, PPC_NO_ERR);
    assert_eq!(
        name,
        crate::trap::TrapDispatcher::boot_volume_name().as_bytes()
    );
    assert_eq!(
        (out_vref, out_dir_id, parent),
        (PPC_BOOT_VOLUME_REF_NUM, 2, 1)
    );
    let (result, _, out_vref, out_dir_id, parent) =
        spare_pb_get_cat_info(&mut loaded, PPC_BOOT_VOLUME_REF_NUM, 2, 0, b"Boot Folder");
    assert_eq!(result, PPC_NO_ERR);
    assert_eq!(
        (out_vref, out_dir_id, parent),
        (PPC_BOOT_VOLUME_REF_NUM, SPARE_GAME_DIR_ID + 1, 2)
    );
}

#[test]
fn fs_make_fsspec_reports_mounted_volume_roots_as_fs_rt_dir_id() {
    let mut loaded = load_with_spare_volume(b"FSMakeFSSpec");
    for (vref, dir_id, name, expected) in [
        (
            SPARE_VREF,
            2,
            b"Titanic".as_slice(),
            (SPARE_VREF, 2, b"Titanic".as_slice()),
        ),
        (SPARE_VREF, 2, b"", (SPARE_VREF, 1, b"Spare")),
        (0, 0, b"Spare:Titanic", (SPARE_VREF, 2, b"Titanic")),
        (0, 0, b"Spare:", (SPARE_VREF, 1, b"Spare")),
        (
            0,
            0,
            b"Spare:Titanic:bootfile",
            (SPARE_VREF, SPARE_GAME_DIR_ID, b"BOOTFILE"),
        ),
        (
            SPARE_VREF,
            2,
            b":Titanic:bootfile",
            (SPARE_VREF, SPARE_GAME_DIR_ID, b"BOOTFILE"),
        ),
    ] {
        let (result, out_vref, out_dir_id, out_name) =
            spare_fs_make_fsspec(&mut loaded, vref, dir_id, name);
        let label = decode_mac_roman(name);
        assert_eq!(result, PPC_NO_ERR, "{label}");
        assert_eq!(
            (out_vref, out_dir_id, out_name.as_slice()),
            expected,
            "{label}"
        );
    }

    // The FSSpec of the root-level folder opens files beneath it.
    let (_, vref, dir_id, _) = spare_fs_make_fsspec(&mut loaded, 0, 0, b"Spare:Titanic");
    let (result, _, out_dir_id, _) = spare_fs_make_fsspec(&mut loaded, vref, dir_id, b"Titanic");
    assert_eq!((result, out_dir_id), (PPC_NO_ERR, 2));
    let (result, _, game_dir_id, _) =
        spare_pb_get_cat_info_dir(&mut loaded, vref, dir_id, b"Titanic");
    assert_eq!((result, game_dir_id), (PPC_NO_ERR, SPARE_GAME_DIR_ID));
}

fn spare_pb_get_cat_info_dir(
    loaded: &mut PpcLoadedApp,
    vref: i16,
    dir_id: u32,
    name: &[u8],
) -> (i16, i16, u32, u32) {
    let (result, _, out_vref, out_dir_id, parent) =
        spare_pb_get_cat_info(loaded, vref, dir_id, 0, name);
    (result, out_vref, out_dir_id, parent)
}

#[test]
fn h_open_resolves_files_relative_to_a_mounted_volume_root() {
    let mut loaded = load_with_spare_volume(b"HOpen");
    let scratch = PPC_DATA_BASE + 0x1000;
    let ref_num_out_ptr = scratch + 0x100;
    for (vref, dir_id, name) in [
        (SPARE_VREF, 2, b":Titanic:bootfile".as_slice()),
        (SPARE_VREF, SPARE_GAME_DIR_ID, b"bootfile"),
        (0, 0, b"Spare:Titanic:bootfile"),
    ] {
        write_ppc_pstring(&mut loaded.memory, scratch, name);
        loaded.cpu.gpr[3] = vref as u16 as u32;
        loaded.cpu.gpr[4] = dir_id;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = ref_num_out_ptr;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HOpen);
        let label = decode_mac_roman(name);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR), "{label}");
        assert_eq!(
            loaded.files.last().unwrap().path,
            "Spare/Titanic/BOOTFILE",
            "{label}"
        );
    }
}

#[test]
fn get_process_information_reports_an_app_on_a_mounted_volume() {
    // processAppSpec names the volume that holds the application, so its
    // parent ID can be followed on that volume. Inside Macintosh: Processes
    // (1994), pp. 2-23 to 2-25; Files (1992), pp. 1-27 and 2-85.
    for (app_path, expected_dir_id) in [
        ("Spare/Titanic/Titanic", SPARE_GAME_DIR_ID),
        ("Spare/Launcher", PPC_ROOT_DIR_ID),
    ] {
        let mut loaded = load_with_spare_volume(b"GetProcessInformation");
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: app_path.into(),
            data: Vec::new().into(),
            creator: u32::from_be_bytes(*b"TEST"),
            file_type: u32::from_be_bytes(*b"APPL"),
            finder_flags: 0,
            dirty: false,
        });
        loaded.set_launched_app_path(app_path);
        let psn_ptr = PPC_DATA_BASE + 0x1000;
        let info_ptr = PPC_DATA_BASE + 0x1100;
        let spec_ptr = PPC_DATA_BASE + 0x1200;
        loaded
            .memory
            .write_u32_be(psn_ptr, ProcessSerialNumber::CURRENT.high)
            .unwrap();
        loaded
            .memory
            .write_u32_be(psn_ptr + 4, ProcessSerialNumber::CURRENT.low)
            .unwrap();
        loaded.memory.write_u16_be(info_ptr, 60).unwrap();
        loaded.memory.write_u32_be(info_ptr + 4, 0).unwrap();
        loaded.memory.write_u32_be(info_ptr + 56, spec_ptr).unwrap();
        loaded.cpu.gpr[3] = psn_ptr;
        loaded.cpu.gpr[4] = info_ptr;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::GetProcessInformation,
        );
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR), "{app_path}");
        assert_eq!(
            loaded.memory.read_u16_be(spec_ptr),
            Some(SPARE_VREF as u16),
            "{app_path}"
        );
        assert_eq!(
            loaded.memory.read_u32_be(spec_ptr + 2),
            Some(expected_dir_id),
            "{app_path}"
        );
    }
}

/// A root folder "Game" beside a mounted-media file "Disc/Game": opening the
/// folder's name at the root must not open the unrelated file.
fn load_folder_named_like_a_file(import: &[u8]) -> PpcLoadedApp {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(import)).unwrap();
    let mut directories = initial_ppc_vfs_directories();
    for (offset, path) in ["Game", "Disc"].into_iter().enumerate() {
        directories.push(PpcVfsDirectory {
            dir_id: PPC_FIRST_DYNAMIC_DIR_ID + offset as u32,
            parent_dir_id: PPC_ROOT_DIR_ID,
            path: path.to_string(),
            creator: PPC_DIRECTORY_CREATOR,
            file_type: PPC_DIRECTORY_FILE_TYPE,
            finder_flags: 0,
            dirty: false,
        });
    }
    loaded.seed_vfs_directories(directories, PPC_ROOT_DIR_ID, PPC_FIRST_DYNAMIC_DIR_ID + 2);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Disc/Game".to_string(),
        data: b"installer".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.memory.add_region(PPC_DATA_BASE + 0x1000, vec![0; 128]);
    loaded
}

#[test]
fn h_open_df_of_a_folder_is_not_a_file() {
    let mut loaded = load_folder_named_like_a_file(b"HOpenDF");
    let name = PPC_DATA_BASE + 0x1000;
    let ref_num_out = name + 64;
    write_ppc_pstring(&mut loaded.memory, name, b"Game");
    loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
    loaded.cpu.gpr[4] = PPC_ROOT_DIR_ID;
    loaded.cpu.gpr[5] = name;
    loaded.cpu.gpr[6] = 1; // fsRdPerm
    loaded.cpu.gpr[7] = ref_num_out;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::HOpen);

    // A folder is not a file the open routines can find: their result codes
    // have no notAFileErr (Inside Macintosh: Files (1992), p. 2-171).
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
    assert!(loaded.files.is_empty());
}

#[test]
fn pbh_open_df_of_a_folder_is_not_a_file() {
    let mut loaded = load_folder_named_like_a_file(b"PBHOpenDFSync");
    let pb = PPC_DATA_BASE + 0x1000;
    let name = pb + 64;
    write_ppc_pstring(&mut loaded.memory, name, b"Game");
    loaded.memory.write_u32_be(pb + 18, name).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded.memory.write_u8(pb + 27, 1).unwrap(); // fsRdPerm
    loaded.memory.write_u32_be(pb + 48, PPC_ROOT_DIR_ID).unwrap();
    loaded.cpu.gpr[3] = pb;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBHOpenDF);

    // As for HOpen: the open routines report a folder as fnfErr
    // (Inside Macintosh: Files (1992), pp. 2-184 and 2-186).
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
    assert_eq!(loaded.memory.read_u16_be(pb + 16), Some(PPC_FNF_ERR as u16));
    assert!(loaded.files.is_empty());
}

#[test]
fn fsp_open_df_of_a_root_folder_is_not_a_file() {
    // The open routines list no notAFileErr (Inside Macintosh: Files (1992),
    // pp. 2-155, 2-169--2-172); a folder where a file was named is fnfErr.
    let mut loaded = load_folder_named_like_a_file(b"FSpOpenDF");
    let spec = PPC_DATA_BASE + 0x1000;
    let ref_num_out = spec + 80;
    write_ppc_fsspec(
        &mut loaded.memory,
        spec,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"Game",
    );
    loaded.cpu.gpr[3] = spec;
    loaded.cpu.gpr[4] = 1; // fsRdPerm
    loaded.cpu.gpr[5] = ref_num_out;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::FSpOpenDF);

    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
    assert!(loaded.files.is_empty());
}

#[test]
fn h_open_df_never_searches_the_volume_for_a_file_elsewhere() {
    let mut loaded = load_folder_named_like_a_file(b"HOpenDF");
    let name = PPC_DATA_BASE + 0x1000;
    let ref_num_out = name + 64;
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Disc/Data File".to_string(),
        data: b"data".to_vec().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    write_ppc_pstring(&mut loaded.memory, name, b"Data File");
    loaded.cpu.gpr[3] = PPC_BOOT_VOLUME_REF_NUM as u16 as u32;
    loaded.cpu.gpr[4] = PPC_ROOT_DIR_ID;
    loaded.cpu.gpr[5] = name;
    loaded.cpu.gpr[6] = 1; // fsRdPerm
    loaded.cpu.gpr[7] = ref_num_out;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::HOpen);

    // The root directory is named explicitly, and the file isn't in it.
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
    assert!(loaded.files.is_empty());

    // With no directory named, the default directory is searched, and the
    // only file of that name elsewhere on the volume is not.
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = name;
    loaded.cpu.gpr[6] = 1;
    loaded.cpu.gpr[7] = ref_num_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HOpen);

    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
    assert!(loaded.files.is_empty());
}

#[test]
fn hfs_names_keep_a_literal_slash_as_one_component() {
    // Only colons separate HFS pathname components; a slash is a legal
    // filename character (Inside Macintosh: Files (1992), pp. 2-27--2-29).
    // Both CPU sides keep it as one component, with the shared VFS stand-in,
    // so a file 68K code created as "F/A-18 Data" opens on PowerPC too.
    let pef = synthetic_pef_with_import(b"FSOpen");
    let mut loaded = load_pef_application(&pef).unwrap();
    let key = format!(
        "Disc/F{}A-18 Data",
        crate::systems::macintosh::file_manager::VFS_HFS_LITERAL_SLASH
    );
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: key.clone(),
        data: b"jet".to_vec().into(),
        creator: u32::from_be_bytes(*b"TEST"),
        file_type: u32::from_be_bytes(*b"DATA"),
        finder_flags: 0,
        dirty: false,
    });
    let scratch = PPC_DATA_BASE + 0x1000;
    let name_ptr = scratch + 16;
    loaded.memory.add_region(scratch, vec![0; 128]);
    // A partial pathname from the root: full pathnames already kept the
    // slash; relative names are where the two sides differed.
    assert!(ppc_write_pstring_bytes(
        &mut loaded.memory,
        name_ptr,
        b":Disc:F/A-18 Data"
    ));
    loaded.cpu.gpr[3] = name_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = scratch;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.files.len(), 1);
    assert_eq!(loaded.files[0].path, key);
}

#[test]
fn h_open_walks_to_a_sibling_via_the_parent_directory() {
    let mut loaded = load_folder_named_like_a_file(b"HOpenDF");
    let name = PPC_DATA_BASE + 0x1000;
    write_ppc_pstring(&mut loaded.memory, name, b"::Disc:Game");
    loaded.cpu.gpr[3..8].copy_from_slice(&[
        PPC_BOOT_VOLUME_REF_NUM as u16 as u32,
        PPC_FIRST_DYNAMIC_DIR_ID,
        name,
        1,
        name + 64,
    ]);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HOpen);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.files.last().unwrap().path, "Disc/Game");
}

#[test]
fn pbh_open_df_on_a_mounted_volume_ignores_a_boot_folder_of_the_same_name() {
    const DISC_VREF: i16 = -2;
    let mut loaded = load_folder_named_like_a_file(b"PBHOpenDFSync");
    loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
        ref_num: DISC_VREF,
        name: "Disc".into(),
        root_dir_id: PPC_FIRST_DYNAMIC_DIR_ID + 1,
        attributes: 0,
        file_count: 1,
        allocation_block_count: 1,
        allocation_block_size: 512,
        clump_size: 512,
        free_blocks: 0,
        bitmap_start: 0,
        allocation_pointer: 0,
        allocation_start: 0,
        next_catalog_id: 100,
        created_date: 0,
        modified_date: 0,
    }]);
    let pb = PPC_DATA_BASE + 0x1000;
    let name = pb + 64;
    write_ppc_pstring(&mut loaded.memory, name, b"Game");
    loaded.memory.write_u32_be(pb + 18, name).unwrap();
    loaded
        .memory
        .write_u16_be(pb + 22, DISC_VREF as u16)
        .unwrap();
    loaded.memory.write_u8(pb + 27, 1).unwrap(); // fsRdPerm
    loaded
        .memory
        .write_u32_be(pb + 48, PPC_ROOT_DIR_ID)
        .unwrap();
    loaded.cpu.gpr[3] = pb;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::PBHOpenDF);

    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.files.len(), 1);
    assert_eq!(loaded.files[0].path, "Disc/Game");
}

#[test]
fn create_res_file_calls_follow_the_shared_rule() {
    // HCreateResFile creates the file where its vRefNum, dirID and name
    // point, on any mounted volume. CreateResFile first looks for an
    // existing file the way PBOpenRF does, including the System Folder
    // (Inside Macintosh: More Macintosh Toolbox (1993), pp. 1-56--1-57).
    use crate::systems::macintosh::loader::ppc::PpcFileManagerOperation;
    const DISC_VREF: i16 = -2;
    let disc_root = PPC_FIRST_DYNAMIC_DIR_ID + 1;
    let mut loaded = load_folder_named_like_a_file(b"HCreateResFile");
    let mut disc = PpcVfsVolumeRecord {
        ref_num: DISC_VREF,
        name: "Disc".into(),
        root_dir_id: disc_root,
        attributes: 0,
        file_count: 1,
        allocation_block_count: 1,
        allocation_block_size: 512,
        clump_size: 512,
        free_blocks: 0,
        bitmap_start: 0,
        allocation_pointer: 0,
        allocation_start: 0,
        next_catalog_id: 100,
        created_date: 0,
        modified_date: 0,
    };
    loaded.seed_vfs_volumes(vec![disc.clone()]);
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "System Folder/Shared".to_string(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        resource_len: 0,
        raw_data: None,
        map_attrs: 0,
        dirty: false,
    });
    let name = PPC_DATA_BASE + 0x1000;

    write_ppc_pstring(&mut loaded.memory, name, b"New");
    loaded.cpu.gpr[3] = DISC_VREF as u16 as u32;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = name;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HCreateResFile);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    assert!(loaded
        .vfs_resource_files
        .iter()
        .any(|file| file.path == "Disc/New"));

    write_ppc_pstring(&mut loaded.memory, name, b"Shared");
    loaded.cpu.gpr[3] = name;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::FileManager(PpcFileManagerOperation::CreateResFile),
    );
    assert_eq!(loaded.test_resource_error(), PPC_DUP_FN_ERR);

    disc.attributes = crate::systems::macintosh::file_manager::VOLUME_HARDWARE_LOCK;
    loaded.seed_vfs_volumes(vec![disc]);
    write_ppc_pstring(&mut loaded.memory, name, b"Locked");
    loaded.cpu.gpr[3] = DISC_VREF as u16 as u32;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = name;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HCreateResFile);
    assert_eq!(loaded.test_resource_error(), -44);
    assert!(!loaded.vfs_resource_files.iter().any(|file| file.path == "Disc/Locked"));

}

#[test]
fn legacy_create_and_delete_resolve_working_directory_from_sf_reply() {
    // SFPutFile returns a working-directory refnum in SFReply.vRefNum and
    // callers pass it straight to Create/FSDelete (Inside Macintosh: Files,
    // 2-27). Odyssey PPC reported "could not create the player file: -35".
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"Create")).unwrap();
    let folder_id = PPC_FIRST_DYNAMIC_DIR_ID;
    loaded.vfs_directories.push(PpcVfsDirectory {
        dir_id: folder_id,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Odyssey Folder".to_string(),
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        finder_flags: 0,
        dirty: false,
    });
    loaded.working_directories.with_mut(|directories| {
        directories.insert(
            32,
            ProcessWorkingDirectory {
                ref_num: 32,
                volume_ref_num: PPC_BOOT_VOLUME_REF_NUM,
                dir_id: folder_id,
                proc_id: 0,
            },
        );
    });
    let name = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(name, b"\x06Wally!".to_vec());
    loaded.cpu.gpr[3] = name;
    loaded.cpu.gpr[4] = 32;
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"ODYS");
    loaded.cpu.gpr[6] = u32::from_be_bytes(*b"PLYR");
    run_test_import(&mut loaded, PpcImportDispatcherTarget::Create);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let file = loaded
        .vfs_files
        .iter()
        .find(|file| file.path == "Odyssey Folder/Wally!")
        .unwrap();
    assert_eq!(file.file_type, u32::from_be_bytes(*b"PLYR"));

    loaded.cpu.gpr[3] = name;
    loaded.cpu.gpr[4] = 33;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::Create);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NSV_ERR));

    loaded.cpu.gpr[3] = name;
    loaded.cpu.gpr[4] = 32;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::DeleteByName(PpcDeleteByNameOperation::LegacyHighLevel),
    );
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(!loaded
        .vfs_files
        .iter()
        .any(|file| file.path == "Odyssey Folder/Wally!"));
}

#[test]
fn fs_open_grants_read_write_access_whatever_the_volume_reference() {
    // FSOpen(fileName, vRefNum, VAR refNum) has no permission parameter: it
    // opens with fsCurPerm, so FSWrite then succeeds. Its vRefNum names the
    // volume, not a permission: SimCity 2000 saves through vRefNum -1, whose
    // low byte read as a permission ($FF) used to open the file read-only.
    for vref in [0i16, PPC_BOOT_VOLUME_REF_NUM] {
        let pef = synthetic_pef_with_import(b"FSOpen");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Disc/New City".to_string(),
            data: b"city".to_vec().into(),
            creator: u32::from_be_bytes(*b"SCDH"),
            file_type: u32::from_be_bytes(*b"MCTY"),
            finder_flags: 0,
            dirty: false,
        });
        let scratch = PPC_DATA_BASE + 0x1000;
        let name_ptr = scratch + 16;
        loaded.memory.add_region(scratch, vec![0; 128]);
        assert!(ppc_write_pstring_bytes(
            &mut loaded.memory,
            name_ptr,
            format!(
                "{}:Disc:New City",
                crate::trap::TrapDispatcher::boot_volume_name()
            )
            .as_bytes()
        ));
        loaded.cpu.gpr[3] = name_ptr;
        loaded.cpu.gpr[4] = vref as u16 as u32;
        loaded.cpu.gpr[5] = scratch;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(
            loaded.cpu.gpr[3],
            ppc_i16_result(PPC_NO_ERR),
            "vRefNum {vref}"
        );
        let ref_num = loaded.memory.read_u16_be(scratch).unwrap();
        assert!(
            loaded.writable_refnums.contains(&ref_num),
            "vRefNum {vref} must not open the file read-only"
        );
    }
}

#[test]
fn fs_open_then_write_respects_the_resolved_volume() {
    const DISC_VREF: i16 = -2;
    for (attributes, name, vref) in [
        (0, "Game", 32),
        (0x0080, "Game", 32),
        (0x8000, "Disc:Game", PPC_BOOT_VOLUME_REF_NUM),
    ] {
        let mut loaded = load_folder_named_like_a_file(b"FSOpen");
        loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
            ref_num: DISC_VREF,
            name: "Disc".into(),
            root_dir_id: PPC_FIRST_DYNAMIC_DIR_ID + 1,
            attributes,
            file_count: 1,
            allocation_block_count: 1,
            allocation_block_size: 512,
            clump_size: 512,
            free_blocks: 0,
            bitmap_start: 0,
            allocation_pointer: 0,
            allocation_start: 0,
            next_catalog_id: 100,
            created_date: 0,
            modified_date: 0,
        }]);
        loaded.working_directories.with_mut(|directories| {
            directories.insert(32, ProcessWorkingDirectory {
                ref_num: 32,
                volume_ref_num: DISC_VREF,
                dir_id: PPC_FIRST_DYNAMIC_DIR_ID + 1,
                proc_id: 0,
            });
        });
        let scratch = PPC_DATA_BASE + 0x1000;
        write_ppc_pstring(&mut loaded.memory, scratch, name.as_bytes());
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = vref as u16 as u32;
        loaded.cpu.gpr[5] = scratch + 32;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::FSOpen);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        loaded.cpu.gpr[3] = u32::from(loaded.memory.read_u16_be(scratch + 32).unwrap());
        loaded.memory.write_u32_be(scratch + 40, 1).unwrap();
        loaded.memory.write_u8(scratch + 44, b'I').unwrap();
        loaded.cpu.gpr[4] = scratch + 40;
        loaded.cpu.gpr[5] = scratch + 44;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::FSWrite);
        let file = loaded.vfs_files.iter().find(|file| file.path == "Disc/Game").unwrap();
        if attributes == 0 {
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
            assert_eq!(file.data, b"Installer");
            assert!(file.dirty);
        } else {
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_WR_PERM_ERR));
            assert_eq!(file.data, b"installer");
            assert!(!file.dirty);
        }
    }
}

#[test]
fn hcreate_on_a_mounted_volume_follows_the_shared_create_rule() {
    // HCreate names the new file with a volume reference, a directory ID and
    // a name, as 68K PBHCreate does: it is made on that volume, unless the
    // volume is locked (wPrErr, vLckdErr) or the name is taken (dupFNErr).
    // Inside Macintosh: Files (1992), pp. 2-186--2-187.
    const DISC_VREF: i16 = -2;
    let disc_root = PPC_FIRST_DYNAMIC_DIR_ID + 1;
    for (attributes, name, expected) in [
        (0u16, &b"Save"[..], PPC_NO_ERR),
        (0, b"Game", PPC_DUP_FN_ERR),
        (0x0080, b"Save", -44),
        (0x8000, b"Save", -46),
    ] {
        let mut loaded = load_folder_named_like_a_file(b"HCreate");
        loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
            ref_num: DISC_VREF,
            name: "Disc".into(),
            root_dir_id: disc_root,
            attributes,
            file_count: 1,
            allocation_block_count: 1,
            allocation_block_size: 512,
            clump_size: 512,
            free_blocks: 0,
            bitmap_start: 0,
            allocation_pointer: 0,
            allocation_start: 0,
            next_catalog_id: 100,
            created_date: 0,
            modified_date: 0,
        }]);
        let scratch = PPC_DATA_BASE + 0x1000;
        write_ppc_pstring(&mut loaded.memory, scratch, name);
        let count = loaded.vfs_files.len();
        loaded.cpu.gpr[3] = DISC_VREF as u16 as u32;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = u32::from_be_bytes(*b"TEST");
        loaded.cpu.gpr[7] = u32::from_be_bytes(*b"SAVE");
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HCreate);
        let case = format!("attributes {attributes:#x}");
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(expected), "{case}");
        let created = loaded.vfs_files.iter().any(|file| file.path == "Disc/Save");
        assert_eq!(created, expected == PPC_NO_ERR, "{case}");
        assert_eq!(
            loaded.vfs_files.len(),
            count + usize::from(created),
            "{case}"
        );
    }
}

#[test]
fn hrename_on_a_mounted_volume_follows_the_shared_rename_rule() {
    // HRename names the file with a volume reference, a directory ID and a
    // name, as 68K PBHRename does: it renames on that volume unless the
    // volume is locked (wPrErr, vLckdErr). Inside Macintosh: Files (1992),
    // pp. 2-198--2-199.
    const DISC_VREF: i16 = -2;
    let disc_root = PPC_FIRST_DYNAMIC_DIR_ID + 1;
    for (attributes, expected) in [(0u16, PPC_NO_ERR), (0x0080, -44), (0x8000, -46)] {
        let mut loaded = load_folder_named_like_a_file(b"HRename");
        loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
            ref_num: DISC_VREF,
            name: "Disc".into(),
            root_dir_id: disc_root,
            attributes,
            file_count: 1,
            allocation_block_count: 1,
            allocation_block_size: 512,
            clump_size: 512,
            free_blocks: 0,
            bitmap_start: 0,
            allocation_pointer: 0,
            allocation_start: 0,
            next_catalog_id: 100,
            created_date: 0,
            modified_date: 0,
        }]);
        let old_name = PPC_DATA_BASE + 0x1000;
        let new_name = old_name + 64;
        write_ppc_pstring(&mut loaded.memory, old_name, b"Game");
        write_ppc_pstring(&mut loaded.memory, new_name, b"Renamed");
        loaded.cpu.gpr[3] = DISC_VREF as u16 as u32;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = old_name;
        loaded.cpu.gpr[6] = new_name;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HRename);
        let case = format!("attributes {attributes:#x}");
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(expected), "{case}");
        let renamed = loaded
            .vfs_files
            .iter()
            .any(|file| file.path == "Disc/Renamed");
        let original = loaded.vfs_files.iter().any(|file| file.path == "Disc/Game");
        assert_eq!(renamed, expected == PPC_NO_ERR, "{case}");
        assert_eq!(original, expected != PPC_NO_ERR, "{case}");
    }
}

#[test]
fn locked_volume_paths_open_for_writing_read_and_refuse_every_mutation() {
    // A path can be opened for writing on a locked volume; the error waits
    // for PBWrite, PBSetEOF or PBAllocate: wPrErr for a hardware lock (vcbAtrb
    // bit 7), vLckdErr for a software lock (bit 15). Inside Macintosh Volume
    // II (1985), pp. II-108--II-113 and II-126. This holds for data and
    // resource fork access paths alike.
    const DISC_VREF: i16 = -2;
    const FS_RD_WR_PERM: u32 = 3;
    let disc_root = PPC_FIRST_DYNAMIC_DIR_ID + 1;
    for (attributes, lock_error) in [(0x0080u16, -44i16), (0x8000, -46)] {
        for open in [PpcImportDispatcherTarget::FSpOpenDF, PpcImportDispatcherTarget::FSpOpenRF] {
            let mut loaded = load_folder_named_like_a_file(b"FSpOpenDF");
            loaded.seed_vfs_volumes(vec![PpcVfsVolumeRecord {
                ref_num: DISC_VREF,
                name: "Disc".into(),
                root_dir_id: disc_root,
                attributes,
                file_count: 1,
                allocation_block_count: 1,
                allocation_block_size: 512,
                clump_size: 512,
                free_blocks: 0,
                bitmap_start: 0,
                allocation_pointer: 0,
                allocation_start: 0,
                next_catalog_id: 100,
                created_date: 0,
                modified_date: 0,
            }]);
            loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
                path: "Disc/Game".to_string(),
                creator: 0,
                file_type: 0,
                finder_flags: 0,
                resource_len: 4,
                raw_data: Some(b"fork".to_vec().into()),
                map_attrs: 0,
                dirty: false,
            });
            let fork: &[u8] = if open == PpcImportDispatcherTarget::FSpOpenDF {
                b"installer"
            } else {
                b"fork"
            };
            let case = format!("{open:?} attributes {attributes:#x}");
            let scratch = PPC_DATA_BASE + 0x1000;
            let ref_num_out = scratch + 120;
            let count = scratch + 100;
            let buffer = scratch + 104;
            // FSSpec: vRefNum, parID, name.
            loaded.memory.write_u16_be(scratch, DISC_VREF as u16).unwrap();
            loaded.memory.write_u32_be(scratch + 2, disc_root).unwrap();
            write_ppc_pstring(&mut loaded.memory, scratch + 6, b"Game");
            loaded.cpu.gpr[3] = scratch;
            loaded.cpu.gpr[4] = FS_RD_WR_PERM;
            loaded.cpu.gpr[5] = ref_num_out;
            run_test_import(&mut loaded, open);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR), "{case} open");
            let ref_num = u32::from(loaded.memory.read_u16_be(ref_num_out).unwrap());
            assert!(loaded.writable_refnums.contains(&(ref_num as u16)), "{case}");

            // Reading works.
            loaded.memory.write_u32_be(count, 2).unwrap();
            loaded.cpu.gpr[3] = ref_num;
            loaded.cpu.gpr[4] = count;
            loaded.cpu.gpr[5] = buffer;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::FSRead);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR), "{case} read");
            assert_eq!(loaded.memory.read_u8(buffer), Some(fork[0]), "{case}");

            // Writing reports the lock and writes nothing.
            loaded.memory.write_u32_be(count, 2).unwrap();
            loaded.memory.write_u8(buffer, b'X').unwrap();
            loaded.memory.write_u8(buffer + 1, b'X').unwrap();
            loaded.cpu.gpr[3] = ref_num;
            loaded.cpu.gpr[4] = count;
            loaded.cpu.gpr[5] = buffer;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::FSWrite);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(lock_error), "{case} write");
            assert_eq!(loaded.memory.read_u32_be(count), Some(0), "{case} count");

            // SetEOF and AllocContig report the lock too.
            loaded.cpu.gpr[3] = ref_num;
            loaded.cpu.gpr[4] = 0;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::SetEOF);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(lock_error), "{case} SetEOF");
            loaded.memory.write_u32_be(count, 512).unwrap();
            loaded.cpu.gpr[3] = ref_num;
            loaded.cpu.gpr[4] = count;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::AllocContig);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(lock_error), "{case} Allocate");
            assert_eq!(loaded.memory.read_u32_be(count), Some(0), "{case} allocated");

            // The fork's bytes and length are unchanged, and nothing is dirty.
            let path = &loaded
                .files
                .iter()
                .find(|file| u32::from(file.ref_num as u16) == ref_num)
                .unwrap()
                .path
                .clone();
            let file = loaded.vfs_files.iter().find(|file| &file.path == path).unwrap();
            assert_eq!(&file.data[..], fork, "{case} bytes");
            assert!(!file.dirty, "{case} dirty");
        }
    }
}

#[test]
fn file_opens_build_fcbs_whose_offsets_are_their_reference_numbers() {
    // Inside Macintosh: Files (1992), pp. 2-81--2-82: each open builds an FCB
    // in the FCB buffer, whose first word is its length; the FCB's offset is
    // the file reference number (2, 96, 190, ...); fcbVPtr (byte 20) points
    // to the volume control block; closing a file clears its FCB.
    use crate::memory::globals::addr;
    const TMFO_ERR: i16 = -42;
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FSOpen")).unwrap();
    for (path, data) in [("Data", &b"12345"[..]), ("Other", b"6"), ("Third", b"78")] {
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: path.to_string(),
            data: data.to_vec().into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"DATA"),
            finder_flags: 0,
            dirty: false,
        });
    }
    let fcb_buffer = PPC_DATA_BASE + 0x2000;
    let fcb_len: u16 = 2 + 94 * 3;
    let vcb = PPC_DATA_BASE + 0x3000;
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 128]);
    loaded
        .memory
        .add_region(fcb_buffer, vec![0; fcb_len as usize]);
    loaded.memory.add_region(vcb, vec![0; 178]);
    loaded.memory.write_u16_be(fcb_buffer, fcb_len).unwrap();
    // The application's resource fork already holds the FCB at 2.
    loaded.memory.write_u32_be(fcb_buffer + 2, 1).unwrap();
    loaded
        .memory
        .write_u16_be(vcb + 78, PPC_BOOT_VOLUME_REF_NUM as u16)
        .unwrap();
    loaded
        .memory
        .write_u32_be(addr::VCB_Q_HDR + 2, vcb)
        .unwrap();
    loaded
        .memory
        .write_u32_be(addr::FCB_S_PTR, fcb_buffer)
        .unwrap();
    // CurDirStore is the default directory every call reads back.
    loaded
        .memory
        .write_u32_be(addr::CUR_DIR_STORE, PPC_ROOT_DIR_ID)
        .unwrap();

    let ref_num_out = scratch + 64;
    let mut open = |loaded: &mut PpcLoadedApp, name: &[u8]| {
        write_ppc_pstring(&mut loaded.memory, scratch, name);
        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = ref_num_out;
        run_test_import(loaded, PpcImportDispatcherTarget::FSOpen);
        (
            loaded.cpu.gpr[3] as u16 as i16,
            loaded.memory.read_u16_be(ref_num_out).unwrap() as i16,
        )
    };

    assert_eq!(open(&mut loaded, b"Data"), (PPC_NO_ERR, 96));
    let fcb = fcb_buffer + 96;
    assert_ne!(loaded.memory.read_u32_be(fcb), Some(0), "fcbFlNum");
    assert_eq!(
        loaded.memory.read_u16_be(fcb + 4).unwrap() & 0x0200,
        0,
        "data fork"
    );
    assert_eq!(loaded.memory.read_u32_be(fcb + 8), Some(5), "fcbEOF");
    assert_eq!(loaded.memory.read_u32_be(fcb + 20), Some(vcb), "fcbVPtr");
    assert_eq!(
        loaded.memory.read_u32_be(fcb + 50),
        Some(u32::from_be_bytes(*b"DATA")),
        "fcbFType"
    );
    assert_eq!(
        ppc_read_pstring_bytes(&mut loaded.memory, fcb + 62).unwrap(),
        b"Data"
    );

    assert_eq!(open(&mut loaded, b"Other"), (PPC_NO_ERR, 190));
    // A full buffer: tmfoErr, "too many files open".
    assert_eq!(open(&mut loaded, b"Third").0, TMFO_ERR);

    loaded.cpu.gpr[3] = 96;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FSClose);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(
        (0..94).all(|offset| loaded.memory.read_u8(fcb + offset) == Some(0)),
        "the closed file's FCB is cleared"
    );
    // A close of a reference number nothing opened leaves its FCB alone.
    loaded.cpu.gpr[3] = 2;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FSClose);
    assert_eq!(loaded.memory.read_u32_be(fcb_buffer + 2), Some(1));

    assert_eq!(open(&mut loaded, b"Third"), (PPC_NO_ERR, 96));
}

#[test]
fn indexed_catalog_keeps_volume_roots_separate() {
    let mut app = load_with_spare_volume(b"PBGetCatInfoSync");
    let boot = [SPARE_GAME_DIR_ID + 1, PPC_SYSTEM_FOLDER_DIR_ID];
    for (vref, children) in [
        (PPC_BOOT_VOLUME_REF_NUM, boot.as_slice()),
        (SPARE_VREF, &[SPARE_GAME_DIR_ID][..]),
    ] {
        assert_eq!(
            spare_pb_get_cat_info(&mut app, vref, 2, -1, b"").0,
            PPC_NO_ERR
        );
        assert_eq!(
            app.memory.read_u16_be(PPC_DATA_BASE + 0x1000 + 52),
            Some(children.len() as u16)
        );
        for (i, &child) in children.iter().enumerate() {
            let (err, _, volume, id, parent) =
                spare_pb_get_cat_info(&mut app, vref, 2, i as i16 + 1, b"");
            assert_eq!((err, volume, id, parent), (PPC_NO_ERR, vref, child, 2));
        }
        assert_eq!(
            spare_pb_get_cat_info(&mut app, vref, 2, children.len() as i16 + 1, b"").0,
            PPC_FNF_ERR
        );
    }
}

#[test]
fn find_folder_trash_is_per_volume_and_never_returns_a_root() {
    let mut app = load_with_spare_volume(b"FindFolder");
    let out = PPC_DATA_BASE + 0x1000;
    let mut find = |vref: i16, kind: [u8; 4], create: bool| {
        app.memory.write_u32_be(out + 4, 0xdeadbeef).unwrap();
        app.cpu.gpr[3] = vref as u32;
        app.cpu.gpr[4] = u32::from_be_bytes(kind);
        app.cpu.gpr[5] = u32::from(create);
        app.cpu.gpr[6] = out;
        app.cpu.gpr[7] = out + 4;
        run_test_import(&mut app, PpcImportDispatcherTarget::FindFolder);
        let err = app.cpu.gpr[3] as i16;
        let id = app.memory.read_u32_be(out + 4).unwrap();
        if err != 0 {
            assert_eq!(id, 0xdeadbeef);
            return Err(err);
        }
        Ok((app.memory.read_u16_be(out).unwrap() as i16, id))
    };
    assert_eq!(find(-1, *b"????", true), Err(PPC_FNF_ERR));
    assert_eq!(find(-1, *b"macs", false), Ok((-1, PPC_SYSTEM_FOLDER_DIR_ID)));
    for (input, volume) in [(i16::MIN, -1), (SPARE_VREF, SPARE_VREF)] {
        assert_eq!(find(input, *b"trsh", false), Err(PPC_FNF_ERR));
        let result = find(input, *b"trsh", true).unwrap();
        assert_eq!(result.0, volume);
        assert_ne!(result.1, PPC_ROOT_DIR_ID);
        assert_eq!(find(volume, *b"trsh", false), Ok(result));
        assert_eq!(find(volume, *b"trsh", true), Ok(result));
    }
    for (path, parent) in [("Trash", PPC_ROOT_DIR_ID), ("Spare/Trash", SPARE_ROOT_DIR_ID)] {
        let dir = app.vfs_directories.iter().find(|d| d.path == path).unwrap();
        assert_eq!(dir.parent_dir_id, parent);
        assert_ne!(dir.finder_flags & 0x4000, 0);
    }
}

#[test]
fn pb_transfers_reject_positions_before_the_start_of_the_file() {
    for import in ["PBReadSync", "PBWriteSync"] {
        let mut app = load_pb_read_sync_with_open_file(b"orchard");
        app.process_file_system
            .with_mut(|fs| fs.files.with_mut(|files| files[0].position = 4));
        app.writable_refnums.insert(PPC_FIRST_FILE_REF_NUM as u16);
        let pb = PPC_DATA_BASE + 0x1000;
        let mem = &mut app.memory;
        mem.write_u16_be(pb + 24, PPC_FIRST_FILE_REF_NUM as u16).unwrap();
        mem.write_u32_be(pb + 32, pb + 100).unwrap();
        mem.write_u32_be(pb + 36, 2).unwrap();
        mem.write_u32_be(pb + 40, 99).unwrap();
        mem.write_u16_be(pb + 44, 3).unwrap(); // fsFromMark
        mem.write_u32_be(pb + 46, (-6_i32) as u32).unwrap();
        app.cpu.gpr[3] = pb;
        let target = dispatcher_target_for_import("InterfaceLib", import);
        run_test_import(&mut app, target);
        assert_eq!(app.cpu.gpr[3] as i16, -40, "{import}");
        assert_eq!(app.memory.read_u16_be(pb + 16).unwrap() as i16, -40);
        assert_eq!(app.memory.read_u32_be(pb + 40), Some(0));
        assert_eq!(app.memory.read_u32_be(pb + 46), Some(4));
        assert_eq!(app.files[0].position, 4);
        assert_eq!(app.vfs_files[0].data.as_slice(), b"orchard");
    }
}

#[test]
fn pb_read_past_eof_reports_eof_and_zero_bytes() {
    let mut app = load_pb_read_sync_with_open_file(b"apricot");
    let pb = PPC_DATA_BASE + 0x1000;
    let mem = &mut app.memory;
    mem.write_u16_be(pb + 24, PPC_FIRST_FILE_REF_NUM as u16)
        .unwrap();
    mem.write_u32_be(pb + 32, pb + 80).unwrap();
    mem.write_u32_be(pb + 80, 0x1234_5678).unwrap();
    mem.write_u32_be(pb + 36, 4).unwrap();
    mem.write_u32_be(pb + 40, 77).unwrap();
    mem.write_u16_be(pb + 44, 1).unwrap(); // fsFromStart
    mem.write_u32_be(pb + 46, 11).unwrap();
    app.cpu.gpr[3] = pb;
    run_test_import(
        &mut app,
        dispatcher_target_for_import("InterfaceLib", "PBReadSync"),
    );
    assert_eq!(app.cpu.gpr[3] as i16, -39);
    assert_eq!(app.memory.read_u32_be(pb + 40), Some(0));
    assert_eq!(app.memory.read_u16_be(pb + 16).unwrap() as i16, -39);
    assert_eq!(app.memory.read_u32_be(pb + 46), Some(7));
    assert_eq!(app.files[0].position, 7);
    assert_eq!(app.memory.read_u32_be(pb + 80), Some(0x1234_5678));
}
