use super::*;

#[test]
fn trunc_string_uses_current_font_and_preserves_pascal_storage() {
    for (size, style) in [(12, 0), (18, 1)] {
        for middle in [false, true] {
            let mut loaded =
                load_pef_application(&synthetic_pef_with_import(b"TruncString")).unwrap();
            let text = PPC_DATA_BASE + 0x1000;
            let original = b"Wide letters and a pathname";
            loaded.memory.add_region(text, vec![0xa5; 258]);
            assert!(ppc_write_pstring_bytes(&mut loaded.memory, text, original));
            loaded.quickdraw_text_size = size;
            loaded
                .memory
                .write_u8(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_TX_FACE_OFFSET, style)
                .unwrap();
            let font = ppc_current_text_font(&mut loaded.memory, PPC_MAIN_GWORLD);
            let width = ppc_text_width_bytes(font, size, style, b"Wide letters");
            loaded.cpu.gpr[3] = width as u32;
            loaded.cpu.gpr[4] = text;
            loaded.cpu.gpr[5] = if middle { 0x4000 } else { 0 };
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 1);
            let result = ppc_read_pstring_bytes(&mut loaded.memory, text).unwrap();
            assert!(ppc_text_width_bytes(font, size, style, &result) <= width);
            assert!(result.contains(&0xc9));
            assert_eq!(result[0], original[0]);
            if middle {
                assert_eq!(result.last(), original.last());
            } else {
                assert_eq!(result.last(), Some(&0xc9));
            }
            assert_eq!(loaded.memory.read_u8(text + 257), Some(0xa5));
        }
    }
    for (width, original, expected) in [
        (32767i16, b"Fits".as_slice(), 0i16),
        (0, b"", 0),
        (0, b"Too wide", -1),
        (-1, b"Negative", -1),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TruncString")).unwrap();
        let text = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(text, vec![0xa5; 258]);
        assert!(ppc_write_pstring_bytes(&mut loaded.memory, text, original));
        loaded.cpu.gpr[3] = width as i32 as u32;
        loaded.cpu.gpr[4] = text;
        loaded.cpu.gpr[5] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(expected));
        assert_eq!(
            ppc_read_pstring_bytes(&mut loaded.memory, text).unwrap(),
            original
        );
    }
}

#[test]
fn hle_import_runner_handles_get_def_font_size() {
    let pef = synthetic_pef_with_import(b"GetDefFontSize");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 12);
}

#[test]
fn hle_import_runner_handles_get_sys_font() {
    let pef = synthetic_pef_with_import(b"GetSysFont");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn hle_import_runner_handles_get_app_font() {
    let pef = synthetic_pef_with_import(b"GetAppFont");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 3);
}

#[test]
fn hle_import_runner_handles_font_metrics() {
    let pef = synthetic_pef_with_import(b"FontMetrics");
    let mut loaded = load_pef_application(&pef).unwrap();
    let metrics_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(metrics_ptr, vec![0xaa; 20]);
    loaded.cpu.gpr[3] = metrics_ptr;
    let text_font = ppc_current_text_font(&mut loaded.memory, *loaded.current_gworld);
    assert_eq!(text_font, 0, "Chicago");
    loaded.quickdraw_text_size = 12;
    let to_fixed = |value: i16| -> u32 { (i32::from(value) as u32) << 16 };

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    // Chicago 12 as Mac OS 9.0's GetFontInfo reports it: ascent 12, descent 3,
    // widMax 16, leading 1.
    assert_eq!(loaded.memory.read_u32_be(metrics_ptr), Some(to_fixed(12)));
    assert_eq!(
        loaded.memory.read_u32_be(metrics_ptr + 4),
        Some(to_fixed(3))
    );
    assert_eq!(
        loaded.memory.read_u32_be(metrics_ptr + 8),
        Some(to_fixed(1))
    );
    assert_eq!(
        loaded.memory.read_u32_be(metrics_ptr + 12),
        Some(to_fixed(16))
    );
    let table = loaded
        .memory
        .read_u32_be(metrics_ptr + 16)
        .and_then(|handle| loaded.memory.read_u32_be(handle))
        .unwrap();
    let width = ppc_text_width_bytes(text_font, loaded.quickdraw_text_size, 0, b"A");
    assert_eq!(
        loaded.memory.read_u32_be(table + 4 * u32::from(b'A')),
        Some(to_fixed(width)),
    );
    assert_eq!(loaded.cpu.gpr[3], metrics_ptr);
}

