use super::*;

#[test]
fn outline_preference_round_trips() {
    let mut loaded =
        load_pef_application(&synthetic_pef_with_import(b"GetOutlinePreferred")).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetOutlinePreferred);
    assert_eq!(loaded.cpu.gpr[3], 0);
    loaded.cpu.gpr[3] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetOutlinePreferred);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetOutlinePreferred);
    assert_eq!(loaded.cpu.gpr[3], 1);
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetOutlinePreferred);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetOutlinePreferred);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn preserve_glyph_preference_round_trips() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SetPreserveGlyph")).unwrap();
    assert!(!loaded.toolbox_startup.preserve_glyph);
    loaded.cpu.gpr[3] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPreserveGlyph);
    assert!(loaded.toolbox_startup.preserve_glyph);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPreserveGlyph);
    assert_eq!(loaded.cpu.gpr[3], 1);
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPreserveGlyph);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPreserveGlyph);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn is_metric_matches_roman_numeric_format() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"IsMetric")).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::IsMetric);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn font_to_script_defaults_to_enabled_roman_script() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FontToScript"),
        PpcImportDispatcherTarget::FontToScript
    );
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FontToScript")).unwrap();
    for font in [0, 1, 3, 16_384, 17_408] {
        loaded.cpu.gpr[3] = font;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::FontToScript);
        assert_eq!(loaded.cpu.gpr[3], 0);
    }
}

#[test]
fn visible_length_excludes_trailing_roman_whitespace() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "VisibleLength"),
        PpcImportDispatcherTarget::VisibleLength
    );
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"VisibleLength")).unwrap();
    let text = PPC_DATA_BASE + 0x2700;
    loaded.memory.add_region(text, b"Hello  \t".to_vec());
    loaded.cpu.gpr[3] = text;
    loaded.cpu.gpr[4] = 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::VisibleLength);
    assert_eq!(loaded.cpu.gpr[3], 5);
    loaded.cpu.gpr[3] = text;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::VisibleLength);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn hle_import_runner_sets_textedit_click_loop_procedure() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "TESetClickLoop"),
        PpcImportDispatcherTarget::TESetClickLoop,
    );
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TENew")).unwrap();
    let rects = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rects, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rects, 0, 0, 100, 200).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 0, 0, 100, 200).unwrap();
    loaded.cpu.gpr[3] = rects;
    loaded.cpu.gpr[4] = rects + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TENew);
    let te_handle = loaded.cpu.gpr[3];
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();

    loaded.cpu.gpr[3] = 0x0123_4568;
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetClickLoop);
    assert_eq!(
        loaded.memory.read_u32_be(te_ptr + PPC_TE_CLIK_LOOP_OFFSET),
        Some(0x0123_4568),
    );
    assert_eq!(loaded.memory.read_u32_be(te_ptr + PPC_TE_CLICK_TIME_OFFSET), Some(0));

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetClickLoop);
    assert_eq!(loaded.memory.read_u32_be(te_ptr + PPC_TE_CLIK_LOOP_OFFSET), Some(0));
}

#[test]
fn hle_import_runner_creates_and_disposes_native_styled_textedit_records() {
    let pef = synthetic_pef_with_import(b"TEStyleNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rects = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rects, vec![0; 16]);
    for (offset, value) in [10u16, 20, 110, 220].into_iter().enumerate() {
        loaded
            .memory
            .write_u16_be(rects + offset as u32 * 2, value)
            .unwrap();
    }
    for (offset, value) in [12u16, 22, 108, 218].into_iter().enumerate() {
        loaded
            .memory
            .write_u16_be(rects + 8 + offset as u32 * 2, value)
            .unwrap();
    }
    loaded.cpu.gpr[3] = rects;
    loaded.cpu.gpr[4] = rects + 8;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let te_handle = loaded.cpu.gpr[3];
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_ne!(te_handle, 0);
    assert_eq!(
        ppc_te_read_rect(&mut loaded.memory, te_ptr + PPC_TE_DEST_RECT_OFFSET),
        Some([10, 20, 110, 220])
    );
    assert_eq!(
        ppc_te_read_rect(&mut loaded.memory, te_ptr + PPC_TE_VIEW_RECT_OFFSET),
        Some([12, 22, 108, 218])
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(te_ptr + PPC_TE_LINE_HEIGHT_OFFSET),
        Some(0xffff)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(te_ptr + PPC_TE_FONT_ASCENT_OFFSET),
        Some(0xffff)
    );
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_TX_SIZE_OFFSET),
        Some(0xffff)
    );
    let text_handle = loaded
        .memory
        .read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET)
        .unwrap();
    let style_handle = loaded
        .memory
        .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
        .unwrap();
    assert_ne!(text_handle, 0);
    assert_ne!(style_handle, 0);
    assert_eq!(test_handle_records!(loaded).len(), 7);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::TEGetText;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = te_handle;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], text_handle);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::TEDispose;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = te_handle;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.memory.read_u32_be(te_handle), Some(0));
    assert!(test_handle_records!(loaded).is_empty());
}

#[test]
fn te_use_style_scrap_applies_the_first_scrap_style_to_the_requested_range() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEStyleNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 80, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 80, 220).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te_handle = loaded.cpu.gpr[3];

    loaded.memory.write_bytes(scratch + 0x20, b"Styled").unwrap();
    loaded.cpu.gpr[3] = scratch + 0x20;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);

    loaded.cpu.gpr[3] = 22;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::NewHandle { clear: true },
    );
    let scrap_handle = loaded.cpu.gpr[3];
    let scrap_ptr = loaded.memory.read_u32_be(scrap_handle).unwrap();
    let element = scrap_ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET;
    loaded
        .memory
        .write_u16_be(scrap_ptr + PPC_TE_SCRAP_N_STYLES_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u16_be(element + PPC_TE_SCRAP_STYLE_FONT_OFFSET, 4)
        .unwrap();
    loaded
        .memory
        .write_u8(element + PPC_TE_SCRAP_STYLE_FACE_OFFSET, 0x04)
        .unwrap();
    loaded
        .memory
        .write_u16_be(element + PPC_TE_SCRAP_STYLE_SIZE_OFFSET, 11)
        .unwrap();
    loaded
        .memory
        .write_u16_be(element + PPC_TE_SCRAP_STYLE_COLOR_OFFSET + 2, 0xffff)
        .unwrap();

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 3;
    loaded.cpu.gpr[5] = scrap_handle;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEUseStyleScrap);

    let runs = ppc_te_style_runs(
        &mut loaded.memory,
        &test_handle_records!(loaded),
        te_handle,
        6,
    );
    assert_eq!(runs[0].start, 0);
    assert_eq!(runs[0].style.font, 4);
    assert_eq!(runs[0].style.face, 0x04);
    assert_eq!(runs[0].style.size, 11);
    assert_eq!(runs[0].style.color.green, 0xffff);
    assert_eq!(runs[1].start, 3);
}

#[test]
fn te_style_insert_applies_every_style_scrap_run_to_the_inserted_text() {
    // Inside Macintosh: Text (1993), pp. 2-102--2-103: TEStyleInsert styles
    // the inserted text with hST's runs, whose start offsets are relative to
    // the insertion point. Ambrosia's PPC registration screens insert a
    // 'TEXT' resource with a Geneva 9 'styl' this way (Barrack, Bubble Trouble).
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEStyleNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 80, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 80, 220).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te_handle = loaded.cpu.gpr[3];

    loaded.memory.write_bytes(scratch + 0x20, b"ab").unwrap();
    loaded.cpu.gpr[3] = scratch + 0x20;
    loaded.cpu.gpr[4] = 2;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    loaded
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 2)
        .unwrap();
    loaded
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, 2)
        .unwrap();

    loaded.cpu.gpr[3] = 2 + 2 * PPC_TE_SCRAP_ELEMENT_SIZE;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::NewHandle { clear: true },
    );
    let scrap_handle = loaded.cpu.gpr[3];
    let scrap_ptr = loaded.memory.read_u32_be(scrap_handle).unwrap();
    loaded
        .memory
        .write_u16_be(scrap_ptr + PPC_TE_SCRAP_N_STYLES_OFFSET, 2)
        .unwrap();
    for (index, start, font, face, size) in [(0u32, 0u32, 3u16, 0u8, 9u16), (1, 4, 3, 1, 9)] {
        let element = scrap_ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET + index * PPC_TE_SCRAP_ELEMENT_SIZE;
        loaded.memory.write_u32_be(element, start).unwrap();
        loaded
            .memory
            .write_u16_be(element + PPC_TE_SCRAP_STYLE_FONT_OFFSET, font)
            .unwrap();
        loaded
            .memory
            .write_u8(element + PPC_TE_SCRAP_STYLE_FACE_OFFSET, face)
            .unwrap();
        loaded
            .memory
            .write_u16_be(element + PPC_TE_SCRAP_STYLE_SIZE_OFFSET, size)
            .unwrap();
    }

    loaded.memory.write_bytes(scratch + 0x40, b"Geneva").unwrap();
    loaded.cpu.gpr[3] = scratch + 0x40;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = scrap_handle;
    loaded.cpu.gpr[6] = te_handle;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::TEInsert { styled: true },
    );

    let runs = ppc_te_style_runs(
        &mut loaded.memory,
        &test_handle_records!(loaded),
        te_handle,
        8,
    );
    let style_at = |offset| ppc_te_style_at_offset(&runs, offset);
    assert_ne!(style_at(0).size, 9, "text before the insertion keeps its style");
    assert_eq!((style_at(2).font, style_at(2).face, style_at(2).size), (3, 0, 9));
    assert_eq!((style_at(5).font, style_at(5).face, style_at(5).size), (3, 0, 9));
    assert_eq!((style_at(6).font, style_at(6).face, style_at(6).size), (3, 1, 9));
    assert_eq!((style_at(7).font, style_at(7).face, style_at(7).size), (3, 1, 9));
}

