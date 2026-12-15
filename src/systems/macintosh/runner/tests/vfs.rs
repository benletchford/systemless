use super::*;
use crate::managers::resource::ResourceFork;
use crate::memory::globals::addr;

#[test]
fn vfs_summary_hashes_observe_same_size_fork_edits() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.dispatcher.vfs.insert("Save".into(), b"hello".to_vec());
    runner.dispatcher.vfs_rsrc.insert("Save".into(), b"hello".to_vec());
    let before = runner.vfs_file_summary("Save").unwrap();
    assert_eq!(before.data_hash, 0xa430_d846_80aa_bd0b);
    assert_eq!(before.resource_hash, before.data_hash);
    runner.dispatcher.vfs.with_entry_mut("Save", |bytes| bytes[0] = b'j');
    runner.dispatcher.vfs_rsrc.with_entry_mut("Save", |bytes| bytes[0] = b'j');
    let after = runner.vfs_file_summary("Save").unwrap();
    assert_eq!(after.data_len, before.data_len);
    assert_ne!(after.data_hash, before.data_hash);
    assert_eq!(after.resource_hash, after.data_hash);
    assert_eq!(runner.vfs_file_summary("Save").unwrap(), after);
}

#[test]
fn vfs_file_snapshot_round_trips_both_forks_and_metadata() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner
        .dispatcher
        .vfs
        .insert("Pilots/Test Pilot".to_string(), vec![1, 2, 3]);
    runner
        .dispatcher
        .vfs_rsrc
        .insert("Pilots/Test Pilot".to_string(), vec![4, 5, 6, 7]);
    runner
        .dispatcher
        .vfs
        .insert("__rsrc__Pilots/Test Pilot".to_string(), vec![0xEE]);
    runner
        .dispatcher
        .vfs
        .insert("Game Data/Shapes".to_string(), vec![0xAA; 1024]);
    runner
        .dispatcher
        .set_vfs_entry_metadata("Pilots/Test Pilot", *b"PIL ", *b"EVO!", 0x4000);
    runner
        .dispatcher
        .set_vfs_entry_metadata("Game Data/Shapes", *b"shap", *b"26.2", 0);

    let summaries = runner.vfs_file_summaries();
    assert_eq!(summaries.len(), 2);
    assert!(summaries
        .iter()
        .any(|summary| summary.path == "Game Data/Shapes"));

    let summaries = runner.vfs_file_summaries_where(|path| path.starts_with("Pilots/"));
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].path, "Pilots/Test Pilot");
    assert_eq!(summaries[0].data_len, 3);
    assert_eq!(summaries[0].resource_len, 4);
    assert_eq!(summaries[0].file_type, u32::from_be_bytes(*b"PIL "));
    assert_eq!(summaries[0].creator, u32::from_be_bytes(*b"EVO!"));

    let snapshot = runner
        .vfs_file_snapshot("Pilots/Test Pilot")
        .expect("snapshot");
    assert_eq!(snapshot.data_fork, vec![1, 2, 3]);
    assert_eq!(snapshot.resource_fork, vec![4, 5, 6, 7]);
    assert_eq!(snapshot.finder_flags, 0x4000);

    let mut restored = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    restored.import_vfs_file(&snapshot);
    assert_eq!(
        restored.vfs_file_snapshot("Pilots/Test Pilot"),
        Some(snapshot)
    );

    assert!(restored.remove_vfs_file("Pilots/Test Pilot"));
    assert_eq!(restored.vfs_file_snapshot("Pilots/Test Pilot"), None);
}