#[test]
fn font_metrics_ignores_a_nil_record() {
    let pef = synthetic_pef_with_import(b"FontMetrics");
    let mut loaded = load_pef_application(&pef).unwrap();
    let before = loaded.memory.read_u32_be(16);
    loaded.cpu.gpr[3] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.memory.read_u32_be(16), before);
}

#[test]
fn font_metrics_reuses_its_width_table_until_the_handle_is_emptied() {
    let pef = synthetic_pef_with_import(b"FontMetrics");
    let mut loaded = load_pef_application(&pef).unwrap();
    let metrics_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(metrics_ptr, vec![0; 20]);
    let font_metrics = |loaded: &mut PpcLoadedApp| {
        loaded.cpu.gpr[3] = metrics_ptr;
        run_test_import(loaded, PpcImportDispatcherTarget::FontMetrics);
        loaded.memory.read_u32_be(metrics_ptr + 16).unwrap()
    };

    let handle = font_metrics(&mut loaded);
    assert_ne!(handle, 0);
    assert_eq!(font_metrics(&mut loaded), handle);

    // An emptied handle has a NIL master pointer; it must not be written through.
    loaded.memory.write_u32_be(handle, 0).unwrap();
    let read_low_memory = |loaded: &mut PpcLoadedApp| {
        (0..0x430u32).step_by(4).map(|addr| loaded.memory.read_u32_be(addr)).collect::<Vec<_>>()
    };
    let low_memory = read_low_memory(&mut loaded);
    let replacement = font_metrics(&mut loaded);
    assert_ne!(replacement, handle);
    assert_ne!(loaded.memory.read_u32_be(replacement), Some(0));
    assert_eq!(read_low_memory(&mut loaded), low_memory);
}

#[test]
fn hle_import_runner_handles_get_font_name() {
    let pef = synthetic_pef_with_import(b"GetFontName");
    let mut loaded = load_pef_application(&pef).unwrap();
    let name_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(name_ptr, vec![0; 256]);
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = name_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u8(name_ptr), Some(6));
    let mut name = [0; 6];
    assert!(loaded
        .memory
        .read_bytes_into(name_ptr + 1, &mut name)
        .is_some());
    assert_eq!(&name, b"Geneva");
}

/// A FOND with one plain association, and the NFNT strike it names.
fn one_glyph_font(family_id: i16, font_resource_id: i16, point_size: i16) -> (Vec<u8>, Vec<u8>) {
    let mut fond = vec![0u8; 60];
    fond[2..4].copy_from_slice(&(family_id as u16).to_be_bytes());
    fond[52..54].copy_from_slice(&0u16.to_be_bytes());
    fond[54..56].copy_from_slice(&(point_size as u16).to_be_bytes());
    fond[56..58].copy_from_slice(&0u16.to_be_bytes());
    fond[58..60].copy_from_slice(&(font_resource_id as u16).to_be_bytes());

    let mut nfnt = vec![0u8; 38];
    nfnt[2..4].copy_from_slice(&32u16.to_be_bytes());
    nfnt[4..6].copy_from_slice(&32u16.to_be_bytes());
    nfnt[6..8].copy_from_slice(&1u16.to_be_bytes());
    nfnt[14..16].copy_from_slice(&1u16.to_be_bytes());
    nfnt[16..18].copy_from_slice(&9u16.to_be_bytes());
    nfnt[18..20].copy_from_slice(&1u16.to_be_bytes());
    nfnt[24..26].copy_from_slice(&1u16.to_be_bytes());
    nfnt[26] = 0xc0;
    nfnt[30..32].copy_from_slice(&1u16.to_be_bytes());
    nfnt[32..34].copy_from_slice(&2u16.to_be_bytes());
    nfnt[34..36].copy_from_slice(&1u16.to_be_bytes());
    nfnt[36..38].copy_from_slice(&1u16.to_be_bytes());
    (fond, nfnt)
}