#[test]
fn te_style_insert_keeps_the_style_scrap_line_height_and_ascent() {
    // TextEdit.a iTEStylInsert -> PstStylGuts -> AddStyle copies each
    // ScrpSTElement from scrpHeight onward into the style table, so inserted
    // runs use the stored line height and ascent rather than metrics derived
    // from the font. Centaurian's help pages ship Helvetica 14 'styl' runs
    // with height 15 / ascent 11; deriving them spread every line to the
    // font's own height and pushed the last entries off the panel.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEStyleNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 200, 420).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 200, 420).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te_handle = loaded.cpu.gpr[3];

    let (font, size, height, ascent) = (21u16, 14u16, 15u16, 11u16);
    let derived = get_font_metrics(font as i16, size as i16);
    assert_ne!(
        (derived.ascent + derived.descent + derived.leading, derived.ascent),
        (height as i16, ascent as i16),
        "the scrap metrics must differ from the font's for this test to bite"
    );

    loaded.cpu.gpr[3] = 2 + PPC_TE_SCRAP_ELEMENT_SIZE;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::NewHandle { clear: true },
    );
    let scrap_handle = loaded.cpu.gpr[3];
    let scrap_ptr = loaded.memory.read_u32_be(scrap_handle).unwrap();
    let element = scrap_ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET;
    loaded
        .memory
        .write_u16_be(scrap_ptr + PPC_TE_SCRAP_N_STYLES_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u16_be(element + PPC_TE_SCRAP_STYLE_HEIGHT_OFFSET, height)
        .unwrap();
    loaded
        .memory
        .write_u16_be(element + PPC_TE_SCRAP_STYLE_ASCENT_OFFSET, ascent)
        .unwrap();
    loaded
        .memory
        .write_u16_be(element + PPC_TE_SCRAP_STYLE_FONT_OFFSET, font)
        .unwrap();
    loaded
        .memory
        .write_u16_be(element + PPC_TE_SCRAP_STYLE_SIZE_OFFSET, size)
        .unwrap();

    loaded.memory.write_bytes(scratch + 0x40, b"Asteroid\rMine").unwrap();
    loaded.cpu.gpr[3] = scratch + 0x40;
    loaded.cpu.gpr[4] = 13;
    loaded.cpu.gpr[5] = scrap_handle;
    loaded.cpu.gpr[6] = te_handle;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::TEInsert { styled: true },
    );

    let runs = ppc_te_style_runs(
        &mut loaded.memory,
        &test_handle_records!(loaded),
        te_handle,
        13,
    );
    let style = ppc_te_style_at_offset(&runs, 10);
    assert_eq!((style.font, style.size), (font as i16, size as i16));
    assert_eq!((style.line_height, style.ascent), (height as i16, ascent as i16));
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET), Some(2));
    assert_eq!(ppc_te_line_height(&mut loaded.memory, te_ptr, 0), height as i16);
    assert_eq!(ppc_te_line_height(&mut loaded.memory, te_ptr, 1), height as i16);
}

#[test]
fn styled_textedit_runs_follow_their_text_across_a_replacement() {
    // Inside Macintosh: Text (1993), pp. 2-21--2-22: editing a styled record
    // moves later runs with their characters. Ambrosia's PPC registration
    // screens insert styled text containing "^0" and then replace it with
    // the product name; the bold "Register..." run must still cover it.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEStyleNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 200, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 200, 220).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te_handle = loaded.cpu.gpr[3];

    loaded.memory.write_bytes(scratch + 0x20, b"a ^0 Bold z").unwrap();
    loaded.cpu.gpr[3] = scratch + 0x20;
    loaded.cpu.gpr[4] = 11;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);

    let style_ptr = scratch + 0x40;
    loaded.memory.write_u8(style_ptr + 2, 1).unwrap();
    let select = |loaded: &mut PpcLoadedApp, start: u32, end: u32| {
        loaded.cpu.gpr[3] = start;
        loaded.cpu.gpr[4] = end;
        loaded.cpu.gpr[5] = te_handle;
        run_test_import(loaded, PpcImportDispatcherTarget::TESetSelect);
    };
    select(&mut loaded, 5, 9);
    loaded.cpu.gpr[3] = 0x0002; // doFace
    loaded.cpu.gpr[4] = style_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyle);

    select(&mut loaded, 2, 4);
    loaded.memory.write_bytes(scratch + 0x60, b"Barrack").unwrap();
    loaded.cpu.gpr[3] = scratch + 0x60;
    loaded.cpu.gpr[4] = 7;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::TEInsert { styled: false },
    );

    let text = ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle)
        .unwrap();
    assert_eq!(text, b"a Barrack Bold z");
    let runs = ppc_te_style_runs(
        &mut loaded.memory,
        &test_handle_records!(loaded),
        te_handle,
        text.len(),
    );
    let faces = (0..text.len())
        .map(|offset| ppc_te_style_at_offset(&runs, offset).face)
        .collect::<Vec<_>>();
    assert_eq!(faces, [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 0, 0]);
}

#[test]
fn styled_textedit_lines_start_below_the_full_height_of_earlier_lines() {
    // Inside Macintosh: Text (1993), pp. 2-17 and 2-71: each line of a styled
    // record has its own height, so a taller line pushes every later line
    // down. Meteor Storm PPC's help pages mix 18-point headings with 9-point
    // body text; placing each line at index * its own height overlapped them.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEStyleNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 200, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 200, 220).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te_handle = loaded.cpu.gpr[3];

    loaded.memory.write_bytes(scratch + 0x20, b"Big\rsmall\rtail").unwrap();
    loaded.cpu.gpr[3] = scratch + 0x20;
    loaded.cpu.gpr[4] = 14;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);

    let style_ptr = scratch + 0x40;
    loaded.memory.write_u16_be(style_ptr, 3).unwrap();
    loaded.memory.write_u16_be(style_ptr + 4, 24).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 3;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.cpu.gpr[3] = 0x0004; // doSize
    loaded.cpu.gpr[4] = style_ptr;
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyle);

    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET), Some(3));
    let heights = (0..3)
        .map(|line| ppc_te_line_height(&mut loaded.memory, te_ptr, line))
        .collect::<Vec<_>>();
    assert!(heights[0] > heights[1], "heading line is taller: {heights:?}");
    let text = ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle)
        .unwrap();
    let runs = ppc_te_style_runs(
        &mut loaded.memory,
        &test_handle_records!(loaded),
        te_handle,
        text.len(),
    );
    let tops = ppc_te_line_tops(&mut loaded.memory, te_ptr, &text, &runs, true, 3, 10, 0);
    assert_eq!(
        tops,
        vec![10, 10 + heights[0], 10 + heights[0] + heights[1]]
    );
}

#[test]
fn native_styled_textedit_styles_runs_and_reports_real_measurements() {
    let pef = synthetic_pef_with_import(b"TEStyleNew");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rects = PPC_DATA_BASE + 0x1000;
    let text_ptr = PPC_DATA_BASE + 0x1020;
    let style_ptr = PPC_DATA_BASE + 0x1040;
    let mode_ptr = PPC_DATA_BASE + 0x1060;
    let result_style_ptr = PPC_DATA_BASE + 0x1064;
    let locations_ptr = PPC_DATA_BASE + 0x1080;
    let name_ptr = PPC_DATA_BASE + 0x10a0;
    loaded
        .memory
        .add_region(PPC_DATA_BASE + 0x1000, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, rects, 10, 20, 80, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 10, 20, 80, 220).unwrap();
    loaded.cpu.gpr[3] = rects;
    loaded.cpu.gpr[4] = rects + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te_handle = loaded.cpu.gpr[3];
    let constructor_te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    let style_handle = loaded
        .memory
        .read_u32_be(constructor_te_ptr + PPC_TE_TX_FONT_OFFSET)
        .unwrap();

    loaded.memory.write_bytes(text_ptr, b"Styled").unwrap();
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);

    let write_style =
        |memory: &mut PpcSectionMem, font: i16, face: u8, size: i16, color: PpcRgbColor| {
            memory.write_u16_be(style_ptr, font as u16).unwrap();
            memory.write_u8(style_ptr + 2, face).unwrap();
            memory.write_u16_be(style_ptr + 4, size as u16).unwrap();
            memory.write_u16_be(style_ptr + 6, color.red).unwrap();
            memory.write_u16_be(style_ptr + 8, color.green).unwrap();
            memory.write_u16_be(style_ptr + 10, color.blue).unwrap();
        };
    write_style(
        &mut loaded.memory,
        3,
        0x01,
        14,
        PpcRgbColor {
            red: 0xffff,
            green: 0,
            blue: 0,
        },
    );
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 3;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.cpu.gpr[3] = 0x000f;
    loaded.cpu.gpr[4] = style_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyle);

    write_style(
        &mut loaded.memory,
        4,
        0x02,
        10,
        PpcRgbColor {
            red: 0,
            green: 0,
            blue: 0xffff,
        },
    );
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.cpu.gpr[3] = 0x000f;
    loaded.cpu.gpr[4] = style_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyle);

    let runs = ppc_te_style_runs(
        &mut loaded.memory,
        &test_handle_records!(loaded),
        te_handle,
        6,
    );
    assert_eq!(
        runs.iter().map(|run| run.start).collect::<Vec<_>>(),
        vec![0, 3]
    );
    assert_eq!(runs[0].style.font, 3);
    assert_eq!(runs[0].style.face, 0x01);
    assert_eq!(runs[0].style.size, 14);
    assert_eq!(runs[0].style.color.red, 0xffff);
    assert_eq!(runs[1].style.font, 4);
    assert_eq!(runs[1].style.face, 0x02);
    assert_eq!(runs[1].style.size, 10);
    assert_eq!(runs[1].style.color.blue, 0xffff);

    loaded.cpu.gpr[3] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TECalText);
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    let n_lines = usize::from(
        loaded
            .memory
            .read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET)
            .unwrap(),
    );
    assert!(n_lines > 0);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + n_lines as u32 * 2),
        Some(6)
    );
    assert_eq!(
        loaded.memory.read_u16_be(
            te_ptr + PPC_TE_LINE_STARTS_OFFSET + n_lines.saturating_add(1) as u32 * 2,
        ),
        Some(0)
    );
    let style_record_ptr = loaded.memory.read_u32_be(style_handle).unwrap();
    let n_runs = usize::from(
        loaded
            .memory
            .read_u16_be(style_record_ptr + PPC_TE_STYLE_N_RUNS_OFFSET)
            .unwrap(),
    );
    assert_eq!(
        loaded.memory.read_u16_be(
            style_record_ptr + PPC_TE_STYLE_RUNS_OFFSET + n_runs as u32 * 4,
        ),
        Some(7)
    );
    let lh_handle = loaded
        .memory
        .read_u32_be(style_record_ptr + PPC_TE_STYLE_LH_TABLE_OFFSET)
        .unwrap();
    let handle_records = test_handle_records!(loaded);
    let lh_record = handle_records
        .iter()
        .find(|record| record.handle == lh_handle)
        .unwrap();
    assert!(lh_record.size >= (n_lines.saturating_add(1) * 4) as u32);
    let lh_ptr = loaded.memory.read_u32_be(lh_handle).unwrap();
    assert!(loaded.memory.read_u16_be(lh_ptr + n_lines as u32 * 4).unwrap() > 0);

    // Text 1993, p. 2-102: a mixed face selection reports the bits
    // common to every face, so bold plus bold-italic reports bold.
    write_style(
        &mut loaded.memory,
        4,
        0x03,
        10,
        PpcRgbColor {
            red: 0,
            green: 0,
            blue: 0xffff,
        },
    );
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.cpu.gpr[3] = 0x0002;
    loaded.cpu.gpr[4] = style_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyle);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.memory.write_u16_be(mode_ptr, 0x0002).unwrap();
    loaded.cpu.gpr[3] = mode_ptr;
    loaded.cpu.gpr[4] = result_style_ptr;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEContinuousStyle);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(mode_ptr), Some(0x0002));
    assert_eq!(loaded.memory.read_u8(result_style_ptr + 2), Some(0x01));

    // TESetStyle at an insertion point updates the null scrap used by
    // later TEInsert/TEStyleInsert calls instead of changing no runs.
    write_style(
        &mut loaded.memory,
        4,
        0x04,
        11,
        PpcRgbColor {
            red: 0,
            green: 0xffff,
            blue: 0,
        },
    );
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 3;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.cpu.gpr[3] = 0x000f;
    loaded.cpu.gpr[4] = style_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyle);
    let style_record_ptr = loaded.memory.read_u32_be(style_handle).unwrap();
    let null_style_handle = loaded
        .memory
        .read_u32_be(style_record_ptr + PPC_TE_STYLE_NULL_STYLE_OFFSET)
        .unwrap();
    let null_style_ptr = loaded.memory.read_u32_be(null_style_handle).unwrap();
    let null_scrap_handle = loaded
        .memory
        .read_u32_be(null_style_ptr + PPC_TE_NULL_STYLE_SCRAP_OFFSET)
        .unwrap();
    let null_scrap_ptr = loaded.memory.read_u32_be(null_scrap_handle).unwrap();
    let null_element = null_scrap_ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET;
    assert_eq!(
        loaded
            .memory
            .read_u16_be(null_scrap_ptr + PPC_TE_SCRAP_N_STYLES_OFFSET),
        Some(1)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(null_element + PPC_TE_SCRAP_STYLE_FONT_OFFSET),
        Some(4)
    );
    assert_eq!(
        loaded
            .memory
            .read_u8(null_element + PPC_TE_SCRAP_STYLE_FACE_OFFSET),
        Some(0x04)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(null_element + PPC_TE_SCRAP_STYLE_SIZE_OFFSET),
        Some(11)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(null_element + PPC_TE_SCRAP_STYLE_COLOR_OFFSET + 2),
        Some(0xffff)
    );
    loaded.memory.write_u16_be(mode_ptr, 0x000f).unwrap();
    loaded.cpu.gpr[3] = mode_ptr;
    loaded.cpu.gpr[4] = result_style_ptr;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEContinuousStyle);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(mode_ptr), Some(0x000f));
    assert_eq!(loaded.memory.read_u8(result_style_ptr + 2), Some(0x04));
    assert_eq!(loaded.memory.read_u16_be(result_style_ptr + 4), Some(11));

    loaded.memory.write_u16_be(mode_ptr, 0x000f).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.cpu.gpr[3] = mode_ptr;
    loaded.cpu.gpr[4] = result_style_ptr;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEContinuousStyle);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(mode_ptr), Some(0x0002));

    loaded.memory.write_u16_be(mode_ptr, 0x000f).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 3;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.cpu.gpr[3] = mode_ptr;
    loaded.cpu.gpr[4] = result_style_ptr;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEContinuousStyle);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.memory.read_u16_be(mode_ptr), Some(0x000f));
    assert_eq!(loaded.memory.read_u16_be(result_style_ptr + 4), Some(14));

    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 10;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TextSize);
    loaded.cpu.gpr[3] = 6;
    loaded.cpu.gpr[4] = text_ptr;
    loaded.cpu.gpr[5] = locations_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MeasureText);
    let measure_width = loaded.memory.read_u16_be(locations_ptr + 12).unwrap();
    assert!(measure_width > 0);
    loaded.cpu.gpr[3] = text_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 6;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TextWidth);
    let text_width = loaded.cpu.gpr[3];
    assert!(text_width > 0);
    assert!((text_width as i32 - measure_width as i32).abs() <= 6);

    write_ppc_pstring(&mut loaded.memory, name_ptr, b"Geneva");
    loaded.cpu.gpr[3] = name_ptr;
    loaded.cpu.gpr[4] = result_style_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetFNum);
    assert_eq!(loaded.memory.read_u16_be(result_style_ptr), Some(3));
    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 9;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RealFont);
    assert_eq!(loaded.cpu.gpr[3], 1);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 12;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RealFont);
    assert_eq!(loaded.cpu.gpr[3], 1);
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 12;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RealFont);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