#[test]
fn import_vfs_file_relative_to_launched_app_mounts_under_app_parent() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner
        .dispatcher
        .set_launched_app_path("EV Override/EV Override");
    let plugin = VfsFileSnapshot {
        path: "Warblade".to_string(),
        data_fork: vec![0, 128, 255, 4],
        resource_fork: vec![1, 2, 3, 4],
        file_type: u32::from_be_bytes(*b"Op.f"),
        creator: u32::from_be_bytes(*b"Es.O"),
        finder_flags: 0x4000,
        created_date: 123,
        modified_date: 456,
    };

    runner
        .import_vfs_file_relative_to_launched_app("EV Plug-Ins", &plugin)
        .expect("relative plugin import");

    let mounted = runner
        .vfs_file_snapshot("EV Override/EV Plug-Ins/Warblade")
        .expect("mounted plugin snapshot");
    assert_eq!(mounted.data_fork, plugin.data_fork);
    assert_eq!(mounted.resource_fork, plugin.resource_fork);
    assert_eq!(mounted.created_date, plugin.created_date);
    assert_eq!(mounted.modified_date, plugin.modified_date);
    assert_eq!(mounted.file_type, plugin.file_type);
    assert_eq!(mounted.creator, plugin.creator);
    assert_eq!(mounted.finder_flags, plugin.finder_flags);

    let parent_dir_id = runner
        .dispatcher
        .vfs_metadata
        .get("EV Override/EV Plug-Ins/Warblade")
        .expect("plugin metadata")
        .parent_dir_id;
    let entries = runner.dispatcher.list_vfs_catalog_entries(parent_dir_id);
    assert!(entries
        .iter()
        .any(|entry| !entry.is_directory && entry.name == "Warblade"));
}

#[test]
fn map_vfs_file_preserves_source_forks_metadata_and_rejects_collisions() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let source = VfsFileSnapshot {
        path: "INDYDEMO.000".to_string(),
        data_fork: vec![1, 2, 3],
        resource_fork: vec![4, 5],
        file_type: u32::from_be_bytes(*b"DATA"),
        creator: u32::from_be_bytes(*b"Iny4"),
        finder_flags: 0x4000,
        created_date: 123,
        modified_date: 456,
    };
    runner.import_vfs_file(&source);

    runner
        .map_vfs_file("INDYDEMO.000", "Atlantis Demo/INDYDEMO.000")
        .expect("file mapping");

    let mapped = runner
        .vfs_file_snapshot("Atlantis Demo/INDYDEMO.000")
        .expect("mapped file");
    assert_eq!(mapped.data_fork, source.data_fork);
    assert_eq!(mapped.resource_fork, source.resource_fork);
    assert_eq!(mapped.file_type, source.file_type);
    assert_eq!(mapped.creator, source.creator);
    assert_eq!(mapped.finder_flags, source.finder_flags);
    assert_eq!(mapped.created_date, source.created_date);
    assert_eq!(mapped.modified_date, source.modified_date);
    assert!(runner.vfs_file_snapshot("INDYDEMO.000").is_some());
    assert!(runner
        .map_vfs_file("INDYDEMO.000", "Atlantis Demo/INDYDEMO.000")
        .unwrap_err()
        .contains("destination already exists"));
    assert!(runner
        .map_vfs_file("MISSING", "Atlantis Demo/MISSING")
        .unwrap_err()
        .contains("source does not exist"));
}