#[test]
fn ppc_vfs_seed_registers_fond_associated_application_font() {
    let pef = synthetic_pef_with_import(b"WaitNextEvent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let family_id = 31001i16;
    let font_resource_id = 2558i16;
    let point_size = 17i16;

    let (fond, nfnt) = one_glyph_font(family_id, font_resource_id, point_size);

    let record = |res_type: [u8; 4], res_id: i16, data: Vec<u8>| PpcVfsResourceRecord {
        ref_num: 0,
        path: "Test App".to_string(),
        res_type: u32::from_be_bytes(res_type),
        res_id,
        name: Vec::new(),
        data: data.into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    };
    loaded.seed_vfs_files_and_resources(
        Vec::new(),
        Vec::new(),
        vec![
            record(*b"FOND", family_id, fond),
            record(*b"NFNT", font_resource_id, nfnt),
        ],
    );

    let face = crate::quickdraw::fonts::get_font_face(family_id, point_size)
        .expect("PPC application font should be registered");
    assert_eq!(face.font_id, family_id);
    assert_eq!(face.size, point_size);
    assert_eq!(face.metrics.ascent, 1);
}

#[test]
fn resource_file_fonts_last_while_the_file_is_open() {
    let (family_id, point_size) = (31017i16, 16i16);
    let record = |ref_num: i16, res_type: &[u8; 4], res_id: i16, name: &[u8], data: Vec<u8>| {
        PpcVfsResourceRecord {
            ref_num,
            path: format!("File {ref_num}"),
            res_type: u32::from_be_bytes(*res_type),
            res_id,
            name: name.to_vec(),
            data: data.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        }
    };
    let file = |ref_num: i16| PpcResourceFileRecord {
        writable: None,
        ref_num,
        path: format!("File {ref_num}"),
    };
    let ascent = |family: i16| {
        crate::quickdraw::fonts::get_font_face(family, point_size)
            .filter(|face| face.font_id == family)
            .map(|face| face.metrics.ascent)
    };
    let (fond, nfnt) = one_glyph_font(family_id, 2600, point_size);
    let mut taller = nfnt.clone();
    taller[18..20].copy_from_slice(&2i16.to_be_bytes());
    let mut resources = vec![
        record(5, b"FOND", family_id, b".Private", fond.clone()),
        record(5, b"NFNT", 2600, b"", nfnt.clone()),
        record(6, b"FOND", family_id, b".Private", fond),
        record(6, b"NFNT", 2600, b"", taller),
        // Font number 384 in the original format: sizes 0 (the name) and 16.
        record(6, b"FONT", -16384, b".Original", Vec::new()),
        record(6, b"FONT", -16368, b"", nfnt),
    ];
    assert_eq!((ascent(family_id), ascent(384)), (None, None));

    ppc_register_opened_file_fonts(&resources, 5);
    assert_eq!((ascent(family_id), ascent(384)), (Some(1), None));
    ppc_register_opened_file_fonts(&resources, 6);
    assert_eq!((ascent(family_id), ascent(384)), (Some(2), Some(1)));
    assert_eq!(ppc_vfs_font_id_for_name(&resources, ".original"), Some(384));
    assert_eq!(
        ppc_vfs_font_name_for_id(&resources, 384).as_deref(),
        Some(".Original")
    );

    // A second map of the first file takes precedence only until it closes.
    ppc_register_opened_file_fonts(&resources, 5);
    assert_eq!(ascent(family_id), Some(1));
    ppc_restore_fonts_on_close(&resources, &[file(5), file(6)], 5);
    assert_eq!(ascent(family_id), Some(2));

    ppc_restore_fonts_on_close(&resources, &[file(5)], 6);
    for resource in resources.iter_mut().filter(|record| record.ref_num == 6) {
        resource.ref_num = PPC_CLOSED_RESOURCE_REF_NUM;
    }
    assert_eq!((ascent(family_id), ascent(384)), (Some(1), None));
    assert_eq!(ppc_vfs_font_id_for_name(&resources, ".Original"), None);
    assert_eq!(
        ppc_vfs_font_id_for_name(&resources, ".Private"),
        Some(family_id)
    );

    ppc_restore_fonts_on_close(&resources, &[], 5);
    assert_eq!(ascent(family_id), None);
}

#[test]
fn font_swap_returns_reusable_output_and_real_outline_resource_metadata() {
    let pef = synthetic_pef_with_import(b"FMSwapFont");
    let mut loaded = load_pef_application(&pef).unwrap();
    let input = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(
        input,
        vec![0, 20, 0, 16, 1, 0, 0, 0, 0, 1, 0, 1, 0, 1, 0, 1],
    );
    loaded.cpu.gpr[3] = input;
    loaded.cpu.gpr[4] = 0x12345678;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x998);
    assert_eq!(loaded.cpu.gpr[4], 0x12345678);
    let handle = loaded.memory.read_u32_be(0x99a).unwrap();
    let data = loaded.memory.read_u32_be(handle).unwrap();
    assert_ne!(data, 0x998);
    let resource = loaded
        .vfs_resources
        .iter()
        .find(|r| r.handle == handle)
        .unwrap();
    assert_eq!(resource.res_type, u32::from_be_bytes(*b"sfnt"));
    assert_eq!(resource.res_id, 20);
    assert_eq!(
        resource.data,
        crate::quickdraw::fonts::bundled_font_bytes(20).unwrap()
    );
    assert!(skrifa::FontRef::new(&resource.data).is_ok());
    assert_eq!(loaded.memory.read_u32_be(data), Some(0x00010000));
    assert_eq!(loaded.memory.read_u16_be(0x9aa), Some(256));
    assert_eq!(loaded.memory.read_u16_be(0x9ac), Some(256));
    assert_eq!(loaded.memory.read_u16_be(0x9ae), Some(256));
    assert_eq!(loaded.memory.read_u16_be(0x9b0), Some(256));
    let info = input + 0x100;
    loaded.memory.add_region(info, vec![0; 64]);
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = info;
    loaded.cpu.gpr[5] = info + 2;
    loaded.cpu.gpr[6] = info + 6;
    let resource_records = loaded.vfs_resources.clone();
    let mut resource_error = PPC_NO_ERR;
    ppc_get_res_info(
        &mut loaded.cpu,
        &mut loaded.memory,
        &resource_records,
        &mut resource_error,
        false,
    );
    assert_eq!(resource_error, PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(info), Some(20));
    assert_eq!(
        loaded.memory.read_u32_be(info + 2),
        Some(u32::from_be_bytes(*b"sfnt"))
    );
    let old_ascent = loaded.memory.read_u8(0x9a5).unwrap();
    let heap_cursor = loaded.heap_cursor();
    let handle_count = loaded.handles().len();
    loaded.memory.write_u16_be(input + 8, 2).unwrap();
    // The low device byte is reserved; only the high driver-reference byte matters.
    loaded.memory.write_u16_be(input + 6, 0x007f).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = input;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0x998);
    assert_eq!(loaded.memory.read_u32_be(0x99a), Some(handle));
    assert_eq!(loaded.handles().len(), handle_count);
    assert_eq!(loaded.heap_cursor(), heap_cursor);
    assert!(loaded.memory.read_u8(0x9a5).unwrap() > old_ascent);
    assert_eq!(loaded.memory.read_u16_be(0x9aa), Some(256));
    assert_eq!(loaded.memory.read_u16_be(0x9ac), Some(128));
}