fn textedit_with_abc(import: &[u8]) -> (PpcLoadedApp, u32) {
    let pef = synthetic_pef_with_import(import);
    let mut loaded = load_pef_application(&pef).unwrap();
    let rects = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rects, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rects, 10, 20, 80, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 10, 20, 80, 220).unwrap();
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        rects,
        rects + 8,
        PPC_MAIN_GWORLD,
        1,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        PpcRgbColor {
            red: 0,
            green: 0,
            blue: 0,
        },
        false,
    );
    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"abc",
        ),
        PPC_NO_ERR
    );

    (loaded, te_handle)
}

#[test]
fn te_click_ends_at_mouse_up_before_later_motion_and_another_click() {
    let (mut loaded, handle) = textedit_with_abc(b"TEClick");
    let ptr = ppc_te_record_ptr(&mut loaded.memory, handle).unwrap();
    loaded.cpu.gpr[3] = (12 << 16) | 20;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = handle;
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_button: true,
        mouse_v: 12,
        mouse_h: 20,
        ..PpcInputSnapshot::default()
    });
    let held = loaded.run_with_hle_imports(64);
    assert!(matches!(held.result, PpcRunResult::CycleLimit { .. }));

    // Release beyond "abc", then move back to its start before TEClick resumes.
    let event = |what, where_h| PpcQueuedEvent {
        what,
        message: 0,
        when: 77,
        where_v: 12,
        where_h,
        modifiers: 0,
    };
    loaded.set_event_queue([event(2, 180), event(1, 20), event(2, 20)]);
    loaded.set_input_snapshot(PpcInputSnapshot {
        mouse_v: 12,
        mouse_h: 20,
        ..PpcInputSnapshot::default()
    });
    let released = loaded.run_with_hle_imports(64);
    assert!(matches!(released.result, PpcRunResult::Halted { .. }));
    assert_eq!(loaded.memory.read_u16_be(ptr + PPC_TE_SEL_START_OFFSET), Some(0));
    assert_eq!(loaded.memory.read_u16_be(ptr + PPC_TE_SEL_END_OFFSET), Some(3));
    let remaining: Vec<_> = loaded.event_queue().iter().map(|event| event.what).collect();
    assert_eq!(remaining, [1, 2]);
}

#[test]
fn native_textedit_key_and_click_update_the_public_edit_record() {
    let (mut loaded, te_handle) = textedit_with_abc(b"TEKey");
    loaded.cpu.gpr[3] = 0x08;
    loaded.cpu.gpr[4] = te_handle;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle),
        Some(b"ab".to_vec())
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = u32::from(b'Z');
    loaded.run_with_hle_imports(64);
    assert_eq!(
        ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle),
        Some(b"abZ".to_vec())
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0x1c;
    loaded.run_with_hle_imports(64);
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET),
        Some(2)
    );
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET),
        Some(2)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0x1d;
    loaded.run_with_hle_imports(64);
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET),
        Some(3)
    );
    assert_eq!(
        ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle),
        Some(b"abZ".to_vec())
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::TEClick;
    loaded.set_tick_count(100);
    loaded.cpu.gpr[3] = (12u32 << 16) | 20;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = te_handle;
    loaded.run_with_hle_imports(64);
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET),
        Some(0)
    );
    let click_time = loaded
        .memory
        .read_u32_be(te_ptr + PPC_TE_CLICK_TIME_OFFSET)
        .unwrap();
    assert!((100..=164).contains(&click_time));
}

#[test]
fn native_textedit_line_starts_follow_shared_word_boundaries() {
    // Inside Macintosh: Text (1993), pp. 5-24--5-27: prefer a word
    // boundary over splitting the next word at the overflowing glyph.
    let pef = synthetic_pef_with_import(b"TECalText");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rects = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rects, vec![0; 16]);
    let font = PPC_QD_TEXT_FONT_DEFAULT;
    let size = PPC_QD_TEXT_SIZE_SYSTEM;
    let first_line_width = ppc_text_bytes_advance_for_font(b"one two", font, size);
    ppc_write_rect(&mut loaded.memory, rects, 10, 20, 80, 20 + first_line_width).unwrap();
    ppc_write_rect(
        &mut loaded.memory,
        rects + 8,
        10,
        20,
        80,
        20 + first_line_width,
    )
    .unwrap();
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        rects,
        rects + 8,
        PPC_MAIN_GWORLD,
        1,
        PPC_QD_TEXT_MODE_SRC_OR,
        size,
        PPC_RGB_BLACK,
        false,
    );

    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"one two three",
        ),
        PPC_NO_ERR
    );
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET),
        Some(2)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + 2),
        Some(8)
    );
}

#[test]
fn te_text_box_replaces_contents_and_erases_empty_text() {
    let pef = synthetic_pef_with_import(b"TETextBox");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let rect = scratch + 0x20;
    loaded.memory.add_region(scratch, vec![0; 0x40]);
    loaded.memory.write_u8(scratch, b'0').unwrap();
    ppc_write_rect(&mut loaded.memory, rect, 10, 10, 40, 100).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    for y in 9..41 {
        for x in 9..101 {
            assert!(ppc_quickdraw_write_raw_pixel(
                &mut loaded.memory,
                front,
                (x, y),
                103
            ));
        }
    }
    let clip = loaded
        .memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    ppc_set_rect_rgn(&mut loaded.memory, clip, 0, 0, 80, 100).unwrap();
    loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 99);
    loaded
        .toolbox_startup
        .quickdraw_back_indices
        .insert(PPC_MAIN_GWORLD, 17);
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = rect;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TETextBox);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (70, 35)),
        Some(17)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (90, 35)),
        Some(103)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (9, 9)),
        Some(103)
    );
    assert!((10..40).any(|y| (10..80)
        .any(|x| { ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == Some(99) })));

    // An empty replacement still removes every previous glyph inside
    // the box, while the portion outside clipRgn stays untouched.
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = rect;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TETextBox);
    for y in 10..40 {
        for x in 10..100 {
            assert_eq!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                Some(if x < 80 { 17 } else { 103 }),
                "replacement pixel ({x}, {y})",
            );
        }
    }
}

#[test]
fn textedit_and_te_text_box_use_explicit_foreground_index() {
    let pef = synthetic_pef_with_import(b"TETextBox");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let text = scratch;
    let text_box_rect = scratch + 0x20;
    let te_rects = scratch + 0x40;
    loaded.memory.add_region(scratch, vec![0; 0x60]);
    loaded.memory.write_u8(text, b'0').unwrap();
    ppc_write_rect(&mut loaded.memory, text_box_rect, 10, 10, 40, 100).unwrap();
    loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 103);
    loaded.cpu.gpr[3] = text;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = text_box_rect;
    loaded.cpu.gpr[6] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!((10..40).any(|y| {
        (10..100)
            .any(|x| ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == Some(103))
    }));

    ppc_write_rect(&mut loaded.memory, te_rects, 60, 10, 100, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, te_rects + 8, 60, 10, 100, 100).unwrap();
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        te_rects,
        te_rects + 8,
        PPC_MAIN_GWORLD,
        0,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        loaded.quickdraw_fore_color,
        false,
    );
    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"0",
        ),
        PPC_NO_ERR
    );
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::TEUpdate;
    loaded.cpu.gpr[3] = te_rects;
    loaded.cpu.gpr[4] = te_handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert!((60..100).any(|y| {
        (10..100)
            .any(|x| ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == Some(103))
    }));
}