#[test]
fn event_yield_services_pending_launch_application_from_vfs() {
    let current_code0 = minimal_code0(0, 0x2000, 0, 0);
    let helper_code0 = minimal_code0(0, 0x2000, 0, 0);
    let current_fork_bytes = make_resource_fork_bytes(&[(*b"CODE", 0, &current_code0)]);
    let helper_fork_bytes = make_resource_fork_bytes(&[(*b"CODE", 0, &helper_code0)]);
    let current_fork = ResourceFork::parse(&current_fork_bytes).expect("parse current app fork");
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());

    runner
        .dispatcher
        .vfs
        .insert("Apps/Main App".to_string(), Vec::new());
    runner
        .dispatcher
        .vfs_rsrc
        .insert("Apps/Main App".to_string(), current_fork_bytes);
    runner
        .dispatcher
        .vfs
        .insert("Apps/Register Helper".to_string(), Vec::new());
    runner
        .dispatcher
        .vfs_rsrc
        .insert("Apps/Register Helper".to_string(), helper_fork_bytes);
    runner.dispatcher.ensure_vfs_catalog();
    runner.dispatcher.set_launched_app_path("Apps/Main App");

    let app = runner.load_app(&current_fork).expect("load current app");
    runner.init_app(&app);
    let tick_count_entry = crate::trap::dispatch::TOOLBOX_TRAP_TABLE_BASE + 0x175 * 4;
    runner.bus.write_long(tick_count_entry, 0x0020_1000);
    assert!(runner.dispatcher.has_native_trap_patch(&runner.bus, 0xA975));
    runner.bus.write_long(addr::TICKS, 1234);
    runner.bus.write_long(addr::TIME, 0x1020_3040);
    runner.bus.write_long(addr::RND_SEED, 0x89AB_CDEF);
    runner.set_guest_tick_for_test(1234);
    runner
        .dispatcher
        .queue_pending_launch_application("Apps/Register Helper", true);

    assert!(
        !runner.service_pending_launch_application(false, false),
        "launchContinue target must wait for an Event Manager yield"
    );
    let switched = runner.service_pending_launch_application(true, false);

    assert!(
        switched,
        "event yield should service the queued helper launch"
    );
    assert!(
        !runner.is_halted(),
        "queued helper launch should not halt the runner"
    );
    assert_eq!(
        runner.dispatcher.launched_app_path(),
        Some("Apps/Register Helper")
    );
    assert_eq!(
        runner.bus.read_long(addr::TICKS),
        1234,
        "Process Manager launch must preserve system TickCount"
    );
    assert_eq!(runner.bus.read_long(addr::TIME), 0x1020_3040);
    assert_eq!(runner.bus.read_long(addr::RND_SEED), 0x89AB_CDEF);
    assert!(
        !runner.dispatcher.has_native_trap_patch(&runner.bus, 0xA975),
        "application trap patches must be torn down at a foreground launch"
    );
    let cur_ap_len = runner.bus.read_byte(addr::CUR_APNAME) as usize;
    let cur_ap_name = String::from_utf8(
        (0..cur_ap_len)
            .map(|i| runner.bus.read_byte(addr::CUR_APNAME + 1 + i as u32))
            .collect(),
    )
    .expect("CurApName is ASCII");
    assert_eq!(cur_ap_name, "Register Helper");
    assert!(
        runner.dispatcher.vfs.contains_key("Apps/Main App"),
        "archive VFS entries must survive the foreground app switch"
    );
    assert!(
        runner
            .dispatcher
            .vfs_rsrc
            .contains_key("Apps/Register Helper"),
        "launched app resource fork must remain available after the switch"
    );
}