#[test]
fn font_swap_rejects_invalid_input_and_readonly_output_before_allocating_resources() {
    let pef = synthetic_pef_with_import(b"FMSwapFont");
    let mut loaded = load_pef_application(&pef).unwrap();
    let input = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(
        input,
        vec![0, 20, 0, 16, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 1],
    );
    let heap_cursor = loaded.heap_cursor();
    let handle_count = loaded.handles().len();
    let resource_count = loaded.vfs_resources.len();
    for pointer in [0, input, u32::MAX - 8] {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = pointer;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert_eq!(loaded.heap_cursor(), heap_cursor);
        assert_eq!(loaded.handles().len(), handle_count);
        assert_eq!(loaded.vfs_resources.len(), resource_count);
    }
    loaded.memory.write_u16_be(input + 12, 1).unwrap();
    loaded.memory.add_readonly_region(0x998, vec![0x5a; 26]);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = input;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(0x998), Some(0x5a5a5a5a));
    assert_eq!(loaded.heap_cursor(), heap_cursor);
    assert_eq!(loaded.handles().len(), handle_count);
    assert_eq!(loaded.vfs_resources.len(), resource_count);
}
#[test]
fn font_swap_selects_real_fond_bitmap_strikes_in_documented_size_order() {
    let pef = synthetic_pef_with_import(b"FMSwapFont");
    let mut loaded = load_pef_application(&pef).unwrap();
    let family = 31002i16;
    let record = |kind: [u8; 4], id: i16, data: Vec<u8>| PpcVfsResourceRecord {
        ref_num: 0,
        path: "Font Suitcase".to_string(),
        res_type: u32::from_be_bytes(kind),
        res_id: id,
        name: Vec::new(),
        data: data.into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    };
    let mut fond = vec![0; 72];
    fond[52..54].copy_from_slice(&2u16.to_be_bytes());
    let mut resources = Vec::new();
    for (index, size) in [12i16, 24, 9].into_iter().enumerate() {
        let id = 1000 + index as i16;
        let offset = 54 + index * 6;
        fond[offset..offset + 2].copy_from_slice(&size.to_be_bytes());
        fond[offset + 4..offset + 6].copy_from_slice(&id.to_be_bytes());
        let mut nfnt = vec![0; 38];
        for (offset, value) in [
            (2, 32u16),
            (4, 32),
            (6, 1),
            (14, 1),
            (16, 9),
            (18, 1),
            (24, 1),
            (30, 1),
            (32, 2),
            (34, 1),
            (36, 1),
        ] {
            nfnt[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
        }
        nfnt[26] = 0xc0;
        resources.push(record(*b"NFNT", id, nfnt));
    }
    resources.push(record(*b"FOND", family, fond));
    loaded.seed_vfs_files_and_resources(Vec::new(), Vec::new(), resources);
    let input = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(input, vec![0; 16]);
    loaded.memory.write_u16_be(input, family as u16).unwrap();
    for offset in [8, 10, 12, 14] {
        loaded.memory.write_u16_be(input + offset, 1).unwrap();
    }
    // Exact size; then half-size before next-larger; then twice-size fallback.
    for (requested, id, numerator) in [(12u16, 1000i16, 256u16), (18, 1002, 512), (6, 1000, 128)] {
        loaded.memory.write_u16_be(input + 2, requested).unwrap();
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = input;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0x998);
        let handle = loaded.memory.read_u32_be(0x99a).unwrap();
        let resource = loaded
            .vfs_resources
            .iter()
            .find(|r| r.handle == handle)
            .unwrap();
        assert_eq!(resource.res_type, u32::from_be_bytes(*b"NFNT"));
        assert_eq!(resource.res_id, id);
        assert_eq!(loaded.memory.read_u8(0x9a5), Some(1)); // unscaled strike ascent
        assert_eq!(loaded.memory.read_u16_be(0x9aa), Some(numerator));
        assert_eq!(loaded.memory.read_u16_be(0x9ae), Some(256));
    }
    let mut style_resources = loaded.vfs_resources.clone();
    let fond = style_resources
        .iter_mut()
        .find(|r| r.res_type == u32::from_be_bytes(*b"FOND"))
        .unwrap();
    fond.data[56..58].copy_from_slice(&1u16.to_be_bytes());
    fond.data[60..62].copy_from_slice(&12u16.to_be_bytes());
    fond.data[62..64].copy_from_slice(&2u16.to_be_bytes());
    loaded.seed_vfs_files_and_resources(Vec::new(), Vec::new(), style_resources.to_vec());
    loaded.memory.write_u16_be(input + 2, 12).unwrap();
    loaded.memory.write_u8(input + 4, 3).unwrap(); // bold + italic
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = input;
    loaded.run_with_hle_imports(64);
    let handle = loaded.memory.read_u32_be(0x99a).unwrap();
    let resource = loaded
        .vfs_resources
        .iter()
        .find(|r| r.handle == handle)
        .unwrap();
    // Italic's documented weight 8 is closer to bold+italic (12) than bold (4).
    assert_eq!(resource.res_id, 1001);
    assert_eq!(loaded.memory.read_u8(0x9a9), Some(2));
    assert_eq!(loaded.memory.read_u8(0x99e), Some(1)); // synthesize missing bold
    assert_eq!(loaded.memory.read_u8(0x99f), Some(0)); // italic is already intrinsic
}