#[test]
fn te_update_clips_text_to_the_view_rect() {
    // Text (1993), pp. 2-16 and 2-29: TextEdit draws only inside viewRect.
    let pef = synthetic_pef_with_import(b"TEUpdate");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let dest_rect = scratch;
    let view_rect = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 0x20]);
    ppc_write_rect(&mut loaded.memory, dest_rect, 60, 10, 200, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, view_rect, 60, 10, 80, 100).unwrap();
    loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 103);
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        dest_rect,
        view_rect,
        PPC_MAIN_GWORLD,
        0,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        loaded.quickdraw_fore_color,
        false,
    );
    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"0\r0\r0\r0\r0",
        ),
        PPC_NO_ERR
    );
    loaded.cpu.gpr[3] = view_rect;
    loaded.cpu.gpr[4] = te_handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let mut ink_rows = |rows: std::ops::Range<i32>| {
        rows.filter(|&y| {
            (10..100)
                .any(|x| ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == Some(103))
        })
        .count()
    };
    assert!(ink_rows(60..80) > 0, "lines inside viewRect must still draw");
    assert_eq!(ink_rows(80..200), 0, "lines below viewRect must be clipped");
}

#[test]
fn te_scroll_erases_the_previous_text_position() {
    // Text (1993), p. 2-89: TEScroll scrolls the text within viewRect, so
    // srcOr text must not remain at its previous position.
    let pef = synthetic_pef_with_import(b"TEScroll");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let dest_rect = scratch;
    let view_rect = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 0x20]);
    ppc_write_rect(&mut loaded.memory, dest_rect, 60, 10, 200, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, view_rect, 60, 10, 120, 100).unwrap();
    loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 103);
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        dest_rect,
        view_rect,
        PPC_MAIN_GWORLD,
        0,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        loaded.quickdraw_fore_color,
        false,
    );
    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"0\r0\r0\r0\r0\r0\r0\r0",
        ),
        PPC_NO_ERR
    );
    ppc_te_draw(
        &mut loaded.memory,
        test_handles!(loaded),
        &loaded.gworlds,
        te_handle,
        PPC_MAIN_GWORLD,
        loaded.quickdraw_fore_color,
        &loaded.quickdraw_fore_indices,
    );
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let ink_rows = |memory: &mut PpcSectionMem| {
        (60..120)
            .filter(|&y| {
                (10..100).any(|x| ppc_quickdraw_read_pixel(memory, front, (x, y)) == Some(103))
            })
            .collect::<Vec<i32>>()
    };
    let before = ink_rows(&mut loaded.memory);
    assert!(!before.is_empty());
    let dv = -7i32;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = dv as u32;
    loaded.cpu.gpr[5] = te_handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let after = ink_rows(&mut loaded.memory);
    let shifted_top = before.iter().map(|y| y + dv).filter(|y| *y >= 60).collect::<Vec<_>>();
    assert_eq!(
        after[..shifted_top.len()],
        shifted_top[..],
        "only the scrolled text may remain inside the view"
    );
}

#[test]
fn te_get_height_accepts_zero_for_the_first_line() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TENew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 100, 200).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 0, 0, 100, 200).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TENew);
    let te_handle = loaded.cpu.gpr[3];
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    loaded.memory.write_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET, 3).unwrap();
    loaded.memory.write_u16_be(te_ptr + PPC_TE_LINE_HEIGHT_OFFSET, 12).unwrap();

    assert_eq!(ppc_te_get_height(&mut loaded.memory, te_handle, 0, 32767), 36);
    assert_eq!(ppc_te_get_height(&mut loaded.memory, te_handle, 1, 32767), 36);
    assert_eq!(ppc_te_get_height(&mut loaded.memory, te_handle, 2, 3), 24);
}


#[test]
fn te_update_skips_text_lines_below_the_view_rectangle() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEUpdate")).unwrap();
    let rects = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(rects, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rects, 60, 10, 100, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 10, 10, 40, 100).unwrap();
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        rects,
        rects + 8,
        PPC_MAIN_GWORLD,
        0,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        loaded.quickdraw_fore_color,
        false,
    );
    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"OUTSIDE VIEW",
        ),
        PPC_NO_ERR
    );
    loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 103);
    loaded.cpu.gpr[4] = te_handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!((60..100).all(|y| (10..100).all(|x| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) != Some(103)
    })));
}


/// Runs TEUpdate on a one-line record over a view filled with a stale colour,
/// returning whether the strip right of the glyph and the space below the
/// line still hold it.
fn te_update_stale_pixels(custom_rect_proc: bool) -> (bool, bool) {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEUpdate")).unwrap();
    let rects = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(rects, vec![0; 24]);
    ppc_write_rect(&mut loaded.memory, rects, 20, 10, 60, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 20, 10, 60, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 16, 0, 0, 100, 200).unwrap();
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        rects,
        rects + 8,
        PPC_MAIN_GWORLD,
        0,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        loaded.quickdraw_fore_color,
        false,
    );
    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"A",
        ),
        PPC_NO_ERR
    );
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    for y in 20..60 {
        for x in 10..100 {
            let red = PpcRgbColor { red: 0xffff, green: 0, blue: 0 };
            ppc_quickdraw_write_pixel(&mut loaded.memory, front, (x, y), red);
        }
    }
    let stale = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 20));
    assert!(stale.is_some());
    if custom_rect_proc {
        let procs = PPC_DATA_BASE + 0x1900;
        loaded.memory.add_region(procs, vec![0; 80]);
        loaded.memory.write_u32_be(procs + 8, 0x0123_4560).unwrap();
        loaded.memory.write_u32_be(PPC_MAIN_GWORLD + 0x68, procs).unwrap();
    }
    loaded.cpu.gpr[3] = rects + 16;
    loaded.cpu.gpr[4] = te_handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    let line_height = loaded.memory.read_u16_be(te_ptr + PPC_TE_LINE_HEIGHT_OFFSET).unwrap() as i32;
    assert!(line_height > 0 && 20 + line_height < 60);
    let strip_stale = (20..20 + line_height).all(|y| (60..100).all(|x| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == stale
    }));
    let below_stale = (20 + line_height..60).all(|y| (10..100).all(|x| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == stale
    }));
    (strip_stale, below_stale)
}

#[test]
fn te_update_erases_each_drawn_line_strip_but_not_below_the_last_line() {
    // TextEdit.a DoDraw erases every line it redraws across the full view
    // width; space below the last line is left alone (IM I-387). Without the
    // erase, The Incredible Machine 3's goal text drew on the window grey
    // instead of the record's white back colour.
    assert_eq!(te_update_stale_pixels(false), (false, true));
}

#[test]
fn te_update_leaves_the_erase_to_a_custom_rect_proc() {
    // The erase goes through grafProcs.rectProc; Imperialism installs its own
    // to keep its wood backdrop behind TEUpdate text.
    assert_eq!(te_update_stale_pixels(true), (true, true));
}

#[test]
fn te_idle_blink_erases_only_the_caret_line() {
    // The 68K TEIdle repaints only the caret's line (TeRepaint::CaretLine).
    // Erasing the whole view rectangle on every blink painted The Incredible
    // Machine 3's grey Goal panel white below its one-line text field.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEIdle")).unwrap();
    loaded.set_clock_cycle_timing(1_000_000, 0);
    let rects = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(rects, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rects, 20, 10, 60, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 20, 10, 60, 100).unwrap();
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        rects,
        rects + 8,
        PPC_MAIN_GWORLD,
        0,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        loaded.quickdraw_fore_color,
        false,
    );
    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"A",
        ),
        PPC_NO_ERR
    );
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    loaded.memory.write_u16_be(te_ptr + PPC_TE_ACTIVE_OFFSET, 1).unwrap();
    loaded.memory.write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, 1).unwrap();
    loaded.memory.write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, 1).unwrap();
    loaded.memory.write_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET, 100).unwrap();
    loaded
        .memory
        .write_u32_be(crate::memory::globals::addr::CARET_TIME, 30)
        .unwrap();
    loaded.set_tick_count(200);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    for y in 20..60 {
        for x in 10..100 {
            let red = PpcRgbColor { red: 0xffff, green: 0, blue: 0 };
            ppc_quickdraw_write_pixel(&mut loaded.memory, front, (x, y), red);
        }
    }
    let stale = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 20));
    assert!(stale.is_some());
    loaded.cpu.gpr[3] = te_handle;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEIdle);

    assert_eq!(
        loaded.memory.read_u32_be(te_ptr + PPC_TE_CARET_TIME_OFFSET),
        Some(200),
        "the caret should have blinked"
    );
    let line_height = loaded.memory.read_u16_be(te_ptr + PPC_TE_LINE_HEIGHT_OFFSET).unwrap() as i32;
    assert!(line_height > 0 && 20 + line_height < 60);
    assert!(
        (20..20 + line_height).all(|y| (60..100).all(|x| {
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) != stale
        })),
        "the caret line strip should be erased"
    );
    assert!(
        (20 + line_height..60).all(|y| (10..100).all(|x| {
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == stale
        })),
        "space below the caret line should keep its pixels"
    );
}

#[test]
fn te_update_clips_partial_glyphs_at_the_view_bottom() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEUpdate")).unwrap();
    let rects = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(rects, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rects, 20, 10, 100, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 20, 10, 26, 100).unwrap();
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        rects,
        rects + 8,
        PPC_MAIN_GWORLD,
        0,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        loaded.quickdraw_fore_color,
        false,
    );
    assert_eq!(
        ppc_te_set_text(
            None,
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            &mut last_mem_error,
            test_handles!(loaded),
            te_handle,
            b"M",
        ),
        PPC_NO_ERR
    );
    loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 103);
    loaded.cpu.gpr[4] = te_handle;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!((20..26).any(|y| (10..100).any(|x| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) == Some(103)
    })));
    assert!((26..40).all(|y| (10..100).all(|x| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) != Some(103)
    })));
}

#[test]
fn textedit_idle_uses_the_same_guest_caret_interval_as_get_caret_time() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TENew")).unwrap();
    // Detached fixtures default to one clock tick per instruction. Keep this
    // short import call within its explicitly chosen guest tick so the exact
    // pre-boundary and boundary assertions exercise the interval itself.
    loaded.set_clock_cycle_timing(1_000_000, 0);
    let rects = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rects, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rects, 0, 0, 100, 200).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 0, 0, 100, 200).unwrap();
    loaded.cpu.gpr[3] = rects;
    loaded.cpu.gpr[4] = rects + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TENew);
    let handle = loaded.cpu.gpr[3];
    let record = loaded.memory.read_u32_be(handle).unwrap();
    loaded
        .memory
        .write_u16_be(record + PPC_TE_ACTIVE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u16_be(record + PPC_TE_SEL_START_OFFSET, 0)
        .unwrap();
    loaded
        .memory
        .write_u16_be(record + PPC_TE_SEL_END_OFFSET, 0)
        .unwrap();
    for (interval, previous, next_state) in [(7, 100, 1), (40, 107, 0)] {
        loaded
            .memory
            .write_u32_be(crate::memory::globals::addr::CARET_TIME, interval)
            .unwrap();
        loaded
            .memory
            .write_u32_be(record + PPC_TE_CARET_TIME_OFFSET, previous)
            .unwrap();
        loaded.set_tick_count(previous + interval - 1);
        loaded.cpu.gpr[3] = handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TEIdle);
        assert_eq!(
            loaded
                .memory
                .read_u16_be(record + PPC_TE_CARET_STATE_OFFSET),
            Some(1 - next_state)
        );
        assert_eq!(
            loaded.memory.read_u32_be(record + PPC_TE_CARET_TIME_OFFSET),
            Some(previous)
        );
        loaded.set_tick_count(previous + interval);
        loaded.cpu.gpr[3] = handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TEIdle);
        assert_eq!(
            loaded
                .memory
                .read_u16_be(record + PPC_TE_CARET_STATE_OFFSET),
            Some(next_state)
        );
        assert_eq!(
            loaded.memory.read_u32_be(record + PPC_TE_CARET_TIME_OFFSET),
            Some(previous + interval)
        );
    }
}