#[test]
fn immediate_pending_launch_application_switches_from_vfs_without_event_yield() {
    let current_code0 = minimal_code0(0, 0x2000, 0, 0);
    let helper_code0 = minimal_code0(0, 0x2000, 0, 0);
    let current_fork_bytes = make_resource_fork_bytes(&[(*b"CODE", 0, &current_code0)]);
    let helper_fork_bytes = make_resource_fork_bytes(&[(*b"CODE", 0, &helper_code0)]);
    let current_fork = ResourceFork::parse(&current_fork_bytes).expect("parse current app fork");
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());

    runner
        .dispatcher
        .vfs
        .insert("Apps/Main App".to_string(), Vec::new());
    runner
        .dispatcher
        .vfs_rsrc
        .insert("Apps/Main App".to_string(), current_fork_bytes);
    runner
        .dispatcher
        .vfs
        .insert("Apps/Register Helper".to_string(), Vec::new());
    runner
        .dispatcher
        .vfs_rsrc
        .insert("Apps/Register Helper".to_string(), helper_fork_bytes);
    runner.dispatcher.ensure_vfs_catalog();
    runner.dispatcher.set_launched_app_path("Apps/Main App");

    let app = runner.load_app(&current_fork).expect("load current app");
    runner.init_app(&app);
    runner.bus.write_long(addr::TICKS, 4321);
    runner.bus.write_long(addr::TIME, 0x5060_7080);
    runner.bus.write_long(addr::RND_SEED, 0x7654_3210);
    runner.set_guest_tick_for_test(4321);
    runner
        .dispatcher
        .queue_pending_launch_application("Apps/Register Helper", false);

    let switched = runner.service_pending_launch_application(false, false);

    assert!(
        switched,
        "immediate pending launch should not require an Event Manager yield"
    );
    assert!(
        !runner.is_halted(),
        "immediate queued helper launch should not halt the runner"
    );
    assert_eq!(
        runner.dispatcher.launched_app_path(),
        Some("Apps/Register Helper")
    );
    assert_eq!(
        runner.bus.read_long(addr::TICKS),
        4321,
        "foreground app switch must preserve system TickCount"
    );
    assert_eq!(runner.bus.read_long(addr::TIME), 0x5060_7080);
    assert_eq!(runner.bus.read_long(addr::RND_SEED), 0x7654_3210);
    let cur_ap_len = runner.bus.read_byte(addr::CUR_APNAME) as usize;
    let cur_ap_name = String::from_utf8(
        (0..cur_ap_len)
            .map(|i| runner.bus.read_byte(addr::CUR_APNAME + 1 + i as u32))
            .collect(),
    )
    .expect("CurApName is ASCII");
    assert_eq!(cur_ap_name, "Register Helper");
}