#[test]
fn ppc_src_copy_space_clears_cell_with_clip_and_scale() {
    for size in [9, 18] {
        for style in [0, 1] {
            for mode in [0, 1] {
                let mut loaded =
                    load_pef_application(&synthetic_pef_with_import(b"DrawText")).unwrap();
                let port = *loaded.current_gworld;
                let surface =
                    ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, port).unwrap();
                let background = PpcRgbColor {
                    red: 0,
                    green: 0,
                    blue: 0,
                };
                ppc_write_rgb_color(
                    &mut loaded.memory,
                    port + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET,
                    background,
                )
                .unwrap();
                let expected =
                    ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, background)
                        .unwrap();
                for y in 0..40 {
                    for x in 10..40 {
                        assert!(ppc_quickdraw_write_raw_pixel(
                            &mut loaded.memory,
                            surface.front_buffer,
                            (x, y),
                            0x55
                        ));
                    }
                }
                ppc_draw_text_bytes_styled_clipped(
                    &mut loaded.memory,
                    &loaded.gworlds,
                    port,
                    (20, 25),
                    4,
                    size,
                    mode,
                    PPC_RGB_WHITE,
                    None,
                    style,
                    Some((0, 20, 40, 22)),
                    b" ",
                );
                assert_eq!(
                    ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (20, 24)),
                    Some(if mode == 0 { expected } else { 0x55 }),
                    "size={size} style={style} mode={mode}"
                );
                assert_eq!(
                    ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (22, 24)),
                    Some(0x55)
                );
                assert_eq!(
                    ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (19, 24)),
                    Some(0x55)
                );
            }
        }
    }
}