#[test]
fn te_get_style_scrap_handle_describes_each_run_in_the_selection() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEStyleNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let style_ptr = scratch + 0x40;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 80, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 80, 220).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te_handle = loaded.cpu.gpr[3];

    loaded
        .memory
        .write_bytes(scratch + 0x20, b"Styled")
        .unwrap();
    loaded.cpu.gpr[3] = scratch + 0x20;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);

    for (start, end, font) in [(0, 3, 3u16), (3, 6, 4)] {
        loaded.memory.write_u16_be(style_ptr, font).unwrap();
        loaded.memory.write_u16_be(style_ptr + 4, 12).unwrap();
        loaded.cpu.gpr[3] = start;
        loaded.cpu.gpr[4] = end;
        loaded.cpu.gpr[5] = te_handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
        loaded.cpu.gpr[3] = 0x0005;
        loaded.cpu.gpr[4] = style_ptr;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = te_handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyle);
    }

    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "TENumStyles"),
        PpcImportDispatcherTarget::TENumStyles
    );
    for (start, end, expected) in [(0, 6, 2), (0, 3, 1), (3, 6, 1), (1, 5, 2), (3, 3, 1)] {
        loaded.cpu.gpr[3] = start;
        loaded.cpu.gpr[4] = end;
        loaded.cpu.gpr[5] = te_handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TENumStyles);
        assert_eq!(loaded.cpu.gpr[3], expected);
    }

    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 5;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    loaded.cpu.gpr[3] = te_handle;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::TEGetStyleScrapHandle,
    );
    let scrap_handle = loaded.cpu.gpr[3];
    assert_ne!(scrap_handle, 0);
    let scrap_ptr = loaded.memory.read_u32_be(scrap_handle).unwrap();
    assert_eq!(
        loaded
            .memory
            .read_u16_be(scrap_ptr + PPC_TE_SCRAP_N_STYLES_OFFSET),
        Some(2)
    );
    let first = scrap_ptr + PPC_TE_SCRAP_STYLE_TAB_OFFSET;
    let second = first + PPC_TE_SCRAP_ELEMENT_SIZE;
    assert_eq!(loaded.memory.read_u32_be(first), Some(0));
    assert_eq!(
        loaded
            .memory
            .read_u16_be(first + PPC_TE_SCRAP_STYLE_FONT_OFFSET),
        Some(3)
    );
    assert_eq!(loaded.memory.read_u32_be(second), Some(2));
    assert_eq!(
        loaded
            .memory
            .read_u16_be(second + PPC_TE_SCRAP_STYLE_FONT_OFFSET),
        Some(4)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(second + PPC_TE_SCRAP_STYLE_SIZE_OFFSET),
        Some(12)
    );
}

#[test]
fn te_get_style_scrap_handle_returns_nil_for_a_monostyled_record() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TENew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x40]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 80, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 80, 220).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TENew);
    let te_handle = loaded.cpu.gpr[3];
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::TEGetStyleScrapHandle,
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 5;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TENumStyles);
    assert_eq!(loaded.cpu.gpr[3], 1);
}

#[test]
fn te_get_offset_get_style_and_sel_view_follow_the_text_layout() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TEStyleNew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let (style_ptr, height_ptr, ascent_ptr) = (scratch + 0x40, scratch + 0x60, scratch + 0x62);
    loaded.memory.add_region(scratch, vec![0; 0x400]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 400, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 40, 220).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te_handle = loaded.cpu.gpr[3];
    let text = b"one\rtwo\rthree\rfour\rfive\rsix\rseven";
    loaded.memory.write_bytes(scratch + 0x100, text).unwrap();
    loaded.cpu.gpr[3] = scratch + 0x100;
    loaded.cpu.gpr[4] = text.len() as u32;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);

    // Offset 4 starts the second line; TEGetPoint and TEGetOffset agree.
    loaded.cpu.gpr[3] = 4;
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEGetPoint);
    let point = loaded.cpu.gpr[3];
    loaded.cpu.gpr[3] = point.wrapping_add(0x0001_0000);
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEGetOffset);
    assert_eq!(loaded.cpu.gpr[3], 4);

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = style_ptr;
    loaded.cpu.gpr[5] = height_ptr;
    loaded.cpu.gpr[6] = ascent_ptr;
    loaded.cpu.gpr[7] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEGetStyle);
    let line_height = loaded.memory.read_u16_be(height_ptr).unwrap();
    assert!(line_height > 0);
    assert!(loaded.memory.read_u16_be(ascent_ptr).unwrap() > 0);

    // Select the last line, below the 30-pixel viewRect.
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    let last = text.len() as u32 - 1;
    loaded.cpu.gpr[3] = last;
    loaded.cpu.gpr[4] = last;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    let dest_top = loaded.memory.read_u16_be(te_ptr).unwrap();

    // Without automatic scrolling, TESelView leaves destRect alone.
    loaded.cpu.gpr[3] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESelView);
    assert_eq!(loaded.memory.read_u16_be(te_ptr), Some(dest_top));

    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEAutoView);
    loaded.cpu.gpr[3] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESelView);
    let scrolled_top = loaded.memory.read_u16_be(te_ptr).unwrap() as i16;
    assert!(scrolled_top < dest_top as i16);
    loaded.cpu.gpr[3] = last;
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEGetPoint);
    let caret_top = (loaded.cpu.gpr[3] >> 16) as u16 as i16;
    assert!(caret_top >= 10 && caret_top + line_height as i16 <= 40);
}

/// An active, empty TextEdit record over the main port's front buffer, with
/// its view at (10, 20)-(40, 220) and its caret showing.
fn caret_fixture(import: &[u8]) -> (PpcLoadedApp, u32, u32) {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(import)).unwrap();
    let rects = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rects, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rects, 10, 20, 40, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 10, 20, 40, 220).unwrap();
    let mut last_mem_error = PPC_NO_ERR;
    let te_handle = ppc_te_initialize_record(
        None,
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        rects,
        rects + 8,
        PPC_MAIN_GWORLD,
        1,
        PPC_QD_TEXT_MODE_SRC_OR,
        12,
        PPC_RGB_BLACK,
        false,
    );
    let record = loaded.memory.read_u32_be(te_handle).unwrap();
    loaded
        .memory
        .write_u16_be(record + PPC_TE_ACTIVE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u16_be(record + PPC_TE_CARET_STATE_OFFSET, 0)
        .unwrap();
    (loaded, te_handle, record)
}

/// The front-buffer pixels of the fixture's view.
fn view_pixels(loaded: &mut PpcLoadedApp) -> Vec<Option<u16>> {
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let mut pixels = Vec::new();
    for y in 10..40 {
        for x in 20..220 {
            pixels.push(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)));
        }
    }
    pixels
}

#[test]
fn typing_leaves_no_caret_behind_the_insertion_point() {
    let (mut loaded, te_handle, record) = caret_fixture(b"TEKey");
    for key in [b'A', b'B'] {
        loaded.cpu.gpr[3] = u32::from(key);
        loaded.cpu.gpr[4] = te_handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TEKey);
    }
    let typed = view_pixels(&mut loaded);
    // The same record drawn once, on an erased view, shows "AB" and one caret.
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let background = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (219, 39)).unwrap();
    for y in 10..40 {
        for x in 20..220 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), background);
        }
    }
    let rect = PPC_DATA_BASE + 0x1000;
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEUpdate);
    assert_eq!(typed, view_pixels(&mut loaded));
}

#[test]
fn a_caret_blink_erases_and_redraws_the_caret() {
    let (mut loaded, te_handle, record) = caret_fixture(b"TEIdle");
    loaded.set_clock_cycle_timing(1_000_000, 0);
    loaded
        .memory
        .write_u32_be(crate::memory::globals::addr::CARET_TIME, 30)
        .unwrap();
    loaded
        .memory
        .write_u32_be(record + PPC_TE_CARET_TIME_OFFSET, 100)
        .unwrap();
    let mut blink = |loaded: &mut PpcLoadedApp, tick: u32| {
        loaded.set_tick_count(tick);
        loaded.cpu.gpr[3] = te_handle;
        run_test_import(loaded, PpcImportDispatcherTarget::TEIdle);
        (
            loaded
                .memory
                .read_u16_be(record + PPC_TE_CARET_STATE_OFFSET),
            view_pixels(loaded),
        )
    };
    // Each blink erases the caret's line and redraws it: hidden, that line
    // is all background; shown, it holds the caret; hidden again, the view
    // is as before. The 68K TEIdle repaints only the caret line too.
    let (state, hidden) = blink(&mut loaded, 130);
    assert_eq!(state, Some(1));
    let line_height = loaded
        .memory
        .read_u16_be(record + PPC_TE_LINE_HEIGHT_OFFSET)
        .unwrap() as usize;
    assert!(line_height > 0 && line_height < 30);
    let caret_line = &hidden[..line_height * 200];
    assert!(caret_line.iter().all(|pixel| *pixel == caret_line[0]), "no caret");
    let (state, shown) = blink(&mut loaded, 160);
    assert_eq!(state, Some(0));
    assert!(shown.iter().any(|pixel| *pixel != caret_line[0]), "the caret");
    let (state, hidden_again) = blink(&mut loaded, 190);
    assert_eq!(state, Some(1));
    assert_eq!(hidden_again, hidden);
}

#[test]
fn te_activate_shows_the_caret_at_once_and_deactivate_removes_it() {
    let (mut loaded, te_handle, record) = caret_fixture(b"TEActivate");
    loaded.set_clock_cycle_timing(1_000_000, 0);
    // Inactive, mid-blink with the caret hidden.
    loaded
        .memory
        .write_u16_be(record + PPC_TE_ACTIVE_OFFSET, 0)
        .unwrap();
    loaded
        .memory
        .write_u16_be(record + PPC_TE_CARET_STATE_OFFSET, 1)
        .unwrap();
    loaded.set_tick_count(500);
    loaded.cpu.gpr[3] = te_handle;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::TEActivate { active: true },
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(record + PPC_TE_CARET_STATE_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded.memory.read_u32_be(record + PPC_TE_CARET_TIME_OFFSET),
        Some(500)
    );
    let active = view_pixels(&mut loaded);
    assert!(active.iter().any(|pixel| *pixel != active[0]), "the caret");

    loaded.set_tick_count(600);
    loaded.cpu.gpr[3] = te_handle;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::TEActivate { active: false },
    );
    let inactive = view_pixels(&mut loaded);
    assert!(
        inactive.iter().all(|pixel| *pixel == inactive[0]),
        "no caret"
    );
    assert_eq!(
        loaded.memory.read_u32_be(record + PPC_TE_CARET_TIME_OFFSET),
        Some(500),
        "TEDeactivate leaves the blink timer alone"
    );
}