#[test]
fn mounted_cd_volume_is_enumerated_locked_and_rejects_file_manager_writes() {
    use crate::cpu::{CpuOps, Register};
    use crate::memory::MemoryBus;
    use crate::trap::test_helpers::MockCpu;

    let mut builder = hfsplus::testutil::HfsPlusImageBuilder::new();
    builder.add_file("Data File", b"disc contents", 0o100644);
    let mut runner = crate::game::new_runner();
    let disc = crate::game::mount_locked_volume_image(&mut runner, &builder.build())
        .expect("disc image should mount");
    let mut cpu = MockCpu::new();
    let pb = 0x30_0000u32;
    let name = pb + 0x100;
    let call = |runner: &mut FixtureRunner, cpu: &mut MockCpu, trap: u16| {
        cpu.write_reg(Register::A0, pb);
        runner
            .dispatcher
            .dispatch(trap, cpu, &mut runner.bus)
            .unwrap();
        cpu.read_reg(Register::D0) as i32
    };

    // Indexed PBHGetVInfo walks the VCB queue: the startup volume, then the
    // disc, then nsvErr. Inside Macintosh: Files (1992), p. 2-145.
    let mut volumes = Vec::new();
    for index in 1..=3u16 {
        runner.bus.fill_bytes(pb, 0x100, 0);
        runner.bus.write_long(pb + 18, name);
        runner.bus.write_word(pb + 28, index);
        let result = call(&mut runner, &mut cpu, 0xA207);
        if result != 0 {
            assert_eq!(result, -35, "nsvErr ends enumeration");
            break;
        }
        volumes.push((
            String::from_utf8(runner.bus.read_pstring(name)).unwrap(),
            runner.bus.read_word(pb + 22) as i16,
            runner.bus.read_word(pb + 38) & 0x0080,
        ));
    }
    assert_eq!(
        volumes,
        [
            ("MacintoshHD".to_string(), -1, 0),
            ("HFS+ Disk Image".to_string(), disc.ref_num, 0x0080),
        ]
    );
    assert_ne!(disc.ref_num, -1);

    // A full pathname reaches the file on the second volume. A path can be
    // opened for writing on a locked volume; the write then fails with the
    // hardware-lock wPrErr (Inside Macintosh Volume II (1985), p. II-108).
    let open = |runner: &mut FixtureRunner, cpu: &mut MockCpu, permission: u8| {
        runner.bus.fill_bytes(pb, 0x100, 0);
        runner.bus.write_long(pb + 18, name);
        runner.bus.write_pstring(name, b"HFS+ Disk Image:Data File");
        runner.bus.write_byte(pb + 27, permission);
        call(runner, cpu, 0xA200)
    };
    assert_eq!(open(&mut runner, &mut cpu, 3), 0, "fsRdWrPerm opens");
    let write_ref_num = runner.bus.read_word(pb + 24);
    let buffer = pb + 0x80;
    let _ = runner.bus.write_bytes(buffer, b"XX");
    runner.bus.write_word(pb + 24, write_ref_num);
    runner.bus.write_long(pb + 32, buffer);
    runner.bus.write_long(pb + 36, 2);
    runner.bus.write_word(pb + 44, 0);
    assert_eq!(call(&mut runner, &mut cpu, 0xA003), -44, "PBWrite is wPrErr");
    assert_eq!(runner.bus.read_long(pb + 40), 0, "nothing written");
    assert_eq!(open(&mut runner, &mut cpu, 1), 0, "fsRdPerm opens");
    let ref_num = runner.bus.read_word(pb + 24);
    assert_eq!(
        runner
            .dispatcher
            .open_files
            .get(&ref_num)
            .map(String::as_str),
        Some("HFS+ Disk Image/Data File")
    );

    // Creating a file is refused on the disc but allowed on the startup disk.
    for (path, expected) in [
        (&b"HFS+ Disk Image:Saved Game"[..], -44),
        (&b"MacintoshHD:Saved Game"[..], 0),
    ] {
        runner.bus.fill_bytes(pb, 0x100, 0);
        runner.bus.write_long(pb + 18, name);
        runner.bus.write_pstring(name, path);
        assert_eq!(
            call(&mut runner, &mut cpu, 0xA208),
            expected,
            "PBHCreate {}",
            String::from_utf8_lossy(path)
        );
    }
    assert!(!runner
        .dispatcher
        .vfs
        .contains_key("HFS+ Disk Image/Saved Game"));
    assert!(runner.dispatcher.vfs.contains_key("Saved Game"));
    assert_eq!(
        runner.dispatcher.vfs.get("HFS+ Disk Image/Data File"),
        Some(&b"disc contents".to_vec()[..])
    );
}