#[test]
fn built_in_fond_reports_its_family_through_get_res_info() {
    let pef = synthetic_pef_with_import(b"GetResource");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let (id_ptr, type_ptr, name_ptr) = (scratch, scratch + 4, scratch + 8);
    loaded.memory.add_region(scratch, vec![0xcc; 0x120]);
    let get_fond = |loaded: &mut PpcLoadedApp| {
        loaded.cpu.gpr[3] = u32::from_be_bytes(*b"FOND");
        loaded.cpu.gpr[4] = 3;
        run_test_import(loaded, PpcImportDispatcherTarget::GetResource);
        loaded.cpu.gpr[3]
    };

    let handle = get_fond(&mut loaded);
    assert_ne!(handle, 0);
    assert_eq!(get_fond(&mut loaded), handle);

    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = id_ptr;
    loaded.cpu.gpr[5] = type_ptr;
    loaded.cpu.gpr[6] = name_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetResInfo);

    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(id_ptr), Some(3));
    assert_eq!(
        loaded.memory.read_u32_be(type_ptr),
        Some(u32::from_be_bytes(*b"FOND"))
    );
    assert_eq!(
        ppc_read_pascal_string(&mut loaded.memory, name_ptr),
        Some(b"Geneva".to_vec())
    );

    // applFont has no FOND of its own.
    loaded.cpu.gpr[3] = u32::from_be_bytes(*b"FOND");
    loaded.cpu.gpr[4] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetResource);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

const TEST_FOND: u32 = u32::from_be_bytes(*b"FOND");

/// Walks a listing by index the way a font menu builder does, returning each
/// resource's handle, ID and name.
fn list_test_fonds(
    loaded: &mut PpcLoadedApp,
    count_target: PpcImportDispatcherTarget,
    index_target: PpcImportDispatcherTarget,
) -> Vec<(u32, i16, Vec<u8>)> {
    let scratch = PPC_DATA_BASE + 0x1000;
    let (id_ptr, type_ptr, name_ptr) = (scratch, scratch + 4, scratch + 8);
    if loaded.memory.read_u8(scratch).is_none() {
        loaded.memory.add_region(scratch, vec![0xcc; 0x120]);
    }
    loaded.cpu.gpr[3] = TEST_FOND;
    run_test_import(loaded, count_target);
    let count = loaded.cpu.gpr[3] as u16;
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
    let mut listed = Vec::new();
    for index in 1..=count {
        loaded.cpu.gpr[3] = TEST_FOND;
        loaded.cpu.gpr[4] = u32::from(index);
        run_test_import(loaded, index_target);
        let handle = loaded.cpu.gpr[3];
        assert_ne!(handle, 0, "index {index}");
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = id_ptr;
        loaded.cpu.gpr[5] = type_ptr;
        loaded.cpu.gpr[6] = name_ptr;
        run_test_import(loaded, PpcImportDispatcherTarget::GetResInfo);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(loaded.memory.read_u32_be(type_ptr), Some(TEST_FOND));
        listed.push((
            handle,
            loaded.memory.read_u16_be(id_ptr).unwrap() as i16,
            ppc_read_pascal_string(&mut loaded.memory, name_ptr).unwrap(),
        ));
    }
    loaded.cpu.gpr[3] = TEST_FOND;
    loaded.cpu.gpr[4] = u32::from(count) + 1;
    run_test_import(loaded, index_target);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
    listed
}

fn test_fond_record(ref_num: i16, res_id: i16, name: &[u8]) -> PpcVfsResourceRecord {
    PpcVfsResourceRecord {
        ref_num,
        path: "Fonts".to_string(),
        res_type: TEST_FOND,
        res_id,
        name: name.to_vec(),
        data: vec![0xab; 60].into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    }
}