#[test]
fn the_caret_follows_a_typed_trailing_space() {
    let (mut loaded, te_handle, record) = caret_fixture(b"TEKey");
    let caret_column = |loaded: &mut PpcLoadedApp| {
        let pixels = view_pixels(loaded);
        let background = pixels[pixels.len() - 1];
        (0..200)
            .find(|x| (0..30).any(|y| pixels[y * 200 + x] != background))
            .expect("a caret")
    };
    let empty = caret_column(&mut loaded);
    loaded.cpu.gpr[3] = u32::from(b' ');
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEKey);
    // Text (1993), p. 2-11: the insertion point sits after the space.
    let (font, size) = ppc_te_primary_font_and_size(&mut loaded.memory, record);
    let space = usize::from(ppc_text_bytes_advance_for_font(b" ", font, size) as u16);
    assert_eq!(caret_column(&mut loaded), empty + space);
}

#[test]
fn chicago_12_hit_testing_uses_measured_widths_on_the_third_wrapped_line() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TENew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 100, 22).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TENew);
    let handle = loaded.cpu.gpr[3];
    let record = loaded.memory.read_u32_be(handle).unwrap();
    loaded
        .memory
        .write_u16_be(record + PPC_TE_TX_FONT_OFFSET, 0)
        .unwrap();
    loaded
        .memory
        .write_u16_be(record + PPC_TE_TX_SIZE_OFFSET, 12)
        .unwrap();
    loaded.memory.write_bytes(scratch + 16, b"######").unwrap();
    loaded.cpu.gpr[3] = scratch + 16;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);
    let record = loaded.memory.read_u32_be(handle).unwrap();
    assert_eq!(
        loaded.memory.read_u16_be(record + PPC_TE_N_LINES_OFFSET),
        Some(3)
    );
    // Each pair advances 20 pixels. Column 10 is the caret after the third '#'.
    let height = loaded
        .memory
        .read_u16_be(record + PPC_TE_LINE_HEIGHT_OFFSET)
        .unwrap();
    loaded.cpu.gpr[3] = (u32::from(height) * 2 + 1) << 16 | 10;
    loaded.cpu.gpr[4] = handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEGetOffset);
    assert_eq!(loaded.cpu.gpr[3], 5);
}

#[test]
fn te_cal_text_takes_the_text_length_from_a_replaced_text_handle() {
    // Inside Macintosh Volume I (1985), I-390: an application that changes
    // hText itself calls TECalText. NetHack's prompt line swaps in each query
    // with PtrToXHand, sets the selection fields directly and never writes
    // teLength; the typed reply must follow the new query, not leftovers of
    // the previous, longer line.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"TENew")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 20, 200, 620).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 20, 200, 620).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TENew);
    let te_handle = loaded.cpu.gpr[3];

    let previous = b"What do you want to wield? [- or ?*]wf";
    loaded.memory.write_bytes(scratch + 0x20, previous).unwrap();
    loaded.cpu.gpr[3] = scratch + 0x20;
    loaded.cpu.gpr[4] = previous.len() as u32;
    loaded.cpu.gpr[5] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);

    // PtrToXHand(query, hText, len): the handle shrinks to the new query.
    let query = b"Really attack?";
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    let text_handle = loaded
        .memory
        .read_u32_be(te_ptr + PPC_TE_HTEXT_OFFSET)
        .unwrap();
    loaded.cpu.gpr[3] = text_handle;
    loaded.cpu.gpr[4] = query.len() as u32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetHandleSize);
    let text_ptr = loaded.memory.read_u32_be(text_handle).unwrap();
    loaded.memory.write_bytes(text_ptr, query).unwrap();
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    let query_len = query.len() as u16;
    loaded
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_START_OFFSET, query_len)
        .unwrap();
    loaded
        .memory
        .write_u16_be(te_ptr + PPC_TE_SEL_END_OFFSET, query_len)
        .unwrap();

    loaded.cpu.gpr[3] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TECalText);
    let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
    assert_eq!(
        loaded.memory.read_u16_be(te_ptr + PPC_TE_LENGTH_OFFSET),
        Some(query_len)
    );

    loaded.cpu.gpr[3] = u32::from(b'y');
    loaded.cpu.gpr[4] = te_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEKey);
    let text = ppc_te_text_bytes(&mut loaded.memory, &test_handle_records!(loaded), te_handle)
        .unwrap();
    assert_eq!(text, b"Really attack?y");
}

#[test]
fn ppc_te_word_bounds_include_control_symbols_before_nonbreaking_spaces() {
    // Mac OS 8.1 Find File selects the symbol, Option-Space and letter
    // together, without including a letter directly before the symbol.
    for symbol in [0x0B, 0x11] {
        let text = [b'a', symbol, 0xCA, b'b'];
        assert_eq!(ppc_te_word_bounds(&text, 0), (0, 1));
        for offset in 1..4 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (1, 4));
        }
        let bridged = [b'a', 0xCA, symbol, 0xCA, b'b'];
        for offset in 0..5 {
            assert_eq!(ppc_te_word_bounds(&bridged, offset), (0, 5));
        }
        assert_eq!(ppc_te_word_bounds(&[symbol, b' ', b'b'], 0), (0, 1));
    }
    for boundary in [0, b'\t', b'\n', b'\r'] {
        assert_eq!(ppc_te_word_bounds(&[boundary, 0xCA, b'b'], 0), (0, 1));
    }
    assert_eq!(ppc_te_word_bounds_with_lf(b"\n\xCAb", 0, true), (0, 3));
}

#[test]
fn ppc_te_word_bounds_include_control_symbols_after_nonbreaking_spaces() {
    for offset in 0..3 {
        assert_eq!(ppc_te_word_bounds_with_lf(b"a\xCA\nb", offset, true), (0, 3));
    }
    for boundary in [b'\t', b'\n', b'\r'] {
        assert_eq!(ppc_te_word_bounds(&[b'a', 0xCA, boundary, b'b'], 0), (0, 1));
    }

    // Mac OS 8.1 Find File includes Home, Control-K and Control-Q with
    // the preceding word across Option-Space, leaving the next letter out.
    for symbol in [0x01, 0x0B, 0x11] {
        let text = [b'a', 0xCA, symbol, b'b'];
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
        }
        assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));

        let spaced = [b'a', b' ', symbol, b'b'];
        assert_eq!(ppc_te_word_bounds(&spaced, 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&spaced, 2), (2, 3));
    }
}

#[test]
fn ppc_te_word_bounds_select_an_embedded_control_symbol() {
    // Mac OS 8.1 Find File keeps both letters separate across a literal
    // Forward Delete byte, as it does for Home and Control-Q.
    for symbol in [0x01, 0x11, 0x7F] {
        let text = [b'a', symbol, b'b'];
        assert_eq!(ppc_te_word_bounds(&text, 1), (1, 2));
        assert_eq!(ppc_te_word_bounds(&text, 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&text, 2), (2, 3));
    }
}

#[test]
fn ppc_te_word_bounds_distinguish_spacing_accents_from_accented_letters() {
    for accent in [0xAB, 0xAC] {
        let text = [b'a', accent, b'b'];
        for offset in 0..text.len() {
            assert_eq!(ppc_te_word_bounds(&text, offset), (offset, offset + 1));
        }
    }
    // Precomposed é and ë still belong to the surrounding word.
    for letter in [0x8E, 0x91] {
        assert_eq!(ppc_te_word_bounds(&[b'a', letter, b'b'], 1), (0, 3));
    }
}

#[test]
fn ppc_te_word_bounds_handles_separators_and_numeric_commas() {
    assert_eq!(ppc_te_word_bounds(b"caf\x8E-bar", 3), (0, 8));
    for (text, ranges) in [
        ("a,c", &[(0, 1), (1, 2), (2, 3)][..]),
        ("a+c", &[(0, 1), (1, 2), (2, 3)][..]),
        ("a\\c", &[(0, 1), (1, 2), (2, 3)][..]),
        ("12_34", &[(0, 2), (2, 3), (3, 5)][..]),
        ("a..c", &[(0, 1), (1, 2), (2, 3), (3, 4)][..]),
        ("a''c", &[(0, 1), (1, 2), (2, 3), (3, 4)][..]),
        ("'ab.", &[(0, 1), (1, 3), (3, 4)][..]),
        ("a.1'b", &[(0, 1), (1, 3), (3, 4), (4, 5)][..]),
        (".12", &[(0, 3)][..]),
        ("ab.12", &[(0, 2), (2, 5)][..]),
        ("$12%", &[(0, 4)][..]),
        ("a$12", &[(0, 1), (1, 4)][..]),
        ("12%34", &[(0, 3), (3, 5)][..]),
        ("$ab%", &[(0, 1), (1, 3), (3, 4)][..]),
        ("$$1.2%%", &[(0, 1), (1, 6), (6, 7)][..]),
        ("..12", &[(0, 1), (1, 4)][..]),
        ("-.12", &[(0, 1), (1, 4)][..]),
        (".ab", &[(0, 1), (1, 3)][..]),
        ("a.b'c", &[(0, 5)][..]),
        ("1'234.5", &[(0, 7)][..]),
        ("a--c", &[(0, 1), (1, 2), (2, 3), (3, 4)][..]),
        ("1-23", &[(0, 1), (1, 2), (2, 4)][..]),
        ("a-c", &[(0, 3)][..]),
        ("-a-", &[(0, 1), (1, 2), (2, 3)][..]),
        ("a-1", &[(0, 1), (1, 2), (2, 3)][..]),
        ("a//c", &[(0, 1), (1, 2), (2, 3), (3, 4)][..]),
        ("a==c", &[(0, 1), (1, 2), (2, 3), (3, 4)][..]),
        ("ab;cd:ef", &[(0, 2), (2, 3), (3, 5), (5, 6), (6, 8)][..]),
        (
            "(ab)[cd]",
            &[(0, 1), (1, 3), (3, 4), (4, 5), (5, 7), (7, 8)][..],
        ),
        ("12=34", &[(0, 2), (2, 3), (3, 5)][..]),
        ("12/34", &[(0, 2), (2, 3), (3, 5)][..]),
        ("12,34", &[(0, 5)][..]),
        ("a,,c", &[(0, 1), (1, 2), (2, 3), (3, 4)][..]),
        (
            ",1,a,2,",
            &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7)][..],
        ),
    ] {
        for &(start, end) in ranges {
            for offset in start..end {
                assert_eq!(
                    ppc_te_word_bounds(text.as_bytes(), offset),
                    (start, end),
                    "{text} at {offset}"
                );
            }
        }
    }
}

#[test]
fn ppc_te_word_bounds_join_digits_across_macroman_fraction_slash() {
    // Roman TextEdit distinguishes the fraction slash from ASCII '/'.
    for offset in 0..5 {
        assert_eq!(ppc_te_word_bounds(b"12\xDA34", offset), (0, 5));
    }
    for text in [b"1/2", b"a\xDA2", b"1\xDAb"] {
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(text, offset), (offset, offset + 1));
        }
    }
}