#[test]
fn empty_vfs_directory_round_trips_with_its_finder_info() {
    let new = || FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let mut source = new();
    let folder = VfsDirectorySnapshot {
        path: "Pilots/Empty".into(),
        file_type: u32::from_be_bytes(*b"fold"),
        creator: u32::from_be_bytes(*b"MACS"),
        finder_flags: 0x400,
    };
    // Create the empty folder through PBDirCreate, as a guest application does.
    const PB: u32 = 0x300000;
    fn call(runner: &mut FixtureRunner, trap: u16, selector: u32) {
        runner.bus.write_bytes(PB + 0x100, b"\x05Empty");
        runner.bus.write_long(PB + 18, PB + 0x100);
        runner.bus.write_word(PB + 22, TrapDispatcher::boot_volume_ref_num() as u16);
        runner.bus.write_word(PB + 28, 0);
        let parent = runner.dispatcher.ensure_vfs_directory("Pilots");
        runner.bus.write_long(PB + 48, parent);
        runner.m68k.cpu.write_reg(Register::A0, PB);
        runner.m68k.cpu.write_reg(Register::D0, selector);
        runner.dispatcher.current_trap_word = trap;
        runner.dispatcher.dispatch_resource(false, trap & 0xff, &mut runner.m68k.cpu, &mut runner.bus)
            .unwrap().unwrap();
        assert_eq!(runner.bus.read_word(PB + 16), 0);
    }
    call(&mut source, 0xa260, 6);
    // The classic directory catalog holds window bounds at offsets 32–39.
    source.bus.write_long(PB + 32, 0x0064_0078);
    source.bus.write_long(PB + 36, 0x012c_01a4);
    source.bus.write_word(PB + 40, folder.finder_flags);
    call(&mut source, 0xa260, 10);
    source.dispatcher.ensure_vfs_directory("__rsrc__Pilots");
    let snapshots = source.vfs_directory_snapshots();
    assert!(snapshots.contains(&folder));
    assert!(snapshots.iter().all(|dir| !dir.path.starts_with("__rsrc__")));
    let mut restored = new();
    for dir in snapshots.iter().rev() {
        restored.import_vfs_directory(dir).unwrap();
    }
    assert_eq!(restored.vfs_directory_snapshots(), snapshots);
    assert_eq!(restored.vfs_directory_snapshot("PILOTS:empty"), Some(folder.clone()));
    assert!(restored.vfs_file_snapshot("Pilots/Empty").is_none());
    call(&mut restored, 0xa260, 9);
    assert_eq!(restored.bus.read_byte(PB + 30), 0x10);
    // Legacy host snapshots carry flags but omit the window bounds.
    assert_eq!(restored.bus.read_long(PB + 32), 0);
    assert_eq!(restored.bus.read_long(PB + 36), 0);
    assert_eq!(restored.bus.read_word(PB + 40), folder.finder_flags);
    assert_eq!(restored.bus.read_word(PB + 52), 0);
    call(&mut restored, 0xa209, 0);
    let mut after_delete = new();
    for dir in restored.vfs_directory_snapshots() {
        after_delete.import_vfs_directory(&dir).unwrap();
    }
    assert!(after_delete.vfs_directory_snapshot("Pilots").is_some());
    assert!(after_delete.vfs_directory_snapshot("Pilots/Empty").is_none());
}