#[test]
fn built_in_font_families_are_listed_as_system_fonds() {
    use PpcImportDispatcherTarget::{
        Count1Resources, Count1Types, CountResources, CountTypes, Get1IndResource, Get1IndType,
        GetFNum, GetIndResource, GetIndType, SetResLoad,
    };
    let pef = synthetic_pef_with_import(b"CountResources");
    let mut loaded = load_pef_application(&pef).unwrap();
    let families = crate::quickdraw::fonts::system_font_families().collect::<Vec<_>>();
    assert!(families.contains(&(20, "Times")));
    assert!(families
        .iter()
        .all(|(id, name)| *id != 1 && *name != "Application"));

    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, SetResLoad);
    let unloaded = list_test_fonds(&mut loaded, CountResources, GetIndResource);
    loaded.cpu.gpr[3] = 1;
    run_test_import(&mut loaded, SetResLoad);

    assert_eq!(
        unloaded
            .iter()
            .map(|(_, id, name)| (*id, name.clone()))
            .collect::<Vec<_>>(),
        families
            .iter()
            .map(|(id, name)| (*id, name.as_bytes().to_vec()))
            .collect::<Vec<_>>()
    );
    let num_ptr = PPC_DATA_BASE + 0x1000;
    let name_ptr = num_ptr + 8;
    for (handle, id, name) in &unloaded {
        // SetResLoad(FALSE) leaves the master pointer NIL.
        assert_eq!(loaded.memory.read_u32_be(*handle), Some(0));
        assert!(ppc_write_pstring_bytes(&mut loaded.memory, name_ptr, name));
        loaded.cpu.gpr[3] = name_ptr;
        loaded.cpu.gpr[4] = num_ptr;
        run_test_import(&mut loaded, GetFNum);
        assert_eq!(loaded.memory.read_u16_be(num_ptr), Some(*id as u16));
    }

    // A second walk returns the same handles, now with each family record.
    let listed = list_test_fonds(&mut loaded, CountResources, GetIndResource);
    assert_eq!(listed, unloaded);
    for (handle, id, _) in &listed {
        let fond =
            ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), *handle).unwrap();
        assert_eq!(fond[2..4], id.to_be_bytes());
    }

    // The application's own file holds none of them.
    assert!(list_test_fonds(&mut loaded, Count1Resources, Get1IndResource).is_empty());
    let type_ptr = num_ptr;
    let list_types = |loaded: &mut PpcLoadedApp, count_target, index_target| {
        run_test_import(loaded, count_target);
        (1..=loaded.cpu.gpr[3] as u16)
            .map(|index| {
                loaded.cpu.gpr[3] = type_ptr;
                loaded.cpu.gpr[4] = u32::from(index);
                run_test_import(loaded, index_target);
                loaded.memory.read_u32_be(type_ptr).unwrap()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(list_types(&mut loaded, CountTypes, GetIndType), [TEST_FOND]);
    assert!(list_types(&mut loaded, Count1Types, Get1IndType).is_empty());

    // With the System file current, the one-file routines list them too.
    loaded
        .memory
        .write_u16_be(crate::memory::globals::addr::SYS_MAP, 96)
        .unwrap();
    loaded.set_current_resource_refnum(96);
    assert_eq!(
        list_test_fonds(&mut loaded, Count1Resources, Get1IndResource),
        listed
    );
    assert_eq!(
        list_types(&mut loaded, Count1Types, Get1IndType),
        [TEST_FOND]
    );
}

#[test]
fn listed_system_families_can_be_fetched_from_the_system_file_by_id_and_name() {
    use PpcImportDispatcherTarget::{
        Get1IndResource, Get1NamedResource, Get1Resource, GetNamedResource, GetResource,
        HomeResFile,
    };
    let name_ptr = PPC_DATA_BASE + 0x1000;
    for listed_first in [false, true] {
        let pef = synthetic_pef_with_import(b"Get1Resource");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.memory.add_region(name_ptr, vec![0; 0x100]);
        assert!(ppc_write_pstring_bytes(
            &mut loaded.memory,
            name_ptr,
            b"Times"
        ));
        let fetch = |loaded: &mut PpcLoadedApp, target, key: u32| {
            loaded.cpu.gpr[3] = TEST_FOND;
            loaded.cpu.gpr[4] = key;
            run_test_import(loaded, target);
            loaded.cpu.gpr[3]
        };
        // The application's own file has no such family.
        assert_eq!(fetch(&mut loaded, Get1Resource, 20), 0);
        assert_eq!(fetch(&mut loaded, Get1NamedResource, name_ptr), 0);
        loaded
            .memory
            .write_u16_be(crate::memory::globals::addr::SYS_MAP, 96)
            .unwrap();
        loaded.set_current_resource_refnum(96);
        if listed_first {
            assert_ne!(fetch(&mut loaded, Get1IndResource, 1), 0);
        }
        let times = fetch(&mut loaded, Get1Resource, 20);
        assert_ne!(times, 0);
        assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
        assert_eq!(fetch(&mut loaded, Get1NamedResource, name_ptr), times);
        assert_eq!(fetch(&mut loaded, GetNamedResource, name_ptr), times);
        // applFont is an alias, not a family of its own.
        assert_eq!(fetch(&mut loaded, Get1Resource, 1), 0);
        loaded.cpu.gpr[3] = times;
        run_test_import(&mut loaded, HomeResFile);
        assert_eq!(loaded.cpu.gpr[3], 96);
        // Fetching a family does not add it to the application's file.
        loaded.set_current_resource_refnum(0);
        assert_eq!(fetch(&mut loaded, Get1Resource, 20), 0);
        assert_eq!(fetch(&mut loaded, Get1NamedResource, name_ptr), 0);
        assert_eq!(fetch(&mut loaded, GetResource, 20), times);
        assert_eq!(fetch(&mut loaded, GetNamedResource, name_ptr), times);
    }
}

#[test]
fn file_fond_replaces_the_system_family_with_its_id_in_listings() {
    use PpcImportDispatcherTarget::{
        Count1Resources, CountResources, Get1IndResource, GetIndResource, GetResource,
    };
    let pef = synthetic_pef_with_import(b"CountResources");
    let mut loaded = load_pef_application(&pef).unwrap();
    let current_refnum = *loaded.process_file_system.current_resource_file;
    let families = crate::quickdraw::fonts::system_font_families().count();

    // A system family already fetched by ID is still listed once.
    loaded.cpu.gpr[3] = TEST_FOND;
    loaded.cpu.gpr[4] = 21;
    run_test_import(&mut loaded, GetResource);
    let helvetica = loaded.cpu.gpr[3];
    assert_ne!(helvetica, 0);
    let listed = list_test_fonds(&mut loaded, CountResources, GetIndResource);
    assert_eq!(listed.len(), families);
    assert!(listed.contains(&(helvetica, 21, b"Helvetica".to_vec())));
    assert!(list_test_fonds(&mut loaded, Count1Resources, Get1IndResource).is_empty());

    loaded
        .process_file_system
        .push_vfs_resource(test_fond_record(current_refnum, 20, b"Times"));
    loaded
        .process_file_system
        .push_vfs_resource(test_fond_record(current_refnum, 300, b"Synthetic Sans"));

    let listed = list_test_fonds(&mut loaded, CountResources, GetIndResource);
    assert_eq!(listed.len(), families + 1);
    // Open files come before the System file.
    assert_eq!(
        listed[..2]
            .iter()
            .map(|(_, id, name)| (*id, name.clone()))
            .collect::<Vec<_>>(),
        [(20, b"Times".to_vec()), (300, b"Synthetic Sans".to_vec())]
    );
    assert_eq!(listed.iter().filter(|(_, id, _)| *id == 20).count(), 1);
    assert_eq!(
        ppc_handle_bytes(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            listed[0].0
        ),
        Some(vec![0xab; 60])
    );
    assert_eq!(
        list_test_fonds(&mut loaded, Count1Resources, Get1IndResource),
        listed[..2]
    );
}

#[test]
fn closed_file_resources_are_left_out_of_listings_and_type_lists() {
    use PpcImportDispatcherTarget::{CountResources, CountTypes, GetIndResource, GetIndType};
    let pef = synthetic_pef_with_import(b"CountResources");
    let mut loaded = load_pef_application(&pef).unwrap();
    let families = crate::quickdraw::fonts::system_font_families().count();
    let closed_only = PpcVfsResourceRecord {
        res_type: u32::from_be_bytes(*b"CLSD"),
        ..test_fond_record(PPC_CLOSED_RESOURCE_REF_NUM, 128, b"")
    };
    loaded
        .process_file_system
        .push_vfs_resource(test_fond_record(PPC_CLOSED_RESOURCE_REF_NUM, 20, b"Times"));
    loaded.process_file_system.push_vfs_resource(closed_only);

    let listed = list_test_fonds(&mut loaded, CountResources, GetIndResource);
    assert_eq!(listed.len(), families);
    let times: Vec<_> = listed.iter().filter(|(_, id, _)| *id == 20).collect();
    assert_eq!(times.len(), 1);
    // The one that is left is the System file's, not the closed record.
    let data = ppc_handle_bytes(
        &mut loaded.memory,
        &test_handle_records!(loaded),
        times[0].0,
    );
    assert!(data.is_some_and(|data| data != [0xab; 60]));

    run_test_import(&mut loaded, CountTypes);
    assert_eq!(loaded.cpu.gpr[3], 1);
    let type_ptr = PPC_DATA_BASE + 0x1000;
    for (index, expected) in [(1, TEST_FOND), (2, 0)] {
        loaded.cpu.gpr[3] = type_ptr;
        loaded.cpu.gpr[4] = index;
        run_test_import(&mut loaded, GetIndType);
        assert_eq!(loaded.memory.read_u32_be(type_ptr), Some(expected));
    }
}