#[test]
fn ppc_te_word_bounds_macroman_currency() {
    // Mac OS 8.1 Roman TextEdit attaches currency marks on one side only.
    for prefix in [0xA3, 0xB4, 0xDB] {
        let text = [b'a', prefix, b'1', b'2', prefix];
        assert_eq!(ppc_te_word_bounds(&text, 0), (0, 1));
        for offset in 1..4 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (1, 4));
        }
        assert_eq!(ppc_te_word_bounds(&text, 4), (4, 5));
    }
    let text = b"\xA212\xA234";
    assert_eq!(ppc_te_word_bounds(text, 0), (0, 1));
    for offset in 1..4 {
        assert_eq!(ppc_te_word_bounds(text, offset), (1, 4));
    }
    assert_eq!(ppc_te_word_bounds(text, 4), (4, 6));
}

#[test]
fn ppc_te_word_bounds_attach_per_mille_only_to_preceding_digits() {
    let text = b"12\xE434";
    for offset in 0..3 {
        assert_eq!(ppc_te_word_bounds(text, offset), (0, 3));
    }
    assert_eq!(ppc_te_word_bounds(text, 3), (3, 5));
    assert_eq!(ppc_te_word_bounds(b"a\xE412", 1), (1, 2));
}

#[test]
fn ppc_te_word_bounds_split_macroman_punctuation() {
    // Mac OS 8.1 Roman selection keeps letters and ligatures inside words.
    for letter in [0xA7, 0xBF, 0xDE, 0xDF] {
        assert_eq!(ppc_te_word_bounds(&[b'a', letter, b'b'], 1), (0, 3));
    }
    for separator in [
        0xA0, 0xA1, 0xA2, 0xA3, 0xA4, 0xA5, 0xA6, 0xA8, 0xA9, 0xAA, 0xAD, 0xB0, 0xB1, 0xB2,
        0xB3, 0xB4, 0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB, 0xBC, 0xBD, 0xC0, 0xC1, 0xC2,
        0xC3, 0xC4, 0xC5, 0xC6, 0xC7, 0xC8, 0xC9, 0xD0, 0xD1, 0xD6, 0xD7, 0xDA, 0xDB, 0xDC,
        0xDD, 0xE0, 0xE1, 0xE2, 0xE3, 0xE4, 0xF0,
    ] {
        let text = [b'a', b'b', separator, b'c', b'd'];
        for (offset, expected) in [(0, (0, 2)), (2, (2, 3)), (4, (3, 5))] {
            assert_eq!(ppc_te_word_bounds(&text, offset), expected);
        }
        assert_eq!(ppc_te_word_bounds(&[b'a', b'-', separator], 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&[separator, b'-', b'a'], 2), (2, 3));
    }
}

#[test]
fn ppc_te_word_bounds_respect_macroman_quotes_and_apostrophes() {
    for quote in 0xD2..=0xD5 {
        let text = [quote, b'a', b'b', quote];
        assert_eq!(ppc_te_word_bounds(&text, 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&text, 1), (1, 3));
        assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        assert_eq!(ppc_te_word_bounds(&[b'a', b'-', quote], 0), (0, 1));
    }
    for quote in 0xD2..=0xD4 {
        assert_eq!(ppc_te_word_bounds(&[b'a', quote, b'b'], 0), (0, 1));
    }
    for text in [b"can\xD5t", b"12\xD534"] {
        assert_eq!(ppc_te_word_bounds(text, 2), (0, 5));
    }
    assert_eq!(ppc_te_word_bounds(b"a\xD51", 1), (1, 2));
}

#[test]
fn ppc_te_word_bounds_keep_nonbreaking_spaces_with_words_around_regular_spaces() {
    // Mac OS 8.1 Find File selects the nonbreaking spaces with their
    // respective words, leaving the regular space between them.
    let text = b"ab\xCA \xCAcd";
    for offset in 0..3 {
        assert_eq!(ppc_te_word_bounds(text, offset), (0, 3));
    }
    assert_eq!(ppc_te_word_bounds(text, 3), (3, 4));
    for offset in 4..7 {
        assert_eq!(ppc_te_word_bounds(text, offset), (4, 7));
    }
    assert_eq!(ppc_te_word_bounds(b"a\xCA\xCA b", 0), (0, 3));
    assert_eq!(ppc_te_word_bounds(b"a  b", 1), (1, 3));
    assert_eq!(ppc_te_word_bounds(b"a-\xCA", 0), (0, 1));
}

#[test]
fn ppc_te_word_bounds_include_leading_nonbreaking_spaces() {
    // Mac OS 8.1 Find File selects the leading gap with the first word.
    for text in [b"\xCAab".as_slice(), b"\xCA\xCAab", b"\xCA1"] {
        for offset in 0..text.len() {
            assert_eq!(ppc_te_word_bounds(text, offset), (0, text.len()));
        }
    }
    assert_eq!(ppc_te_word_bounds(b"\xCAa b", 0), (0, 2));
    assert_eq!(ppc_te_word_bounds(b" ab", 0), (0, 1));
    assert_eq!(ppc_te_word_bounds(b"\xCA b", 0), (0, 2));
}

#[test]
fn ppc_te_word_bounds_include_trailing_nonbreaking_spaces() {
    for text in [b"ab\xCA".as_slice(), b"ab\xCA\xCA", b"!\xCA"] {
        for offset in 0..text.len() {
            assert_eq!(ppc_te_word_bounds(text, offset), (0, text.len()));
        }
    }
    assert_eq!(ppc_te_word_bounds(b"x ab\xCA", 4), (2, 5));
    assert_eq!(ppc_te_word_bounds(b"ab ", 2), (2, 3));
    assert_eq!(ppc_te_word_bounds(b"ab\xCA ", 0), (0, 3));
    assert_eq!(ppc_te_word_bounds(b"ab \xCA", 3), (2, 4));
}

#[test]
fn ppc_te_word_bounds_join_words_across_embedded_nonbreaking_spaces() {
    for text in [b"a\xCAc", b"1\xCA2", b"\x8E\xCAc"] {
        for offset in 0..text.len() {
            assert_eq!(ppc_te_word_bounds(text, offset), (0, 3));
        }
    }
    assert_eq!(ppc_te_word_bounds(b"a c", 1), (1, 2));
    assert_eq!(ppc_te_word_bounds(b"a\xCA", 1), (0, 2));
}

#[test]
fn ppc_te_word_bounds_include_ascii_punctuation_after_a_nonbreaking_space() {
    for mark in *br#"`~:;!?&*@=#()+"_[]{}<>^|\"# {
        for (left, right) in [(b'a', b'b'), (b'1', b'2')] {
            let text = [left, 0xCA, mark, right];
            for offset in 0..3 {
                assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
            }
            assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
            assert_eq!(ppc_te_word_bounds(&[left, b' ', mark, right], 0), (0, 1));
            assert_eq!(ppc_te_word_bounds(&[left, mark, right], 1), (1, 2));
        }
    }
}

#[test]
fn ppc_te_word_bounds_include_a_comma_after_a_nonbreaking_space() {
    for first in [b'a', b'1'] {
        let text = [first, 0xCA, b',', b'b'];
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
        }
        assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        assert_eq!(ppc_te_word_bounds(&[first, b' ', b',', b'b'], 0), (0, 1));
    }
}

#[test]
fn ppc_te_word_bounds_include_an_ascii_slash_after_a_nonbreaking_space() {
    for (left, right) in [(b'a', b'b'), (b'1', b'2')] {
        let text = [left, 0xCA, b'/', right];
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
        }
        assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        assert_eq!(ppc_te_word_bounds(&[left, b' ', b'/', right], 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&[left, b'/', right], 1), (1, 2));
    }
}

#[test]
fn ppc_te_word_bounds_include_a_fraction_slash_after_a_nonbreaking_space() {
    for first in [b'a', b'1'] {
        let text = [first, 0xCA, 0xDA, b'b'];
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
        }
        assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        assert_eq!(ppc_te_word_bounds(&[first, b' ', 0xDA, b'b'], 0), (0, 1));
    }
}

#[test]
fn ppc_te_word_bounds_attach_apostrophes_after_nonbreaking_spaces() {
    for quote in [b'\'', 0xD5] {
        for (left, right) in [(b'a', b'1'), (b'1', b'b'), (b'1', b'2'), (b'a', b'b')] {
            let text = [left, 0xCA, quote, right];
            for offset in 0..3 {
                assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
            }
            assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        }
        assert_eq!(ppc_te_word_bounds(&[b'a', 0xCA, quote], 2), (0, 3));
        assert_eq!(ppc_te_word_bounds(&[b'a', b' ', quote, b'b'], 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&[b'a', quote, b'b'], 1), (0, 3));
    }
}

#[test]
fn ppc_te_word_bounds_include_a_hyphen_after_a_nonbreaking_space() {
    for text in [b"a\xCA-1", b"1\xCA-b", b"1\xCA-2"] {
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(text, offset), (0, 3));
        }
        assert_eq!(ppc_te_word_bounds(text, 3), (3, 4));
    }
    assert_eq!(ppc_te_word_bounds(b"1\xCA-", 0), (0, 3));
    assert_eq!(ppc_te_word_bounds(b"a -1", 0), (0, 1));
    assert_eq!(ppc_te_word_bounds(b"1-2", 0), (0, 1));
}

#[test]
fn ppc_te_word_bounds_include_a_connector_after_a_nonbreaking_space() {
    for mark in [b'-', b'.'] {
        let text = [b'a', 0xCA, mark, b'b'];
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
        }
        assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        assert_eq!(ppc_te_word_bounds(&[b'a', b' ', mark, b'b'], 0), (0, 1));
    }
    assert_eq!(ppc_te_word_bounds(b"a\xCA.2", 0), (0, 4));
}

#[test]
fn ppc_te_word_bounds_start_a_new_word_at_punctuation_before_a_nonbreaking_space() {
    for text in [b"a.\xCAb".as_slice(), b"a-\xCAb", b"a!\xCA\xCAb"] {
        assert_eq!(ppc_te_word_bounds(text, 0), (0, 1));
        for offset in 1..text.len() {
            assert_eq!(ppc_te_word_bounds(text, offset), (1, text.len()));
        }
    }
    assert_eq!(ppc_te_word_bounds(b"a. b", 3), (3, 4));
}

#[test]
fn ppc_te_word_bounds_join_leading_punctuation_across_nonbreaking_spaces() {
    for text in [b"!\xCAb".as_slice(), b"!\xCA\xCAb", b"-\xCAb"] {
        for offset in 0..text.len() {
            assert_eq!(ppc_te_word_bounds(text, offset), (0, text.len()));
        }
    }
    assert_eq!(ppc_te_word_bounds(b"a !\xCAb", 4), (2, 5));
    assert_eq!(ppc_te_word_bounds(b"! b", 0), (0, 1));
    assert_eq!(ppc_te_word_bounds(b"!\xCA", 0), (0, 2));
    assert_eq!(ppc_te_word_bounds(b"a!\xCAb", 0), (0, 1));
}