#[test]
fn finder_layout_restores_from_disk_and_legacy_imports_preserve_guest_coordinates() {
    let mut source = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    source.dispatcher.ensure_vfs_directory("Pilots");
    source.dispatcher.vfs.insert("Pilots/A".into(), vec![1]);
    let directory = VfsDirectoryLayout {
        window_bounds: Some([-100, 120, 300, 420]),
        view: Some(0x1234),
        scroll: Some([-33, 44]),
        icon_location: Some([11, 22]),
    };
    let file = VfsFileLayout { icon_location: Some([-55, 66]), folder: Some(77) };
    let pb = 0x30_0000;
    let prepare = |runner: &mut FixtureRunner, name: &[u8]| {
        runner.bus.fill_zeros(pb, 128);
        let id = runner.dispatcher.ensure_vfs_directory("Pilots");
        runner.bus.write_long(pb + 48, id);
        runner.bus.write_long(pb + 18, pb + 128);
        runner.bus.write_byte(pb + 128, name.len() as u8);
        runner.bus.write_bytes(pb + 129, name);
    };
    let catalog = |runner: &mut FixtureRunner, selector| {
        runner.m68k.cpu.write_reg(Register::A0, pb);
        runner.m68k.cpu.write_reg(Register::D0, selector);
        runner.dispatcher.dispatch_resource(false, 0x60, &mut runner.m68k.cpu, &mut runner.bus)
            .unwrap().unwrap();
        assert_eq!(runner.m68k.cpu.read_reg(Register::D0), 0);
    };
    prepare(&mut source, b"");
    source.bus.write_long(pb + 32, 0xff9c_0078);
    source.bus.write_long(pb + 36, 0x012c_01a4);
    source.bus.write_long(pb + 42, 0x000b_0016);
    source.bus.write_word(pb + 46, 0x1234);
    source.bus.write_long(pb + 84, 0xffdf_002c);
    catalog(&mut source, 10);
    prepare(&mut source, b"A");
    source.bus.write_long(pb + 42, 0xffc9_0042);
    source.bus.write_word(pb + 46, 77);
    catalog(&mut source, 10);

    let dir_record = source.vfs_directory_snapshot_with_layout("Pilots").unwrap();
    let file_record = source.vfs_file_snapshot_with_layout("Pilots/A").unwrap();
    let storage = tempfile::tempdir().unwrap();
    let path = storage.path().join("catalog.json");
    std::fs::write(&path, serde_json::to_vec(&(&dir_record, &file_record)).unwrap()).unwrap();
    drop(source);

    let (dir_record, file_record) = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut restored = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    restored.import_vfs_directory_with_layout(&dir_record).unwrap();
    restored.import_vfs_file_with_layout(&file_record).unwrap();
    assert_eq!(restored.vfs_directory_layout("Pilots"), Some(directory));
    assert_eq!(restored.vfs_file_layout("Pilots/A"), Some(file));
    prepare(&mut restored, b"");
    catalog(&mut restored, 9);
    assert_eq!(restored.bus.read_long(pb + 32), 0xff9c_0078);
    assert_eq!(restored.bus.read_long(pb + 36), 0x012c_01a4);
    assert_eq!(restored.bus.read_long(pb + 42), 0x000b_0016);
    assert_eq!(restored.bus.read_word(pb + 46), 0x1234);
    assert_eq!(restored.bus.read_long(pb + 84), 0xffdf_002c);
    prepare(&mut restored, b"A");
    catalog(&mut restored, 9);
    assert_eq!(restored.bus.read_long(pb + 42), 0xffc9_0042);
    assert_eq!(restored.bus.read_word(pb + 46), 77);
    let legacy = serde_json::to_value(&file_record.record).unwrap();
    restored.import_vfs_file_with_layout(&serde_json::from_value(legacy).unwrap()).unwrap();
    let legacy = serde_json::to_value(&dir_record.record).unwrap();
    restored.import_vfs_directory_with_layout(&serde_json::from_value(legacy).unwrap()).unwrap();
    assert_eq!(restored.vfs_directory_layout("Pilots"), Some(directory));
    assert_eq!(restored.vfs_file_layout("Pilots/A"), Some(file));
    restored.map_vfs_file("Pilots/A", "Pilots/B").unwrap();
    assert_eq!(restored.vfs_file_layout("Pilots/B"), Some(file));
    let before = restored.vfs_file_stats_with_layout_where(|path| path == "Pilots/A").pop().unwrap();
    restored.import_vfs_file_layout("Pilots/A", VfsFileLayout {
        icon_location: Some([0, 0]), folder: None,
    }).unwrap();
    let after = restored.vfs_file_stats_with_layout_where(|path| path == "Pilots/A").pop().unwrap();
    assert_eq!(before.record, after.record);
    assert_ne!(before.layout, after.layout);
    assert_eq!(restored.vfs_file_layout("Pilots/A").unwrap().folder, Some(77));
    assert_eq!(restored.vfs_file_layout("Pilots/A").unwrap().icon_location, Some([0, 0]));
}

#[test]
fn host_unmount_preserves_guest_queue_edits_without_reviving_removed_disc() {
    use crate::systems::macintosh::game::insert_locked_volume_from_path;

    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    // GetEvQHdr has already exposed the queue to the guest.
    runner.dispatcher.reconcile_os_event_queue(&mut runner.bus);
    let media = tempfile::tempdir().unwrap();
    let mut insert = |name: &str| {
        let folder = media.path().join(name);
        std::fs::create_dir(&folder).unwrap();
        insert_locked_volume_from_path(&mut runner, &folder).unwrap()
    };
    let first = insert("First");
    let second = insert("Second");

    // A guest can edit an EvQEl through GetEvQHdr between trap boundaries.
    const Q_HEAD: u32 = 0x014A + 2;
    const MESSAGE: u32 = 8;
    const WHEN: u32 = 12;
    let head = runner.bus.read_long(Q_HEAD);
    assert_ne!(head, 0);
    let next = runner.bus.read_long(head);
    assert_ne!(next, 0);
    let drive = u32::from(second.ref_num.unsigned_abs());
    assert_eq!(runner.bus.read_long(next + MESSAGE), drive);
    runner.bus.write_long(next + WHEN, 12345);

    runner.unmount_removable_volume(first.ref_num).unwrap();
    assert_eq!(runner.bus.read_long(Q_HEAD), next);
    runner.dispatcher.reconcile_os_event_queue(&mut runner.bus);
    assert_eq!(runner.dispatcher.event_queue.len(), 1);
    let event = runner.dispatcher.event_queue.get(0).unwrap();
    assert_eq!((event.what, event.message, event.when), (7, drive, 12345));
    assert_eq!(runner.bus.read_long(Q_HEAD), next);
    assert_eq!(runner.bus.read_long(next), 0);
}

