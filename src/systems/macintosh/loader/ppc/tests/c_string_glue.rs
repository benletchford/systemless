//! Lowercase C-string Toolbox glue, PPostEvent, Open Transport `errno`, and
//! writable code for self-modifying applications.
use super::*;
use crate::loader::ppc::pef_loader::ppc_imports_declare_code_writes;

#[test]
fn c_string_glue_and_ppostevent_bind_to_dispatchers() {
    for (symbol, target) in [
        ("PPostEvent", PpcImportDispatcherTarget::PPostEvent),
        ("equalstring", PpcImportDispatcherTarget::EqualCString),
        ("upperstring", PpcImportDispatcherTarget::UpperCString),
        ("drawstring", PpcImportDispatcherTarget::DrawCString),
        ("openresfile", PpcImportDispatcherTarget::OpenResFileCString),
        ("relstring", PpcImportDispatcherTarget::RelCString),
        ("getfnum", PpcImportDispatcherTarget::GetFNumCString),
        ("getfontname", PpcImportDispatcherTarget::GetFontNameCString),
        ("stringwidth", PpcImportDispatcherTarget::StringWidthCString),
        ("getindstring", PpcImportDispatcherTarget::GetIndCString),
        ("appendmenu", PpcImportDispatcherTarget::AppendMenuCString),
        ("paramtext", PpcImportDispatcherTarget::ParamTextCString),
    ] {
        assert_eq!(dispatcher_target_for_import("InterfaceLib", symbol), target);
    }
}

#[test]
fn equalstring_compares_c_strings_with_equalstring_rules() {
    let pef = synthetic_pef_with_import(b"equalstring");
    let mut loaded = load_pef_application(&pef).unwrap();
    let a = PPC_DATA_BASE + 0x1000;
    let b = a + 0x100;
    loaded.memory.add_region(a, vec![0; 0x200]);
    loaded.memory.write_bytes(a, b"Duke\0").unwrap();
    loaded.memory.write_bytes(b, b"DUKE\0").unwrap();
    loaded.cpu.gpr[3] = a;
    loaded.cpu.gpr[4] = b;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1, "case-insensitive match");

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = a;
    loaded.cpu.gpr[4] = b;
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = 0;
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0, "case-sensitive mismatch");
}

#[test]
fn upperstring_uppercases_a_c_string_in_place() {
    let pef = synthetic_pef_with_import(b"upperstring");
    let mut loaded = load_pef_application(&pef).unwrap();
    let s = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(s, vec![0; 0x40]);
    loaded.memory.write_bytes(s, b"e1l1.map\0x").unwrap();
    loaded.cpu.gpr[3] = s;
    loaded.cpu.gpr[4] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let mut out = [0u8; 10];
    loaded.memory.read_bytes_into(s, &mut out).unwrap();
    assert_eq!(&out, b"E1L1.MAP\0x");
}

#[test]
fn relstring_orders_c_strings_like_relstring() {
    let pef = synthetic_pef_with_import(b"relstring");
    let mut loaded = load_pef_application(&pef).unwrap();
    let a = PPC_DATA_BASE + 0x1000;
    let b = a + 0x100;
    loaded.memory.add_region(a, vec![0; 0x200]);
    loaded.memory.write_bytes(a, b"apple\0").unwrap();
    loaded.memory.write_bytes(b, b"banana\0").unwrap();
    loaded.cpu.gpr[3] = a;
    loaded.cpu.gpr[4] = b;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-1));
}

#[test]
fn relstring_with_an_unterminated_string_returns_instead_of_halting() {
    let pef = synthetic_pef_with_import(b"relstring");
    let mut loaded = load_pef_application(&pef).unwrap();
    let a = PPC_DATA_BASE + 0x1000;
    let b = a + 0x200;
    loaded.memory.add_region(a, vec![b'x'; 0x400]);
    loaded.memory.write_bytes(b, b"x\0").unwrap();
    loaded.cpu.gpr[3] = a;
    loaded.cpu.gpr[4] = b;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn getfnum_and_getfontname_use_c_strings() {
    let pef = synthetic_pef_with_import(b"getfnum");
    let mut loaded = load_pef_application(&pef).unwrap();
    let name = PPC_DATA_BASE + 0x1000;
    let out = name + 0x100;
    loaded.memory.add_region(name, vec![0xff; 0x200]);
    loaded.memory.write_bytes(name, b"Geneva\0").unwrap();
    loaded.cpu.gpr[3] = name;
    loaded.cpu.gpr[4] = out;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(out), Some(3));
    let mut restored = [0u8; 7];
    loaded.memory.read_bytes_into(name, &mut restored).unwrap();
    assert_eq!(&restored, b"Geneva\0");

    let pef = synthetic_pef_with_import(b"getfontname");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.memory.add_region(out, vec![0xff; 0x40]);
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = out;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let mut written = [0u8; 7];
    loaded.memory.read_bytes_into(out, &mut written).unwrap();
    assert_eq!(&written, b"Geneva\0");
}