#[test]
fn ppc_te_word_bounds_join_punctuation_between_nonbreaking_spaces() {
    for text in [
        b"a\xCA!\xCAb".as_slice(),
        b"a\xCA-\xCAb",
        b"a\xCA.\xCAb",
        b"a\xCA\xCA!\xCA\xCAb",
    ] {
        for offset in 0..text.len() {
            assert_eq!(ppc_te_word_bounds(text, offset), (0, text.len()));
        }
    }
    assert_eq!(ppc_te_word_bounds(b"a\xCA! b", 0), (0, 3));
    assert_eq!(ppc_te_word_bounds(b"a ! b", 2), (2, 3));
}

#[test]
fn ppc_te_word_bounds_join_runs_of_embedded_nonbreaking_spaces() {
    for text in [b"a\xCA\xCAb".as_slice(), b"1\xCA\xCA\xCA2", b"1%\xCA\xCA$2"] {
        for offset in 0..text.len() {
            assert_eq!(ppc_te_word_bounds(text, offset), (0, text.len()));
        }
    }
    for offset in 1..3 {
        assert_eq!(ppc_te_word_bounds(b"a  b", offset), (1, 3));
    }
}

#[test]
fn ppc_te_word_bounds_include_a_percent_after_a_nonbreaking_space() {
    for text in [b"1\xCA%b".as_slice(), b"1\xCA%", b"12\xCA\xCA%3"] {
        let end = text.iter().position(|&b| b == b'%').unwrap() + 1;
        for offset in 0..end {
            assert_eq!(ppc_te_word_bounds(text, offset), (0, end));
        }
        if end < text.len() {
            assert_eq!(ppc_te_word_bounds(text, end), (end, text.len()));
        }
    }
    assert_eq!(ppc_te_word_bounds(b"1 %b", 0), (0, 1));
    assert_eq!(ppc_te_word_bounds(b"1 %b", 2), (2, 3));
}

#[test]
fn ppc_te_word_bounds_include_spaced_numeric_signs() {
    for sign in [b'%', 0xA2, 0xE4] {
        let text = [b'1', 0xCA, sign, b'b'];
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
        }
        assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        assert_eq!(ppc_te_word_bounds(&[b'1', b' ', sign], 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&[b'a', 0xCA, sign, b'b'], 0), (0, 3));
        assert_eq!(ppc_te_word_bounds(&[b'a', sign, b'b'], 0), (0, 1));
    }
}

#[test]
fn ppc_te_word_bounds_join_punctuation_after_spaced_numeric_suffixes() {
    for suffix in [b'%', 0xA2, 0xE4] {
        for mark in [b'!', b','] {
            let text = [b'1', suffix, 0xCA, mark, b'2'];
            for offset in 0..4 {
                assert_eq!(ppc_te_word_bounds(&text, offset), (0, 4));
            }
            assert_eq!(ppc_te_word_bounds(&text, 4), (4, 5));

            let spaced = [b'1', suffix, b' ', mark, b'2'];
            assert_eq!(ppc_te_word_bounds(&spaced, 0), (0, 2));
            assert_eq!(ppc_te_word_bounds(&spaced, 3), (3, 4));
        }
    }
}

#[test]
fn ppc_te_word_bounds_join_numeric_suffixes_across_nonbreaking_spaces() {
    for suffix in [b'%', 0xA2, 0xE4] {
        let amount = [b'1', suffix, 0xCA, b'2'];
        for offset in 0..amount.len() {
            assert_eq!(ppc_te_word_bounds(&amount, offset), (0, 4));
        }
        let spaced = [b'1', suffix, b' ', b'2'];
        assert_eq!(ppc_te_word_bounds(&spaced, 0), (0, 2));
        assert_eq!(ppc_te_word_bounds(&spaced, 2), (2, 3));
        assert_eq!(ppc_te_word_bounds(&[b'1', suffix, 0xCA], 1), (0, 3));
        assert_eq!(ppc_te_word_bounds(&[b'a', suffix, 0xCA, b'2'], 0), (0, 1));
    }
}

#[test]
fn ppc_te_word_bounds_join_numeric_prefixes_across_nonbreaking_spaces() {
    for prefix in [b'$', b'.', 0xA3, 0xB4, 0xDB] {
        let amount = [b'1', 0xCA, prefix, b'2'];
        for offset in 0..amount.len() {
            assert_eq!(ppc_te_word_bounds(&amount, offset), (0, 4));
        }
        let spaced = [b'1', b' ', prefix, b'2'];
        assert_eq!(ppc_te_word_bounds(&spaced, 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&spaced, 2), (2, 4));
        let leading = [0xCA, prefix, b'2'];
        for offset in 0..leading.len() {
            assert_eq!(ppc_te_word_bounds(&leading, offset), (0, 3));
        }
    }
}

#[test]
fn ppc_te_word_bounds_attach_spaced_prefix_marks_unless_they_start_a_number() {
    // Mac OS 8.1 Find File selects through the sign, leaving the next letter.
    for sign in [b'.', b'$', 0xA3, 0xB4, 0xDB] {
        for first in [b'a', b'1'] {
            let text = [first, 0xCA, sign, b'b'];
            for offset in 0..3 {
                assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
                assert_eq!(ppc_te_word_bounds(&text[..3], offset), (0, 3));
            }
            assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        }
        for offset in 0..4 {
            assert_eq!(
                ppc_te_word_bounds(&[b'a', 0xCA, sign, b'2'], offset),
                (0, 4)
            );
        }
        assert_eq!(ppc_te_word_bounds(&[b'a', b' ', sign, b'b'], 2), (2, 3));
    }
}

#[test]
fn ppc_te_word_bounds_include_symbols_after_nonbreaking_space() {
    // Mac OS 8.1 Find File selects through the symbol but stops before b.
    // Cover spacing accents, degree, florin, single guillemets and the Apple
    // symbol alongside the other non-prefix MacRoman separators.
    for mark in [
        0xA0, 0xA1, 0xA4, 0xA5, 0xA6, 0xA8, 0xA9, 0xAA, 0xAB, 0xAC, 0xAD, 0xB0, 0xB1, 0xB2, 0xB3,
        0xB5, 0xB6, 0xB7, 0xB8, 0xB9, 0xBA, 0xBB, 0xBC, 0xBD, 0xC0, 0xC1, 0xC2, 0xC3, 0xC4, 0xC5,
        0xC6, 0xC7, 0xC8, 0xC9, 0xD0, 0xD1, 0xD2, 0xD3, 0xD4, 0xD6, 0xD7, 0xDA, 0xDC, 0xDD, 0xE0,
        0xE1, 0xE2, 0xE3, 0xF0,
    ] {
        let text = [b'a', 0xCA, mark, b'b'];
        for offset in 0..3 {
            assert_eq!(ppc_te_word_bounds(&text, offset), (0, 3));
        }
        assert_eq!(ppc_te_word_bounds(&text, 3), (3, 4));
        assert_eq!(ppc_te_word_bounds(&[b'a', b' ', mark, b'b'], 0), (0, 1));
        assert_eq!(ppc_te_word_bounds(&[b'a', mark, b'b'], 1), (1, 2));
    }
}

#[test]
fn classic_caret_inverts_both_ink_and_background_at_the_glyph_edge() {
    let (mut loaded, handle, record) = caret_fixture(b"TEKey");
    loaded.memory.write_u16_be(record + PPC_TE_TX_FONT_OFFSET, 0).unwrap();
    for _ in 0..2 {
        loaded.cpu.gpr[3] = u32::from(b'@');
        loaded.cpu.gpr[4] = handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TEKey);
    }

    // After a one-pixel inset, Chicago 12 advances 11 pixels per glyph.
    // Mac OS 8.1 inverts the last column of the second @, including
    // the rows where the loop touches it.
    let pixels = view_pixels(&mut loaded);
    let background = pixels[199];
    let height = loaded.memory.read_u16_be(record + PPC_TE_LINE_HEIGHT_OFFSET).unwrap();
    let mut touched_ink = false;
    for row in pixels.chunks_exact(200).take(usize::from(height)) {
        let ink = row[11] != background;
        touched_ink |= ink;
        assert_eq!(row[22] == background, ink);
    }
    assert!(touched_ink);
}

#[test]
fn te_insert_grows_locked_te_handle_line_starts_and_preserves_lock_state() {
    // Giza 2.1.7 locks its TEHandle before calling TEInsert with 4,634 bytes of
    // multi-line text. Because lineStarts grows past the initial 128-byte TERec,
    // recalculating layout must relocate the record despite the lock bit and
    // restore the caller's lock state afterwards.
    for styled in [false, true] {
        let pef = synthetic_pef_with_import(if styled { b"TEStyleNew" } else { b"TENew" });
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let text_lines = (0..30)
            .map(|index| format!("Line {index:02}: pyramid story text\r"))
            .collect::<String>();
        let text_bytes = text_lines.as_bytes();
        loaded
            .memory
            .add_region(scratch, vec![0; 0x100 + text_bytes.len()]);
        ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 200, 300).unwrap();
        loaded
            .memory
            .write_bytes(scratch + 0x40, text_bytes)
            .unwrap();

        loaded.cpu.gpr[3] = scratch;
        loaded.cpu.gpr[4] = scratch;
        run_test_import(
            &mut loaded,
            if styled {
                PpcImportDispatcherTarget::TEStyleNew
            } else {
                PpcImportDispatcherTarget::TENew
            },
        );
        let te_handle = loaded.cpu.gpr[3];
        assert_ne!(te_handle, 0);

        // Allocate another handle so te_handle cannot expand in place.
        loaded.cpu.gpr[3] = 256;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewHandle { clear: true });
        assert_ne!(loaded.cpu.gpr[3], 0);

        // Lock te_handle before inserting enough lines to exceed PPC_TE_REC_MIN_SIZE.
        loaded.cpu.gpr[3] = te_handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HLock);
        loaded.cpu.gpr[3] = te_handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HGetState);
        assert_ne!(loaded.cpu.gpr[3] & 0x80, 0, "te_handle should be locked");

        loaded.cpu.gpr[3] = scratch + 0x40;
        loaded.cpu.gpr[4] = text_bytes.len() as u32;
        if styled {
            loaded.cpu.gpr[5] = 0; // NIL StScrpHandle
            loaded.cpu.gpr[6] = te_handle;
        } else {
            loaded.cpu.gpr[5] = te_handle;
        }
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TEInsert { styled });

        assert_eq!(
            loaded.last_mem_error(), PPC_NO_ERR,
            "TEInsert must not fail with memFullErr on a locked TEHandle (styled={styled})"
        );
        let te_ptr = loaded.memory.read_u32_be(te_handle).unwrap();
        let n_lines = loaded
            .memory
            .read_u16_be(te_ptr + PPC_TE_N_LINES_OFFSET)
            .unwrap();
        assert!(
            n_lines >= 30,
            "expected at least 30 wrapped lines after TEInsert, got {n_lines} (styled={styled})"
        );
        assert_eq!(
            loaded
                .memory
                .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET),
            Some(0)
        );
        assert!(
            loaded
                .memory
                .read_u16_be(te_ptr + PPC_TE_LINE_STARTS_OFFSET + 29 * 2)
                .unwrap()
                > 0
        );

        loaded.cpu.gpr[3] = te_handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::HGetState);
        assert_ne!(
            loaded.cpu.gpr[3] & 0x80,
            0,
            "TEInsert must preserve the caller's lock state on te_handle (styled={styled})"
        );
    }
}