#[test]
fn boot_and_startup_vfs_scans_skip_fork_content_hashing() {
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    let data_path = "Nova/Nova Data 1";
    let sys_path = "Disk/System Folder/System";
    let cdev_path = "Disk/System Folder/Control Panels/Sound";
    for (path, data, rsrc, file_type, creator) in [
        (data_path, vec![0xAB; 4096], vec![0xCD; 2048], *b"DATA", *b"NOVA"),
        (sys_path, vec![0x11; 1024], vec![0x22; 1024], *b"zsys", *b"MACS"),
        (cdev_path, vec![0x33; 512], vec![0x44; 512], *b"cdev", *b"sdev"),
    ] {
        runner.dispatcher.vfs.insert(path.into(), data);
        runner.dispatcher.vfs_rsrc.insert(path.into(), rsrc);
        runner
            .dispatcher
            .set_vfs_entry_metadata(path, file_type, creator, 0);
    }

    let assert_no_fork_hashed = |runner: &FixtureRunner, stage: &str| {
        for path in [data_path, sys_path, cdev_path] {
            assert!(
                !runner
                    .dispatcher
                    .vfs
                    .get_shared(path)
                    .unwrap()
                    .has_cached_content_hash(),
                "{stage} unexpectedly hashed data fork of {path}"
            );
            assert!(
                !runner
                    .dispatcher
                    .vfs_rsrc
                    .get_shared(path)
                    .unwrap()
                    .has_cached_content_hash(),
                "{stage} unexpectedly hashed resource fork of {path}"
            );
        }
    };

    runner.record_launch_media_files();
    assert_eq!(
        runner.launch_media_files.as_ref().map(std::collections::BTreeSet::len),
        Some(3)
    );
    assert_no_fork_hashed(&runner, "record_launch_media_files");

    runner.arm_installer_handoff();
    assert_eq!(
        runner
            .installer_handoff_baseline
            .as_ref()
            .map(std::collections::BTreeSet::len),
        Some(3)
    );
    assert_no_fork_hashed(&runner, "arm_installer_handoff");

    let baseline = runner.launch_media_files.clone().unwrap();
    assert_eq!(
        crate::game::launch::select_installed_application(&mut runner, &baseline),
        None
    );
    assert_no_fork_hashed(&runner, "select_installed_application");

    assert_eq!(
        crate::game::launch::select_restored_application(&mut runner, &baseline, true),
        None
    );
    assert_no_fork_hashed(&runner, "select_restored_application");

    assert_eq!(runner.start_system_extensions(), 0);
    assert_no_fork_hashed(&runner, "start_system_extensions");

    assert!(!runner.start_control_panel("Sound"));
    assert_no_fork_hashed(&runner, "start_control_panel");

    // Sanity check that `vfs_file_summary` does populate the hash cache.
    let _ = runner.vfs_file_summary(data_path).unwrap();
    assert!(
        runner
            .dispatcher
            .vfs
            .get_shared(data_path)
            .unwrap()
            .has_cached_content_hash()
    );
}