#[test]
fn getindstring_writes_a_c_string() {
    let pef = synthetic_pef_with_import(b"getindstring");
    let mut loaded = load_pef_application(&pef).unwrap();
    let output = PPC_DATA_BASE + 0x2100;
    loaded.memory.add_region(output, vec![0xcc; 0x200]);
    loaded.set_current_resource_refnum(5);
    loaded
        .process_file_system
        .push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: "current".to_string(),
            res_type: u32::from_be_bytes(*b"STR#"),
            res_id: 128,
            name: Vec::new(),
            data: [0, 2, 3, b'o', b'n', b'e', 3, b't', b'w', b'o']
                .to_vec()
                .into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    loaded.cpu.gpr[3] = output;
    loaded.cpu.gpr[4] = 128;
    loaded.cpu.gpr[5] = 2;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let mut written = [0u8; 5];
    loaded.memory.read_bytes_into(output, &mut written).unwrap();
    assert_eq!(&written, b"two\0\xcc");

    // An index past the end of the list gives an empty string.
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = output;
    loaded.cpu.gpr[4] = 128;
    loaded.cpu.gpr[5] = 3;
    let _ = loaded.run_with_hle_imports(64);
    assert_eq!(loaded.memory.read_u8(output), Some(0));
}

#[test]
fn appendmenu_appends_a_c_string_without_changing_it() {
    let pef = synthetic_pef_with_import(b"appendmenu");
    let mut loaded = load_pef_application(&pef).unwrap();
    let menu = super::menu_manager::install_test_menu(&mut loaded, 0x60000, 201, b"Font", b"");
    let item = 0x60100;
    // 'C' is 67: read as a Pascal string this would run past the terminator.
    loaded
        .memory
        .write_bytes(item, b"Courier [default]\0tail")
        .unwrap();
    loaded.cpu.gpr[3] = menu;
    loaded.cpu.gpr[4] = item;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let items = ppc_menu_items_from_memory(&mut loaded.memory, menu)
        .unwrap()
        .items;
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].text, b"Courier [default]");
    let mut restored = [0u8; 22];
    loaded.memory.read_bytes_into(item, &mut restored).unwrap();
    assert_eq!(&restored, b"Courier [default]\0tail");
}

#[test]
fn stringwidth_measures_a_c_string_and_restores_it() {
    let pef = synthetic_pef_with_import(b"stringwidth");
    let mut loaded = load_pef_application(&pef).unwrap();
    let text = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text, vec![0; 0x40]);
    loaded.memory.write_bytes(text, b"Width\0").unwrap();
    loaded.cpu.gpr[3] = text;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert!(loaded.cpu.gpr[3] > 0);
    let mut restored = [0u8; 6];
    loaded.memory.read_bytes_into(text, &mut restored).unwrap();
    assert_eq!(&restored, b"Width\0");
}

#[test]
fn ppostevent_posts_like_postevent_and_clears_the_element_pointer() {
    let pef = synthetic_pef_with_import(b"PPostEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let qel = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(qel, vec![0xff; 4]);
    loaded.cpu.gpr[3] = 3; // keyDown
    loaded.cpu.gpr[4] = 0x0000_2061;
    loaded.cpu.gpr[5] = qel;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(qel), Some(0));
}

#[test]
fn open_transport_errno_has_its_own_writable_storage() {
    let address = import_data_address_for("OTXTILib", "errno").unwrap();
    assert_ne!(Some(address), import_data_address_for("StdCLib", "errno"));
}

#[test]
fn code_cache_flush_imports_declare_self_modifying_code() {
    let import = |library: &str, symbol: &str| crate::loader::pef::PefResolvedImport {
        library_index: 0,
        symbol_index: 0,
        library_name: library.to_string(),
        symbol_name: symbol.to_string(),
        class: 2,
        weak: false,
    };
    assert!(!ppc_imports_declare_code_writes(&[import(
        "InterfaceLib",
        "DrawString"
    )]));
    for symbol in [
        "MakeDataExecutable",
        "FlushCodeCache",
        "FlushCodeCacheRange",
        "FlushInstructionCache",
    ] {
        assert!(ppc_imports_declare_code_writes(&[import(
            "InterfaceLib",
            symbol
        )]));
    }
}

#[test]
fn self_modifying_application_code_is_writable_and_others_stay_read_only() {
    let plain = load_pef_application(&synthetic_pef_with_import(b"DrawString")).unwrap();
    let flushing =
        load_pef_application(&synthetic_pef_with_import(b"MakeDataExecutable")).unwrap();
    for (mut loaded, writable) in [(plain, false), (flushing, true)] {
        let pc = loaded.entry_pc;
        let word = loaded.memory.read_u32_be(pc).unwrap();
        assert_eq!(loaded.memory.write_u32_be(pc, word).is_some(), writable);
    }
}

#[test]
fn appendmenu_leaves_long_and_unterminated_strings_intact() {
    // 256 characters before the terminator, then a string whose memory ends
    // before any terminator.
    for (source, appended) in [
        ([vec![b'a'; 256], vec![0]].concat(), 255),
        (vec![b'b'; 40], 0),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"appendmenu")).unwrap();
        let menu = super::menu_manager::install_test_menu(&mut loaded, 0x60000, 201, b"Font", b"");
        let item = 0x7100_0000;
        loaded.memory.add_region(item, source.clone());
        loaded.cpu.gpr[3] = menu;
        loaded.cpu.gpr[4] = item;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        let items = ppc_menu_items_from_memory(&mut loaded.memory, menu)
            .unwrap()
            .items;
        assert_eq!(
            items.iter().map(|item| item.text.len()).sum::<usize>(),
            appended
        );
        let mut after = vec![0u8; source.len()];
        loaded.memory.read_bytes_into(item, &mut after).unwrap();
        assert_eq!(after, source);
    }
}
