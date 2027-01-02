use super::*;
use crate::cpu::{CpuOps, Register};
use crate::trap::test_helpers::{setup_with_port, MockCpu, TEST_SP};

#[test]
fn function_key_glyph_draws_ink_before_the_next_character() {
    let mut app = load_pef_application(&synthetic_pef_with_import(b"DrawString")).unwrap();
    let port = *app.current_gworld;
    let front = ppc_live_front_buffer_for_gworld(&mut app.memory, &app.gworlds, port).unwrap();
    let text = PPC_DATA_BASE + 0x1000;
    app.memory.add_region(text, vec![0; 3]);
    app.quickdraw_text_size = 12;
    app.quickdraw_fore_indices.insert(port, 255);
    let mut draw = |bytes: &[u8], start: u32| {
        for row in 0..32 {
            for column in 0..40 {
                assert!(ppc_quickdraw_write_raw_pixel(&mut app.memory, front, (column, row), 0));
            }
        }
        app.memory.write_u8(text, bytes.len() as u8).unwrap();
        app.memory.write_bytes(text + 1, bytes).unwrap();
        app.cpu.gpr[3] = start;
        app.cpu.gpr[4] = 20;
        run_test_import(&mut app, PpcImportDispatcherTarget::MoveTo);
        app.cpu.gpr[3] = text;
        run_test_import(&mut app, PpcImportDispatcherTarget::DrawString);
        (0..32).flat_map(|row| (0..40).map(move |column| (column, row)))
            .filter(|&point| ppc_quickdraw_read_pixel(&mut app.memory, front, point) == Some(255))
            .collect::<std::collections::BTreeSet<_>>()
    };
    for (byte, bearing, width, height, advance) in [(0x10, 1, 5, 10, 9), (0x04, 1, 11, 7, 13)] {
        let ink = draw(&[byte], 4);
        let left = ink.iter().map(|p| p.0).min().unwrap();
        let right = ink.iter().map(|p| p.0).max().unwrap();
        let top = ink.iter().map(|p| p.1).min().unwrap();
        let bottom = ink.iter().map(|p| p.1).max().unwrap();
        assert_eq!((left - 4, right - left + 1, bottom - top + 1), (bearing, width, height));
        assert_eq!(ppc_text_byte_advance(byte, 12), advance);
        let letter = draw(b"a", 4 + u32::try_from(advance).unwrap());
        assert!(!letter.is_empty());
        assert!(ink.is_disjoint(&letter));
        assert_eq!(draw(&[byte, b'a'], 4), &ink | &letter);
    }
}

#[test]
fn draw_string_inverted_source_modes_apply_to_ink_and_character_cell() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DrawString")).unwrap();
    let port = *loaded.current_gworld;
    let front = ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, port).unwrap();
    assert_eq!(front.depth, 8);
    loaded.quickdraw_fore_color = PpcRgbColor { red: 0, green: 0, blue: 0 };
    loaded.quickdraw_fore_indices.insert(port, 255);
    loaded.quickdraw_text_size = 12;
    let text = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text, b"\x010".to_vec());
    let mut copy_pixels = Vec::new();
    for mode in 4..=7 {
        for y in 0..32 {
            for x in 0..32 {
                assert!(ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 128));
            }
        }
        loaded.cpu.gpr[3] = mode;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TextMode);
        loaded.cpu.gpr[3] = 5;
        loaded.cpu.gpr[4] = 20;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveTo);
        loaded.cpu.gpr[3] = text;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawString);
        let pixels: Vec<_> = (0..32).flat_map(|y| (0..32).map(move |x| (x, y)))
            .map(|point| ppc_quickdraw_read_pixel(&mut loaded.memory, front, point).unwrap())
            .collect();
        if mode == 4 {
            assert!(pixels.contains(&0), "notSrcCopy must draw background-colored glyphs");
            assert!(pixels.contains(&255), "notSrcCopy must draw foreground-colored cell background");
            copy_pixels = pixels;
        } else {
            for (index, (&source, &actual)) in copy_pixels.iter().zip(&pixels).enumerate() {
                let expected = match (mode, source) {
                    (5, 255) => 255,
                    (6, 255) => 127,
                    (7, 255) => 0,
                    _ => 128,
                };
                assert_eq!(actual, expected, "mode {mode}, pixel {index}");
            }
        }
    }
}

#[test]
fn draw_string_src_xor_and_src_bic_use_colour_semantics_on_direct_screens() {
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 4-34..4-36: in a
    // colour port srcXor inverts the destination where the glyph is set and
    // srcBic paints it with the background colour. MaxZip (Spider and Web,
    // So Far) draws its status line as black-foreground srcBic text over a
    // black bar; treating the modes as `dst ^ fore` / `dst & !fore` made both
    // no-ops for black (pixel 0) on the default 16-bit screen.
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"DrawString"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let port = *loaded.current_gworld;
    let front = ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, port).unwrap();
    assert_eq!(front.depth, 16);
    loaded.quickdraw_fore_color = PpcRgbColor { red: 0, green: 0, blue: 0 };
    loaded.quickdraw_text_size = 12;
    let text = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text, b"\x01W".to_vec());
    let red = [0xff, 0xff, 0, 0, 0, 0];
    let white = [0xff; 6];
    for (mode, background, expected) in [
        (2, white, 0x7fff),
        (3, white, 0x7fff),
        (3, red, 0x7c00),
    ] {
        loaded
            .memory
            .write_bytes(port + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET, &background)
            .unwrap();
        for y in 0..32 {
            for x in 0..32 {
                assert!(ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 0));
            }
        }
        loaded.cpu.gpr[3] = mode;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TextMode);
        loaded.cpu.gpr[3] = 5;
        loaded.cpu.gpr[4] = 20;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveTo);
        loaded.cpu.gpr[3] = text;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawString);
        let pixels: Vec<_> = (0..32)
            .flat_map(|y| (0..32).map(move |x| (x, y)))
            .map(|point| ppc_quickdraw_read_pixel(&mut loaded.memory, front, point).unwrap())
            .collect();
        let ink = pixels.iter().filter(|&&pixel| pixel == expected).count();
        assert!(ink > 10, "mode {mode} drew {ink} glyph pixels");
        assert!(
            pixels.iter().all(|&pixel| pixel == 0 || pixel == expected),
            "mode {mode} must only touch glyph pixels"
        );
    }
}

#[test]
fn host_chrome_text_ignores_and_restores_application_screen_clip() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DrawString")).unwrap();
    let clip = loaded
        .memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, clip, 0x7ffe, 0x7ffe, 0x7ffd, 0x7ffd).unwrap();
    let clip_ptr = ppc_rgn_ptr(&mut loaded.memory, clip).unwrap();
    let saved = ppc_memory_read_bytes(&mut loaded.memory, clip_ptr, 10).unwrap();
    let front = ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    for y in 2..16 {
        for x in 40..72 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 255);
        }
    }
    let draw = |memory: &mut PpcSectionMem| {
        ppc_draw_text_bytes(
            memory,
            &loaded.gworlds,
            PPC_MAIN_GWORLD,
            (42, 14),
            PPC_QD_TEXT_FONT_DEFAULT,
            PPC_QD_TEXT_SIZE_SYSTEM,
            PPC_QD_TEXT_MODE_SRC_OR,
            PPC_RGB_BLACK,
            Some(0),
            b"File",
        )
    };
    draw(&mut loaded.memory);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (42, 8)), Some(255));
    ppc_with_unclipped_screen_port(&mut loaded.memory, draw);
    assert!((2..16).any(|y| (40..72).any(|x| {
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)) != Some(255)
    })));
    assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, clip_ptr, 10), Some(saved));
}

#[test]
fn inset_rgn_contracts_and_expands_rectangular_bounds() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewRgn")).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
    let region = loaded.cpu.gpr[3];
    ppc_write_rgn_bbox(&mut loaded.memory, region, 10, 20, 90, 120).unwrap();
    loaded.cpu.gpr[3] = region;
    loaded.cpu.gpr[4] = 5;
    loaded.cpu.gpr[5] = 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InsetRgn);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, region), Some((18, 25, 82, 115)));
    loaded.cpu.gpr[3] = region;
    loaded.cpu.gpr[4] = (-5i16) as u16 as u32;
    loaded.cpu.gpr[5] = (-8i16) as u16 as u32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InsetRgn);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, region), Some((10, 20, 90, 120)));
}

#[test]
fn move_port_to_shifts_bitmap_bounds_without_moving_port_rect() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "MovePortTo"),
        PpcImportDispatcherTarget::MovePortTo,
    );
    let pef = synthetic_pef_with_import(b"MovePortTo");
    let mut loaded = load_pef_application(&pef).unwrap();
    let port_rect = (100, 200, 220, 360);
    ppc_write_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 16, 100, 200, 220, 360).unwrap();
    loaded.cpu.gpr[3] = 50;
    loaded.cpu.gpr[4] = 30;

    loaded.memory.write_u16_be(PPC_MAIN_GWORLD + 6, 0xc000).unwrap();
    ppc_write_rect(&mut loaded.memory, PPC_MAIN_PIXMAP + 6, 100, 200, 220, 360).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MovePortTo);
    assert_eq!(ppc_read_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 16), Some(port_rect));
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, PPC_MAIN_PIXMAP + 6),
        Some((70, 150, 190, 310)),
    );

    loaded.memory.write_u16_be(PPC_MAIN_GWORLD + 6, 0).unwrap();
    ppc_write_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 8, 100, 200, 220, 360).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MovePortTo);
    assert_eq!(ppc_read_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 16), Some(port_rect));
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 8),
        Some((70, 150, 190, 310)),
    );
}

#[test]
fn port_size_changes_only_current_port_rect_dimensions() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PortSize"),
        PpcImportDispatcherTarget::PortSize,
    );
    let pef = synthetic_pef_with_import(b"PortSize");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 80;
    loaded.cpu.gpr[4] = 60;

    for (version, bits_rect_ptr) in [(0xc000, PPC_MAIN_PIXMAP + 6), (0, PPC_MAIN_GWORLD + 8)] {
        loaded.memory.write_u16_be(PPC_MAIN_GWORLD + 6, version).unwrap();
        ppc_write_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 16, 100, 200, 220, 360).unwrap();
        ppc_write_rect(&mut loaded.memory, bits_rect_ptr, 10, 20, 130, 180).unwrap();
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PortSize);
        assert_eq!(
            ppc_read_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 16),
            Some((100, 200, 160, 280)),
        );
        assert_eq!(
            ppc_read_rect(&mut loaded.memory, bits_rect_ptr),
            Some((10, 20, 130, 180)),
        );
    }
}

#[test]
fn char_extra_updates_color_port_and_nonspace_widths() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "CharExtra"),
        PpcImportDispatcherTarget::CharExtra,
    );
    let pef = synthetic_pef_with_import(b"CharExtra");
    let mut loaded = load_pef_application(&pef).unwrap();
    let string = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(string, vec![0; 8]);
    loaded.memory.write_bytes(string, b"\x03A A").unwrap();
    loaded.quickdraw_text_size = 12;
    loaded.cpu.gpr[3] = 1 << 16;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CharExtra);

    let packed = ppc_port_char_extra_packed(&mut loaded.memory, PPC_MAIN_GWORLD);
    assert_eq!(packed, 341);
    let extra = PpcTextExtra::of_port(&mut loaded.memory, PPC_MAIN_GWORLD);
    assert_eq!(extra.width(12, b"A A"), 2);
    assert_eq!(extra.width(12, b"   "), 0);

    loaded.cpu.gpr[3] = string;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::StringWidth);
    assert_eq!(
        loaded.cpu.gpr[3],
        (i32::from(ppc_text_width_bytes(
            PPC_QD_TEXT_FONT_DEFAULT,
            12,
            0,
            b"A A",
        )) + 2) as u32,
    );

    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CharExtra);
    let red = PpcRgbColor {
        red: u16::MAX,
        green: 0,
        blue: 0,
    };
    let baseline_advance = ppc_draw_text_bytes_styled(
        &mut loaded.memory,
        &loaded.gworlds,
        PPC_MAIN_GWORLD,
        (20, 50),
        PPC_QD_TEXT_FONT_DEFAULT,
        12,
        PPC_QD_TEXT_MODE_SRC_OR,
        red,
        None,
        0,
        b"A A",
    );
    loaded.cpu.gpr[3] = 1 << 16;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CharExtra);
    let expanded_advance = ppc_draw_text_bytes_styled(
        &mut loaded.memory,
        &loaded.gworlds,
        PPC_MAIN_GWORLD,
        (20, 80),
        PPC_QD_TEXT_FONT_DEFAULT,
        12,
        PPC_QD_TEXT_MODE_SRC_OR,
        red,
        None,
        0,
        b"A A",
    );
    assert_eq!(expanded_advance, baseline_advance + 2);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let red_pixel = u16::from(ppc_rgb_color_to_8bpp_index(red));
    let rightmost = |memory: &mut PpcSectionMem, baseline: i32| {
        (20..100)
            .filter(|&x| {
                (baseline - 12..baseline + 5)
                    .any(|y| ppc_quickdraw_read_pixel(memory, front, (x, y)) == Some(red_pixel))
            })
            .max()
            .unwrap()
    };
    assert_eq!(
        rightmost(&mut loaded.memory, 80),
        rightmost(&mut loaded.memory, 50) + 1,
    );

    loaded.cpu.gpr[3] = (-1i32 << 16) as u32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CharExtra);
    assert_eq!(
        PpcTextExtra::of_port(&mut loaded.memory, PPC_MAIN_GWORLD).width(12, b"A A"),
        -2
    );

    loaded.memory.write_u16_be(PPC_MAIN_GWORLD + 6, 0).unwrap();
    loaded.cpu.gpr[3] = 1 << 16;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CharExtra);
    assert_eq!(
        ppc_port_char_extra_packed(&mut loaded.memory, PPC_MAIN_GWORLD),
        0
    );

    loaded
        .memory
        .write_u16_be(PPC_MAIN_GWORLD + 6, 0xc000)
        .unwrap();
    loaded.quickdraw_text_size = PPC_QD_TEXT_SIZE_SYSTEM;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CharExtra);
    assert_eq!(
        ppc_port_char_extra_packed(&mut loaded.memory, PPC_MAIN_GWORLD),
        341
    );
}

#[test]
fn space_extra_widens_only_spaces_when_measuring_and_drawing() {
    // Inside Macintosh Volume I (1985), p. I-171.
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SpaceExtra"),
        PpcImportDispatcherTarget::SpaceExtra,
    );
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SpaceExtra")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let locations = scratch + 16;
    loaded.memory.add_region(scratch, vec![0; 32]);
    loaded.memory.write_bytes(scratch, b"\x05A B C").unwrap();
    loaded.quickdraw_text_size = 12;

    let measure = |loaded: &mut PpcLoadedApp, extra: i32| {
        loaded.cpu.gpr[3] = extra as u32;
        run_test_import(loaded, PpcImportDispatcherTarget::SpaceExtra);
        loaded.cpu.gpr[3] = scratch;
        run_test_import(loaded, PpcImportDispatcherTarget::StringWidth);
        let string_width = loaded.cpu.gpr[3] as i32;
        loaded.cpu.gpr[3] = 5;
        loaded.cpu.gpr[4] = scratch + 1;
        loaded.cpu.gpr[5] = locations;
        run_test_import(loaded, PpcImportDispatcherTarget::MeasureText);
        let measured: Vec<i32> = (0..6)
            .map(|index| i32::from(loaded.memory.read_u16_be(locations + index * 2).unwrap()))
            .collect();
        loaded.quickdraw_pen_h = 20;
        loaded.quickdraw_pen_v = 50;
        loaded.cpu.gpr[3] = scratch;
        run_test_import(loaded, PpcImportDispatcherTarget::DrawString);
        let advance = i32::from(loaded.quickdraw_pen_h) - 20;
        (string_width, measured, advance)
    };

    let (width, locs, advance) = measure(&mut loaded, 0);
    assert_eq!(advance, width);
    // Two and a half pixels: the fraction carries over to the second space.
    let (wide, wide_locs, wide_advance) = measure(&mut loaded, 0x0002_8000);
    assert_eq!((wide, wide_advance), (width + 5, width + 5));
    let added: Vec<i32> = wide_locs.iter().zip(&locs).map(|(a, b)| a - b).collect();
    assert_eq!(added, [0, 0, 3, 3, 5, 5]);
    let (narrow, _, narrow_advance) = measure(&mut loaded, -0x0001_0000);
    assert_eq!((narrow, narrow_advance), (width - 2, width - 2));
}

#[test]
fn hle_import_runner_converts_one_bit_bitmaps_to_regions() {
    let pef = synthetic_pef_with_import(b"BitMapToRegion");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let bitmap = PPC_DATA_BASE + 0x1000;
    let pixels = bitmap + 0x40;
    loaded.memory.add_region(bitmap, vec![0; 0x80]);
    loaded.memory.write_u32_be(bitmap, pixels).unwrap();
    loaded.memory.write_u16_be(bitmap + 4, 1).unwrap();
    ppc_write_rect(&mut loaded.memory, bitmap + 6, 0, 0, 1, 8).unwrap();
    loaded.memory.write_u8(pixels, 0b1011_0000).unwrap();
    let region = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    loaded.cpu.gpr[3] = region;
    loaded.cpu.gpr[4] = bitmap;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, region),
        Some((0, 0, 1, 4))
    );
    let storage = ppc_region_storage(&mut loaded.memory, region).unwrap();
    assert_eq!(
        ppc_region_rows_for_band(&storage, 0, 1),
        Some(vec![vec![0, 1, 2, 4]])
    );

    loaded.memory.write_u16_be(bitmap + 4, 0x8001).unwrap();
    loaded.memory.write_u16_be(bitmap + 32, 8).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = region;
    loaded.cpu.gpr[4] = bitmap;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PIXMAP_TOO_DEEP_ERR));
}

#[test]
fn hle_import_runner_handles_region_basics() {
    let pef = synthetic_pef_with_import(b"NewRgn");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let rgn_handle = loaded.cpu.gpr[3];
    assert_ne!(rgn_handle, 0);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    let rgn_ptr = loaded.memory.read_u32_be(rgn_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(rgn_ptr), Some(10));
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle),
        Some((0, 0, 0, 0))
    );

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::EmptyRgn;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = rgn_handle;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetRectRgn;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = rgn_handle;
    loaded.cpu.gpr[4] = 10;
    loaded.cpu.gpr[5] = 20;
    loaded.cpu.gpr[6] = 110;
    loaded.cpu.gpr[7] = 220;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle),
        Some((20, 10, 220, 110))
    );

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::EmptyRgn;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = rgn_handle;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn open_and_close_rgn_record_guest_outline_bounds() {
    let pef = synthetic_pef_with_import(b"NewRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let destination = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    assert_ne!(destination, 0);

    let mut handle_states = loaded.handle_states();
    ppc_open_rgn(
        None,
        &mut loaded.memory,
        PPC_MAIN_GWORLD,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        Some(&mut handle_states),
        &mut loaded.toolbox_startup,
    );
    loaded.replace_handle_states(handle_states);
    assert_ne!(loaded.toolbox_startup.open_region_save_handle, 0);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_RGN_SAVE_OFFSET),
        Some(loaded.toolbox_startup.open_region_save_handle)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_PN_VIS_OFFSET),
        Some(u16::MAX)
    );
    for (h, v) in [(10, 20), (110, 20), (110, 70), (10, 70), (10, 20)] {
        ppc_open_region_include_point(&mut loaded.toolbox_startup, h, v);
    }

    let mut handle_states = loaded.handle_states();
    ppc_close_rgn(
        None,
        &mut loaded.memory,
        destination,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        Some(&mut handle_states),
        &mut loaded.toolbox_startup,
    );
    loaded.replace_handle_states(handle_states);

    assert_eq!(last_mem_error, PPC_NO_ERR);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, destination),
        Some((20, 10, 70, 110))
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_RGN_SAVE_OFFSET),
        Some(0)
    );
    assert_eq!(
        loaded
            .memory
            .read_u16_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_PN_VIS_OFFSET),
        Some(0)
    );
    assert_eq!(loaded.toolbox_startup.open_region_port, 0);
}

#[test]
fn open_and_close_rgn_preserve_powerpc_curved_shape_rows() {
    let pef = synthetic_pef_with_import(b"FrameOval");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, scratch, 10, 10, 30, 30).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 40, 10, 60, 50).unwrap();

    let oval = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    let mut handle_states = loaded.handle_states();
    ppc_open_rgn(
        None,
        &mut loaded.memory,
        PPC_MAIN_GWORLD,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        Some(&mut handle_states),
        &mut loaded.toolbox_startup,
    );
    loaded.replace_handle_states(handle_states);
    loaded.cpu.gpr[3] = scratch;
    loaded.run_with_hle_imports(64);
    let mut handle_states = loaded.handle_states();
    ppc_close_rgn(
        None,
        &mut loaded.memory,
        oval,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        Some(&mut handle_states),
        &mut loaded.toolbox_startup,
    );
    loaded.replace_handle_states(handle_states);
    assert!(ppc_point_in_region(&mut loaded.memory, oval, 20, 20));
    assert!(!ppc_point_in_region(&mut loaded.memory, oval, 10, 10));
    assert!(
        loaded
            .memory
            .read_u32_be(oval)
            .and_then(|ptr| loaded.memory.read_u16_be(ptr))
            .unwrap()
            > 10
    );

    let rounded = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    let mut handle_states = loaded.handle_states();
    ppc_open_rgn(
        None,
        &mut loaded.memory,
        PPC_MAIN_GWORLD,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        Some(&mut handle_states),
        &mut loaded.toolbox_startup,
    );
    loaded.replace_handle_states(handle_states);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FrameRoundRect;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = scratch + 8;
    loaded.cpu.gpr[4] = 12;
    loaded.cpu.gpr[5] = 12;
    loaded.run_with_hle_imports(64);
    let mut handle_states = loaded.handle_states();
    ppc_close_rgn(
        None,
        &mut loaded.memory,
        rounded,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
        Some(&mut handle_states),
        &mut loaded.toolbox_startup,
    );
    loaded.replace_handle_states(handle_states);
    assert!(ppc_point_in_region(&mut loaded.memory, rounded, 50, 10));
    assert!(!ppc_point_in_region(&mut loaded.memory, rounded, 40, 10));
    assert!(
        loaded
            .memory
            .read_u32_be(rounded)
            .and_then(|ptr| loaded.memory.read_u16_be(ptr))
            .unwrap()
            > 10
    );
}

#[test]
fn text_calls_record_into_an_open_picture_and_respect_a_hidden_pen() {
    // PageMaker 7 draws the copied text with DrawText between OpenPicture and
    // ClosePicture, in a color port that shares the screen's pixels.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum When {
        Drawn,
        PenHidden,
        Recorded,
    }
    let run = |target: PpcImportDispatcherTarget, when: When, scale: u32| {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DrawText")).unwrap();
        let text = PPC_DATA_BASE + 0x1800;
        loaded.memory.add_region(text, vec![0; 64]);
        loaded.memory.write_bytes(text, b"\x02HH").unwrap();
        loaded.cpu.gpr[3] = 12;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TextSize);
        loaded.cpu.gpr[3] = 30;
        loaded.cpu.gpr[4] = 40;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveTo);
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        for v in 20..50 {
            for h in 25..80 {
                ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (h, v), 0);
            }
        }
        match when {
            When::Drawn => {}
            When::PenHidden => run_test_import(&mut loaded, PpcImportDispatcherTarget::HidePen),
            When::Recorded => {
                loaded.toolbox_startup.open_picture =
                    Some((1, PPC_MAIN_GWORLD, (0, 0, 60, 90), Vec::new()));
            }
        }
        let (r3, r4, r5, r6) = match target {
            PpcImportDispatcherTarget::DrawChar => (u32::from(b'H'), 0, 0, 0),
            PpcImportDispatcherTarget::DrawText => (text, 1, 2, 0),
            PpcImportDispatcherTarget::StdText => (2, text + 1, scale, 0x0001_0001),
            _ => (text, 0, 0, 0),
        };
        loaded.cpu.gpr[3..7].copy_from_slice(&[r3, r4, r5, r6]);
        run_test_import(&mut loaded, target);
        let inked = (20..50).any(|v| {
            (25..80).any(|h| ppc_quickdraw_read_pixel(&mut loaded.memory, front, (h, v)) != Some(0))
        });
        let open_picture = loaded.toolbox_startup.open_picture.take();
        let commands = open_picture.map(|(_, _, _, commands)| commands);
        (loaded.quickdraw_pen_h, inked, commands)
    };
    for target in [
        PpcImportDispatcherTarget::DrawChar,
        PpcImportDispatcherTarget::DrawText,
        PpcImportDispatcherTarget::DrawString,
        PpcImportDispatcherTarget::StdText,
    ] {
        let (pen, inked, _) = run(target, When::Drawn, 0x0001_0001);
        assert!(inked && pen > 30, "{target:?}");
        assert_eq!(
            run(target, When::PenHidden, 0x0001_0001),
            (pen, false, None),
            "{target:?}"
        );
        let expected: &[u8] = if target == PpcImportDispatcherTarget::DrawChar {
            &[0, 0x28, 0, 40, 0, 30, 1, b'H']
        } else {
            &[0, 0x28, 0, 40, 0, 30, 2, b'H', b'H', 0]
        };
        assert_eq!(
            run(target, When::Recorded, 0x0001_0001),
            (pen, false, Some(expected.to_vec())),
            "{target:?}"
        );
    }

    // Scaled text records its ratio and then restores the unit ratio.
    let std_text = PpcImportDispatcherTarget::StdText;
    let (pen, ..) = run(std_text, When::Drawn, 0x0002_0002);
    let mut expected = vec![0, 0x10, 0, 2, 0, 2, 0, 1, 0, 1];
    expected.extend([0, 0x28, 0, 40, 0, 30, 2, b'H', b'H', 0]);
    expected.extend([0, 0x10, 0, 1, 0, 1, 0, 1, 0, 1]);
    assert_eq!(
        run(std_text, When::Recorded, 0x0002_0002),
        (pen, false, Some(expected))
    );
}

#[test]
fn scaled_text_in_a_picture_replays_as_it_draws() {
    // Doubled on both axes or on one, then unscaled. Sizes above 96 have no
    // strike of their own, so 120 scales the 96-point one. srcXor (2) shows
    // columns that a narrowed run puts on the same pixel. SpaceExtra and
    // CharExtra amounts with a fraction add up within a run.
    const UNIT: u32 = 0x0001_0001;
    let std_text = PpcImportDispatcherTarget::StdText;
    let [open, close] = [
        PpcQuickDrawCompatibilityOperation::OpenPicture,
        PpcQuickDrawCompatibilityOperation::ClosePicture,
    ]
    .map(PpcImportDispatcherTarget::QuickDrawCompatibility);
    for (size, numer, mode, extra) in [
        (12, 0x0002_0002, 1, (0, 0)),
        (12, 0x0001_0002, 1, (0, 0)),
        (12, 0x0002_0001, 1, (0, 0)),
        (12, 0x0002_0001, 2, (0, 0)),
        (60, 0x0002_0002, 1, (0, 0)),
        (60, 0x0002_0001, 1, (0, 0)),
        (12, UNIT, 1, (4 << 16, 0)),
        (12, UNIT, 1, (0, 3 << 16)),
        (12, UNIT, 1, (0x0004_8000, 0x0001_8000)),
        (12, UNIT, 1, (-0x0001_8000, -0x0000_8000)),
        (12, 0x0002_0002, 1, (0x0004_8000, 0x0001_8000)),
        (12, 0x0001_0002, 1, (0x0004_8000, 0x0001_8000)),
        (12, 0x0002_0001, 2, (0x0004_8000, 0x0001_8000)),
        (60, 0x0002_0001, 1, (0x0004_8000, 0x0001_8000)),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"StdText")).unwrap();
        let text = PPC_DATA_BASE + 0x1800;
        let frame = text + 16;
        loaded.memory.add_region(text, vec![0; 64]);
        loaded.memory.write_bytes(text, b"H H").unwrap();
        ppc_write_rect(&mut loaded.memory, frame, 0, 0, 150, 420).unwrap();
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
        let run = |loaded: &mut PpcLoadedApp, calls: &[(PpcImportDispatcherTarget, [u32; 4])]| {
            for (target, args) in calls {
                loaded.cpu.gpr[3..7].copy_from_slice(args);
                run_test_import(loaded, *target);
            }
        };
        let set_text = |loaded: &mut PpcLoadedApp, font, size, mode, (space, ch): (i32, i32)| {
            run(
                loaded,
                &[
                    (PpcImportDispatcherTarget::TextFont, [font, 0, 0, 0]),
                    (PpcImportDispatcherTarget::TextSize, [size, 0, 0, 0]),
                    (PpcImportDispatcherTarget::TextMode, [mode, 0, 0, 0]),
                    (
                        PpcImportDispatcherTarget::SpaceExtra,
                        [space as u32, 0, 0, 0],
                    ),
                    (PpcImportDispatcherTarget::CharExtra, [ch as u32, 0, 0, 0]),
                ],
            );
        };
        let draw = |loaded: &mut PpcLoadedApp| {
            run(
                loaded,
                &[
                    (PpcImportDispatcherTarget::MoveTo, [10, 110, 0, 0]),
                    (std_text, [3, text, numer, UNIT]),
                    (std_text, [3, text, UNIT, UNIT]),
                ],
            );
        };
        let clear = |loaded: &mut PpcLoadedApp| {
            for v in 0..150 {
                for h in 0..420 {
                    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (h, v), 0);
                }
            }
        };
        let ink = |loaded: &mut PpcLoadedApp| {
            let mut ink = Vec::new();
            for v in 0..150 {
                for h in 0..420 {
                    if ppc_quickdraw_read_pixel(&mut loaded.memory, front, (h, v)) != Some(0) {
                        ink.push((v, h));
                    }
                }
            }
            ink
        };
        let replay = |loaded: &mut PpcLoadedApp, picture: &[u8]| {
            loaded.cpu.gpr[3] = 1;
            loaded.cpu.gpr[4] = frame;
            assert!(with_test_color_manager_clut!(
                loaded,
                |color_manager_clut| ppc_draw_picture_bytes(
                    &mut loaded.cpu,
                    &mut loaded.memory,
                    &loaded.process_file_system.vfs_resources,
                    &loaded.gworlds,
                    *loaded.current_gworld,
                    &loaded.screen_clut,
                    color_manager_clut,
                    picture,
                )
            ));
        };
        clear(&mut loaded);
        set_text(&mut loaded, 3, size, mode, extra);
        assert_eq!(
            PpcTextExtra::of_port(&mut loaded.memory, PPC_MAIN_GWORLD),
            PpcTextExtra {
                char_extra: (extra.1 / (size as i32 * 16)) as i16,
                space_extra: extra.0,
            }
        );
        draw(&mut loaded);
        let drawn = ink(&mut loaded);
        assert!(!drawn.is_empty());

        // The attributes may be set before the picture opens or while it is open.
        let mut pictures = Vec::new();
        for set_before in [true, false] {
            clear(&mut loaded);
            if !set_before {
                set_text(&mut loaded, 4, 9, 1, (2 << 16, 1 << 16));
            }
            loaded.cpu.gpr[3] = frame;
            run_test_import(&mut loaded, open);
            let handle = loaded.cpu.gpr[3];
            if !set_before {
                set_text(&mut loaded, 3, size, mode, extra);
            }
            draw(&mut loaded);
            run_test_import(&mut loaded, close);
            assert_eq!(ink(&mut loaded), []);
            let records = test_handle_records!(loaded);
            let picture = ppc_handle_bytes(&mut loaded.memory, &records, handle).unwrap();
            replay(&mut loaded, &picture);
            assert_eq!(
                ink(&mut loaded),
                drawn,
                "{size} {numer:08X} {mode} {extra:?}"
            );
            pictures.push(picture);
        }
        let picture = &pictures[0];

        // A clip region recorded first cuts stretched columns at its edges.
        let mut clipped = picture[..14].to_vec();
        clipped.extend([0, 1, 0, 10, 0, 95, 0, 13, 0, 104, 0, 30]);
        clipped.extend(&picture[14..]);
        clear(&mut loaded);
        replay(&mut loaded, &clipped);
        let mut inside = drawn;
        inside.retain(|(v, h)| (95..104).contains(v) && (13..30).contains(h));
        assert!(!inside.is_empty());
        let replayed = ink(&mut loaded);
        assert_eq!(replayed, inside, "{size} {numer:08X} {mode} {extra:?}");
    }
}

#[test]
fn a_picture_starts_with_the_text_attributes_and_colors_of_its_port() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"OpenPicture")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1800;
    let color = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 40, 40).unwrap();
    let red = PpcRgbColor {
        red: 0xDD6B,
        green: 0x08C2,
        blue: 0x06A2,
    };
    ppc_write_rgb_color(&mut loaded.memory, color, red).unwrap();
    for (target, r3) in [
        (PpcImportDispatcherTarget::TextFont, 4),
        (PpcImportDispatcherTarget::TextFace, 1),
        (PpcImportDispatcherTarget::TextMode, 2),
        (PpcImportDispatcherTarget::TextSize, 9),
        (PpcImportDispatcherTarget::SpaceExtra, 0x0004_8000),
        (PpcImportDispatcherTarget::CharExtra, 0xFFFF_0000),
        (PpcImportDispatcherTarget::RGBForeColor, color),
        (
            PpcImportDispatcherTarget::QuickDrawCompatibility(
                PpcQuickDrawCompatibilityOperation::OpenPicture,
            ),
            scratch,
        ),
    ] {
        loaded.cpu.gpr[3] = r3;
        run_test_import(&mut loaded, target);
    }
    let (_, _, _, commands) = loaded.toolbox_startup.open_picture.take().unwrap();
    let mut expected = vec![0, 3, 0, 4, 0, 4, 1, 0, 0, 5, 0, 2, 0, 0x0D, 0, 9];
    // CharExtra(-1.0) at 9 points is -455 in 4.12 pixels per point.
    expected.extend([0, 6, 0, 4, 0x80, 0, 0, 0x16, 0xFE, 0x39]);
    expected.extend([0, 0x1A, 0xDD, 0x6B, 0x08, 0xC2, 0x06, 0xA2]);
    assert_eq!(commands, expected);
}

#[test]
fn long_scaled_text_records_each_run_where_the_text_before_it_ends() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"StdText")).unwrap();
    let text = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(text, vec![b'i'; 1000]);
    // Stretched by 8/7, so most widths have a fraction to round.
    let (numer, denom) = (0x0001_0008, 0x0001_0007);
    let std_text = PpcImportDispatcherTarget::StdText;
    let mut record = |count: u32, h: i16, numer: u32, extra: u32| {
        let h = u32::from(h as u16);
        loaded.toolbox_startup.open_picture =
            Some((1, PPC_MAIN_GWORLD, (0, 0, 40, 40), Vec::new()));
        for (target, args) in [
            (PpcImportDispatcherTarget::TextFont, [3, 0, 0, 0]),
            (PpcImportDispatcherTarget::TextSize, [12, 0, 0, 0]),
            (PpcImportDispatcherTarget::CharExtra, [extra, 0, 0, 0]),
            (PpcImportDispatcherTarget::MoveTo, [h, 30, 0, 0]),
            (std_text, [count, text, numer, denom]),
        ] {
            loaded.cpu.gpr[3..7].copy_from_slice(&args);
            run_test_import(&mut loaded, target);
        }
        let (_, _, _, commands) = loaded.toolbox_startup.open_picture.take().unwrap();
        (loaded.quickdraw_pen_h, commands)
    };
    // TxFont, TxSize, ChExtra and TxRatio come first: 4 + 4 + 4 + 10 bytes. A
    // full run is 7 bytes of opcode, position and count, then its 255 bytes.
    for extra in [0, 0x6000] {
        let (_, commands) = record(1000, 10, numer, extra);
        for run in 0..4 {
            let at = 22 + run * 262;
            assert_eq!(&commands[at..at + 4], [0, 0x28, 0, 30]);
            let start = i16::from_be_bytes([commands[at + 4], commands[at + 5]]);
            let (pen_h, _) = record(run as u32 * 255, 10, numer, extra);
            assert_eq!(start, pen_h, "run {run} extra {extra:#x}");
        }
    }

    // A run may start more than 32767 pixels from the pen.
    let run_starts = |commands: &[u8]| -> Vec<i16> {
        let runs = commands[22..].chunks(262);
        runs.filter(|run| run.len() > 6 && run[..2] == [0, 0x28])
            .map(|run| i16::from_be_bytes([run[4], run[5]]))
            .collect()
    };
    let (_, commands) = record(1000, i16::MIN, 0x0001_0078, 0);
    let starts = run_starts(&commands);
    assert_eq!(starts.len(), 4);
    let gap = i32::from(starts[1]) - i32::from(starts[0]);
    assert!(gap * 3 > i32::from(i16::MAX), "gap {gap}");
    assert!((i32::from(starts[3]) - i32::from(starts[0]) - gap * 3).abs() <= 3);
}

#[test]
fn powerpc_openpicture_records_and_replays_dynamic_commands() {
    // Imaging With QuickDraw (1994), pp. 7-39--7-45: commands issued
    // between OpenPicture and ClosePicture are hidden, retained, and replayed.
    let pef = synthetic_pef_with_import(b"OpenPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1800;
    let frame = scratch;
    let color = scratch + 8;
    let text = scratch + 16;
    let destination = scratch + 32;
    loaded.memory.add_region(scratch, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, frame, 0, 0, 40, 40).unwrap();
    ppc_write_rgb_color(
        &mut loaded.memory,
        color,
        PpcRgbColor {
            red: 0xEEEE,
            green: 0x7777,
            blue: 0x1111,
        },
    )
    .unwrap();
    loaded.memory.write_bytes(text, b"\x04PICT").unwrap();
    ppc_write_rect(&mut loaded.memory, destination, 50, 50, 90, 90).unwrap();
    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, *loaded.current_gworld)
            .unwrap();
    let before = ppc_quickdraw_read_pixel(
        &mut loaded.memory,
        surface.front_buffer,
        surface.local_point((20, 20)),
    );

    loaded.cpu.gpr[3] = frame;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::OpenPicture,
        ),
    );
    let handle = loaded.cpu.gpr[3];
    assert_ne!(handle, 0);
    loaded.cpu.gpr[3] = color;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RGBForeColor);
    loaded.cpu.gpr[3] = frame;
    loaded.cpu.gpr[4] = 10;
    loaded.cpu.gpr[5] = 10;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRoundRect);
    loaded.cpu.gpr[3] = frame;
    loaded.cpu.gpr[4] = 10;
    loaded.cpu.gpr[5] = 10;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FrameRoundRect);
    loaded.cpu.gpr[3] = 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TextFont);
    loaded.cpu.gpr[3] = 9;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TextSize);
    loaded.cpu.gpr[3] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TextFace);
    loaded.cpu.gpr[3] = 6;
    loaded.cpu.gpr[4] = 25;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveTo);
    loaded.cpu.gpr[3] = text;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawString);
    assert_eq!(
        ppc_quickdraw_read_pixel(
            &mut loaded.memory,
            surface.front_buffer,
            surface.local_point((20, 20)),
        ),
        before,
        "recording must not paint into the live port"
    );

    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::ClosePicture,
        ),
    );
    let picture =
        ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle).unwrap();
    for opcode in [[0x00, 0x41], [0x00, 0x40], [0x00, 0x28]] {
        assert!(picture.windows(2).any(|word| word == opcode));
    }
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = destination;
    assert!(with_test_color_manager_clut!(
        loaded,
        |color_manager_clut| ppc_draw_picture(
            &mut loaded.cpu,
            &mut loaded.memory,
            &test_handle_records!(loaded),
            &loaded.process_file_system.vfs_resources,
            &loaded.gworlds,
            *loaded.current_gworld,
            &loaded.screen_clut,
            color_manager_clut,
        )
    ));
    assert_ne!(
        ppc_quickdraw_read_pixel(
            &mut loaded.memory,
            surface.front_buffer,
            surface.local_point((70, 70)),
        ),
        before
    );
}

#[test]
fn hle_import_runner_handles_rect_rgn() {
    let pef = synthetic_pef_with_import(b"RectRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rgn_ptr = PPC_DATA_BASE + 0x1000;
    let rgn_handle = PPC_DATA_BASE + 0x1100;
    let rect_ptr = PPC_DATA_BASE + 0x1200;
    loaded.memory.add_region(rgn_ptr, vec![0; 10]);
    loaded.memory.add_region(rgn_handle, vec![0; 4]);
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    loaded.memory.write_u32_be(rgn_handle, rgn_ptr).unwrap();
    ppc_write_rect(&mut loaded.memory, rect_ptr, 3, 4, 30, 40).unwrap();
    loaded.cpu.gpr[3] = rgn_handle;
    loaded.cpu.gpr[4] = rect_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(rgn_ptr), Some(10));
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle),
        Some((3, 4, 30, 40))
    );
}

#[test]
fn hle_import_runner_equal_rgn_compares_complete_shape_and_empty_regions() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "EqualRgn"),
        PpcImportDispatcherTarget::EqualRgn,
    );
    let pef = synthetic_pef_with_import(b"EqualRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    let first_ptr = PPC_DATA_BASE + 0x1000;
    let first_handle = PPC_DATA_BASE + 0x1100;
    let second_ptr = PPC_DATA_BASE + 0x1200;
    let second_handle = PPC_DATA_BASE + 0x1300;
    let region = [0, 16, 0, 1, 0, 2, 0, 20, 0, 30, 0, 3, 0, 10, 0x7f, 0xff];
    loaded.memory.add_region(first_ptr, region.to_vec());
    loaded.memory.add_region(second_ptr, region.to_vec());
    loaded.memory.add_region(first_handle, vec![0; 4]);
    loaded.memory.add_region(second_handle, vec![0; 4]);
    loaded.memory.write_u32_be(first_handle, first_ptr).unwrap();
    loaded.memory.write_u32_be(second_handle, second_ptr).unwrap();

    loaded.memory.write_u16_be(first_ptr, 10).unwrap();
    loaded.memory.write_u16_be(second_ptr, 10).unwrap();
    loaded.cpu.gpr[3] = first_handle;
    loaded.cpu.gpr[4] = second_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EqualRgn);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.memory.write_u16_be(first_ptr, 16).unwrap();
    loaded.memory.write_u16_be(second_ptr, 16).unwrap();
    loaded.cpu.gpr[3] = first_handle;
    loaded.cpu.gpr[4] = second_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EqualRgn);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.memory.write_u16_be(second_ptr + 12, 12).unwrap();
    loaded.cpu.gpr[3] = first_handle;
    loaded.cpu.gpr[4] = second_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EqualRgn);
    assert_eq!(loaded.cpu.gpr[3], 0, "matching bounds do not imply equal shapes");

    loaded.memory.write_u16_be(first_ptr, 10).unwrap();
    loaded.memory.write_u16_be(second_ptr, 10).unwrap();
    ppc_write_rect(&mut loaded.memory, first_ptr + 2, 0, 0, 0, 0).unwrap();
    ppc_write_rect(&mut loaded.memory, second_ptr + 2, 5, 4, 5, 9).unwrap();
    loaded.cpu.gpr[3] = first_handle;
    loaded.cpu.gpr[4] = second_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EqualRgn);
    assert_eq!(loaded.cpu.gpr[3], 1, "any two empty regions are equal");
}

#[test]
fn hle_import_runner_copies_complete_region_storage() {
    let pef = synthetic_pef_with_import(b"NewRgn");
    let mut loaded = load_pef_application(&pef).unwrap();

    loaded.run_with_hle_imports(64);
    let src_rgn = loaded.cpu.gpr[3];
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.run_with_hle_imports(64);
    let dst_rgn = loaded.cpu.gpr[3];

    assert_eq!(
        ppc_set_handle_size(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            src_rgn,
            16,
        ),
        PPC_NO_ERR
    );
    let src_ptr = loaded.memory.read_u32_be(src_rgn).unwrap();
    let region = [0, 16, 0, 1, 0, 2, 0, 20, 0, 30, 0, 3, 0, 10, 0x7f, 0xff];
    for (offset, byte) in region.into_iter().enumerate() {
        loaded
            .memory
            .write_u8(src_ptr + offset as u32, byte)
            .unwrap();
    }

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::CopyRgn;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = src_rgn;
    loaded.cpu.gpr[4] = dst_rgn;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    let dst_ptr = loaded.memory.read_u32_be(dst_rgn).unwrap();
    assert_ne!(src_ptr, dst_ptr);
    let copied = (0..16)
        .map(|offset| loaded.memory.read_u8(dst_ptr + offset).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(copied, region);

    loaded.memory.write_u8(src_ptr + 10, 0xaa).unwrap();
    assert_eq!(loaded.memory.read_u8(dst_ptr + 10), Some(0));
}

#[test]
fn hle_import_runner_unions_disjoint_rectangles_as_complex_region() {
    let pef = synthetic_pef_with_import(b"NewRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut regions = Vec::new();
    for _ in 0..3 {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.run_with_hle_imports(64);
        regions.push(loaded.cpu.gpr[3]);
    }
    ppc_write_rgn_bbox(&mut loaded.memory, regions[0], 0, 0, 2, 2).unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, regions[1], 0, 3, 2, 5).unwrap();

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UnionRgn;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = regions[0];
    loaded.cpu.gpr[4] = regions[1];
    loaded.cpu.gpr[5] = regions[2];
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    let storage = ppc_region_storage(&mut loaded.memory, regions[2]).unwrap();
    assert!(storage.len() > 10);
    assert_eq!(ppc_region_storage_bbox(&storage), Some((0, 0, 2, 5)));
    assert_eq!(
        ppc_region_rows_for_band(&storage, 0, 2),
        Some(vec![vec![0, 2, 3, 5], vec![0, 2, 3, 5]])
    );
}

#[test]
fn hle_import_runner_draws_quickdraw_color_rects_into_current_gworld() {
    let pef = synthetic_pef_with_import(b"ForeColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let color_ptr = scratch;
    let rect_ptr = scratch + 8;
    loaded.memory.add_region(scratch, vec![0; 32]);

    loaded.cpu.gpr[3] = 205; // redColor
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_fore_color, ppc_legacy_qd_color_to_rgb(205));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetForeColor;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_read_rgb_color(&mut loaded.memory, color_ptr),
        Some(ppc_legacy_qd_color_to_rgb(205))
    );

    let green = PpcRgbColor {
        red: 0,
        green: 0xffff,
        blue: 0,
    };
    ppc_write_rgb_color(&mut loaded.memory, color_ptr, green).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RGBForeColor;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_fore_color, green);

    ppc_write_rect(&mut loaded.memory, rect_ptr, 1, 2, 4, 5).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::PaintRect;
    loaded.cpu.gpr[3] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(green)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (4, 3)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(green)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 1)),
        Some(0)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::BackColor;
    loaded.cpu.gpr[3] = 409; // blueColor
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_back_color, ppc_legacy_qd_color_to_rgb(409));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetBackColor;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_read_rgb_color(&mut loaded.memory, color_ptr),
        Some(ppc_legacy_qd_color_to_rgb(409))
    );

    let cyan = PpcRgbColor {
        red: 0,
        green: 0xffff,
        blue: 0xffff,
    };
    ppc_write_rgb_color(&mut loaded.memory, color_ptr, cyan).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RGBBackColor;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_back_color, cyan);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetBackColor;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_read_rgb_color(&mut loaded.memory, color_ptr),
        Some(cyan)
    );

    ppc_write_rect(&mut loaded.memory, rect_ptr, 2, 3, 5, 6).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::EraseRect;
    loaded.cpu.gpr[3] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 2)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(cyan)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(green)))
    );

    let red = PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    };
    ppc_write_rgb_color(&mut loaded.memory, color_ptr, red).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RGBForeColor;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);

    ppc_write_rect(&mut loaded.memory, rect_ptr, 6, 6, 9, 9).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FrameRect;
    loaded.cpu.gpr[3] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (6, 6)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(red)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (8, 8)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(red)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (7, 7)),
        Some(0)
    );
}

#[test]
fn hle_import_runner_restores_quickdraw_colors_when_switching_ports() {
    let pef = synthetic_pef_with_import(b"ForeColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let offscreen_port = PPC_DATA_BASE + 0x1000;
    loaded
        .memory
        .add_region(offscreen_port, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
    loaded
        .memory
        .write_u16_be(offscreen_port + 6, 0xc000)
        .unwrap();
    ppc_write_rgb_color(
        &mut loaded.memory,
        offscreen_port + PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET,
        PPC_RGB_BLACK,
    )
    .unwrap();
    ppc_write_rgb_color(
        &mut loaded.memory,
        offscreen_port + PPC_CGRAF_PORT_RGB_BK_COLOR_OFFSET,
        PPC_RGB_WHITE,
    )
    .unwrap();

    let red = ppc_legacy_qd_color_to_rgb(205);
    loaded.cpu.gpr[3] = 205;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quickdraw_fore_color, red);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetPort;
    loaded.cpu.gpr[3] = offscreen_port;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quickdraw_fore_color, PPC_RGB_BLACK);

    let green = ppc_legacy_qd_color_to_rgb(341);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ForeColor;
    loaded.cpu.gpr[3] = 341;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quickdraw_fore_color, green);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetPort;
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quickdraw_fore_color, red);
    assert_eq!(
        ppc_read_rgb_color(
            &mut loaded.memory,
            offscreen_port + PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET,
        ),
        Some(green)
    );
}

#[test]
fn hle_import_runner_erases_oval_with_the_background_color() {
    let pef = synthetic_pef_with_import(b"EraseOval");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 10, 20, 20, 30).unwrap();
    let cyan = PpcRgbColor {
        red: 0,
        green: 0xffff,
        blue: 0xffff,
    };
    loaded.quickdraw_back_color = cyan;
    loaded.cpu.gpr[3] = rect_ptr;
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, *loaded.current_gworld).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (25, 15)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(cyan)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20, 10)),
        Some(0)
    );
}

#[test]
fn hle_import_runner_inverts_quickdraw_rect_pixels() {
    let pef = synthetic_pef_with_import(b"InvertRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 1, 2, 4, 5).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, *loaded.current_gworld).unwrap();
    assert_eq!(front.depth, 8);
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (2, 1),
        0x12,
    ));
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (1, 1),
        0x34,
    ));
    loaded.cpu.gpr[3] = rect_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(0xed)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 1)),
        Some(0x34)
    );
}

#[test]
fn hle_import_runner_inverts_one_bit_bitmap_before_region_conversion() {
    let pef = synthetic_pef_with_import(b"InvertRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 0, 0, 1, 8).unwrap();

    let port = PPC_HEAP_BASE + 0x1000;
    let pixels = PPC_HEAP_BASE + 0x2000;
    loaded.memory.add_region(port, vec![0; 0x80]);
    loaded.memory.add_region(pixels, vec![0b1011_0000]);
    loaded.memory.write_u32_be(port + 2, pixels).unwrap();
    loaded.memory.write_u16_be(port + 6, 1).unwrap();
    ppc_write_rect(&mut loaded.memory, port + 8, 0, 0, 1, 8).unwrap();
    ppc_write_rect(&mut loaded.memory, port + 16, 0, 0, 1, 8).unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pixels,
        gdevice: PPC_MAIN_GDEVICE,
        width: 8,
        height: 1,
        depth: 1,
        row_bytes: 1,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = port);
    loaded.cpu.gpr[3] = rect_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u8(pixels), Some(0b0100_1111));

    let region = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::BitMapToRegion;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = region;
    loaded.cpu.gpr[4] = port + 2;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, region),
        Some((0, 1, 1, 8))
    );
    let storage = ppc_region_storage(&mut loaded.memory, region).unwrap();
    assert_eq!(
        ppc_region_rows_for_band(&storage, 0, 1),
        Some(vec![vec![1, 2, 4, 8]])
    );
    assert!(ppc_point_in_region_storage(&storage, 0, 1));
    assert!(!ppc_point_in_region_storage(&storage, 0, 0));
}

#[test]
fn hle_import_runner_inverts_only_pixels_inside_quickdraw_region() {
    let pef = synthetic_pef_with_import(b"InvertRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let region = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, region, 1, 2, 4, 5).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, *loaded.current_gworld).unwrap();
    assert_eq!(front.depth, 8);
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (2, 1),
        0x12,
    ));
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (1, 1),
        0x34,
    ));
    loaded.cpu.gpr[3] = region;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(0xed)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 1)),
        Some(0x34)
    );
}

#[test]
fn quickdraw_uses_the_live_pixmap_coordinate_origin_and_color_table() {
    let pef = synthetic_pef_with_import(b"PaintRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let port = scratch;
    let pixmap_handle = scratch + 0x100;
    let pixmap = scratch + 0x200;
    let stale_pixels = scratch + 0x300;
    let live_pixels = scratch + 0x400;
    let rect = scratch + 0x500;
    let ctable_handle = scratch + 0x520;
    let ctable = scratch + 0x540;
    loaded.memory.add_region(scratch, vec![0; 0x600]);
    loaded.memory.write_u32_be(port + 2, pixmap_handle).unwrap();
    loaded.memory.write_u16_be(port + 6, 0xc000).unwrap();
    loaded.memory.write_u32_be(pixmap_handle, pixmap).unwrap();
    ppc_write_pixmap(
        &mut loaded.memory,
        pixmap,
        live_pixels,
        4,
        320,
        100,
        323,
        104,
        8,
    )
    .unwrap();
    loaded
        .memory
        .write_u32_be(pixmap + 42, ctable_handle)
        .unwrap();
    loaded.memory.write_u32_be(ctable_handle, ctable).unwrap();
    loaded.memory.write_u16_be(ctable + 4, 0).unwrap();
    loaded.memory.write_u16_be(ctable + 6, 0).unwrap();
    loaded.memory.write_u16_be(ctable + 8, 77).unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle,
        pixmap,
        base_addr: stale_pixels,
        gdevice: PPC_MAIN_GDEVICE,
        width: 4,
        height: 3,
        depth: 8,
        row_bytes: 4,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = port);
    loaded.quickdraw_fore_color = PpcRgbColor {
        red: 0x1234,
        green: 0x5678,
        blue: 0x9abc,
    };
    let [red, green, blue] =
        ppc_rgb555_to_rgb16(ppc_rgb_color_to_rgb555(loaded.quickdraw_fore_color));
    loaded.memory.write_u16_be(ctable + 10, red).unwrap();
    loaded.memory.write_u16_be(ctable + 12, green).unwrap();
    loaded.memory.write_u16_be(ctable + 14, blue).unwrap();
    // Imaging With QuickDraw (1994), pp. 2-9 and 2-45--2-46: the
    // PixMap boundary rectangle defines the port's local coordinate
    // system, so these coordinates address the first two rows and
    // columns even though neither coordinate begins at zero.
    ppc_write_rect(&mut loaded.memory, rect, 320, 100, 322, 102).unwrap();
    loaded.cpu.gpr[3] = rect;

    let live =
        ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, port).unwrap();
    assert_eq!(live.base_addr, live_pixels);
    assert_eq!((live.width, live.height, live.depth), (4, 3, 8));

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_ne!(ppc_rgb_color_to_8bpp_index(loaded.quickdraw_fore_color), 77);
    assert_eq!(loaded.memory.read_u8(live_pixels), Some(77));
    assert_eq!(loaded.memory.read_u8(live_pixels + 5), Some(77));
    assert_eq!(loaded.memory.read_u8(stale_pixels), Some(0));
}

#[test]
fn onscreen_color_port_keeps_its_logical_pm_table_during_a_hardware_fade() {
    let pef = synthetic_pef_with_import(b"PaintRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let port = scratch;
    let pixmap_handle = scratch + 0x100;
    let pixmap = scratch + 0x200;
    let private_ctable_handle = scratch + 0x300;
    let private_ctable = scratch + 0x400;
    loaded.memory.add_region(scratch, vec![0; 0x1000]);
    loaded.memory.write_u32_be(port + 2, pixmap_handle).unwrap();
    loaded.memory.write_u16_be(port + 6, 0xc000).unwrap();
    loaded.memory.write_u32_be(pixmap_handle, pixmap).unwrap();
    ppc_write_pixmap(
        &mut loaded.memory,
        pixmap,
        PPC_MAIN_SCREEN_BASE,
        ppc_main_screen_row_bytes(),
        0,
        0,
        ppc_main_screen_height() as i16,
        ppc_main_screen_width() as i16,
        8,
    )
    .unwrap();
    loaded
        .memory
        .write_u32_be(pixmap + 42, private_ctable_handle)
        .unwrap();
    loaded
        .memory
        .write_u32_be(private_ctable_handle, private_ctable)
        .unwrap();
    loaded.memory.write_u16_be(private_ctable + 6, 0).unwrap();
    loaded.memory.write_u16_be(private_ctable + 8, 42).unwrap();
    loaded
        .memory
        .write_u16_be(private_ctable + 10, 0x4444)
        .unwrap();
    loaded
        .memory
        .write_u16_be(private_ctable + 12, 0x5555)
        .unwrap();
    loaded
        .memory
        .write_u16_be(private_ctable + 14, 0x6666)
        .unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle,
        pixmap,
        base_addr: PPC_MAIN_SCREEN_BASE,
        gdevice: PPC_MAIN_GDEVICE,
        width: ppc_main_screen_width(),
        height: ppc_main_screen_height(),
        depth: 8,
        row_bytes: ppc_main_screen_row_bytes(),
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    let screen_clut = [[0; 3]; 256];
    let color_manager_clut = [[0; 3]; 256];

    let clut = ppc_live_gworld_clut(
        &mut loaded.memory,
        &loaded.gworlds,
        port,
        &screen_clut,
        &color_manager_clut,
    );

    assert_eq!(clut[42], [0x4444, 0x5555, 0x6666]);
}

#[test]
fn hle_import_runner_draws_quickdraw_primitives_into_8bpp_current_gworld() {
    let pef = synthetic_pef_with_import(b"PaintRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let port = scratch;
    let rect_ptr = scratch + 0x100;
    let string_ptr = scratch + 0x120;
    let pixels = scratch + 0x200;
    loaded.memory.add_region(scratch, vec![0; 0x400]);
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pixels,
        gdevice: PPC_MAIN_GDEVICE,
        width: 16,
        height: 16,
        depth: 8,
        row_bytes: 16,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = port);
    // NewGWorld makes a colour port (version bits at +6).
    loaded.memory.write_u16_be(port + 6, 0xc000).unwrap();
    loaded
        .memory
        .write_u16_be(port + PPC_CGRAF_PORT_PN_SIZE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u16_be(port + PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2, 1)
        .unwrap();
    let red = PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    };
    loaded.quickdraw_fore_color = red;
    let red_index = ppc_rgb_color_to_8bpp_index(red);
    let pixel_addr = |x: u32, y: u32| pixels + y * 16 + x;

    ppc_write_rect(&mut loaded.memory, rect_ptr, 2, 3, 5, 7).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u8(pixel_addr(3, 2)), Some(red_index));
    assert_eq!(loaded.memory.read_u8(pixel_addr(6, 4)), Some(red_index));
    assert_eq!(loaded.memory.read_u8(pixel_addr(2, 2)), Some(0));

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FrameRect;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    ppc_write_rect(&mut loaded.memory, rect_ptr, 8, 8, 12, 12).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u8(pixel_addr(8, 8)), Some(red_index));
    assert_eq!(loaded.memory.read_u8(pixel_addr(11, 11)), Some(red_index));
    assert_eq!(loaded.memory.read_u8(pixel_addr(9, 9)), Some(0));

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::MoveTo;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 14;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LineTo;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 4;
    loaded.cpu.gpr[4] = 14;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    for x in 1..=4 {
        assert_eq!(loaded.memory.read_u8(pixel_addr(x, 14)), Some(red_index));
    }

    loaded.memory.write_u8(string_ptr, 1).unwrap();
    loaded.memory.write_u8(string_ptr + 1, b'H').unwrap();
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::MoveTo;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = 10;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawString;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = string_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let (glyph, data) =
        get_glyph(PPC_QD_TEXT_FONT_DEFAULT, loaded.quickdraw_text_size, 'H').unwrap();
    let mut covered = false;
    for row in 0..glyph.height as usize {
        for col in 0..glyph.width as usize {
            let index = glyph.data_offset + row * glyph.width as usize + col;
            if index < data.len() && data[index] >= 128 {
                let x = 2 + i32::from(glyph.origin_x) + col as i32;
                let y = 10 + i32::from(glyph.origin_y) + row as i32;
                if x >= 0
                    && y >= 0
                    && x < 16
                    && y < 16
                    && loaded.memory.read_u8(pixel_addr(x as u32, y as u32)) == Some(red_index)
                {
                    covered = true;
                }
            }
        }
    }
    assert!(covered, "8bpp DrawString should write covered glyph pixels");
}

#[test]
fn hle_import_runner_does_not_cross_short_two_bit_pixmap_rows() {
    let pef = synthetic_pef_with_import(b"FillRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1c00;
    let port = scratch;
    let pixmap_handle = scratch + 0x100;
    let pixmap = scratch + 0x120;
    let rect = scratch + 0x180;
    let pixels = scratch + 0x200;
    loaded.memory.add_region(scratch, vec![0; 0x300]);
    ppc_write_gworld_port(&mut loaded.memory, port, pixmap_handle, 0, 0, 2, 8).unwrap();
    loaded.memory.write_u32_be(pixmap_handle, pixmap).unwrap();
    ppc_write_pixmap(&mut loaded.memory, pixmap, pixels, 1, 0, 0, 2, 8, 2).unwrap();
    loaded.memory.write_bytes(pixels, &[0x55, 0xa5]).unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle,
        pixmap,
        base_addr: pixels,
        gdevice: PPC_MAIN_GDEVICE,
        width: 8,
        height: 2,
        depth: 2,
        row_bytes: 1,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = port);
    loaded.quickdraw_fore_indices.insert(port, 2);
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 1, 8).unwrap();
    loaded.memory.write_bytes(rect + 8, &[0xff; 8]).unwrap();
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = rect + 8;

    assert!(ppc_read_pixmap_bits(&mut loaded.memory, pixmap).is_none());
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillRect);

    assert_eq!(loaded.memory.read_u8(pixels), Some(0xaa));
    assert_eq!(loaded.memory.read_u8(pixels + 1), Some(0xa5));
}

#[test]
fn hle_import_runner_draws_representative_quickdraw_primitives_into_2bpp_gworld() {
    const WIDTH: u32 = 9;
    const HEIGHT: u32 = 32;
    const ROW_BYTES: u32 = 4;

    let pef = synthetic_pef_with_import(b"PaintRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1800;
    let port = scratch;
    let rect_ptr = scratch + 0x100;
    let string_ptr = scratch + 0x120;
    let pixels = scratch + 0x200;
    loaded.memory.add_region(scratch, vec![0; 0x400]);
    loaded
        .memory
        .write_bytes(pixels, &vec![0x55; (ROW_BYTES * HEIGHT) as usize])
        .unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pixels,
        gdevice: PPC_MAIN_GDEVICE,
        width: WIDTH,
        height: HEIGHT,
        depth: 2,
        row_bytes: ROW_BYTES,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = port);
    // NewGWorld makes a colour port (version bits at +6).
    loaded.memory.write_u16_be(port + 6, 0xc000).unwrap();
    loaded
        .memory
        .write_u16_be(port + PPC_CGRAF_PORT_PN_SIZE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u16_be(port + PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2, 1)
        .unwrap();
    loaded.quickdraw_fore_color = PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    };
    loaded.quickdraw_fore_indices.insert(port, 2);
    loaded.quickdraw_text_size = 12;
    loaded.quickdraw_text_mode = PPC_QD_TEXT_MODE_SRC_OR;
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, port).unwrap();

    // Start each field at index 1. PaintRect begins at odd x=1 and must
    // replace only x=1..2 within the first packed byte.
    ppc_write_rect(&mut loaded.memory, rect_ptr, 0, 1, 1, 3).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
    assert_eq!(loaded.memory.read_u8(pixels), Some(0x69));
    assert_eq!(loaded.memory.read_u8(pixels + 1), Some(0x55));

    // FillRect begins at odd x=5 and spans the remaining fields of its
    // byte without changing the adjacent x=4 field.
    ppc_write_rect(&mut loaded.memory, rect_ptr, 1, 5, 2, 8).unwrap();
    loaded.memory.write_bytes(rect_ptr + 8, &[0xff; 8]).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = rect_ptr + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillRect);
    assert_eq!(loaded.memory.read_u8(pixels + ROW_BYTES), Some(0x55));
    assert_eq!(loaded.memory.read_u8(pixels + ROW_BYTES + 1), Some(0x6a));

    // Inverting index 1 at odd x=1..2 produces index 2 while retaining
    // both neighbouring fields.
    ppc_write_rect(&mut loaded.memory, rect_ptr, 2, 1, 3, 3).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvertRect);
    assert_eq!(loaded.memory.read_u8(pixels + 2 * ROW_BYTES), Some(0x69));

    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveTo);
    loaded.cpu.gpr[3] = 6;
    loaded.cpu.gpr[4] = 3;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LineTo);
    assert_eq!(loaded.memory.read_u8(pixels + 3 * ROW_BYTES), Some(0x6a));
    assert_eq!(
        loaded.memory.read_u8(pixels + 3 * ROW_BYTES + 1),
        Some(0xa9)
    );

    let first_covered_glyph_pixel = |ch: char| {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, 12, ch).unwrap();
        for row in 0..glyph.height as usize {
            for col in 0..glyph.width as usize {
                let index = glyph.data_offset + row * glyph.width as usize + col;
                if index < data.len() && data[index] >= 128 {
                    return (
                        i32::from(glyph.origin_x) + col as i32,
                        i32::from(glyph.origin_y) + row as i32,
                    );
                }
            }
        }
        panic!("glyph should contain at least one covered pixel");
    };
    let (glyph_dx, glyph_dy) = first_covered_glyph_pixel('H');

    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 16;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveTo);
    loaded.cpu.gpr[3] = b'H' as u32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawChar);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1 + glyph_dx, 16 + glyph_dy)),
        Some(2),
        "DrawChar must reach the packed 2bpp destination"
    );

    loaded.memory.write_u8(string_ptr, 1).unwrap();
    loaded.memory.write_u8(string_ptr + 1, b'H').unwrap();
    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 30;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveTo);
    loaded.cpu.gpr[3] = string_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawString);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1 + glyph_dx, 30 + glyph_dy)),
        Some(2),
        "DrawString must reach the packed 2bpp destination"
    );

    // Width 9 consumes only the high field of byte 2. Every operation
    // above must preserve its low six tail bits, the fourth padding byte,
    // and the x=0 neighbour on each touched scanline.
    for y in 0..HEIGHT {
        let row = pixels + y * ROW_BYTES;
        assert_eq!(loaded.memory.read_u8(row + 2).unwrap() & 0x3f, 0x15);
        assert_eq!(loaded.memory.read_u8(row + 3), Some(0x55));
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, y as i32)),
            Some(1),
            "left neighbour changed on row {y}"
        );
    }
}

#[test]
fn hle_import_runner_round_trips_quickdraw_pen_state() {
    let pef = synthetic_pef_with_import(b"GetPenState");
    let mut loaded = load_pef_application(&pef).unwrap();
    // A basic GrafPort stores PenState contiguously.
    loaded.memory.write_u16_be(PPC_MAIN_GWORLD + 6, 0).unwrap();
    let state_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(state_ptr, vec![0; 18]);
    let expected = [
        0x00, 0x0a, 0x00, 0x14, 0x00, 0x02, 0x00, 0x03, 0x00, 0x08, 0xaa, 0x55, 0xaa, 0x55,
        0xaa, 0x55, 0xaa, 0x55,
    ];
    loaded
        .memory
        .write_bytes(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_PN_LOC_OFFSET, &expected)
        .unwrap();
    loaded.cpu.gpr[3] = state_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, state_ptr, 18),
        Some(expected.to_vec())
    );

    let replacement = [
        0x00, 0x1e, 0x00, 0x28, 0x00, 0x04, 0x00, 0x05, 0x00, 0x09, 0xff, 0x00, 0xff, 0x00,
        0xff, 0x00, 0xff, 0x00,
    ];
    loaded.memory.write_bytes(state_ptr, &replacement).unwrap();
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetPenState;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_memory_read_bytes(
            &mut loaded.memory,
            PPC_MAIN_GWORLD + PPC_CGRAF_PORT_PN_LOC_OFFSET,
            18,
        ),
        Some(replacement.to_vec())
    );
}

fn run_pen_pat(loaded: &mut PpcLoadedApp, pattern_ptr: u32) {
    loaded.cpu.gpr[3] = pattern_ptr;
    run_test_import(
        loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::PenPat,
        ),
    );
}

#[test]
fn pen_pattern_belongs_to_the_port_that_set_it() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PaintRect")).unwrap();
    let scratch = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(scratch, vec![0; 0x400]);
    let clear = scratch; // an all-zero pattern paints the background
    let rect = scratch + 0x10;
    loaded.memory.write_u16_be(rect + 4, 2).unwrap();
    loaded.memory.write_u16_be(rect + 6, 2).unwrap();
    let state = scratch + 0x20;
    // A second colour port with no pen PixPat yet.
    let other = scratch + 0x100;
    loaded.memory.write_u16_be(other + 6, 0xc000).unwrap();
    let main = PPC_MAIN_GWORLD;
    assert_eq!(
        loaded.memory.read_u16_be(main + 6).map(|v| v & 0xc000),
        Some(0xc000)
    );
    let front = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, main)
        .unwrap()
        .front_buffer;

    // PenPat in the other port...
    loaded.cpu.gpr[3] = other;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    run_pen_pat(&mut loaded, clear);
    assert_eq!(ppc_port_pen_pattern(&mut loaded.memory, other), [0; 8]);
    // ...leaves the main port's pen black, so PaintRect there paints black.
    loaded.cpu.gpr[3] = main;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    loaded.cpu.gpr[3] = state;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPenState);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, state + 10, 8),
        Some(vec![0xff; 8])
    );
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 1)),
        Some(255)
    );
    // The other port still has its own pattern when selected again.
    loaded.cpu.gpr[3] = other;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    loaded.cpu.gpr[3] = state;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPenState);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, state + 10, 8),
        Some(vec![0; 8])
    );
}

#[test]
fn pen_patterns_reuse_the_ports_own_pixpat_and_leave_a_callers_alone() {
    let (mut loaded, port, state_ptr, caller) = color_port_pen_state_fixture();
    let scratch = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(scratch, vec![0x11; 8]);
    loaded.memory.add_region(scratch + 8, vec![0x22; 8]);
    run_pen_pat(&mut loaded, scratch);
    let own = loaded.memory.read_u32_be(port + 58).unwrap();
    assert!(own != 0 && own != caller);
    assert_eq!(ppc_port_pen_pattern(&mut loaded.memory, port), [0x11; 8]);
    // Later patterns, from PenPat or SetPenState, rewrite the same PixPat.
    run_pen_pat(&mut loaded, scratch + 8);
    assert_eq!(loaded.memory.read_u32_be(port + 58), Some(own));
    loaded
        .memory
        .write_bytes(
            state_ptr,
            &[0, 1, 0, 2, 0, 1, 0, 1, 0, 8, 9, 9, 9, 9, 9, 9, 9, 9],
        )
        .unwrap();
    loaded.cpu.gpr[3] = state_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPenState);
    assert_eq!(loaded.memory.read_u32_be(port + 58), Some(own));
    assert_eq!(ppc_port_pen_pattern(&mut loaded.memory, port), [9; 8]);
    // After a caller's PixPat, PenPat goes back to the port's own one and
    // leaves the caller's pattern as it was.
    loaded.cpu.gpr[3] = caller;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PenPixPat);
    run_pen_pat(&mut loaded, scratch);
    assert_eq!(loaded.memory.read_u32_be(port + 58), Some(own));
    let caller_record = loaded.memory.read_u32_be(caller).unwrap();
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, caller_record + 20, 8),
        Some(vec![0x33; 8])
    );
}

#[test]
fn close_cport_releases_its_owned_pen_pattern() {
    let (mut loaded, _, state, caller) = color_port_pen_state_fixture();
    let port = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(port, vec![0; 256]);
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenCPort);
    run_pen_pat(&mut loaded, state);
    let owned = loaded.memory.read_u32_be(port + 58).unwrap();
    assert_ne!(owned, caller);
    assert_ne!(owned, 0);
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CloseCPort);
    assert_eq!(loaded.memory.read_u32_be(owned), Some(0));
    assert!(!loaded.toolbox_startup.quickdraw_pen_pixpats.contains_key(&port));
    assert_ne!(loaded.memory.read_u32_be(caller), Some(0));
}

#[test]
fn paint_rect_in_a_basic_port_uses_that_ports_pen_pattern() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PaintRect")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let port = scratch;
    let pixels = scratch + 0x200;
    let rect = scratch + 0x100;
    let pattern = scratch + 0x120;
    loaded.memory.add_region(scratch, vec![0; 0x400]);
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pixels,
        gdevice: PPC_MAIN_GDEVICE,
        width: 16,
        height: 16,
        depth: 8,
        row_bytes: 16,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    // A basic GrafPort (no colour version bits) with a 1x1 pen.
    loaded
        .memory
        .write_u16_be(port + PPC_CGRAF_PORT_PN_SIZE_OFFSET, 1)
        .unwrap();
    loaded
        .memory
        .write_u16_be(port + PPC_CGRAF_PORT_PN_SIZE_OFFSET + 2, 1)
        .unwrap();
    loaded
        .memory
        .write_bytes(pattern, &[0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa])
        .unwrap();
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    run_pen_pat(&mut loaded, pattern);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, port + 58, 8),
        Some(vec![0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa])
    );
    loaded.quickdraw_fore_color = PPC_RGB_BLACK;
    loaded.quickdraw_back_color = PPC_RGB_WHITE;
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 2, 2).unwrap();
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
    let at = |loaded: &mut PpcLoadedApp, x: u32, y: u32| loaded.memory.read_u8(pixels + y * 16 + x);
    // 0x55 on row 0 sets bits 1, 3, 5, 7: pixel 1 is ink, pixel 0 background.
    let (ink, paper) = (at(&mut loaded, 1, 0), at(&mut loaded, 0, 0));
    assert_ne!(ink, paper);
    assert_eq!(at(&mut loaded, 0, 1), ink);
    assert_eq!(at(&mut loaded, 1, 1), paper);
}

#[test]
fn line_to_in_a_basic_port_draws_with_that_ports_pen_pattern() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"LineTo")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let port = scratch;
    let pixels = scratch + 0x200;
    let pattern = scratch + 0x120;
    loaded.memory.add_region(scratch, vec![0; 0x400]);
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pixels,
        gdevice: PPC_MAIN_GDEVICE,
        width: 16,
        height: 16,
        depth: 8,
        row_bytes: 16,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    loaded.quickdraw_fore_color = PPC_RGB_BLACK;
    loaded.quickdraw_back_color = PPC_RGB_WHITE;
    loaded.memory.write_bytes(pixels, &[0x5a; 256]).unwrap();
    let draw =
        |loaded: &mut PpcLoadedApp, bits: [u8; 8], mode: u16, pen: (u16, u16), to: (u32, u32)| {
            loaded.memory.write_bytes(pattern, &bits).unwrap();
            run_pen_pat(loaded, pattern);
            for (offset, value) in [(0, pen.1), (2, pen.0)] {
                loaded
                    .memory
                    .write_u16_be(port + PPC_CGRAF_PORT_PN_SIZE_OFFSET + offset, value)
                    .unwrap();
            }
            loaded
                .memory
                .write_u16_be(port + PPC_CGRAF_PORT_PN_MODE_OFFSET, mode)
                .unwrap();
            for (target, h, v) in [
                (PpcImportDispatcherTarget::MoveTo, 3, 0),
                (PpcImportDispatcherTarget::LineTo, to.0, to.1),
            ] {
                loaded.cpu.gpr[3] = h;
                loaded.cpu.gpr[4] = v;
                run_test_import(loaded, target);
            }
        };
    let column = |loaded: &mut PpcLoadedApp, x: u32| -> Vec<u8> {
        (0..12)
            .map(|y| loaded.memory.read_u8(pixels + y * 16 + x).unwrap())
            .collect()
    };
    // Solid lines give the ink and paper pixels.
    draw(&mut loaded, [0xff; 8], 8, (1, 12), (3, 0));
    let ink = column(&mut loaded, 3)[0];
    draw(&mut loaded, [0xff; 8], 12, (1, 12), (3, 0));
    let paper = column(&mut loaded, 3)[0];
    assert_ne!(ink, paper);
    assert!(ink != 0x5a && paper != 0x5a);

    // A 1-by-12 pen stamped once, as a dotted guide is drawn: column 3 of
    // this pattern is set on every fourth row.
    let dotted = [0x88, 0x44, 0x22, 0x11, 0x88, 0x44, 0x22, 0x11];
    loaded.memory.write_bytes(pixels, &[0x5a; 256]).unwrap();
    draw(&mut loaded, dotted, 9, (1, 12), (3, 0));
    let expected: Vec<u8> = (0..12)
        .map(|y| if y % 4 == 3 { ink } else { 0x5a })
        .collect();
    assert_eq!(column(&mut loaded, 3), expected);
    assert_eq!(column(&mut loaded, 2), vec![0x5a; 12]);
    assert_eq!(column(&mut loaded, 4), vec![0x5a; 12]);

    // patCopy also paints the background where the pattern is clear.
    draw(&mut loaded, dotted, 8, (1, 12), (3, 0));
    let expected: Vec<u8> = (0..12)
        .map(|y| if y % 4 == 3 { ink } else { paper })
        .collect();
    assert_eq!(column(&mut loaded, 3), expected);
}

/// A colour port with live pnPixPat and fillPixPat handles, a PixPat whose
/// pat1Data is `0x33`, and an 18-byte PenState buffer.
fn color_port_pen_state_fixture() -> (PpcLoadedApp, u32, u32, u32) {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetPenState")).unwrap();
    let port = PPC_MAIN_GWORLD;
    let state_ptr = PPC_DATA_BASE + 0x1000;
    let handle = PPC_DATA_BASE + 0x1100;
    let record = PPC_DATA_BASE + 0x1200;
    let fill_handle = PPC_DATA_BASE + 0x1300;
    loaded.memory.add_region(state_ptr, vec![0; 18]);
    loaded.memory.add_region(handle, vec![0; 4]);
    loaded.memory.add_region(record, vec![0; 28]);
    loaded.memory.write_u32_be(handle, record).unwrap();
    loaded.memory.write_bytes(record + 20, &[0x33; 8]).unwrap();
    loaded.memory.write_u16_be(port + 6, 0xc000).unwrap();
    loaded
        .memory
        .write_bytes(
            port + PPC_CGRAF_PORT_PN_LOC_OFFSET,
            &[0, 0x0a, 0, 0x14, 0, 2, 0, 3, 0, 8],
        )
        .unwrap();
    loaded.memory.write_u32_be(port + 58, handle).unwrap();
    loaded.memory.write_u32_be(port + 62, fill_handle).unwrap();
    (loaded, port, state_ptr, handle)
}

#[test]
fn get_pen_state_reads_pat1_data_from_a_color_ports_pixpat() {
    let (mut loaded, port, state_ptr, handle) = color_port_pen_state_fixture();
    loaded.cpu.gpr[3] = state_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPenState);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, state_ptr, 18).unwrap(),
        [0, 0x0a, 0, 0x14, 0, 2, 0, 3, 0, 8, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33, 0x33]
    );
    assert_eq!(loaded.memory.read_u32_be(port + 58), Some(handle));
}

#[test]
fn get_pen_state_reads_black_when_a_color_port_has_no_pixpat() {
    let (mut loaded, port, state_ptr, _) = color_port_pen_state_fixture();
    loaded.memory.write_u32_be(port + 58, 0).unwrap();
    loaded.cpu.gpr[3] = state_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPenState);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, state_ptr + 10, 8).unwrap(),
        [0xff; 8]
    );
}

#[test]
fn set_pen_state_on_a_color_port_keeps_handle_fields_and_restores_the_pen() {
    let (mut loaded, port, state_ptr, caller_handle) = color_port_pen_state_fixture();
    let fill_handle = loaded.memory.read_u32_be(port + 62).unwrap();
    let pn_vis = loaded.memory.read_u16_be(port + 66).unwrap();
    loaded
        .memory
        .write_bytes(
            state_ptr,
            &[0, 0x1e, 0, 0x28, 0, 4, 0, 5, 0, 9, 1, 2, 3, 4, 5, 6, 7, 8],
        )
        .unwrap();
    loaded.cpu.gpr[3] = state_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPenState);

    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, port + PPC_CGRAF_PORT_PN_LOC_OFFSET, 10).unwrap(),
        [0, 0x1e, 0, 0x28, 0, 4, 0, 5, 0, 9]
    );
    // Same result as PenPat: no pattern bytes land in the handle fields, and
    // the restored bit pattern gets a PixPat of its own in place of the
    // caller's, whose pattern is untouched.
    let installed = loaded.memory.read_u32_be(port + 58).unwrap();
    assert!(installed != 0 && installed != caller_handle);
    assert_eq!(
        ppc_port_pen_pattern(&mut loaded.memory, port),
        [1, 2, 3, 4, 5, 6, 7, 8]
    );
    let caller_record = loaded.memory.read_u32_be(caller_handle).unwrap();
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, caller_record + 20, 8),
        Some(vec![0x33; 8])
    );
    assert_eq!(loaded.memory.read_u32_be(port + 62), Some(fill_handle));
    assert_eq!(loaded.memory.read_u16_be(port + 66), Some(pn_vis));
    // pnLoc is vertical first; LineTo and GetPen read the dispatcher's copy.
    assert_eq!(
        (loaded.quickdraw_pen_h, loaded.quickdraw_pen_v),
        (0x28, 0x1e)
    );

    let saved = ppc_memory_read_bytes(&mut loaded.memory, state_ptr, 18).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPenState);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, state_ptr, 18).unwrap(),
        saved
    );
}

#[test]
fn set_pen_state_ignores_a_nil_record() {
    let (mut loaded, port, _, handle) = color_port_pen_state_fixture();
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPenState);
    assert_eq!(loaded.memory.read_u32_be(port + 58), Some(handle));
}

#[test]
fn hle_import_runner_tracks_quickdraw_pen_and_draws_lines_into_current_gworld() {
    let pef = synthetic_pef_with_import(b"MoveTo");
    let mut loaded = load_pef_application(&pef).unwrap();
    let red = PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    };
    loaded.quickdraw_fore_color = red;

    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = 3;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_pen_h, 2);
    assert_eq!(loaded.quickdraw_pen_v, 3);
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 48), Some(3));
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 50), Some(2));

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 3)),
        Some(0)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LineTo;
    loaded.cpu.gpr[3] = 6;
    loaded.cpu.gpr[4] = 3;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_pen_h, 6);
    assert_eq!(loaded.quickdraw_pen_v, 3);
    for x in 2..=6 {
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, 3)),
            Some(u16::from(ppc_rgb_color_to_8bpp_index(red)))
        );
    }
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 4)),
        Some(0)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 6;
    loaded.cpu.gpr[4] = 6;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_pen_h, 6);
    assert_eq!(loaded.quickdraw_pen_v, 6);
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 48), Some(6));
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 50), Some(6));
    for y in 3..=6 {
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (6, y)),
            Some(u16::from(ppc_rgb_color_to_8bpp_index(red)))
        );
    }
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (5, 6)),
        Some(0)
    );

    let clip_rgn = loaded
        .memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, clip_rgn, 8, 4, 9, 7).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::MoveTo;
    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = 8;
    loaded.run_with_hle_imports(64);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LineTo;
    loaded.cpu.gpr[3] = 9;
    loaded.cpu.gpr[4] = 8;
    loaded.run_with_hle_imports(64);
    for x in 2..=9 {
        let expected = if (4..7).contains(&x) {
            u16::from(ppc_rgb_color_to_8bpp_index(red))
        } else {
            0
        };
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, 8)),
            Some(expected)
        );
    }

    ppc_write_rgn_bbox(&mut loaded.memory, clip_rgn, 0, 0, 600, 800).unwrap();
    let vis_rgn = loaded
        .memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, vis_rgn, 12, 4, 13, 7).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::MoveTo;
    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = 12;
    loaded.run_with_hle_imports(64);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LineTo;
    loaded.cpu.gpr[3] = 9;
    loaded.cpu.gpr[4] = 12;
    loaded.run_with_hle_imports(64);
    for x in 2..=9 {
        let expected = if (4..7).contains(&x) {
            u16::from(ppc_rgb_color_to_8bpp_index(red))
        } else {
            0
        };
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, 12)),
            Some(expected)
        );
    }

    ppc_write_rgn_bbox(&mut loaded.memory, vis_rgn, 0, 0, 600, 800).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HidePen;
    loaded.run_with_hle_imports(64);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::MoveTo;
    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = 10;
    loaded.run_with_hle_imports(64);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LineTo;
    loaded.cpu.gpr[3] = 6;
    loaded.cpu.gpr[4] = 10;
    loaded.run_with_hle_imports(64);
    for x in 2..=6 {
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, 10)),
            Some(0)
        );
    }
}

#[test]
fn hle_import_runner_records_and_fills_classic_quickdraw_polygons() {
    let pef = synthetic_pef_with_import(b"OpenPoly");
    let mut loaded = load_pef_application(&pef).unwrap();
    let red = PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    };
    loaded.quickdraw_fore_color = red;
    loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 103);

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let polygon = loaded.cpu.gpr[3];
    assert_ne!(polygon, 0);
    assert_eq!(
        loaded.memory.read_u32_be(PPC_MAIN_GWORLD + 100),
        Some(polygon)
    );

    for (target, h, v) in [
        (PpcImportDispatcherTarget::MoveTo, 2, 2),
        (PpcImportDispatcherTarget::LineTo, 10, 2),
        (PpcImportDispatcherTarget::LineTo, 2, 10),
        (PpcImportDispatcherTarget::LineTo, 2, 2),
    ] {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = target;
        loaded.cpu.gpr[3] = h;
        loaded.cpu.gpr[4] = v;
        loaded.run_with_hle_imports(64);
    }
    assert_eq!(
        ppc_polygon_points(&mut loaded.memory, polygon),
        Some(vec![(2, 2), (10, 2), (2, 10), (2, 2)])
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ClosePoly;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.memory.read_u32_be(PPC_MAIN_GWORLD + 100), Some(0));

    // FillPoly takes its pattern from the caller, not the pen.
    let pattern_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(pattern_ptr, vec![0xff; 16]);
    loaded
        .memory
        .write_bytes(
            pattern_ptr + 8,
            &[0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55],
        )
        .unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FillPoly;
    loaded.cpu.gpr[3] = polygon;
    loaded.cpu.gpr[4] = pattern_ptr;
    loaded.run_with_hle_imports(64);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 3)),
        Some(103)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (4, 3)),
        Some(103)
    );

    // A checkerboard alternates foreground and background along a row
    // (row 3 is 0x55: column 3 set, column 4 clear).
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = polygon;
    loaded.cpu.gpr[4] = pattern_ptr + 8;
    loaded.run_with_hle_imports(64);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 3)),
        Some(103)
    );
    assert_ne!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (4, 3)),
        Some(103)
    );
    let outside = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (12, 12));
    assert_ne!(outside, Some(103));

    // ErasePoly fills the interior with the background, not the pen.
    loaded.quickdraw_back_color = PpcRgbColor {
        red: 0xffff,
        green: 0xffff,
        blue: 0xffff,
    };
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ErasePoly;
    loaded.cpu.gpr[3] = polygon;
    let pen = loaded.memory.read_u32_be(PPC_MAIN_GWORLD + 48);
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let erased = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 3));
    assert_ne!(erased, Some(103));
    assert_eq!(
        erased,
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (4, 3)),
        "the whole interior takes the background"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (12, 12)),
        outside
    );
    assert_eq!(loaded.memory.read_u32_be(PPC_MAIN_GWORLD + 48), pen);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::KillPoly;
    loaded.cpu.gpr[3] = polygon;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.memory.read_u32_be(polygon), Some(0));
}

#[test]
fn region_membership_and_clip_copy_use_full_region_storage() {
    let pef = synthetic_pef_with_import(b"PtInRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut last_mem_error = loaded.last_mem_error();
    let region = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    ppc_write_rgn_bbox(&mut loaded.memory, region, 5, 10, 20, 30).unwrap();
    loaded.cpu.gpr[3] = (6u32 << 16) | 11;
    loaded.cpu.gpr[4] = region;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 1);

    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 19, 29, 25, 35).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::RectInRgn;
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = region;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 1);

    let saved = ppc_new_rgn(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        &mut last_mem_error,
        test_handles!(loaded),
    );
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::SetClip;
    loaded.cpu.gpr[3] = region;
    loaded.run_with_hle_imports(64);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetClip;
    loaded.cpu.gpr[3] = saved;
    loaded.run_with_hle_imports(64);
    assert_eq!(
        ppc_region_storage(&mut loaded.memory, saved),
        ppc_region_storage(&mut loaded.memory, region)
    );
}

#[test]
fn rectangle_fill_respects_disjoint_clip_spans_at_every_depth() {
    for depth in [1, 2, 4, 8, 16] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef(),
            PpcLoadConfig {
                screen_depth: depth,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        assert!(ppc_paint_rect_bounds(
            &mut loaded.memory,
            &loaded.gworlds,
            PPC_MAIN_GWORLD,
            (0, 0, 8, 10),
            PPC_RGB_WHITE,
            None
        ));
        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 512]);
        let clip = ppc_region_storage_from_rows(2, &vec![vec![1, 3, 5, 9]; 3]).unwrap();
        let vis = ppc_region_storage_from_rows(1, &vec![vec![2, 8]; 5]).unwrap();
        for (handle, ptr, bytes, field) in [
            (scratch, scratch + 16, clip, PPC_CGRAF_PORT_CLIP_RGN_OFFSET),
            (
                scratch + 4,
                scratch + 128,
                vis,
                PPC_CGRAF_PORT_VIS_RGN_OFFSET,
            ),
        ] {
            loaded.memory.write_u32_be(handle, ptr).unwrap();
            loaded.memory.write_bytes(ptr, &bytes).unwrap();
            loaded
                .memory
                .write_u32_be(PPC_MAIN_GWORLD + field, handle)
                .unwrap();
        }
        let surface =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                .unwrap();
        let front = surface.front_buffer;
        let before: Vec<_> = (0..8)
            .flat_map(|y| (0..10).map(move |x| (x, y)))
            .map(|point| ppc_quickdraw_read_pixel(&mut loaded.memory, front, point).unwrap())
            .collect();
        let color =
            ppc_quickdraw_surface_fore_pixel(&mut loaded.memory, surface, PPC_RGB_BLACK, None)
                .unwrap();
        assert!(ppc_paint_rect_bounds(
            &mut loaded.memory,
            &loaded.gworlds,
            PPC_MAIN_GWORLD,
            (0, 0, 8, 10),
            PPC_RGB_BLACK,
            None
        ));
        for y in 0..8 {
            for x in 0..10 {
                let painted = (2..5).contains(&y) && (x == 2 || (5..8).contains(&x));
                assert_eq!(
                    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                    Some(if painted {
                        color
                    } else {
                        before[(y * 10 + x) as usize]
                    }),
                    "depth {depth}, pixel ({x}, {y})"
                );
            }
        }
    }
}

#[test]
fn frame_round_rect_respects_the_current_port_clip_region() {
    let pef = synthetic_pef_with_import(b"ClipRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    let clip_ptr = rect_ptr + 8;
    loaded.memory.add_region(rect_ptr, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 10, 10, 30, 30).unwrap();
    ppc_write_rect(&mut loaded.memory, clip_ptr, 0, 20, 40, 40).unwrap();
    loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 103);

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let clipped_pixel_before = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 20));

    loaded.cpu.gpr[3] = clip_ptr;
    loaded.run_with_hle_imports(64);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::FrameRoundRect;
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 8;
    loaded.run_with_hle_imports(64);

    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 20)),
        clipped_pixel_before,
        "the rounded rectangle must not draw left of clipRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (29, 20)),
        Some(103),
        "the rounded rectangle must draw inside clipRgn"
    );
}

#[test]
fn hle_import_runner_draws_quickdraw_text_into_current_gworld() {
    let pef = synthetic_pef_with_import(b"TextSize");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let string_ptr = scratch;
    loaded.memory.add_region(scratch, vec![0; 16]);
    loaded.memory.write_u8(string_ptr, 2).unwrap();
    loaded.memory.write_u8(string_ptr + 1, b'H').unwrap();
    loaded.memory.write_u8(string_ptr + 2, b'i').unwrap();
    let red = PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    };
    loaded.quickdraw_fore_color = red;

    loaded.cpu.gpr[3] = 12;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_text_size, 12);
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 74), Some(12));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::TextMode;
    loaded.cpu.gpr[3] = PPC_QD_TEXT_MODE_SRC_OR as u32;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_text_mode, PPC_QD_TEXT_MODE_SRC_OR);
    assert_eq!(
        loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 72),
        Some(PPC_QD_TEXT_MODE_SRC_OR as u16)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::MoveTo;
    loaded.cpu.gpr[3] = 20;
    loaded.cpu.gpr[4] = 30;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let first_covered_glyph_pixel = |ch: char| {
        let (glyph, data) = get_glyph(PPC_QD_TEXT_FONT_DEFAULT, 12, ch).unwrap();
        for row in 0..glyph.height as usize {
            for col in 0..glyph.width as usize {
                let index = glyph.data_offset + row * glyph.width as usize + col;
                if index < data.len() && data[index] >= 128 {
                    return (
                        i32::from(glyph.origin_x) + col as i32,
                        i32::from(glyph.origin_y) + row as i32,
                    );
                }
            }
        }
        panic!("glyph should contain at least one covered pixel");
    };
    let (glyph_dx, glyph_dy) = first_covered_glyph_pixel('H');

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawChar;
    loaded.cpu.gpr[3] = b'H' as u32;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let h_advance = ppc_text_byte_advance(b'H', 12);
    assert_eq!(loaded.quickdraw_pen_h, 20 + h_advance);
    assert_eq!(loaded.quickdraw_pen_v, 30);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20 + glyph_dx, 30 + glyph_dy),),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(red)))
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::TextWidth;
    loaded.cpu.gpr[3] = string_ptr + 1;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 2;
    let probe = loaded.run_with_hle_imports(64);
    let string_advance = ppc_text_bytes_advance(b"Hi", 12);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], string_advance as u32);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::StringWidth;
    loaded.cpu.gpr[3] = string_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], string_advance as u32);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::MoveTo;
    loaded.cpu.gpr[3] = 50;
    loaded.cpu.gpr[4] = 30;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawString;
    loaded.cpu.gpr[3] = string_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quickdraw_pen_h, 50 + string_advance);
    assert_eq!(loaded.quickdraw_pen_v, 30);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (50 + glyph_dx, 30 + glyph_dy),),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(red)))
    );
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 48), Some(30));
    assert_eq!(
        loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 50),
        Some((50 + string_advance) as u16)
    );
}

#[test]
fn text_face_writes_the_cgrafport_style_byte() {
    let pef = synthetic_pef_with_import(b"TextFace");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .memory
        .write_u8(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_TX_FACE_OFFSET + 1, 0xa5)
        .unwrap();
    loaded.cpu.gpr[3] = QuickDrawTextStyle::BOLD_BIT.into();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(
        loaded
            .memory
            .read_u8(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_TX_FACE_OFFSET),
        Some(QuickDrawTextStyle::BOLD_BIT)
    );
    assert_eq!(
        loaded
            .memory
            .read_u8(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_TX_FACE_OFFSET + 1),
        Some(0xa5),
        "TextFace must not overwrite the adjacent filler byte"
    );

    loaded.quickdraw_pen_h = 20;
    loaded.quickdraw_pen_v = 30;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawChar;
    loaded.cpu.gpr[3] = b'H'.into();
    loaded.run_with_hle_imports(64);

    let plain_advance = ppc_text_byte_advance(b'H', loaded.quickdraw_text_size);
    assert_eq!(loaded.quickdraw_pen_h, 20 + plain_advance + 1);
}

#[test]
fn hle_import_runner_op_color_records_the_arithmetic_transfer_operand() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "OpColor"),
        PpcImportDispatcherTarget::OpColor
    );
    let pef = synthetic_pef_with_import(b"OpColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let color_ptr = PPC_DATA_BASE + 0x1000;
    let color = PpcRgbColor {
        red: 0x1234,
        green: 0x5678,
        blue: 0x9abc,
    };
    loaded.memory.add_region(color_ptr, vec![0; 6]);
    ppc_write_rgb_color(&mut loaded.memory, color_ptr, color).unwrap();
    loaded.cpu.gpr[3] = color_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.quickdraw_op_colors.quickdraw_op_color(PPC_MAIN_GWORLD),
        Some((color.red, color.green, color.blue))
    );
}

#[test]
fn hle_import_runner_hilite_color_records_the_highlight_operand() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HiliteColor"),
        PpcImportDispatcherTarget::HiliteColor
    );
    let pef = synthetic_pef_with_import(b"HiliteColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let color_ptr = PPC_DATA_BASE + 0x1000;
    let color = PpcRgbColor {
        red: 0x1234,
        green: 0x5678,
        blue: 0x9abc,
    };
    loaded.memory.add_region(color_ptr, vec![0; 6]);
    ppc_write_rgb_color(&mut loaded.memory, color_ptr, color).unwrap();
    loaded.cpu.gpr[3] = color_ptr;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::HiliteColor);

    assert_eq!(
        loaded
            .quickdraw_hilite_colors
            .quickdraw_hilite_color(PPC_MAIN_GWORLD),
        Some((color.red, color.green, color.blue))
    );
    assert_eq!(
        ppc_current_hilite_color(
            &mut loaded.memory,
            PPC_MAIN_GWORLD,
            &loaded.quickdraw_hilite_colors,
        ),
        color
    );
}

#[test]
fn classic_hilite_color_is_immediately_visible_to_attached_native_get_ctable() {
    let pef = synthetic_pef_with_import(b"GetCTable");
    let mut native = load_pef_application(&pef).unwrap();
    let mut classic = TrapDispatcher::new();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    classic.attach_unconverted_process_services(&mut context);

    let mut classic_bus = MacMemoryBus::new(0x2000);
    classic_bus.attach_guest_address_space(native.memory.shared_view());
    context.attach_classic_memory_bus(&mut classic_bus);
    let mut classic_cpu = MockCpu::new();
    let sp = 0x0100;
    let color_ptr = 0x0120;
    classic_cpu.write_reg(Register::A7, sp);
    classic_bus.write_long(sp, color_ptr);
    classic_bus.write_word(color_ptr, 0x1357);
    classic_bus.write_word(color_ptr + 2, 0x2468);
    classic_bus.write_word(color_ptr + 4, 0x369a);
    assert!(classic
        .dispatch_quickdraw(true, 0x222, &mut classic_cpu, &mut classic_bus)
        .expect("HiliteColor trap")
        .is_ok());
    assert_eq!(classic_cpu.read_reg(Register::A7), sp + 4);
    assert_eq!(
        native
            .quickdraw_hilite_colors
            .quickdraw_hilite_color(PPC_MAIN_GWORLD),
        Some((0x1357, 0x2468, 0x369a))
    );

    native.cpu.gpr[3] = 66;
    run_test_import(&mut native, PpcImportDispatcherTarget::GetCTable);
    let ctable = native.cpu.gpr[3];
    let ctable_ptr = native
        .memory
        .read_u32_be(ctable)
        .expect("native enhanced ColorTable handle");
    assert_eq!(native.memory.read_u16_be(ctable_ptr + 6), Some(3));
    assert_eq!(native.memory.read_u16_be(ctable_ptr + 8 + 2 * 8 + 2), Some(0x1357));
    assert_eq!(native.memory.read_u16_be(ctable_ptr + 8 + 2 * 8 + 4), Some(0x2468));
    assert_eq!(native.memory.read_u16_be(ctable_ptr + 8 + 2 * 8 + 6), Some(0x369a));
}

#[test]
fn native_hilite_color_is_immediately_visible_to_attached_classic_grafvars() {
    let pef = synthetic_pef_with_import(b"HiliteColor");
    let mut native = load_pef_application(&pef).unwrap();
    let mut classic = TrapDispatcher::new();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    classic.attach_unconverted_process_services(&mut context);

    let base = PPC_HEAP_BASE + 0x15_000;
    let port = base;
    let graf_vars_handle = base + 0x100;
    let graf_vars = base + 0x110;
    let color_ptr = base + 0x120;
    native.memory.add_region(base, vec![0; 0x140]);
    native.memory.write_u16_be(port + 6, 0xc000).unwrap();
    native
        .memory
        .write_u32_be(port + PPC_CGRAF_PORT_GRAF_VARS_OFFSET, graf_vars_handle)
        .unwrap();
    native.memory.write_u32_be(graf_vars_handle, graf_vars).unwrap();
    let color = PpcRgbColor {
        red: 0x1357,
        green: 0x2468,
        blue: 0x369a,
    };
    ppc_write_rgb_color(&mut native.memory, color_ptr, color).unwrap();
    native
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = port);

    native.cpu.gpr[3] = color_ptr;
    run_test_import(&mut native, PpcImportDispatcherTarget::HiliteColor);

    let mut classic_bus = MacMemoryBus::new(0x2000);
    classic_bus.attach_guest_address_space(native.memory.shared_view());
    context.attach_classic_memory_bus(&mut classic_bus);
    assert_eq!(*classic.current_port, port);
    assert_eq!(classic_bus.read_word(graf_vars + 6), color.red);
    assert_eq!(classic_bus.read_word(graf_vars + 8), color.green);
    assert_eq!(classic_bus.read_word(graf_vars + 10), color.blue);
    assert_eq!(classic.current_hilite_color(&classic_bus), (color.red, color.green, color.blue));
}

#[test]
fn hilite_color_keeps_distinct_values_when_switching_between_ports() {
    let pef = synthetic_pef_with_import(b"HiliteColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let base = PPC_HEAP_BASE + 0x16_000;
    let first_port = base;
    let second_port = base + 0x40;
    let basic_port = base + 0x80;
    let first_color_ptr = base + 0x100;
    let second_color_ptr = base + 0x110;
    let basic_color_ptr = base + 0x120;
    loaded.memory.add_region(base, vec![0; 0x140]);
    for port in [first_port, second_port] {
        loaded.memory.write_u16_be(port + 6, 0xc000).unwrap();
    }
    loaded.memory.write_u16_be(basic_port + 6, 0).unwrap();
    let first_color = PpcRgbColor {
        red: 0x1111,
        green: 0x2222,
        blue: 0x3333,
    };
    let second_color = PpcRgbColor {
        red: 0xaaaa,
        green: 0xbbbb,
        blue: 0xcccc,
    };
    let basic_color = PpcRgbColor {
        red: 0xdddd,
        green: 0xeeee,
        blue: 0xffff,
    };
    ppc_write_rgb_color(&mut loaded.memory, first_color_ptr, first_color).unwrap();
    ppc_write_rgb_color(&mut loaded.memory, second_color_ptr, second_color).unwrap();
    ppc_write_rgb_color(&mut loaded.memory, basic_color_ptr, basic_color).unwrap();

    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = first_port);
    loaded.cpu.gpr[3] = first_color_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HiliteColor);
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = second_port);
    loaded.cpu.gpr[3] = second_color_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HiliteColor);

    assert_eq!(
        ppc_current_hilite_color(
            &mut loaded.memory,
            first_port,
            &loaded.quickdraw_hilite_colors,
        ),
        first_color
    );
    assert_eq!(
        ppc_current_hilite_color(
            &mut loaded.memory,
            second_port,
            &loaded.quickdraw_hilite_colors,
        ),
        second_color
    );

    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = basic_port);
    loaded.cpu.gpr[3] = basic_color_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HiliteColor);
    assert_eq!(
        loaded
            .quickdraw_hilite_colors
            .quickdraw_hilite_color(basic_port),
        None
    );
    let (red, green, blue) = DEFAULT_QUICKDRAW_HILITE_COLOR;
    assert_eq!(
        ppc_current_hilite_color(
            &mut loaded.memory,
            basic_port,
            &loaded.quickdraw_hilite_colors,
        ),
        PpcRgbColor { red, green, blue }
    );
}

#[test]
fn detached_ppc_clone_has_independent_quickdraw_hilite_colors() {
    let pef = synthetic_pef_with_import(b"HiliteColor");
    let loaded = load_pef_application(&pef).unwrap();
    let port = PPC_HEAP_BASE + 0x17_000;
    loaded
        .quickdraw_hilite_colors
        .set_quickdraw_hilite_color(port, (0x1111, 0x2222, 0x3333));
    let detached = loaded.clone();
    loaded
        .quickdraw_hilite_colors
        .set_quickdraw_hilite_color(port, (0xaaaa, 0xbbbb, 0xcccc));

    assert_eq!(
        loaded
            .quickdraw_hilite_colors
            .quickdraw_hilite_color(port),
        Some((0xaaaa, 0xbbbb, 0xcccc))
    );
    assert_eq!(
        detached
            .quickdraw_hilite_colors
            .quickdraw_hilite_color(port),
        Some((0x1111, 0x2222, 0x3333))
    );
}

#[test]
fn classic_op_color_is_consumed_by_attached_native_copybits() {
    // The native CopyBits implementation is the current arithmetic-mode
    // consumer. Exercise the actual 68K -> process state -> PPC path.
    let pef = synthetic_pef_with_import(b"CopyBits");
    let mut native = load_pef_application(&pef).unwrap();
    let mut classic = TrapDispatcher::new();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    classic.attach_unconverted_process_services(&mut context);

    let mut classic_bus = MacMemoryBus::new(0x2000);
    classic_bus.attach_guest_address_space(native.memory.shared_view());
    context.attach_classic_memory_bus(&mut classic_bus);
    let mut classic_cpu = MockCpu::new();
    let sp = 0x0100;
    let color_ptr = 0x0120;
    classic_cpu.write_reg(Register::A7, sp);
    classic_bus.write_long(sp, color_ptr);
    classic_bus.write_word(color_ptr, 0x8000);
    classic_bus.write_word(color_ptr + 2, 0x8000);
    classic_bus.write_word(color_ptr + 4, 0x8000);
    assert!(classic
        .dispatch_quickdraw(true, 0x221, &mut classic_cpu, &mut classic_bus)
        .expect("OpColor trap")
        .is_ok());
    assert_eq!(classic_cpu.read_reg(Register::A7), sp + 4);
    assert_eq!(
        native.quickdraw_op_colors.quickdraw_op_color(PPC_MAIN_GWORLD),
        Some((0x8000, 0x8000, 0x8000))
    );

    let scratch = PPC_HEAP_BASE + 0x11600;
    let src_pixels = scratch;
    let dst_pixels = scratch + 4;
    let src_pixmap = scratch + 8;
    let dst_pixmap = scratch + 64;
    let rect = scratch + 120;
    native.memory.add_region(scratch, vec![0; 128]);
    ppc_write_pixmap(
        &mut native.memory,
        src_pixmap,
        src_pixels,
        2,
        0,
        0,
        1,
        1,
        16,
    )
    .unwrap();
    ppc_write_pixmap(
        &mut native.memory,
        dst_pixmap,
        dst_pixels,
        2,
        0,
        0,
        1,
        1,
        16,
    )
    .unwrap();
    native.memory.write_u16_be(src_pixels, 0x7c00).unwrap();
    native.memory.write_u16_be(dst_pixels, 0x001f).unwrap();
    ppc_write_rect(&mut native.memory, rect, 0, 0, 1, 1).unwrap();
    native.cpu.gpr[3] = src_pixmap;
    native.cpu.gpr[4] = dst_pixmap;
    native.cpu.gpr[5] = rect;
    native.cpu.gpr[6] = rect;
    native.cpu.gpr[7] = 32;
    native.cpu.gpr[8] = 0;

    run_test_import(&mut native, PpcImportDispatcherTarget::CopyBits);

    assert_eq!(native.memory.read_u16_be(dst_pixels), Some(0x3c0f));
}

#[test]
fn native_op_color_is_immediately_visible_to_attached_classic_grafvars() {
    let pef = synthetic_pef_with_import(b"OpColor");
    let mut native = load_pef_application(&pef).unwrap();
    let mut classic = TrapDispatcher::new();
    let mut context = ProcessContext::default();
    native.attach_unconverted_process_services(&mut context);
    classic.attach_unconverted_process_services(&mut context);

    let base = PPC_HEAP_BASE + 0x12_000;
    let port = base;
    let graf_vars_handle = base + 0x100;
    let graf_vars = base + 0x110;
    let color_ptr = base + 0x120;
    native.memory.add_region(base, vec![0; 0x140]);
    native.memory.write_u16_be(port + 6, 0xc000).unwrap();
    native
        .memory
        .write_u32_be(port + PPC_CGRAF_PORT_GRAF_VARS_OFFSET, graf_vars_handle)
        .unwrap();
    native.memory.write_u32_be(graf_vars_handle, graf_vars).unwrap();
    let color = PpcRgbColor {
        red: 0x1234,
        green: 0x5678,
        blue: 0x9abc,
    };
    ppc_write_rgb_color(&mut native.memory, color_ptr, color).unwrap();
    native
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = port);

    native.cpu.gpr[3] = color_ptr;
    run_test_import(&mut native, PpcImportDispatcherTarget::OpColor);

    let mut classic_bus = MacMemoryBus::new(0x2000);
    classic_bus.attach_guest_address_space(native.memory.shared_view());
    context.attach_classic_memory_bus(&mut classic_bus);
    assert_eq!(*classic.current_port, port);
    assert_eq!(classic_bus.read_word(graf_vars), color.red);
    assert_eq!(classic_bus.read_word(graf_vars + 2), color.green);
    assert_eq!(classic_bus.read_word(graf_vars + 4), color.blue);
}

#[test]
fn op_color_keeps_distinct_values_when_switching_between_ports() {
    let pef = synthetic_pef_with_import(b"OpColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let base = PPC_HEAP_BASE + 0x13_000;
    let first_port = base;
    let second_port = base + 0x40;
    let first_color_ptr = base + 0x80;
    let second_color_ptr = base + 0x90;
    loaded.memory.add_region(base, vec![0; 0xa0]);
    for port in [first_port, second_port] {
        loaded.memory.write_u16_be(port + 6, 0xc000).unwrap();
    }
    let first_color = PpcRgbColor {
        red: 0x1111,
        green: 0x2222,
        blue: 0x3333,
    };
    let second_color = PpcRgbColor {
        red: 0xaaaa,
        green: 0xbbbb,
        blue: 0xcccc,
    };
    ppc_write_rgb_color(&mut loaded.memory, first_color_ptr, first_color).unwrap();
    ppc_write_rgb_color(&mut loaded.memory, second_color_ptr, second_color).unwrap();

    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = first_port);
    loaded.cpu.gpr[3] = first_color_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpColor);
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = second_port);
    loaded.cpu.gpr[3] = second_color_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpColor);

    assert_eq!(
        ppc_current_op_color(&mut loaded.memory, first_port, &loaded.quickdraw_op_colors),
        first_color
    );
    assert_eq!(
        ppc_current_op_color(&mut loaded.memory, second_port, &loaded.quickdraw_op_colors),
        second_color
    );
}

#[test]
fn detached_ppc_clone_has_independent_quickdraw_op_colors() {
    let pef = synthetic_pef_with_import(b"OpColor");
    let loaded = load_pef_application(&pef).unwrap();
    let port = PPC_HEAP_BASE + 0x14_000;
    loaded
        .quickdraw_op_colors
        .set_quickdraw_op_color(port, (0x1111, 0x2222, 0x3333));
    let detached = loaded.clone();
    loaded
        .quickdraw_op_colors
        .set_quickdraw_op_color(port, (0xaaaa, 0xbbbb, 0xcccc));

    assert_eq!(
        loaded.quickdraw_op_colors.quickdraw_op_color(port),
        Some((0xaaaa, 0xbbbb, 0xcccc))
    );
    assert_eq!(
        detached.quickdraw_op_colors.quickdraw_op_color(port),
        Some((0x1111, 0x2222, 0x3333))
    );
}

#[test]
fn hle_import_runner_get_picture_returns_nil_for_missing_pict() {
    // GetPicture is GetResource('PICT', picID). Inside Macintosh Volume I,
    // I-475. EV Nova falls back to an earlier ship's target PICT on NIL.
    let pef = synthetic_pef_with_import(b"GetPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 128;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert!(test_handle_records!(loaded).is_empty());
    assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
}

#[test]
fn hle_import_runner_get_picture_prefers_loaded_pict_resource() {
    let pef = synthetic_pef_with_import(b"GetPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_current_resource_refnum(42);
    let pict = test_v1_one_bit_packbits_pict();
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: 42,
        path: "Data/Images".to_string(),
        res_type: u32::from_be_bytes(*b"PICT"),
        res_id: 128,
        name: b"Title".to_vec(),
        data: pict.clone().into(),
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
    let ptr = loaded.memory.read_u32_be(handle).unwrap();
    for (offset, byte) in pict.iter().copied().enumerate() {
        assert_eq!(loaded.memory.read_u8(ptr + offset as u32), Some(byte));
    }
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);
}

#[test]
fn hle_import_runner_get_pix_pat_returns_fresh_resource_copies() {
    let pef = synthetic_pef_with_import(b"GetPixPat");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_current_resource_refnum(42);
    let pattern = vec![
        0x00, 0x01, // patType
        0x00, 0x00, 0x00, 0x1c, // patMap offset
        0x00, 0x00, 0x00, 0x4e, // patData offset
        0x00, 0x00, 0x00, 0x00, // patXData
        0xff, 0xff, // patXValid
        0x00, 0x00, 0x00, 0x00, // patXMap
        0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, // pat1Data
    ];
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: 42,
        path: "Escape Velocity".to_string(),
        res_type: u32::from_be_bytes(*b"ppat"),
        res_id: 129,
        name: b"Dialog Pattern".to_vec(),
        data: pattern.clone().into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    loaded.cpu.gpr[3] = 129;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let first_handle = loaded.cpu.gpr[3];
    assert_ne!(first_handle, 0);
    assert_eq!(loaded.process_file_system.vfs_resources[0].handle, 0);
    assert_eq!(
        ppc_handle_bytes(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            first_handle
        ),
        Some(pattern.clone())
    );
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 129;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let second_handle = loaded.cpu.gpr[3];
    assert_ne!(second_handle, 0);
    assert_ne!(second_handle, first_handle);
    assert_eq!(
        ppc_handle_bytes(
            &mut loaded.memory,
            &test_handle_records!(loaded),
            second_handle
        ),
        Some(pattern)
    );
}

#[test]
fn hle_import_runner_draws_picture_handle_into_current_gworld() {
    let pef = synthetic_pef_with_import(b"DrawPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pict = test_v1_one_bit_packbits_pict();
    let handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &pict,
    );
    assert_ne!(handle, 0);
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 5, 6, 6, 14).unwrap();

    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let red = ppc_rgb_color_to_rgb555(PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    });
    let red_index = u16::from(ppc_rgb555_to_clut_index(red, &loaded.screen_clut));
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (6, 5),
        red_index,
    ));
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (7, 5),
        red_index,
    ));
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (20, 5),
        red_index,
    ));

    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (6, 5)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (7, 5)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20, 5)),
        Some(red_index)
    );
}

#[test]
fn hle_import_runner_draws_picture_handle_into_8bpp_current_gworld() {
    let pef = synthetic_pef_with_import(b"DrawPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pict = test_v1_one_bit_packbits_pict();
    let handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &pict,
    );
    assert_ne!(handle, 0);
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 5, 6, 6, 14).unwrap();

    let gworld = PPC_HEAP_BASE + 0x1000;
    let pix_base = PPC_HEAP_BASE + 0x2000;
    loaded.memory.add_region(pix_base, vec![42; 8 * 8]);
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pix_base,
        gdevice: PPC_MAIN_GDEVICE,
        width: 8,
        height: 8,
        depth: 8,
        row_bytes: 8,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = gworld);

    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u8(pix_base + 5 * 8 + 6), Some(255));
    assert_eq!(loaded.memory.read_u8(pix_base + 5 * 8 + 7), Some(0));
    assert_eq!(loaded.memory.read_u8(pix_base + 5 * 8), Some(42));
}

#[test]
fn hle_import_runner_draws_picture_handle_into_4bpp_current_gworld() {
    let pef = synthetic_pef_with_import(b"DrawPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pict = test_v1_one_bit_packbits_pict();
    let handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &pict,
    );
    assert_ne!(handle, 0);
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 5, 0, 6, 8).unwrap();

    let gworld = PPC_HEAP_BASE + 0x1000;
    let pix_base = PPC_HEAP_BASE + 0x2000;
    loaded.memory.add_region(pix_base, vec![0; 4 * 8]);
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pix_base,
        gdevice: PPC_MAIN_GDEVICE,
        width: 8,
        height: 8,
        depth: 4,
        row_bytes: 4,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = gworld);

    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    // The source row alternates black/white for its first four pixels;
    // black is index 11 in the standard 4-bpp GWorld table. Packed output
    // must update both nibbles instead of reporting a successful parse
    // while leaving the destination bytes untouched.
    assert_eq!(loaded.memory.read_u8(pix_base + 5 * 4), Some(0xb0));
    assert_eq!(loaded.memory.read_u8(pix_base + 5 * 4 + 1), Some(0xb0));
    assert_eq!(loaded.memory.read_u8(pix_base + 4 * 4), Some(0));
    assert_eq!(loaded.memory.read_u8(pix_base + 6 * 4), Some(0));
}

#[test]
fn basic_grafport_uses_port_rect_when_copied_bitmap_bounds_exceed_row_bytes() {
    let pef = synthetic_pef_with_import(b"DrawPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    let port = PPC_HEAP_BASE + 0x1000;
    let pixels = PPC_HEAP_BASE + 0x2000;
    loaded.memory.add_region(port, vec![0xff; 0x80]);
    loaded.memory.add_region(pixels, vec![0; 8]);
    loaded.memory.write_u32_be(port + 2, pixels).unwrap();
    loaded.memory.write_u16_be(port + 6, 1).unwrap();
    ppc_write_rect(&mut loaded.memory, port + 8, 0, 0, 480, 640).unwrap();
    ppc_write_rect(&mut loaded.memory, port + 16, 0, 0, 8, 8).unwrap();
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pixels,
        gdevice: PPC_MAIN_GDEVICE,
        width: 8,
        height: 8,
        depth: 1,
        row_bytes: 1,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });

    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, port).unwrap();

    assert_eq!(surface.front_buffer.base_addr, pixels);
    assert_eq!(surface.front_buffer.row_bytes, 1);
    assert_eq!(surface.front_buffer.width, 8);
    assert_eq!(surface.front_buffer.height, 8);
    assert_eq!(surface.front_buffer.depth, 1);
}

#[test]
fn picture_renderer_draws_into_packed_one_bit_bitmap() {
    let pef = synthetic_pef_with_import(b"DrawPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pixels = PPC_HEAP_BASE + 0x2000;
    loaded.memory.add_region(pixels, vec![0x55; 8]);
    let front = PpcFrontBuffer {
        base_addr: pixels,
        row_bytes: 1,
        width: 8,
        height: 8,
        depth: 1,
    };

    // Only entries 0 and 1 are representable. Black deliberately has an
    // exact match at the even index 42 in the inherited logical tail; an
    // unclamped 256-entry match would truncate that to bit 0 and invert
    // the source's black pixels.
    let mut one_bit_clut = [[0xffff; 3]; 256];
    one_bit_clut[1] = [0x1111, 0x1111, 0x1111];
    one_bit_clut[42] = [0, 0, 0];
    assert!(ppc_draw_pict_bytes_to_16bpp(
        &mut loaded.memory,
        front,
        &test_v1_one_bit_packbits_pict(),
        (5, 0, 6, 8),
        &one_bit_clut,
        0,
        false,
    ));
    assert_eq!(loaded.memory.read_u8(pixels + 5), Some(0b1010_0000));
    assert_eq!(loaded.memory.read_u8(pixels + 4), Some(0x55));
    assert_eq!(loaded.memory.read_u8(pixels + 6), Some(0x55));
}

#[test]
fn hle_import_runner_draws_raw_quilt_picture_frame_into_8bpp_current_gworld() {
    let pef = synthetic_pef_with_import(b"DrawPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut pict = Vec::new();
    pict.extend_from_slice(&56u16.to_be_bytes());
    pict.extend_from_slice(&[0, 0, 0, 0, 0, 2, 0, 3]);
    pict.extend_from_slice(&[0; 14]);
    let mut raw = vec![0u8; 32];
    raw[0] = 11;
    raw[1] = 12;
    raw[2] = 13;
    raw[16] = 21;
    raw[17] = 0;
    raw[18] = 23;
    pict.extend_from_slice(&raw);
    let handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &pict,
    );
    assert_ne!(handle, 0);
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 1, 2, 3, 5).unwrap();

    let gworld = PPC_HEAP_BASE + 0x1000;
    let pix_base = PPC_HEAP_BASE + 0x2000;
    loaded.memory.add_region(pix_base, vec![42; 8 * 8]);
    loaded.gworlds.push(PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: pix_base,
        gdevice: PPC_MAIN_GDEVICE,
        width: 8,
        height: 8,
        depth: 8,
        row_bytes: 8,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    });
    loaded
        .current_gworld
        .with_mut(|current_gworld| *current_gworld = gworld);

    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u8(pix_base + 8 + 2), Some(11));
    assert_eq!(loaded.memory.read_u8(pix_base + 8 + 3), Some(12));
    assert_eq!(loaded.memory.read_u8(pix_base + 8 + 4), Some(13));
    assert_eq!(loaded.memory.read_u8(pix_base + 16 + 2), Some(21));
    assert_eq!(loaded.memory.read_u8(pix_base + 16 + 3), Some(0));
    assert_eq!(loaded.memory.read_u8(pix_base + 16 + 4), Some(23));
    assert_eq!(loaded.memory.read_u8(pix_base), Some(42));

    assert!(ppc_draw_pict_bytes_to_16bpp(
        &mut loaded.memory,
        PpcFrontBuffer {
            base_addr: pix_base,
            row_bytes: 8,
            width: 8,
            height: 8,
            depth: 8,
        },
        &pict,
        (1, 2, 3, 5),
        &loaded.screen_clut,
        0,
        true,
    ));
    assert_eq!(
        loaded.memory.read_u8(pix_base + 16 + 3),
        Some(pict::closest_clut_index(0, 0, 0, &loaded.screen_clut))
    );
}

#[test]
fn quilt_img_compositing_mode_controls_whether_zero_is_opaque() {
    let picture_handle = PPC_HEAP_BASE + 0x1000;
    let mut img = vec![0; 18];
    img[10..12].copy_from_slice(&3u16.to_be_bytes());
    let mut resources = vec![
        PpcVfsResourceRecord {
            ref_num: 128,
            path: "Sprites/Robot.PICR".to_string(),
            res_type: u32::from_be_bytes(*b"PICT"),
            res_id: 1000,
            name: Vec::new(),
            data: Vec::new().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: picture_handle,
        },
        PpcVfsResourceRecord {
            ref_num: 128,
            path: "Sprites/Robot.PICR".to_string(),
            res_type: u32::from_be_bytes(*b"#Img"),
            res_id: 1000,
            name: Vec::new(),
            data: img.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        },
    ];

    assert!(ppc_quilt_picture_zero_is_opaque(&resources, picture_handle));
    resources[1].data[10..12].copy_from_slice(&2u16.to_be_bytes());
    assert!(!ppc_quilt_picture_zero_is_opaque(
        &resources,
        picture_handle
    ));
}

#[test]
fn hle_import_runner_kill_picture_invalidates_tracked_handle() {
    let pef = synthetic_pef_with_import(b"KillPicture");
    let mut loaded = load_pef_application(&pef).unwrap();
    let handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &minimal_pict_bytes(),
    );
    assert_ne!(handle, 0);
    assert_eq!(test_handle_records!(loaded).len(), 1);

    loaded.cpu.gpr[3] = handle;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert!(test_handle_records!(loaded).is_empty());
    assert_eq!(loaded.memory.read_u32_be(handle), Some(0));
}

// Four RGB pixels encoded as component PackBits, with no direct-pixel ColorTable.
fn picture_info_direct_fixture() -> Vec<u8> {
    let mut bytes = vec![0; 10];
    bytes[6..8].copy_from_slice(&1u16.to_be_bytes());
    bytes[8..10].copy_from_slice(&4u16.to_be_bytes());
    bytes.extend_from_slice(&[0, 0x11, 2, 0xff, 0, 0x9a]);
    bytes.extend_from_slice(&0xffu32.to_be_bytes());
    for value in [0x8010u16, 0, 0, 1, 4, 0, 4] { bytes.extend_from_slice(&value.to_be_bytes()); }
    for value in [0u32, 72 << 16, 72 << 16] { bytes.extend_from_slice(&value.to_be_bytes()); }
    for value in [16u16, 32, 3, 8] { bytes.extend_from_slice(&value.to_be_bytes()); }
    bytes.extend_from_slice(&[0; 12]);
    for value in [0u16, 0, 1, 4, 0, 0, 1, 4, 0] { bytes.extend_from_slice(&value.to_be_bytes()); }
    bytes.extend_from_slice(&[13, 11, 0, 0x12, 0x67, 0xff, 0, 0x34, 0x89, 0xff, 0, 0x56, 0xab, 0xff]);
    bytes.extend_from_slice(&[0, 0xff]);
    let len = bytes.len() as u16;
    bytes[..2].copy_from_slice(&len.to_be_bytes());
    bytes
}

#[test]
fn hle_import_runner_get_pict_info_reports_source_depth() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetPictInfo")).unwrap();
    let bytes = picture_info_direct_fixture();
    loaded.cpu.gpr[3] = bytes.len() as u32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewHandle { clear: false });
    let handle = loaded.cpu.gpr[3];
    let data = loaded.memory.read_u32_be(handle).unwrap();
    loaded.memory.write_bytes(data, &bytes).unwrap();
    let out = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(out, vec![0xaa; PPC_PICT_INFO_SIZE as usize]);
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = out;
    loaded.cpu.gpr[5..9].fill(0);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPictInfo);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(out + 22), Some(32));
    assert_eq!(loaded.memory.read_u32_be(out + 14), Some(72 << 16));
    assert_eq!(loaded.memory.read_u32_be(out + 18), Some(72 << 16));
    assert_eq!(ppc_read_rect(&mut loaded.memory, out + 24), Some((0, 0, 1, 4)));
    for offset in [6, 10, 80, 88, 92] {
        assert_eq!(loaded.memory.read_u32_be(out + offset), Some(0), "optional handle must be nil");
    }
    loaded.memory.write_u16_be(data + bytes.len() as u32 - 2, 0).unwrap(); // Missing EndOfPicture.
    loaded.memory.write_u16_be(out + 22, 0xbeef).unwrap();
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPictInfo);
    assert_eq!(loaded.cpu.gpr[3] as i32, -11005);
    assert_eq!(loaded.memory.read_u16_be(out + 22), Some(0xbeef));
}

#[test]
fn hle_import_runner_get_pict_info_rejects_truncated_large_bounds() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetPictInfo")).unwrap();
    let mut bytes = picture_info_direct_fixture();
    // The PixMap height is 65535, which must not overflow an i16 subtraction.
    // Its short pixel payload cannot contain that many rows.
    bytes[22..24].copy_from_slice(&i16::MIN.to_be_bytes());
    bytes[26..28].copy_from_slice(&i16::MAX.to_be_bytes());
    loaded.cpu.gpr[3] = bytes.len() as u32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewHandle { clear: false });
    let handle = loaded.cpu.gpr[3];
    let data = loaded.memory.read_u32_be(handle).unwrap();
    loaded.memory.write_bytes(data, &bytes).unwrap();
    let out = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(out, vec![0xaa; PPC_PICT_INFO_SIZE as usize]);
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = out;
    loaded.cpu.gpr[5..9].fill(0);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPictInfo);
    assert_eq!(loaded.cpu.gpr[3] as i32, -11005);
    for offset in 0..PPC_PICT_INFO_SIZE {
        assert_eq!(loaded.memory.read_u8(out + offset), Some(0xaa));
    }
}

#[test]
fn ppc_picture_draw_preserves_rgb_in_32bit_destination() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DrawPicture")).unwrap();
    let base = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(base, vec![0xaa; 24]);
    let front = PpcFrontBuffer { base_addr: base, row_bytes: 24, width: 6, height: 1, depth: 32 };
    assert!(ppc_draw_pict_bytes_to_16bpp(&mut loaded.memory, front,
        &picture_info_direct_fixture(), (0, 1, 1, 5), &[[0; 3]; 256], 0, false));
    let expected = [0xaaaaaaaa, 0, 0x00123456, 0x006789ab, 0x00ffffff, 0xaaaaaaaa];
    for (x, pixel) in expected.into_iter().enumerate() {
        assert_eq!(loaded.memory.read_u32_be(base + x as u32 * 4), Some(pixel), "pixel {x}");
    }
}

#[test]
fn hle_import_runner_get_pict_info_output_is_all_or_nothing() {
    let pef = synthetic_pef_with_import(b"GetPictInfo");
    let mut loaded = load_pef_application(&pef).unwrap();
    let pict_info_ptr = 0x06ff_0000;
    loaded.memory.add_region(pict_info_ptr, vec![0xbb; 4]);
    loaded.cpu.gpr[3] = PPC_HEAP_BASE + PPC_PICT_INFO_SIZE;
    loaded.cpu.gpr[4] = pict_info_ptr;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_PARAM_ERR);
    for offset in 0..4 {
        assert_eq!(loaded.memory.read_u8(pict_info_ptr + offset), Some(0xbb));
    }
}

#[test]
fn hle_import_runner_handles_get_gworld_outputs() {
    let pef = synthetic_pef_with_import(b"GetGWorld");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_HEAP_BASE;
    loaded.memory.add_region(scratch, vec![0; 16]);
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 4;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], scratch);
    assert_eq!(loaded.memory.read_u32_be(scratch), Some(PPC_MAIN_GWORLD));
    assert_eq!(
        loaded.memory.read_u32_be(scratch + 4),
        Some(PPC_MAIN_GDEVICE)
    );

    let pef = synthetic_pef_with_import(b"GetPort");
    let mut loaded = load_pef_application(&pef).unwrap();
    let port_ptr = PPC_HEAP_BASE;
    loaded.memory.add_region(port_ptr, vec![0; 4]);
    loaded.cpu.gpr[3] = port_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(port_ptr), Some(PPC_MAIN_GWORLD));

    let pef = synthetic_pef_with_import(b"GetWMgrPort");
    let mut loaded = load_pef_application(&pef).unwrap();
    let port_ptr = PPC_HEAP_BASE;
    loaded.memory.add_region(port_ptr, vec![0; 4]);
    loaded.cpu.gpr[3] = port_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(port_ptr), Some(PPC_WMGR_PORT));
}

#[test]
fn hle_import_runner_handles_set_gworld_state() {
    let pef = synthetic_pef_with_import(b"SetGWorld");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .memory
        .write_u16_be(PPC_HEAP_BASE + PPC_CGRAF_PORT_PN_LOC_OFFSET, 23)
        .unwrap();
    loaded
        .memory
        .write_u16_be(PPC_HEAP_BASE + PPC_CGRAF_PORT_PN_LOC_OFFSET + 2, 17)
        .unwrap();
    loaded.cpu.gpr[3] = PPC_HEAP_BASE;
    loaded.cpu.gpr[4] = PPC_HEAP_BASE + 4;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_HEAP_BASE);
    assert_eq!(*loaded.current_gworld, PPC_HEAP_BASE);
    assert_eq!(*loaded.current_gdevice, PPC_HEAP_BASE + 4);
    assert_eq!(loaded.quickdraw_pen_h, 17);
    assert_eq!(loaded.quickdraw_pen_v, 23);
}


#[test]
fn hle_import_runner_scrollrect_clips_and_reports_exact_l_shape() {
    let pef = synthetic_pef_with_import(b"ScrollRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_HEAP_BASE + 0x14000;
    let rect_ptr = scratch + 0x80;
    let pixpat_handle = scratch + 0x1c0;
    let pixpat_ptr = scratch + 0x1c4;
    loaded.memory.add_region(scratch, vec![0; 0x300]);
    // Replace the main PixMap's live base/bounds with a small test raster;
    // the live-port resolver must follow these fields rather than the
    // creation-time GWorld record.
    ppc_write_pixmap(
        &mut loaded.memory,
        PPC_MAIN_PIXMAP,
        scratch,
        8,
        0,
        0,
        6,
        6,
        8,
    )
    .unwrap();
    for y in 0..8u32 {
        for x in 0..8u32 {
            loaded
                .memory
                .write_u8(scratch + y * 8 + x, (100 + y * 8 + x) as u8)
                .unwrap();
        }
    }
    // A live bkPixPat should supply the fill pattern in preference to
    // the legacy cache. The differing fallback makes that precedence
    // observable in the first exposed row.
    loaded
        .memory
        .write_u32_be(pixpat_handle, pixpat_ptr)
        .unwrap();
    loaded
        .memory
        .write_bytes(pixpat_ptr + 20, &[0x80, 0, 0, 0, 0, 0, 0, 0])
        .unwrap();
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_BK_PIXPAT_OFFSET, pixpat_handle)
        .unwrap();
    loaded.toolbox_startup.quickdraw_back_pattern = [0; 8];
    let region = {
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
        loaded.cpu.gpr[3]
    };
    ppc_write_rect(&mut loaded.memory, rect_ptr, -1, -1, 5, 5).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 2;
    loaded.cpu.gpr[5] = 2;
    loaded.cpu.gpr[6] = region;

    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::ScrollRect,
        ),
    );

    // The requested rect is clipped to [0,5)×[0,5), and the source is
    // snapshotted before overlapping writes. x=5/y=5 remain untouched.
    assert_eq!(loaded.memory.read_u8(scratch), Some(255));
    assert_eq!(loaded.memory.read_u8(scratch + 1), Some(0));
    assert_eq!(loaded.memory.read_u8(scratch + 8), Some(0));
    assert_eq!(loaded.memory.read_u8(scratch + 2 + 2 * 8), Some(100));
    assert_eq!(loaded.memory.read_u8(scratch + 5), Some(105));
    assert_eq!(loaded.memory.read_u8(scratch + 5 * 8), Some(140));

    let storage = ppc_region_storage(&mut loaded.memory, region).unwrap();
    assert_eq!(ppc_region_storage_bbox(&storage), Some((0, 0, 5, 5)));
    assert!(ppc_point_in_region_storage(&storage, 0, 4));
    assert!(ppc_point_in_region_storage(&storage, 1, 0));
    assert!(ppc_point_in_region_storage(&storage, 2, 1));
    assert!(!ppc_point_in_region_storage(&storage, 2, 2));
    assert!(!ppc_point_in_region_storage(&storage, 4, 2));
    assert!(!ppc_point_in_region_storage(&storage, 5, 0));
    assert_eq!(loaded.cpu.gpr[3], rect_ptr);
}

#[test]
fn scroll_rect_leaves_covered_pixels_alone_and_reports_what_they_hid() {
    let pef = synthetic_pef_with_import(b"ScrollRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_HEAP_BASE + 0x14000;
    let rect_ptr = scratch + 0x80;
    loaded.memory.add_region(scratch, vec![0; 0x300]);
    ppc_write_pixmap(
        &mut loaded.memory,
        PPC_MAIN_PIXMAP,
        scratch,
        8,
        0,
        0,
        8,
        8,
        8,
    )
    .unwrap();
    for offset in 0..64u32 {
        loaded
            .memory
            .write_u8(scratch + offset, (100 + offset) as u8)
            .unwrap();
    }
    loaded.toolbox_startup.quickdraw_back_pattern = [0; 8];
    let mut new_region = || {
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
        loaded.cpu.gpr[3]
    };
    let (update, clip) = (new_region(), new_region());
    // A window covers columns 2-3 of rows 2-3, and the clip region leaves
    // out the last column.
    let mut rows = vec![vec![0i16, 8]; 8];
    for row in &mut rows[2..4] {
        *row = vec![0, 2, 4, 8];
    }
    let vis_storage = ppc_region_storage_from_rows(0, &rows).unwrap();
    let vis = scratch + 0x200;
    loaded.memory.write_u32_be(vis, vis + 4).unwrap();
    loaded.memory.write_bytes(vis + 4, &vis_storage).unwrap();
    ppc_set_rect_rgn(&mut loaded.memory, clip, 0, 0, 7, 8).unwrap();
    for (offset, region) in [
        (PPC_CGRAF_PORT_VIS_RGN_OFFSET, vis),
        (PPC_CGRAF_PORT_CLIP_RGN_OFFSET, clip),
    ] {
        loaded
            .memory
            .write_u32_be(PPC_MAIN_GWORLD + offset, region)
            .unwrap();
    }
    ppc_write_rect(&mut loaded.memory, rect_ptr, 0, 0, 8, 8).unwrap();
    let scroll = |loaded: &mut PpcLoadedApp, dv: u32| {
        loaded.cpu.gpr[3] = rect_ptr;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = dv;
        loaded.cpu.gpr[6] = update;
        run_test_import(
            loaded,
            PpcImportDispatcherTarget::QuickDrawCompatibility(
                PpcQuickDrawCompatibilityOperation::ScrollRect,
            ),
        );
    };

    scroll(&mut loaded, 2);

    let storage = ppc_region_storage(&mut loaded.memory, update).unwrap();
    for v in 0..8u32 {
        for h in 0..8u32 {
            let original = 100 + v * 8 + h;
            let covered = (2..4).contains(&v) && (2..4).contains(&h);
            let below_covered = (4..6).contains(&v) && (2..4).contains(&h);
            let exposed = h < 7 && (v < 2 || below_covered);
            let expected = if covered || h == 7 {
                original
            } else if exposed {
                0
            } else {
                original - 16
            };
            assert_eq!(
                loaded.memory.read_u8(scratch + v * 8 + h),
                Some(expected as u8),
                "pixel ({v}, {h})"
            );
            assert_eq!(
                ppc_point_in_region_storage(&storage, v as i16, h as i16),
                exposed,
                "update region at ({v}, {h})"
            );
        }
    }

    // Scrolling by nothing exposes nothing.
    scroll(&mut loaded, 0);
    let storage = ppc_region_storage(&mut loaded.memory, update).unwrap();
    assert_eq!(ppc_region_storage_bbox(&storage), None);
}

#[test]
fn hle_import_runner_backpat_and_backpixpat_install_fill_patterns() {
    let backpat_pef = synthetic_pef_with_import(b"BackPat");
    let mut loaded = load_pef_application(&backpat_pef).unwrap();
    let pattern_ptr = PPC_HEAP_BASE + 0x14200;
    loaded.memory.add_region(pattern_ptr, vec![0; 8]);
    loaded.memory.write_bytes(pattern_ptr, &[0x80; 8]).unwrap();
    loaded.cpu.gpr[3] = pattern_ptr;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::BackPat,
        ),
    );
    assert_eq!(loaded.toolbox_startup.quickdraw_back_pattern, [0x80; 8]);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_BK_PIXPAT_OFFSET),
        Some(0),
        "BackPat must clear a stale bkPixPat so its Pattern is authoritative"
    );

    let pixpat_pef = synthetic_pef_with_import(b"BackPixPat");
    let mut loaded = load_pef_application(&pixpat_pef).unwrap();
    let scratch = PPC_HEAP_BASE + 0x14400;
    let pattern_handle = scratch;
    let pattern_record = scratch + 4;
    loaded.memory.add_region(scratch, vec![0; 0x40]);
    loaded.memory.write_u32_be(pattern_handle, pattern_record).unwrap();
    loaded
        .memory
        .write_bytes(pattern_record + 20, &[0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0])
        .unwrap();
    loaded.cpu.gpr[3] = pattern_handle;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::BackPixPat,
        ),
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_BK_PIXPAT_OFFSET),
        Some(pattern_handle)
    );
    assert_eq!(
        loaded.toolbox_startup.quickdraw_back_pattern,
        [0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc, 0xde, 0xf0]
    );
}

#[test]
fn back_pat_in_one_color_port_does_not_change_another_ports_background() {
    // BackPat changes the current port's bkPixPat only: Imaging With
    // QuickDraw (1994), p. 3-48.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"BackPat")).unwrap();
    let port = PPC_DATA_BASE + 0x2000;
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(port, vec![0; 256]);
    loaded.memory.add_region(scratch, vec![0; 16]);
    loaded.memory.write_bytes(scratch, &[0xff; 8]).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 8, 10, 10, 20, 20).unwrap();
    let back_pat = PpcImportDispatcherTarget::QuickDrawCompatibility(
        PpcQuickDrawCompatibilityOperation::BackPat,
    );
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenCPort);
    loaded.cpu.gpr[3] = scratch;
    run_test_import(&mut loaded, back_pat);

    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let erased_pixel = |loaded: &mut PpcLoadedApp| {
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (15, 15), 17);
        loaded.cpu.gpr[3] = scratch + 8;
        run_test_import(loaded, PpcImportDispatcherTarget::EraseRect);
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (15, 15)).unwrap()
    };
    let background = erased_pixel(&mut loaded);
    loaded.cpu.gpr[3] = scratch;
    run_test_import(&mut loaded, back_pat);
    let patterned = erased_pixel(&mut loaded);
    assert_ne!(background, 17);
    assert_ne!(background, patterned, "the other port's pattern was used");

    // The public field sets the main port's pattern and no other's.
    loaded.toolbox_startup.quickdraw_back_pattern = [0; 8];
    assert_eq!(erased_pixel(&mut loaded), background);
    assert_eq!(loaded.toolbox_startup.port_back_pattern(port), [0xff; 8]);
    loaded.toolbox_startup.quickdraw_back_pattern = [0xff; 8];
    assert_eq!(erased_pixel(&mut loaded), patterned);

    // Reopening the first port gives it a white background pattern again.
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenCPort);
    assert_eq!(loaded.toolbox_startup.port_back_pattern(port), [0; 8]);
}

#[test]
fn rectangle_intersection_does_not_snapshot_unrelated_handles() {
    let pef = synthetic_pef_with_import(b"SectRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    for _ in 0..64 {
        assert_ne!(loaded.process_memory_manager.0.borrow_mut()
            .new_native_handle(&mut loaded.memory, 32, true), 0);
    }
    let rect = PPC_HEAP_BASE + 0x18000;
    loaded.memory.add_region(rect, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 20, 20).unwrap();
    ppc_write_rect(&mut loaded.memory, rect + 8, 10, 5, 30, 40).unwrap();
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = rect + 8;
    loaded.cpu.gpr[5] = rect;
    let snapshots = super::super::dispatch_imports::handle_snapshot_count;
    let before = snapshots();
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(ppc_read_rect(&mut loaded.memory, rect), Some((10, 5, 20, 20)));
    assert_eq!(snapshots(), before);
}

#[test]
fn hle_import_runner_handles_set_rect() {
    let pef = synthetic_pef_with_import(b"SetRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_HEAP_BASE;
    loaded.memory.add_region(rect_ptr, vec![0xaa; 8]);
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 20; // left
    loaded.cpu.gpr[5] = 10; // top
    loaded.cpu.gpr[6] = 120; // right
    loaded.cpu.gpr[7] = 80; // bottom

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], rect_ptr);
    assert_eq!(loaded.memory.read_u16_be(rect_ptr), Some(10));
    assert_eq!(loaded.memory.read_u16_be(rect_ptr + 2), Some(20));
    assert_eq!(loaded.memory.read_u16_be(rect_ptr + 4), Some(80));
    assert_eq!(loaded.memory.read_u16_be(rect_ptr + 6), Some(120));
}

#[test]
fn hle_import_runner_handles_union_rect_with_aliased_destination() {
    let pef = synthetic_pef_with_import(b"UnionRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let first = PPC_HEAP_BASE;
    let second = PPC_HEAP_BASE + 8;
    loaded.memory.add_region(first, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, first, 10, 30, 80, 100).unwrap();
    ppc_write_rect(&mut loaded.memory, second, -5, 40, 60, 120).unwrap();
    loaded.cpu.gpr[3] = first;
    loaded.cpu.gpr[4] = second;
    loaded.cpu.gpr[5] = first;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, first),
        Some((-5, 30, 80, 120))
    );
}

#[test]
fn hle_import_runner_handles_empty_rect() {
    let pef = synthetic_pef_with_import(b"EmptyRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_HEAP_BASE;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 10, 20, 10, 40).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);
}

#[test]
fn hle_import_runner_handles_set_pt() {
    let pef = synthetic_pef_with_import(b"SetPt");
    let mut loaded = load_pef_application(&pef).unwrap();
    let point_ptr = PPC_HEAP_BASE;
    loaded.memory.add_region(point_ptr, vec![0xaa; 4]);
    loaded.cpu.gpr[3] = point_ptr;
    loaded.cpu.gpr[4] = 123; // h
    loaded.cpu.gpr[5] = 45; // v

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(point_ptr), Some(45));
    assert_eq!(loaded.memory.read_u16_be(point_ptr + 2), Some(123));
}

#[test]
fn hle_import_runner_handles_equal_pt() {
    let pef = synthetic_pef_with_import(b"EqualPt");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = (45u32 << 16) | 123;
    loaded.cpu.gpr[4] = (45u32 << 16) | 123;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = (45u32 << 16) | 123;
    loaded.cpu.gpr[4] = (46u32 << 16) | 123;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn quickdraw_point_transforms_use_current_port_offset() {
    let pef = synthetic_pef_with_import(b"SetPt");
    let mut loaded = load_pef_application(&pef).unwrap();
    let point_ptr = PPC_HEAP_BASE;
    loaded.memory.add_region(point_ptr, vec![0; 4]);
    ppc_write_rect(&mut loaded.memory, PPC_MAIN_GWORLD + 16, 0, 0, 460, 590).unwrap();
    ppc_write_rect(&mut loaded.memory, PPC_MAIN_PIXMAP + 6, -20, -50, 460, 590).unwrap();
    loaded.memory.write_u16_be(point_ptr, 100).unwrap();
    loaded.memory.write_u16_be(point_ptr + 2, 200).unwrap();

    ppc_transform_port_point(&mut loaded.memory, PPC_MAIN_GWORLD, point_ptr, true).unwrap();
    assert_eq!(loaded.memory.read_u16_be(point_ptr), Some(120));
    assert_eq!(loaded.memory.read_u16_be(point_ptr + 2), Some(250));

    ppc_transform_port_point(&mut loaded.memory, PPC_MAIN_GWORLD, point_ptr, false).unwrap();
    assert_eq!(loaded.memory.read_u16_be(point_ptr), Some(100));
    assert_eq!(loaded.memory.read_u16_be(point_ptr + 2), Some(200));
}

#[test]
fn hle_import_runner_handles_pt_in_rect() {
    let pef = synthetic_pef_with_import(b"PtInRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_HEAP_BASE;
    loaded.memory.add_region(rect_ptr, vec![0xaa; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 10, 20, 30, 40).unwrap();
    loaded.cpu.gpr[3] = (10u32 << 16) | 20;
    loaded.cpu.gpr[4] = rect_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = (30u32 << 16) | 20;
    loaded.cpu.gpr[4] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn hle_import_runner_handles_offset_rect() {
    let pef = synthetic_pef_with_import(b"OffsetRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_HEAP_BASE;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 10, 20, 80, 120).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = (-3i16 as u16) as u32; // dh
    loaded.cpu.gpr[5] = 7; // dv

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], rect_ptr);
    assert_eq!(loaded.memory.read_u16_be(rect_ptr), Some(17));
    assert_eq!(loaded.memory.read_u16_be(rect_ptr + 2), Some(17));
    assert_eq!(loaded.memory.read_u16_be(rect_ptr + 4), Some(87));
    assert_eq!(loaded.memory.read_u16_be(rect_ptr + 6), Some(117));
}

#[test]
fn hle_import_runner_handles_map_rect() {
    let pef = synthetic_pef_with_import(b"MapRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_HEAP_BASE;
    let src_ptr = rect_ptr + 8;
    let dst_ptr = src_ptr + 8;
    loaded.memory.add_region(rect_ptr, vec![0; 24]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 20, 25, 60, 75).unwrap();
    ppc_write_rect(&mut loaded.memory, src_ptr, 10, 20, 110, 120).unwrap();
    ppc_write_rect(&mut loaded.memory, dst_ptr, -30, 200, 170, 600).unwrap();
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = src_ptr;
    loaded.cpu.gpr[5] = dst_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, rect_ptr),
        Some((-10, 220, 70, 420))
    );
}

#[test]
fn hle_import_runner_maps_points_between_rectangles() {
    // Inside Macintosh: Imaging With QuickDraw (1994), p. 3-106:
    // MapPt also extrapolates points outside the source rectangle.
    for (point, source, destination, expected) in [
        (
            (20, 25),
            (10, 20, 110, 120),
            (-30, 200, 170, 600),
            (-10, 220),
        ),
        (
            (120, 150),
            (10, 20, 110, 120),
            (-30, 200, 170, 600),
            (190, 720),
        ),
        (
            (45, 66),
            (10, 20, 10, 20),
            (-30, 200, 170, 600),
            (45, 66),
        ),
    ] {
        let pef = synthetic_pef_with_import(b"MapPt");
        let mut loaded = load_pef_application(&pef).unwrap();
        let point_ptr = PPC_HEAP_BASE;
        let src_ptr = point_ptr + 4;
        let dst_ptr = src_ptr + 8;
        loaded.memory.add_region(point_ptr, vec![0; 20]);
        loaded
            .memory
            .write_u16_be(point_ptr, point.0 as u16)
            .unwrap();
        loaded
            .memory
            .write_u16_be(point_ptr + 2, point.1 as u16)
            .unwrap();
        ppc_write_rect(&mut loaded.memory, src_ptr, source.0, source.1, source.2, source.3)
            .unwrap();
        ppc_write_rect(
            &mut loaded.memory,
            dst_ptr,
            destination.0,
            destination.1,
            destination.2,
            destination.3,
        )
        .unwrap();
        loaded.cpu.gpr[3] = point_ptr;
        loaded.cpu.gpr[4] = src_ptr;
        loaded.cpu.gpr[5] = dst_ptr;

        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(
            loaded.memory.read_u16_be(point_ptr).map(|v| v as i16),
            Some(expected.0)
        );
        assert_eq!(
            loaded.memory.read_u16_be(point_ptr + 2).map(|v| v as i16),
            Some(expected.1)
        );
    }
}

#[test]
fn hle_import_runner_quickdraw_outputs_are_all_or_nothing() {
    let pef = synthetic_pef_with_import(b"GetForeColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let color_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(color_ptr, vec![0xab; 4]);
    loaded.cpu.gpr[3] = color_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(color_ptr), Some(0xabab_abab));

    let pef = synthetic_pef_with_import(b"GetPort");
    let mut loaded = load_pef_application(&pef).unwrap();
    let port_ptr = PPC_DATA_BASE + 0x1080;
    loaded.memory.add_region(port_ptr, vec![0xba; 2]);
    loaded.cpu.gpr[3] = port_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u16_be(port_ptr), Some(0xbaba));

    let pef = synthetic_pef_with_import(b"GetGWorld");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(scratch, vec![0xcc; 6]);
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = scratch + 4;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    for offset in 0..6 {
        assert_eq!(loaded.memory.read_u8(scratch + offset), Some(0xcc));
    }

    let pef = synthetic_pef_with_import(b"DMGetGDeviceByDisplayID");
    let mut loaded = load_pef_application(&pef).unwrap();
    let gdevice_ptr = PPC_DATA_BASE + 0x1180;
    loaded.memory.add_region(gdevice_ptr, vec![0xcd; 2]);
    loaded.cpu.gpr[3] = PPC_DSP_DISPLAY_ID;
    loaded.cpu.gpr[4] = gdevice_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.memory.read_u16_be(gdevice_ptr), Some(0xcdcd));

    let pef = synthetic_pef_with_import(b"SetRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_DATA_BASE + 0x1200;
    loaded.memory.add_region(rect_ptr, vec![0xdd; 4]);
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 20;
    loaded.cpu.gpr[5] = 10;
    loaded.cpu.gpr[6] = 120;
    loaded.cpu.gpr[7] = 80;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(rect_ptr), Some(0xdddd_dddd));

    let pef = synthetic_pef_with_import(b"OffsetRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let rect_ptr = PPC_DATA_BASE + 0x1300;
    loaded.memory.add_region(rect_ptr, vec![0xee; 4]);
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 3;
    loaded.cpu.gpr[5] = 7;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(rect_ptr), Some(0xeeee_eeee));
}

#[test]
fn hle_import_runner_tracks_quickdraw_cursor_level() {
    let pef = synthetic_pef_with_import(b"HideCursor");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 0x1234_5678;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x1234_5678);
    assert_eq!(loaded.cursor_level(), -1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::HideCursor;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cursor_level(), -2);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ShowCursor;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cursor_level(), -1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ShowCursor;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cursor_level(), 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::ShowCursor;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cursor_level(), 0);

    loaded.cursor_state.set_level_for_test(-3);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::InitCursor;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cursor_level(), 0);
}

#[test]
fn hle_import_runner_obscure_cursor_preserves_cursor_level() {
    let pef = synthetic_pef_with_import(b"ObscureCursor");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cursor_state.set_level_for_test(-2);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cursor_level(), -2);
}

#[test]
fn hle_import_runner_shield_cursor_hides_until_show_cursor() {
    let pef = synthetic_pef_with_import(b"ShieldCursor");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 12;
    loaded.cpu.gpr[4] = 34;
    loaded.cpu.gpr[5] = PPC_HEAP_BASE + 0x40;
    loaded.cursor_state.set_level_for_test(-2);

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 12);
    assert_eq!(loaded.cpu.gpr[4], 34);
    assert_eq!(loaded.cpu.gpr[5], PPC_HEAP_BASE + 0x40);
    assert_eq!(loaded.cursor_level(), -3);
}

#[test]
fn cloned_native_adapter_detaches_process_cursor_state() {
    let loaded = load_pef_application(&synthetic_pef_with_import(b"TestImport")).unwrap();
    let detached = loaded.clone();
    let mut data = [0; 32];
    data[0] = 0x80;
    let mut mask = [0; 32];
    mask[0] = 0xc0;

    detached.cursor_state.hide();
    detached
        .cursor_state
        .install(crate::display::CursorImage::mono(data, mask, 3, 4));

    assert_eq!(loaded.cursor_level(), 0);
    assert_eq!(loaded.cursor_data(), Some(TrapDispatcher::default_arrow_cursor()));
    assert_eq!(detached.cursor_level(), -1);
    assert_eq!(detached.cursor_data(), Some((data, mask, 3, 4)));
}

#[test]
fn carbon_get_qd_globals_arrow_copies_cursor_and_returns_buffer() {
    let pef = synthetic_pef_with_loader(synthetic_loader_with_symbol_class(
        b"CarbonLib",
        b"GetQDGlobalsArrow",
        0x82,
        &[sm_index_reloc(0x30, 0)],
    ));
    let mut weak_loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        weak_loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::GetQDGlobalsArrow
    );
    assert_ne!(weak_loaded.imports[0].address, 0);
    assert_eq!(
        weak_loaded.memory.read_u32_be(PPC_DATA_BASE),
        Some(weak_loaded.imports[0].address)
    );

    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetQDGlobalsArrow")).unwrap();
    let out = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(out, vec![0; 68]);
    loaded.cpu.gpr[3] = out;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], out);

    let (data, mask, hot_v, hot_h) = crate::display::default_arrow_cursor();
    let mut cursor = [0; 68];
    loaded.memory.read_bytes_into(out, &mut cursor).unwrap();
    assert_eq!(&cursor[..32], &data);
    assert_eq!(&cursor[32..64], &mask);
    assert_eq!(i16::from_be_bytes([cursor[64], cursor[65]]), hot_v);
    assert_eq!(i16::from_be_bytes([cursor[66], cursor[67]]), hot_h);
}

#[test]
fn attached_cursor_visibility_mutations_cross_isa_immediately() {
    let pef = synthetic_pef_with_import(b"HideCursor");
    let mut native = load_pef_application(&pef).unwrap();
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);

    let probe = native.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(classic.cursor_level(), -1);
    assert!(!classic.cursor_visible());

    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_dialog(true, 0x053, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());
    assert_eq!(native.cursor_level(), 0);
}

#[test]
fn attached_cursor_image_mutations_cross_isa_immediately() {
    let pef = synthetic_pef_with_import(b"SetCursor");
    let mut native = load_pef_application(&pef).unwrap();
    let (mut classic, mut classic_cpu, mut classic_bus) = setup_with_port();
    let mut context = ProcessContext::default();
    classic.attach_unconverted_process_services(&mut context);
    native.attach_unconverted_process_services(&mut context);

    let native_cursor = PPC_DATA_BASE + 0x1000;
    let mut native_data = [0; 32];
    native_data[0] = 0x80;
    let mut native_mask = [0; 32];
    native_mask[0] = 0xc0;
    let mut cursor = vec![0; 68];
    cursor[..32].copy_from_slice(&native_data);
    cursor[32..64].copy_from_slice(&native_mask);
    cursor[64..66].copy_from_slice(&3u16.to_be_bytes());
    cursor[66..68].copy_from_slice(&4u16.to_be_bytes());
    native.memory.add_region(native_cursor, cursor);
    native.cpu.gpr[3] = native_cursor;

    let probe = native.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(classic.cursor_data(), Some((native_data, native_mask, 3, 4)));

    let classic_cursor = 0x0002_0000;
    let mut classic_data = [0; 32];
    classic_data[0] = 0x40;
    let mut classic_mask = [0; 32];
    classic_mask[0] = 0xe0;
    for (index, byte) in classic_data.iter().enumerate() {
        classic_bus.write_byte(classic_cursor + index as u32, *byte);
    }
    for (index, byte) in classic_mask.iter().enumerate() {
        classic_bus.write_byte(classic_cursor + 32 + index as u32, *byte);
    }
    classic_bus.write_word(classic_cursor + 64, 5);
    classic_bus.write_word(classic_cursor + 66, 6);
    classic_bus.write_long(TEST_SP, classic_cursor);
    classic_cpu.write_reg(Register::A7, TEST_SP);
    assert!(classic
        .dispatch_dialog(true, 0x051, &mut classic_cpu, &mut classic_bus)
        .unwrap()
        .is_ok());

    assert_eq!(native.cursor_data(), Some((classic_data, classic_mask, 5, 6)));
}

#[test]
fn hle_import_runner_handles_color_cursor_resources() {
    let pef = synthetic_pef_with_import(b"GetCCursor");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_current_resource_refnum(5);
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: 5,
        path: "Gridz Demo/Gridz Demo".to_string(),
        res_type: u32::from_be_bytes(*b"crsr"),
        res_id: 128,
        name: b"Gridz Cursor".to_vec(),
        data: (0..96).map(|value| value as u8).collect::<Vec<_>>().into(),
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
    let cursor_ptr = loaded.memory.read_u32_be(handle).unwrap();
    assert_eq!(loaded.memory.read_u8(cursor_ptr + 20), Some(20));
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 128;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], handle);

    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 999;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
}

#[test]
fn get_ccursor_materializes_independent_live_pixmap_and_color_table_handles() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetCCursor")).unwrap();
    loaded.set_current_resource_refnum(5);
    let mut data = vec![0; 2458];
    data[0..2].copy_from_slice(&0x8001u16.to_be_bytes());
    data[2..6].copy_from_slice(&96u32.to_be_bytes());
    data[6..10].copy_from_slice(&146u32.to_be_bytes());
    data[100..102].copy_from_slice(&0x8010u16.to_be_bytes());
    data[106..108].copy_from_slice(&16u16.to_be_bytes());
    data[108..110].copy_from_slice(&16u16.to_be_bytes());
    data[128..130].copy_from_slice(&8u16.to_be_bytes());
    data[138..142].copy_from_slice(&402u32.to_be_bytes());
    data[146] = 0x42;
    data[408..410].copy_from_slice(&255u16.to_be_bytes());
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: 5,
        path: "Color Cursor Fixture".to_string(),
        res_type: u32::from_be_bytes(*b"crsr"),
        res_id: 9999,
        name: vec![],
        data: data.into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    loaded.cpu.gpr[3] = 9999;

    assert_eq!(loaded.run_with_hle_imports(64).handled_import_count, 1);
    let cursor_handle = loaded.cpu.gpr[3];
    let cursor = loaded.memory.read_u32_be(cursor_handle).unwrap();
    let map_handle = loaded.memory.read_u32_be(cursor + 2).unwrap();
    let map = loaded.memory.read_u32_be(map_handle).unwrap();
    let pixel_handle = loaded.memory.read_u32_be(cursor + 6).unwrap();
    let pixels = loaded.memory.read_u32_be(pixel_handle).unwrap();
    let table_handle = loaded.memory.read_u32_be(map + 42).unwrap();
    let table = loaded.memory.read_u32_be(table_handle).unwrap();
    assert_eq!(loaded.memory.read_u32_be(map), Some(pixels));
    assert_eq!(loaded.memory.read_u8(pixels), Some(0x42));
    assert_eq!(loaded.memory.read_u16_be(table + 6), Some(255));
    assert_eq!(loaded.process_file_system.vfs_resources[0].handle, 0);

    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeCCursor);
    assert!(test_handle_records!(loaded).is_empty());
    for handle in [cursor_handle, map_handle, pixel_handle, table_handle] {
        assert_eq!(loaded.memory.read_u32_be(handle), Some(0));
    }
}

#[test]
fn hle_import_runner_handles_cursor_resources_and_system_fallbacks() {
    let pef = synthetic_pef_with_import(b"GetCursor");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_current_resource_refnum(5);
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: 5,
        path: "Gridz Demo/Gridz Demo".to_string(),
        res_type: u32::from_be_bytes(*b"CURS"),
        res_id: 128,
        name: b"Gridz Cursor".to_vec(),
        data: (0..68).map(|value| value as u8).collect::<Vec<_>>().into(),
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
    let cursor_ptr = loaded.memory.read_u32_be(handle).unwrap();
    assert_eq!(loaded.memory.read_u8(cursor_ptr + 20), Some(20));
    assert_eq!(loaded.test_resource_error(), PPC_NO_ERR);

    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 2;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let system_handle = loaded.cpu.gpr[3];
    assert_ne!(system_handle, 0);
    let system_cursor_ptr = loaded.memory.read_u32_be(system_handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(system_cursor_ptr + 64), Some(7));
    assert_eq!(loaded.memory.read_u16_be(system_cursor_ptr + 66), Some(7));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 2;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], system_handle);

    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 999;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.test_resource_error(), PPC_RES_NOT_FOUND_ERR);
}

#[test]
fn hle_import_runner_gets_plots_and_disposes_color_icons() {
    let pef = synthetic_pef_with_import(b"GetCIcon");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_current_resource_refnum(5);
    loaded.process_file_system.push_vfs_resource(PpcVfsResourceRecord {
        ref_num: 5,
        path: "Escape Velocity".to_string(),
        res_type: u32::from_be_bytes(*b"cicn"),
        res_id: 128,
        name: b"Pilot".to_vec(),
        data: test_one_bit_cicon().into(),
        raw_data: None,
        raw_attrs: None,
        attrs: 0,
        handle: 0,
    });
    loaded.cpu.gpr[3] = 128;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let icon_handle = loaded.cpu.gpr[3];
    let icon_ptr = loaded.memory.read_u32_be(icon_handle).unwrap();
    let color_table_handle = loaded.memory.read_u32_be(icon_ptr + 42).unwrap();
    let pixel_data_handle = loaded.memory.read_u32_be(icon_ptr + 78).unwrap();
    assert_ne!(icon_handle, 0);
    assert_ne!(color_table_handle, 0);
    assert_ne!(pixel_data_handle, 0);
    assert_eq!(
        loaded.memory.read_u32_be(icon_ptr + 50),
        Some(icon_ptr + 82)
    );
    assert_eq!(
        loaded.memory.read_u32_be(icon_ptr + 64),
        Some(icon_ptr + 83)
    );
    assert_eq!(test_handle_records!(loaded).len(), 3);

    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 1, 2, 2, 10).unwrap();
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::PlotCIcon;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = icon_handle;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, *loaded.current_gworld).unwrap();
    let red_index = pict::closest_clut_index(0xffff, 0, 0, &loaded.screen_clut);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(u16::from(red_index))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (5, 1)),
        Some(u16::from(red_index))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (6, 1)),
        Some(0)
    );

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DisposeCIcon;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = icon_handle;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(icon_handle), Some(0));
    assert!(test_handle_records!(loaded).is_empty());
    assert_eq!(loaded.free_handle_blocks().len(), 3);
}

#[test]
fn hle_import_runner_handles_color_cursor_procedures() {
    let pef = synthetic_pef_with_import(b"SetCCursor");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = PPC_HEAP_BASE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_HEAP_BASE);

    let pef = synthetic_pef_with_import(b"DisposeCCursor");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = PPC_HEAP_BASE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_HEAP_BASE);

    let pef = synthetic_pef_with_import(b"SetCursor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let cursor_ptr = PPC_DATA_BASE + 0x1000;
    let mut cursor = vec![0; 68];
    cursor[0] = 0x80;
    cursor[32] = 0xc0;
    cursor[64..66].copy_from_slice(&3u16.to_be_bytes());
    cursor[66..68].copy_from_slice(&4u16.to_be_bytes());
    loaded.memory.add_region(cursor_ptr, cursor);
    loaded.cpu.gpr[3] = cursor_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], cursor_ptr);
    let (data, mask, hot_v, hot_h) = loaded.cursor_data().expect("installed cursor");
    assert_eq!(data[0], 0x80);
    assert_eq!(mask[0], 0xc0);
    assert_eq!(hot_v, 3);
    assert_eq!(hot_h, 4);
}

#[test]
fn hle_import_runner_handles_color2_index() {
    let pef = synthetic_pef_with_import(b"Color2Index");
    let mut loaded = load_pef_application(&pef).unwrap();
    let color_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(color_ptr, vec![0; 8]);

    ppc_write_rgb_color(&mut loaded.memory, color_ptr, PPC_RGB_BLACK).unwrap();
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 255);

    ppc_write_rgb_color(&mut loaded.memory, color_ptr, PPC_RGB_WHITE).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);

    let teal = PpcRgbColor {
        red: 0,
        green: 0x8000,
        blue: 0x8000,
    };
    ppc_write_rgb_color(&mut loaded.memory, color_ptr, teal).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.cpu.gpr[3],
        u32::from(pict::closest_clut_index(
            teal.red,
            teal.green,
            teal.blue,
            &TrapDispatcher::standard_mac_8bpp_clut(),
        ))
    );

    loaded
        .memory
        .write_u16_be(PPC_MAIN_PIXMAP + 32, 16)
        .unwrap();
    ppc_write_rgb_color(&mut loaded.memory, color_ptr, PPC_RGB_WHITE).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = color_ptr;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x7fff);
}

#[test]
fn hle_import_runner_handles_index2_color() {
    let pef = synthetic_pef_with_import(b"Index2Color");
    let mut loaded = load_pef_application(&pef).unwrap();
    let color_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(color_ptr, vec![0; 8]);
    loaded.cpu.gpr[3] = 255;
    loaded.cpu.gpr[4] = color_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let [red, green, blue] = TrapDispatcher::standard_mac_8bpp_clut()[255];
    assert_eq!(
        ppc_read_rgb_color(&mut loaded.memory, color_ptr),
        Some(PpcRgbColor { red, green, blue })
    );
}

#[test]
fn index2_color_reverses_color2_index_on_direct_devices() {
    let pef = synthetic_pef_with_import(b"Color2Index");
    let mut loaded = load_pef_application(&pef).unwrap();
    let color_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(color_ptr, vec![0; 8]);
    let gdevice = loaded.memory.read_u32_be(PPC_MAIN_GDEVICE).unwrap();
    let pixmap_handle = loaded.memory.read_u32_be(gdevice + 22).unwrap();
    let pixmap = loaded.memory.read_u32_be(pixmap_handle).unwrap();
    let color = PpcRgbColor {
        red: 0xFFFF,
        green: 0x7FFF,
        blue: 0,
    };
    for (depth, pixel, displayed) in [
        (16, 0x7DE0, [0xFFFF, 0x7BDE, 0]),
        (32, 0x00FF_7F00, [0xFFFF, 0x7F7F, 0]),
    ] {
        loaded.memory.write_u16_be(pixmap + 30, 16).unwrap();
        loaded.memory.write_u16_be(pixmap + 32, depth).unwrap();
        ppc_write_rgb_color(&mut loaded.memory, color_ptr, color).unwrap();
        for (target, argument) in [
            (PpcImportDispatcherTarget::Color2Index, color_ptr),
            (PpcImportDispatcherTarget::Index2Color, pixel),
        ] {
            loaded.imports[0].dispatcher_target = target;
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = argument;
            loaded.cpu.gpr[4] = color_ptr;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None);
            if target == PpcImportDispatcherTarget::Color2Index {
                assert_eq!(loaded.cpu.gpr[3], pixel, "depth {depth}");
            }
        }
        let [red, green, blue] = displayed;
        assert_eq!(
            ppc_read_rgb_color(&mut loaded.memory, color_ptr),
            Some(PpcRgbColor { red, green, blue }),
            "depth {depth}"
        );
    }
}

#[test]
fn restore_entries_updates_selected_device_colors_without_reseeding() {
    let pef = synthetic_pef_with_import(b"RestoreEntries");
    let mut loaded = load_pef_application(&pef).unwrap();
    let mut source_bytes = vec![0; 24];
    source_bytes[0..4].copy_from_slice(&0x1234_5678u32.to_be_bytes());
    source_bytes[6..8].copy_from_slice(&1u16.to_be_bytes());
    source_bytes[8..10].copy_from_slice(&9u16.to_be_bytes());
    source_bytes[10..12].copy_from_slice(&0x1111u16.to_be_bytes());
    source_bytes[12..14].copy_from_slice(&0x2222u16.to_be_bytes());
    source_bytes[14..16].copy_from_slice(&0x3333u16.to_be_bytes());
    source_bytes[16..18].copy_from_slice(&10u16.to_be_bytes());
    source_bytes[18..20].copy_from_slice(&0x4444u16.to_be_bytes());
    source_bytes[20..22].copy_from_slice(&0x5555u16.to_be_bytes());
    source_bytes[22..24].copy_from_slice(&0x6666u16.to_be_bytes());
    let source = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &source_bytes,
    );
    let selection = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(selection, vec![0; 6]);
    loaded.memory.write_u16_be(selection, 1).unwrap();
    loaded.memory.write_u16_be(selection + 2, 42).unwrap();
    loaded.memory.write_u16_be(selection + 4, 300).unwrap();
    let destination = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
    let original_seed = loaded.memory.read_u32_be(destination).unwrap();
    let original_sp = loaded.cpu.gpr[1];
    loaded.cpu.gpr[3] = source;
    loaded.cpu.gpr[4] = PPC_MAIN_CTABLE_HANDLE;
    loaded.cpu.gpr[5] = selection;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[1], original_sp);
    assert_eq!(loaded.screen_clut[42], [0x1111, 0x2222, 0x3333]);
    assert_eq!(loaded.memory.read_u16_be(destination + 8 + 42 * 8), Some(9));
    assert_eq!(
        loaded.memory.read_u16_be(destination + 10 + 42 * 8),
        Some(0x1111)
    );
    assert_eq!(loaded.memory.read_u32_be(destination), Some(original_seed));
    assert_eq!(loaded.memory.read_u16_be(selection + 4), Some(u16::MAX));
}

#[test]
fn direct_video_set_entries_updates_screen_clut() {
    let parameter_block = 0x2000;
    let request = 0x2100;
    let table = 0x2200;
    let mut memory = PpcSectionMem::new();
    memory.add_region(parameter_block, vec![0; 64]);
    memory.add_region(request, vec![0; 8]);
    memory.add_region(table, vec![0; 8]);
    memory.write_u16_be(parameter_block + 26, 8).unwrap();
    memory.write_u32_be(parameter_block + 28, request).unwrap();
    memory.write_u32_be(request, table).unwrap();
    memory.write_u16_be(request + 4, 7).unwrap();
    memory.write_u16_be(request + 6, 0).unwrap();
    memory.write_u16_be(table, 99).unwrap();
    memory.write_u16_be(table + 2, 0x1111).unwrap();
    memory.write_u16_be(table + 4, 0x2222).unwrap();
    memory.write_u16_be(table + 6, 0x3333).unwrap();
    let mut screen_clut = [[0; 3]; 256];
    let display_gamma = SharedProcessDisplayGamma::default();
    let mut startup = PpcToolboxStartupState::default();
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = parameter_block;

    assert_eq!(
        ppc_pb_control(
            &cpu,
            &mut memory,
            0,
            &mut screen_clut,
            &display_gamma,
            &mut startup,
        ),
        PPC_NO_ERR
    );
    assert_eq!(screen_clut[7], [0x1111, 0x2222, 0x3333]);
    assert_eq!(display_gamma.table(), crate::display::linear_display_gamma());
    assert_eq!(memory.read_u16_be(parameter_block + 16), Some(0));

    let installed_gamma = [[42; 256]; 3];
    display_gamma.install(installed_gamma);
    assert_eq!(
        ppc_pb_control(
            &cpu,
            &mut memory,
            0,
            &mut screen_clut,
            &display_gamma,
            &mut startup,
        ),
        PPC_NO_ERR
    );
    assert_eq!(display_gamma.table(), installed_gamma);
}

#[test]
fn video_status_returns_device_owned_linear_gamma_table() {
    let pef = synthetic_pef_with_import(b"PBStatusSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let parameter_block = PPC_DATA_BASE + 0x1000;
    let vd_gamma = parameter_block + 64;
    loaded.memory.add_region(parameter_block, vec![0; 128]);
    loaded.memory.write_u16_be(parameter_block + 24, 0).unwrap();
    loaded.memory.write_u16_be(parameter_block + 26, 8).unwrap();
    loaded
        .memory
        .write_u32_be(parameter_block + 28, vd_gamma)
        .unwrap();
    loaded.cpu.gpr[3] = parameter_block;

    assert_eq!(ppc_pb_status(&loaded.cpu, &mut loaded.memory), PPC_NO_ERR);
    assert_eq!(loaded.memory.read_u16_be(parameter_block + 16), Some(0));
    assert_eq!(
        loaded.memory.read_u32_be(vd_gamma),
        Some(PPC_MAIN_GAMMA_TABLE)
    );
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GAMMA_TABLE), Some(0));
    assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GAMMA_TABLE + 6), Some(1));
    assert_eq!(
        loaded.memory.read_u16_be(PPC_MAIN_GAMMA_TABLE + 8),
        Some(256)
    );
    assert_eq!(
        loaded.memory.read_u16_be(PPC_MAIN_GAMMA_TABLE + 10),
        Some(8)
    );
    for value in 0..256u32 {
        assert_eq!(
            loaded.memory.read_u8(PPC_MAIN_GAMMA_TABLE + 12 + value),
            Some(value as u8)
        );
    }
}

#[test]
fn synthetic_main_color_table_does_not_overlap_gamma_storage() {
    let color_table_end = PPC_MAIN_CTABLE + PPC_MAIN_CTABLE_SIZE;
    let gamma_table_end = PPC_MAIN_GAMMA_TABLE + PPC_MAIN_GAMMA_TABLE_SIZE;

    assert!(
        color_table_end <= PPC_MAIN_GAMMA_TABLE || gamma_table_end <= PPC_MAIN_CTABLE,
        "the 256-entry ColorTable and device GammaTbl must occupy disjoint storage"
    );
}

#[test]
fn video_control_installs_three_channel_gamma_table() {
    let parameter_block = 0x2000;
    let vd_gamma = 0x2100;
    let table = 0x2200;
    let mut memory = PpcSectionMem::new();
    memory.add_region(parameter_block, vec![0; 64]);
    memory.add_region(vd_gamma, vec![0; 4]);
    memory.add_region(table, vec![0; 24]);
    memory.write_u16_be(parameter_block + 26, 4).unwrap();
    memory.write_u32_be(parameter_block + 28, vd_gamma).unwrap();
    memory.write_u32_be(vd_gamma, table).unwrap();
    memory.write_u16_be(table, 0).unwrap();
    memory.write_u16_be(table + 2, 0).unwrap();
    memory.write_u16_be(table + 4, 0).unwrap();
    memory.write_u16_be(table + 6, 3).unwrap();
    memory.write_u16_be(table + 8, 4).unwrap();
    memory.write_u16_be(table + 10, 2).unwrap();
    memory
        .write_bytes(table + 12, &[0, 10, 20, 30, 1, 11, 21, 31, 2, 12, 22, 32])
        .unwrap();
    let mut screen_clut = [[0; 3]; 256];
    let display_gamma = SharedProcessDisplayGamma::default();
    let mut startup = PpcToolboxStartupState::default();
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = parameter_block;

    assert_eq!(
        ppc_pb_control(
            &cpu,
            &mut memory,
            0,
            &mut screen_clut,
            &display_gamma,
            &mut startup,
        ),
        PPC_NO_ERR
    );
    let installed = display_gamma.table();
    assert_eq!(installed[0][0], 0);
    assert_eq!(installed[0][64], 10);
    assert_eq!(installed[0][255], 30);
    assert_eq!(installed[1][64], 11);
    assert_eq!(installed[2][255], 32);
    assert!(display_gamma.is_explicit());
}

#[test]
fn direct_video_set_entries_does_not_replace_quickdraws_logical_color_table() {
    let pef = synthetic_pef_with_import(b"PBControlSync");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let parameter_block = scratch;
    let request = scratch + 0x100;
    let table = scratch + 0x200;
    loaded.memory.add_region(scratch, vec![0; 0x300]);
    loaded.memory.write_u16_be(parameter_block + 26, 8).unwrap();
    loaded
        .memory
        .write_u32_be(parameter_block + 28, request)
        .unwrap();
    loaded.memory.write_u32_be(request, table).unwrap();
    loaded.memory.write_u16_be(request + 4, 7).unwrap();
    loaded.memory.write_u16_be(request + 6, 0).unwrap();
    loaded.memory.write_u16_be(table, 7).unwrap();
    loaded.memory.write_u16_be(table + 2, 0x1111).unwrap();
    loaded.memory.write_u16_be(table + 4, 0x2222).unwrap();
    loaded.memory.write_u16_be(table + 6, 0x3333).unwrap();
    let ctable_handle =
        ppc_gdevice_ctable_handle(&mut loaded.memory, *loaded.current_gdevice).unwrap();
    let logical_before = ppc_read_ctable_clut(
        &mut loaded.memory,
        ctable_handle,
        &loaded.color_manager_clut,
    )
    .unwrap();
    let screen_clut = loaded.screen_clut;
    let display_gamma = loaded.display_gamma.shared_handle();
    let mut startup = loaded.toolbox_startup;
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = parameter_block;

    assert_eq!(
        screen_clut.with_mut(|screen_clut| ppc_pb_control(
            &cpu,
            &mut loaded.memory,
            *loaded.current_gdevice,
            screen_clut,
            &display_gamma,
            &mut startup,
        )),
        PPC_NO_ERR
    );
    assert_eq!(screen_clut[7], [0x1111, 0x2222, 0x3333]);
    assert_eq!(
        ppc_read_ctable_clut(
            &mut loaded.memory,
            ctable_handle,
            &loaded.color_manager_clut,
        )
        .unwrap(),
        logical_before
    );
}

#[test]
fn ppc_rgb2hsl_converts_primary_and_gray_colors() {
    let rgb = 0x2000;
    let hsl = 0x2100;
    let mut memory = PpcSectionMem::new();
    memory.add_region(rgb, vec![0; 0x200]);
    memory.write_u16_be(rgb, 0xffff).unwrap();
    memory.write_u16_be(rgb + 2, 0).unwrap();
    memory.write_u16_be(rgb + 4, 0).unwrap();

    assert!(ppc_rgb2hsl(&mut memory, rgb, hsl));
    assert_eq!(memory.read_u16_be(hsl), Some(0));
    assert_eq!(memory.read_u16_be(hsl + 2), Some(0xffff));
    assert_eq!(memory.read_u16_be(hsl + 4), Some(0x8000));

    memory.write_u16_be(rgb, 0x2468).unwrap();
    memory.write_u16_be(rgb + 2, 0x2468).unwrap();
    memory.write_u16_be(rgb + 4, 0x2468).unwrap();
    assert!(ppc_rgb2hsl(&mut memory, rgb, hsl));
    assert_eq!(memory.read_u16_be(hsl), Some(0));
    assert_eq!(memory.read_u16_be(hsl + 2), Some(0));
    assert_eq!(memory.read_u16_be(hsl + 4), Some(0x2468));
}

#[test]
fn ppc_rgb2hsv_converts_primary_and_gray_colors() {
    let rgb = 0x2000;
    let hsv = 0x2100;
    let mut memory = PpcSectionMem::new();
    memory.add_region(rgb, vec![0; 0x200]);
    memory.write_u16_be(rgb, 0).unwrap();
    memory.write_u16_be(rgb + 2, 0xffff).unwrap();
    memory.write_u16_be(rgb + 4, 0).unwrap();

    assert!(ppc_rgb2hsv(&mut memory, rgb, hsv));
    assert_eq!(memory.read_u16_be(hsv), Some(0x5555));
    assert_eq!(memory.read_u16_be(hsv + 2), Some(0xffff));
    assert_eq!(memory.read_u16_be(hsv + 4), Some(0xffff));

    memory.write_u16_be(rgb, 0x2468).unwrap();
    memory.write_u16_be(rgb + 2, 0x2468).unwrap();
    memory.write_u16_be(rgb + 4, 0x2468).unwrap();
    assert!(ppc_rgb2hsv(&mut memory, rgb, hsv));
    assert_eq!(memory.read_u16_be(hsv), Some(0));
    assert_eq!(memory.read_u16_be(hsv + 2), Some(0));
    assert_eq!(memory.read_u16_be(hsv + 4), Some(0x2468));

    memory.write_u16_be(hsv, 0xaaaa).unwrap();
    memory.write_u16_be(hsv + 2, 0xffff).unwrap();
    memory.write_u16_be(hsv + 4, 0xffff).unwrap();
    assert!(ppc_hsv2rgb(&mut memory, hsv, rgb));
    assert_eq!(memory.read_u16_be(rgb), Some(0));
    assert_eq!(memory.read_u16_be(rgb + 2), Some(0));
    assert_eq!(memory.read_u16_be(rgb + 4), Some(0xffff));
}

#[test]
fn protected_ppc_clut_entries_are_unchanged_by_set_entries() {
    let table = 0x2000;
    let mut memory = PpcSectionMem::new();
    memory.add_region(table, vec![0; 8]);
    memory.write_u16_be(table, 7).unwrap();
    memory.write_u16_be(table + 2, 0x1111).unwrap();
    memory.write_u16_be(table + 4, 0x2222).unwrap();
    memory.write_u16_be(table + 6, 0x3333).unwrap();
    let mut screen_clut = [[0; 3]; 256];
    let mut startup = PpcToolboxStartupState::default();
    ppc_set_clut_entry_flag(&mut startup.clut_protected, 7, true);

    let protected = startup.clut_protected;
    assert!(ppc_apply_set_entries(
        &mut memory,
        -1,
        0,
        table,
        0,
        &mut screen_clut,
        &protected,
        None,
        true,
        &mut startup,
    ));
    assert_eq!(screen_clut[7], [0, 0, 0]);

    ppc_set_clut_entry_flag(&mut startup.clut_protected, 7, false);
    let protected = startup.clut_protected;
    assert!(ppc_apply_set_entries(
        &mut memory,
        -1,
        0,
        table,
        0,
        &mut screen_clut,
        &protected,
        None,
        true,
        &mut startup,
    ));
    assert_eq!(screen_clut[7], [0x1111, 0x2222, 0x3333]);
}

#[test]
fn black_stays_on_the_last_clut_entry_after_a_set_entries_fade_to_black() {
    // Escape Velocity fades the 8-bit screen to black by calling SetEntries
    // with every entry black, paints the screen black, and fades back in.
    // Black must land on entry 255, not the first tied entry (white once
    // the palette is restored). Imaging With QuickDraw (1994), p. 4-82.
    let table = 0x2000;
    let mut memory = PpcSectionMem::new();
    memory.add_region(table, vec![0; 256 * 8]);
    let mut screen_clut = TrapDispatcher::standard_mac_8bpp_clut();
    let mut startup = PpcToolboxStartupState::default();
    assert!(ppc_apply_set_entries(
        &mut memory,
        0,
        255,
        table,
        0,
        &mut screen_clut,
        &[false; 256],
        None,
        true,
        &mut startup,
    ));
    assert!(screen_clut.iter().all(|entry| *entry == [0; 3]));

    assert_eq!(ppc_rgb_color_to_index_in_clut(PPC_RGB_BLACK, &screen_clut, 256), 255);
    let bits = PpcPixMapBits {
        base_addr: 0,
        row_bytes: 1,
        top: 0,
        left: 0,
        bottom: 1,
        right: 1,
        width: 1,
        height: 1,
        depth: 8,
    };
    assert_eq!(ppc_rgb_to_pixmap_pixel(bits, [0; 3], Some(&screen_clut)), Some(255));
    // A 4-bit destination pins black to its own last entry.
    assert_eq!(ppc_rgb_color_to_index_in_clut(PPC_RGB_BLACK, &screen_clut, 16), 15);

    // With the standard palette back, white and black keep their reserved
    // endpoints and other colours still match by distance.
    let standard = TrapDispatcher::standard_mac_8bpp_clut();
    assert_eq!(ppc_rgb_color_to_index_in_clut(PPC_RGB_WHITE, &standard, 256), 0);
    assert_eq!(ppc_rgb_color_to_index_in_clut(PPC_RGB_BLACK, &standard, 256), 255);
    let red = PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    };
    let red_index = ppc_rgb_color_to_index_in_clut(red, &standard, 256);
    assert_eq!(standard[usize::from(red_index)], [0xffff, 0, 0]);
}

#[test]
fn ppc_clut_entry_flags_ignore_invalid_indices_and_can_be_cleared() {
    let mut flags = [false; 256];
    ppc_set_clut_entry_flag(&mut flags, 3, true);
    ppc_set_clut_entry_flag(&mut flags, -1, true);
    ppc_set_clut_entry_flag(&mut flags, 256, true);
    assert!(flags[3]);
    assert_eq!(flags.iter().filter(|flag| **flag).count(), 1);

    ppc_set_clut_entry_flag(&mut flags, 3, false);
    assert!(!flags[3]);
}

#[test]
fn color_manager_entry_flags_are_scoped_per_gdevice() {
    let mut startup = PpcToolboxStartupState::default();
    let other_gdevice = PPC_DATA_BASE + 0x9000;
    ppc_set_clut_entry_flag(
        ppc_device_clut_protected_mut(&mut startup, other_gdevice),
        7,
        true,
    );
    ppc_set_clut_entry_flag(
        ppc_device_clut_reserved_mut(&mut startup, other_gdevice),
        8,
        true,
    );

    assert!(!ppc_device_clut_protected(&startup, PPC_MAIN_GDEVICE)[7]);
    assert!(!ppc_device_clut_reserved(&startup, PPC_MAIN_GDEVICE)[8]);
    assert!(ppc_device_clut_protected(&startup, other_gdevice)[7]);
    assert!(ppc_device_clut_reserved(&startup, other_gdevice)[8]);
}

#[test]
fn make_itable_resizes_target_and_excludes_reserved_colors() {
    let heap_base = 0x3000;
    let heap_limit = heap_base + 0x20_000;
    let mut memory = PpcSectionMem::new();
    memory.add_region(heap_base, vec![0; (heap_limit - heap_base) as usize]);
    let mut heap_cursor = heap_base;
    let mut handles = Vec::new();
    let mut ctable = Vec::new();
    ctable.extend_from_slice(&0x1234_5678u32.to_be_bytes());
    ctable.extend_from_slice(&0u16.to_be_bytes());
    ctable.extend_from_slice(&1u16.to_be_bytes());
    for (index, color) in [(7u16, [0u16, 0, 0]), (9u16, [0xffffu16; 3])] {
        ctable.extend_from_slice(&index.to_be_bytes());
        for component in color {
            ctable.extend_from_slice(&component.to_be_bytes());
        }
    }
    let ctable_handle = ppc_alloc_handle_with_bytes(
        &mut memory,
        &mut heap_cursor,
        heap_limit,
        &mut handles,
        &ctable,
    );
    let itable_handle = ppc_alloc_handle(
        &mut memory,
        &mut heap_cursor,
        heap_limit,
        &mut handles,
        1,
        true,
    );
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = ctable_handle;
    cpu.gpr[4] = itable_handle;
    cpu.gpr[5] = 4;
    let mut startup = PpcToolboxStartupState::default();
    ppc_set_clut_entry_flag(&mut startup.clut_reserved, 7, true);
    let mut last_mem_error = PPC_NO_ERR;

    ppc_make_itable(
        &cpu,
        None,
        &mut memory,
        &mut heap_cursor,
        heap_limit,
        &mut last_mem_error,
        &mut handles,
        PPC_MAIN_GDEVICE,
        &mut [[0; 3]; 256],
        &mut startup,
    );

    assert_eq!(*startup.last_quickdraw_error, PPC_NO_ERR);
    let record = handles
        .iter()
        .find(|record| record.handle == itable_handle)
        .unwrap();
    assert_eq!(record.size, 6 + 4096);
    let itable = memory.read_u32_be(itable_handle).unwrap();
    assert_eq!(memory.read_u32_be(itable), Some(0x1234_5678));
    assert_eq!(memory.read_u16_be(itable + 4), Some(4));
    assert!(ppc_memory_read_bytes(&mut memory, itable + 6, 4096)
        .unwrap()
        .iter()
        .all(|index| *index == 9));
}

#[test]
fn make_itable_reports_invalid_resolution_without_touching_target() {
    let heap_base = 0x3000;
    let heap_limit = heap_base + 0x1000;
    let mut memory = PpcSectionMem::new();
    memory.add_region(heap_base, vec![0; (heap_limit - heap_base) as usize]);
    let mut heap_cursor = heap_base;
    let mut handles = Vec::new();
    let itable_handle = ppc_alloc_handle_with_bytes(
        &mut memory,
        &mut heap_cursor,
        heap_limit,
        &mut handles,
        b"unchanged",
    );
    let mut cpu = PpcCpu::new();
    cpu.gpr[4] = itable_handle;
    cpu.gpr[5] = 2;
    let mut startup = PpcToolboxStartupState::default();
    let mut last_mem_error = PPC_NO_ERR;

    ppc_make_itable(
        &cpu,
        None,
        &mut memory,
        &mut heap_cursor,
        heap_limit,
        &mut last_mem_error,
        &mut handles,
        0,
        &mut [[0; 3]; 256],
        &mut startup,
    );

    assert_eq!(*startup.last_quickdraw_error, PPC_C_RES_ERR);
    let itable = memory.read_u32_be(itable_handle).unwrap();
    assert_eq!(
        ppc_memory_read_bytes(&mut memory, itable, 9),
        Some(b"unchanged".to_vec())
    );
}

#[test]
fn import_bindings_classify_picture_bootstrap_imports() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPicture"),
        PpcImportDispatcherTarget::GetPicture
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPixPat"),
        PpcImportDispatcherTarget::GetPixPat
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPictInfo"),
        PpcImportDispatcherTarget::GetPictInfo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DrawPicture"),
        PpcImportDispatcherTarget::DrawPicture
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "KillPicture"),
        PpcImportDispatcherTarget::KillPicture
    );
}


#[test]
fn import_bindings_classify_rect_utility_imports() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetRect"),
        PpcImportDispatcherTarget::SetRect
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "UnionRect"),
        PpcImportDispatcherTarget::UnionRect
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetPt"),
        PpcImportDispatcherTarget::SetPt
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LocalToGlobal"),
        PpcImportDispatcherTarget::LocalToGlobal
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GlobalToLocal"),
        PpcImportDispatcherTarget::GlobalToLocal
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PtInRect"),
        PpcImportDispatcherTarget::PtInRect
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "OffsetRect"),
        PpcImportDispatcherTarget::OffsetRect
    );
}

#[test]
fn import_bindings_classify_quickdraw_bootstrap_noops() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "InitCursor"),
        PpcImportDispatcherTarget::InitCursor
    );
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "InitCursor"),
        PpcImportDispatcherTarget::InitCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HideCursor"),
        PpcImportDispatcherTarget::HideCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ShowCursor"),
        PpcImportDispatcherTarget::ShowCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ShieldCursor"),
        PpcImportDispatcherTarget::ShieldCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetCursor"),
        PpcImportDispatcherTarget::GetCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetCursor"),
        PpcImportDispatcherTarget::SetCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetCCursor"),
        PpcImportDispatcherTarget::GetCCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetCIcon"),
        PpcImportDispatcherTarget::GetCIcon
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PlotCIcon"),
        PpcImportDispatcherTarget::PlotCIcon
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DisposeCIcon"),
        PpcImportDispatcherTarget::DisposeCIcon
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetCCursor"),
        PpcImportDispatcherTarget::SetCCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DisposeCCursor"),
        PpcImportDispatcherTarget::DisposeCCursor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetForeColor"),
        PpcImportDispatcherTarget::GetForeColor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetBackColor"),
        PpcImportDispatcherTarget::GetBackColor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ForeColor"),
        PpcImportDispatcherTarget::ForeColor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "BackColor"),
        PpcImportDispatcherTarget::BackColor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "RGBForeColor"),
        PpcImportDispatcherTarget::RGBForeColor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "RGBBackColor"),
        PpcImportDispatcherTarget::RGBBackColor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "Color2Index"),
        PpcImportDispatcherTarget::Color2Index
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "Index2Color"),
        PpcImportDispatcherTarget::Index2Color
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "MoveTo"),
        PpcImportDispatcherTarget::MoveTo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LineTo"),
        PpcImportDispatcherTarget::LineTo
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DrawChar"),
        PpcImportDispatcherTarget::DrawChar
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DrawString"),
        PpcImportDispatcherTarget::DrawString
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DrawText"),
        PpcImportDispatcherTarget::DrawText
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "TextMode"),
        PpcImportDispatcherTarget::TextMode
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "TextSize"),
        PpcImportDispatcherTarget::TextSize
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PaintRect"),
        PpcImportDispatcherTarget::PaintRect
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "EraseRect"),
        PpcImportDispatcherTarget::EraseRect
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "InvertRect"),
        PpcImportDispatcherTarget::InvertRect
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "FrameRect"),
        PpcImportDispatcherTarget::FrameRect
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "InvalRect"),
        PpcImportDispatcherTarget::InvalRect
    );
}

#[test]
fn import_bindings_classify_classic_quickdraw_shape_imports() {
    for (symbol, target) in [
        ("Move", PpcImportDispatcherTarget::Move),
        ("Line", PpcImportDispatcherTarget::Line),
        ("GetPen", PpcImportDispatcherTarget::GetPen),
        ("HidePen", PpcImportDispatcherTarget::HidePen),
        ("ShowPen", PpcImportDispatcherTarget::ShowPen),
        ("GetClip", PpcImportDispatcherTarget::GetClip),
        ("SetClip", PpcImportDispatcherTarget::SetClip),
        ("FillRect", PpcImportDispatcherTarget::FillRect),
        ("FrameOval", PpcImportDispatcherTarget::FrameOval),
        ("PaintOval", PpcImportDispatcherTarget::PaintOval),
        ("EraseOval", PpcImportDispatcherTarget::EraseOval),
        ("PaintArc", PpcImportDispatcherTarget::PaintArc),
        ("FrameRgn", PpcImportDispatcherTarget::FrameRgn),
        ("PaintRgn", PpcImportDispatcherTarget::PaintRgn),
        ("FillRgn", PpcImportDispatcherTarget::FillRgn),
        ("FillCRgn", PpcImportDispatcherTarget::FillCRgn),
        ("InvertRgn", PpcImportDispatcherTarget::InvertRgn),
        ("FillCRect", PpcImportDispatcherTarget::FillCRect),
        ("PtInRgn", PpcImportDispatcherTarget::PtInRgn),
        ("RectInRgn", PpcImportDispatcherTarget::RectInRgn),
        ("OpenPoly", PpcImportDispatcherTarget::OpenPoly),
        ("ClosePoly", PpcImportDispatcherTarget::ClosePoly),
        ("KillPoly", PpcImportDispatcherTarget::KillPoly),
        ("PaintPoly", PpcImportDispatcherTarget::PaintPoly),
        ("FramePoly", PpcImportDispatcherTarget::FramePoly),
        ("FillPoly", PpcImportDispatcherTarget::FillPoly),
        ("ErasePoly", PpcImportDispatcherTarget::ErasePoly),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            target,
            "{symbol}"
        );
        if ["FillCRgn", "FillRgn", "FillCRect", "FrameRgn", "PaintRgn", "InvertRgn"].contains(&symbol) {
            assert_eq!(
                dispatcher_target_for_import("CarbonLib", symbol),
                target,
                "CarbonLib {symbol}"
            );
        }
    }
}


#[test]
fn new_pixpat_allocates_device_pixmap_and_pattern_handles() {
    let pef = synthetic_pef_with_import(b"NewPixPat");
    let mut loaded = load_pef_application(&pef).unwrap();

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    let handle = loaded.cpu.gpr[3];
    assert_ne!(handle, 0);
    let record = loaded.memory.read_u32_be(handle).unwrap();
    assert_eq!(loaded.memory.read_u16_be(record), Some(1));
    let pixmap_handle = loaded.memory.read_u32_be(record + 2).unwrap();
    let pixmap = loaded.memory.read_u32_be(pixmap_handle).unwrap();
    let color_table_handle = loaded.memory.read_u32_be(pixmap + 42).unwrap();
    assert_ne!(color_table_handle, 0);
    let mut owned = vec![handle, pixmap_handle, color_table_handle];
    for offset in [6, 10, 16] {
        let nested = loaded.memory.read_u32_be(record + offset).unwrap();
        assert_ne!(nested, 0);
        assert_ne!(loaded.memory.read_u32_be(nested), Some(0));
        owned.push(nested);
    }
    let mut gray = [0; 8];
    loaded.memory.read_bytes_into(record + 20, &mut gray).unwrap();
    assert_eq!(gray, [0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55, 0xAA, 0x55]);

    loaded.cpu.gpr[3] = handle;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::DisposePixPat,
        ),
    );
    for nested in owned {
        assert!(!test_handle_records!(loaded)
            .iter()
            .any(|record| record.handle == nested));
    }
}

#[test]
fn quickdraw_compatibility_imports_pre_resolve_to_typed_operations() {
    for (symbol, operation) in [
        ("AnimateEntry", PpcQuickDrawCompatibilityOperation::AnimateEntry),
        ("AnimatePalette", PpcQuickDrawCompatibilityOperation::AnimatePalette),
        ("BackPat", PpcQuickDrawCompatibilityOperation::BackPat),
        ("BackPixPat", PpcQuickDrawCompatibilityOperation::BackPixPat),
        ("ClosePicture", PpcQuickDrawCompatibilityOperation::ClosePicture),
        ("CopyDeepMask", PpcQuickDrawCompatibilityOperation::CopyDeepMask),
        ("CopyMask", PpcQuickDrawCompatibilityOperation::CopyMask),
        ("CopyPalette", PpcQuickDrawCompatibilityOperation::CopyPalette),
        ("CTab2Palette", PpcQuickDrawCompatibilityOperation::Ctab2Palette),
        ("DisposeGDevice", PpcQuickDrawCompatibilityOperation::DisposeGDevice),
        ("DisposePalette", PpcQuickDrawCompatibilityOperation::DisposePalette),
        ("DisposePixPat", PpcQuickDrawCompatibilityOperation::DisposePixPat),
        ("Exp1to3", PpcQuickDrawCompatibilityOperation::Exp1To3),
        ("Exp1to6", PpcQuickDrawCompatibilityOperation::Exp1To6),
        ("GetCPixel", PpcQuickDrawCompatibilityOperation::GetCPixel),
        ("GetEntryColor", PpcQuickDrawCompatibilityOperation::GetEntryColor),
        ("GetEntryUsage", PpcQuickDrawCompatibilityOperation::GetEntryUsage),
        ("GetItemIcon", PpcQuickDrawCompatibilityOperation::GetItemIcon),
        ("GetItemStyle", PpcQuickDrawCompatibilityOperation::GetItemStyle),
        ("GetNewPalette", PpcQuickDrawCompatibilityOperation::GetNewPalette),
        ("NewGDevice", PpcQuickDrawCompatibilityOperation::NewGDevice),
        ("NewPalette", PpcQuickDrawCompatibilityOperation::NewPalette),
        ("NewPixPat", PpcQuickDrawCompatibilityOperation::NewPixPat),
        ("OpenPicture", PpcQuickDrawCompatibilityOperation::OpenPicture),
        ("Palette2CTab", PpcQuickDrawCompatibilityOperation::Palette2Ctab),
        ("PenPat", PpcQuickDrawCompatibilityOperation::PenPat),
        ("PlotIcon", PpcQuickDrawCompatibilityOperation::PlotIcon),
        ("ScrollRect", PpcQuickDrawCompatibilityOperation::ScrollRect),
        ("SetCPixel", PpcQuickDrawCompatibilityOperation::SetCPixel),
        ("SetEntryColor", PpcQuickDrawCompatibilityOperation::SetEntryColor),
        ("SetEntryUsage", PpcQuickDrawCompatibilityOperation::SetEntryUsage),
        ("SetItemIcon", PpcQuickDrawCompatibilityOperation::SetItemIcon),
        ("SetItemStyle", PpcQuickDrawCompatibilityOperation::SetItemStyle),
        ("SetStdCProcs", PpcQuickDrawCompatibilityOperation::SetStdCProcs),
        ("SetStdProcs", PpcQuickDrawCompatibilityOperation::SetStdProcs),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            PpcImportDispatcherTarget::QuickDrawCompatibility(operation),
        );
    }
}

#[test]
fn init_graf_initializes_application_quickdraw_globals() {
    let pef = synthetic_pef_with_import(b"InitGraf");
    let mut loaded = load_pef_application(&pef).unwrap();
    let global_ptr = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(global_ptr - 126, vec![0; 130]);
    loaded.cpu.gpr[3] = global_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.memory.read_u32_be(global_ptr - 126), Some(1));
    assert_eq!(
        loaded.memory.read_u32_be(global_ptr - 122),
        Some(PPC_MAIN_SCREEN_BASE)
    );
    assert_eq!(
        loaded.memory.read_u16_be(global_ptr - 118),
        Some(ppc_main_screen_row_bytes() as u16)
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, global_ptr - 116),
        Some((
            0,
            0,
            ppc_main_screen_height() as i16,
            ppc_main_screen_width() as i16,
        ))
    );
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, global_ptr - 24, 8),
        Some(vec![0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55])
    );
    assert_eq!(loaded.memory.read_u32_be(global_ptr), Some(PPC_MAIN_GWORLD));
}

#[test]
fn set_port_updates_qd_globals_the_port() {
    let pef = synthetic_pef_with_import(b"InitGraf");
    let mut loaded = load_pef_application(&pef).unwrap();
    let globals = PPC_DATA_BASE + 0x2000;
    let port = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(globals - 126, vec![0; 130]);
    loaded.memory.add_region(port, vec![0; 128]);
    loaded.cpu.gpr[3] = globals;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InitGraf);
    assert_eq!(loaded.memory.read_u32_be(globals), Some(PPC_MAIN_GWORLD));

    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    assert_eq!(loaded.memory.read_u32_be(globals), Some(port));

    // Window operations may already select this port internally while the
    // guest-visible global still names the screen port. Explicit reselection
    // must publish the selected port even when the host current port is equal.
    for target in [
        PpcImportDispatcherTarget::SetPort,
        PpcImportDispatcherTarget::SetPortWindowPort,
        PpcImportDispatcherTarget::SetPortDialogPort,
        PpcImportDispatcherTarget::SetGWorld,
    ] {
        loaded.memory.write_u32_be(globals, PPC_MAIN_GWORLD).unwrap();
        loaded.cpu.gpr[3] = port;
        loaded.cpu.gpr[4] = 0;
        run_test_import(&mut loaded, target);
        assert_eq!(loaded.memory.read_u32_be(globals), Some(port));
    }

    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    assert_eq!(loaded.memory.read_u32_be(globals), Some(PPC_MAIN_GWORLD));
}

#[test]
fn hle_import_runner_gets_and_sets_gray_region_low_memory_handle() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LMSetGrayRgn"),
        PpcImportDispatcherTarget::LMSetGrayRgn
    );

    let pef = synthetic_pef_with_import(b"LMSetGrayRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        loaded.memory.read_u32_be(PPC_GRAY_RGN_ADDR),
        Some(PPC_GRAY_RGN_HANDLE)
    );

    loaded.cpu.gpr[3] = 0x0300_1234;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u32_be(PPC_GRAY_RGN_ADDR),
        Some(0x0300_1234)
    );

    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::GetGrayRgn;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = 0;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x0300_1234);
}

#[test]
fn hle_get_gray_returns_representable_intermediate_color() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetGray")).unwrap();
    let background = PPC_DATA_BASE + 0x1000;
    let foreground = PPC_DATA_BASE + 0x1010;
    loaded.memory.add_region(background, vec![0; 6]);
    loaded.memory.add_region(foreground, vec![0; 6]);
    ppc_write_rgb_color(&mut loaded.memory, background, PPC_RGB_WHITE).unwrap();
    ppc_write_rgb_color(&mut loaded.memory, foreground, PPC_RGB_BLACK).unwrap();
    loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
    loaded.cpu.gpr[4] = background;
    loaded.cpu.gpr[5] = foreground;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);
    let gray = ppc_read_rgb_color(&mut loaded.memory, foreground).unwrap();
    assert_ne!(gray, PPC_RGB_BLACK);
    assert_ne!(gray, PPC_RGB_WHITE);
}

#[test]
fn hle_import_runner_handles_get_fore_color() {
    let pef = synthetic_pef_with_import(b"GetForeColor");
    let mut loaded = load_pef_application(&pef).unwrap();
    let color_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(color_ptr, vec![0xaa; 6]);
    loaded.cpu.gpr[3] = color_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], color_ptr);
    assert_eq!(
        ppc_read_rgb_color(&mut loaded.memory, color_ptr),
        Some(PpcRgbColor {
            red: 0,
            green: 0,
            blue: 0,
        })
    );
}

#[test]
fn drawing_imports_charge_guest_time_below_one_tick_per_redraw() {
    use PpcImportDispatcherTarget as T;
    for target in [T::DrawText, T::DrawPicture, T::CopyBits, T::PaintRect, T::GetIndString] {
        assert!(ppc_import_extra_cycles_for_target(&target) > 0);
    }
    let tick_cycles = (crate::runner::DEFAULT_REALTIME_PPC_CPU_MHZ * 1_000_000.0
        / crate::runner::DEFAULT_VBL_HZ) as u64;
    let redraw = 370 * ppc_import_extra_cycles_for_target(&T::DrawText)
        + 165 * ppc_import_extra_cycles_for_target(&T::DrawPicture)
        + 135 * ppc_import_extra_cycles_for_target(&T::CopyBits);
    assert!(redraw < tick_cycles / 2, "{redraw} of {tick_cycles}");
}

#[test]
fn hle_import_runner_handles_text_width() {
    let pef = synthetic_pef_with_import(b"TextWidth");
    let mut loaded = load_pef_application(&pef).unwrap();
    // Chicago 12 advances for Home, End, Help, Page Up and Page Down.
    let text = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text, vec![0x01, 0x04, 0x05, 0x0b, 0x0c]);
    loaded.quickdraw_text_size = 12;
    loaded.cpu.gpr[3] = text;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 5;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 6 + 13 + 14 + 14 + 14);
}

#[test]
fn offset_full_clip_region_preserves_unbounded_extent() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"OffsetRgn")).unwrap();
    let full = Some((i16::MIN, i16::MIN, i16::MAX, i16::MAX));
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, PPC_MAIN_CLIP_RGN_HANDLE), full);
    assert_eq!(ppc_offset_rgn(&mut loaded.memory, PPC_MAIN_CLIP_RGN_HANDLE, -2, -2), PPC_NO_ERR);
    assert_eq!(ppc_read_rgn_bbox(&mut loaded.memory, PPC_MAIN_CLIP_RGN_HANDLE), full);
    assert!(!ppc_empty_rgn(&mut loaded.memory, PPC_MAIN_CLIP_RGN_HANDLE));
}

#[test]
fn set_origin_preserves_window_screen_position() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SetOrigin")).unwrap();
    let port = PPC_MAIN_GWORLD;
    let pixmap_handle = loaded.memory.read_u32_be(port + 2).unwrap();
    let pixmap = loaded.memory.read_u32_be(pixmap_handle).unwrap();
    ppc_write_rect(&mut loaded.memory, pixmap + 6, -50, -40, 550, 760).unwrap();
    ppc_write_rect(&mut loaded.memory, port + 16, 0, 0, 200, 300).unwrap();

    ppc_set_port_origin(&mut loaded.memory, port, 0, -360).unwrap();

    assert_eq!(ppc_read_rect(&mut loaded.memory, port + 16), Some((-360, 0, -160, 300)));
    assert_eq!(ppc_read_rect(&mut loaded.memory, pixmap + 6), Some((-410, -40, 190, 760)));
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, port + 16).unwrap().0
            - ppc_read_rect(&mut loaded.memory, pixmap + 6).unwrap().0,
        50,
    );
}

#[test]
fn set_origin_keeps_visible_screen_pixels_inside_the_port_region() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SetOrigin")).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    let clip_before = ppc_read_rgn_bbox(&mut loaded.memory, PPC_MAIN_CLIP_RGN_HANDLE);
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (0, 0),
        0x7fff,
    ));

    ppc_set_port_origin(&mut loaded.memory, PPC_MAIN_GWORLD, -80, -60).unwrap();
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, PPC_MAIN_VIS_RGN_HANDLE),
        Some((-60, -80, 540, 720)),
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, PPC_MAIN_CLIP_RGN_HANDLE),
        clip_before,
    );
    assert!(ppc_paint_rect_bounds(
        &mut loaded.memory,
        &loaded.gworlds,
        PPC_MAIN_GWORLD,
        (-60, -80, 540, 720),
        PPC_RGB_BLACK,
        None,
    ));
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)),
        Some(255)
    );
}

#[test]
fn frame_rect_is_clipped_to_clip_and_visible_regions() {
    // Angband frames each terminal window in white; a back window's frame
    // must not draw through the window in front of it.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FrameRect")).unwrap();
    let rect = PPC_DATA_BASE + 0x1000;
    let clip = rect + 8;
    loaded.memory.add_region(rect, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rect, 10, 10, 30, 30).unwrap();
    ppc_write_rect(&mut loaded.memory, clip, 0, 20, 40, 40).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    for y in 0..40 {
        for x in 0..40 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 17);
        }
    }
    let vis_rgn = loaded
        .memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    let vis_before = ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn).unwrap();

    loaded.cpu.gpr[3] = clip;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClipRect);
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FrameRect);
    let ink = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (25, 10)).unwrap();
    assert_ne!(ink, 17, "top edge inside clipRgn");
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (29, 20)),
        Some(ink),
        "right edge inside clipRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 20)),
        Some(17),
        "left edge outside clipRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (15, 10)),
        Some(17),
        "top edge outside clipRgn"
    );

    // Same frame with an unrestricted clipRgn but a visRgn that excludes
    // the bottom half, as for a window partly covered by another.
    for y in 0..40 {
        for x in 0..40 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 17);
        }
    }
    ppc_write_rect(&mut loaded.memory, clip, -32768, -32768, 32767, 32767).unwrap();
    loaded.cpu.gpr[3] = clip;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClipRect);
    ppc_write_rgn_bbox(&mut loaded.memory, vis_rgn, 0, 0, 20, 640).unwrap();
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FrameRect);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (15, 10)),
        Some(ink),
        "top edge inside visRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 19)),
        Some(ink),
        "left edge inside visRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (10, 25)),
        Some(17),
        "left edge outside visRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (15, 29)),
        Some(17),
        "bottom edge outside visRgn"
    );
    let (top, left, bottom, right) = vis_before;
    ppc_write_rgn_bbox(&mut loaded.memory, vis_rgn, top, left, bottom, right).unwrap();
}

#[test]
fn invert_rect_is_clipped_to_clip_and_visible_regions() {
    // Odyssey clips its Objects list to the column left of the window's
    // scroll bar, then inverts a selection bar that is far wider; only the
    // clipped part may change.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"InvertRect")).unwrap();
    let rect = PPC_DATA_BASE + 0x1000;
    let clip = rect + 8;
    loaded.memory.add_region(rect, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rect, 10, 5, 20, 60).unwrap();
    ppc_write_rect(&mut loaded.memory, clip, 0, 0, 40, 30).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    for y in 0..40 {
        for x in 0..70 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 17);
        }
    }
    let vis_rgn = loaded
        .memory
        .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    let vis_before = ppc_read_rgn_bbox(&mut loaded.memory, vis_rgn).unwrap();

    loaded.cpu.gpr[3] = clip;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClipRect);
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvertRect);
    let inverted = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (5, 10)).unwrap();
    assert_ne!(inverted, 17, "inside rect and clipRgn");
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (29, 19)),
        Some(inverted),
        "last column inside clipRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (30, 10)),
        Some(17),
        "first column outside clipRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (59, 15)),
        Some(17),
        "far end of the bar outside clipRgn"
    );

    // An unrestricted clipRgn with a visRgn covering only the top rows, as
    // for a window partly behind another.
    for y in 0..40 {
        for x in 0..70 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 17);
        }
    }
    ppc_write_rect(&mut loaded.memory, clip, -32768, -32768, 32767, 32767).unwrap();
    loaded.cpu.gpr[3] = clip;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClipRect);
    ppc_write_rgn_bbox(&mut loaded.memory, vis_rgn, 0, 0, 15, 640).unwrap();
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvertRect);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (59, 14)),
        Some(inverted),
        "inside visRgn"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (59, 15)),
        Some(17),
        "outside visRgn"
    );
    let (top, left, bottom, right) = vis_before;
    ppc_write_rgn_bbox(&mut loaded.memory, vis_rgn, top, left, bottom, right).unwrap();
}

#[test]
fn erase_round_rect_uses_background_pattern_and_original_curves_under_clipping() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"EraseRoundRect")).unwrap();
    let rect = PPC_DATA_BASE + 0x1000;
    let clip = rect + 8;
    loaded.memory.add_region(rect, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rect, 10, 10, 30, 30).unwrap();
    ppc_write_rect(&mut loaded.memory, clip, 0, 20, 40, 40).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    for y in 10..30 {
        for x in 10..30 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 17);
        }
    }
    loaded.toolbox_startup.quickdraw_back_pattern = [0xaa; 8];
    loaded
        .toolbox_startup
        .quickdraw_back_indices
        .insert(PPC_MAIN_GWORLD, 84);
    loaded.cpu.gpr[3] = clip;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClipRect);
    loaded.cpu.gpr[3] = 10; // patXor must not affect EraseRoundRect's patCopy.
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PenMode);
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EraseRoundRect);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (15, 20)),
        Some(17),
        "outside clip"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (29, 10)),
        Some(17),
        "outside curved corner"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (22, 20)),
        Some(255),
        "foreground bits of bkPat"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (23, 20)),
        Some(84),
        "background bits of bkPat"
    );
}

#[test]
fn fill_round_rect_uses_supplied_pattern_and_original_curves_under_clipping() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FillRoundRect")).unwrap();
    let rect = PPC_DATA_BASE + 0x1000;
    let clip = rect + 8;
    loaded.memory.add_region(rect, vec![0; 24]);
    ppc_write_rect(&mut loaded.memory, rect, 10, 10, 30, 30).unwrap();
    ppc_write_rect(&mut loaded.memory, clip, 0, 20, 40, 40).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    for y in 10..30 {
        for x in 10..30 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 17);
        }
    }
    loaded.toolbox_startup.quickdraw_back_pattern = [0; 8];
    let pattern = rect + 16;
    loaded.memory.write_bytes(pattern, &[0xaa; 8]).unwrap();
    loaded
        .toolbox_startup
        .quickdraw_back_indices
        .insert(PPC_MAIN_GWORLD, 84);
    loaded.cpu.gpr[3] = clip;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClipRect);
    loaded.cpu.gpr[3] = 10; // patXor must not affect FillRoundRect's patCopy.
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PenMode);
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 8;
    loaded.cpu.gpr[6] = pattern;
    let pen_mode = loaded
        .memory
        .read_u16_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_PN_MODE_OFFSET);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillRoundRect);
    assert_eq!(
        loaded
            .memory
            .read_u16_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_PN_MODE_OFFSET),
        pen_mode
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (15, 20)),
        Some(17),
        "outside clip"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (29, 10)),
        Some(17),
        "outside curved corner"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (22, 20)),
        Some(255),
        "foreground bits of supplied pattern"
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (23, 20)),
        Some(84),
        "background bits of supplied pattern"
    );
}

#[test]
fn fill_round_rect_records_pattern_and_curved_region_without_painting() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"FillRoundRect")).unwrap();
    let rect = PPC_DATA_BASE + 0x1000;
    let pattern = rect + 8;
    loaded.memory.add_region(rect, vec![0; 16]);
    ppc_write_rect(&mut loaded.memory, rect, 10, 10, 30, 30).unwrap();
    loaded.memory.write_bytes(pattern, &[0xaa; 8]).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (20, 20), 17);
    loaded.toolbox_startup.open_picture = Some((1, PPC_MAIN_GWORLD, (0, 0, 40, 40), Vec::new()));
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 12;
    loaded.cpu.gpr[6] = pattern;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillRoundRect);
    let commands = &loaded.toolbox_startup.open_picture.as_ref().unwrap().3;
    assert_eq!(
        &commands[..10],
        &[0, 10, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa, 0xaa]
    );
    assert_eq!(
        &commands[10..],
        &[0, 11, 0, 12, 0, 8, 0, 0x44, 0, 10, 0, 10, 0, 30, 0, 30]
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20, 20)),
        Some(17)
    );

    loaded.toolbox_startup.open_picture = None;
    loaded.toolbox_startup.open_region_port = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillRoundRect);
    let (top, rows) = loaded.toolbox_startup.open_region_rows.as_ref().unwrap();
    assert_eq!(*top, 10);
    assert_eq!(
        loaded.toolbox_startup.open_region_bounds,
        Some((10, 10, 30, 30))
    );
    assert!(rows[0][0] > 10, "rounded upper-left corner is excluded");
    assert_eq!(rows[10], vec![10, 30]);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20, 20)),
        Some(17)
    );
}

#[test]
fn qd_global_screen_bits_copies_live_bitmap_and_guards_complete_destination() {
    for library in ["InterfaceLib", "CarbonLib"] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            library.as_bytes(),
            b"GetQDGlobalsScreenBits",
        ))
        .unwrap();
        let target = dispatcher_target_for_import(library, "GetQDGlobalsScreenBits");
        assert_eq!(target, PpcImportDispatcherTarget::GetQDGlobalsScreenBits);
        assert_eq!(
            dispatcher_target_for_import(library, "getqdglobalsscreenbits"),
            target
        );
        let destination = PPC_DATA_BASE + 0x2400;
        loaded.memory.add_region(destination - 1, vec![0xA5; 16]);
        let front = loaded
            .gworlds
            .iter_mut()
            .find(|g| g.port == PPC_MAIN_GWORLD)
            .unwrap();
        front.width = 320;
        front.height = 240;
        front.row_bytes = 640;
        loaded.cpu.gpr[3] = destination;
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], destination);
        assert_eq!(
            loaded.memory.read_u32_be(destination),
            Some(PPC_MAIN_SCREEN_BASE)
        );
        assert_eq!(loaded.memory.read_u16_be(destination + 4), Some(640));
        assert_eq!(
            ppc_read_rect(&mut loaded.memory, destination + 6),
            Some((0, 0, 240, 320))
        );
        assert_eq!(loaded.memory.read_u8(destination - 1), Some(0xA5));
        assert_eq!(loaded.memory.read_u8(destination + 14), Some(0xA5));
        let globals = PPC_DATA_BASE + 0x2800;
        loaded.memory.add_region(globals - 126, vec![0; 130]);
        loaded.cpu.gpr[3] = globals;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::InitGraf);
        let source = globals - 122;
        // The initialized global record, including signed bounds, is authoritative.
        loaded.memory.write_u32_be(source, 0x00123456).unwrap();
        loaded.memory.write_u16_be(source + 4, 512).unwrap();
        ppc_write_rect(&mut loaded.memory, source + 6, -12, -24, 188, 276).unwrap();
        let original = ppc_memory_read_bytes(&mut loaded.memory, source, 14).unwrap();
        loaded.cpu.gpr[3] = destination;
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], destination);
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, destination, 14),
            Some(original)
        );
        let short = 0x70000000;
        loaded.memory.add_region(short, vec![0x5A; 13]);
        assert_eq!(loaded.memory.read_u8(short + 13), None);
        for invalid in [0, short, u32::MAX - 6] {
            loaded.cpu.gpr[3] = invalid;
            run_test_import(&mut loaded, target.clone());
            assert_eq!(loaded.cpu.gpr[3], 0);
        }
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, short, 13),
            Some(vec![0x5A; 13])
        );
    }
}

#[test]
fn classic_carbon_port_buffering_weak_imports_use_documented_mac_os_9_contract() {
    for (symbol, operation, boolean) in [
        (
            "QDIsPortBuffered",
            PpcQuickDrawCompatibilityOperation::IsPortBuffered,
            true,
        ),
        (
            "QDIsPortBufferDirty",
            PpcQuickDrawCompatibilityOperation::IsPortBufferDirty,
            true,
        ),
        (
            "QDFlushPortBuffer",
            PpcQuickDrawCompatibilityOperation::FlushPortBuffer,
            false,
        ),
    ] {
        for spelling in [symbol.to_owned(), symbol.to_ascii_lowercase()] {
            for unavailable_library in ["InterfaceLib", "AppearanceLib"] {
                assert_eq!(
                    dispatcher_target_for_import(unavailable_library, &spelling),
                    PpcImportDispatcherTarget::Unsupported,
                );
            }
            let loader = synthetic_loader_with_symbol_class(
                b"CarbonLib",
                spelling.as_bytes(),
                0x82,
                &[run_reloc(0x23, 1)],
            );
            let mut loaded = load_pef_application(&synthetic_pef_with_loader(loader)).unwrap();
            assert!(loaded.imports[0].weak);
            assert_ne!(loaded.imports[0].address, 0);
            assert_eq!(
                loaded.imports[0].dispatcher_target,
                PpcImportDispatcherTarget::QuickDrawCompatibility(operation)
            );
            let port = PPC_MAIN_GWORLD;
            let before = ppc_memory_read_bytes(&mut loaded.memory, port, 108).unwrap();
            loaded.cpu.gpr[3] = port;
            // A classic flush must not dereference its optional region.
            loaded.cpu.gpr[4] = u32::MAX;
            run_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::QuickDrawCompatibility(operation),
            );
            assert_eq!(loaded.cpu.gpr[3], if boolean { 0 } else { port });
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, port, 108),
                Some(before)
            );
        }
    }
}

#[test]
fn classic_port_drawing_is_visible_without_a_quartz_flush() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"InvertRect")).unwrap();
    let rect = PPC_DATA_BASE + 0x1400;
    loaded.memory.add_region(rect, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect, 1, 2, 4, 5).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    assert!(ppc_quickdraw_write_raw_pixel(
        &mut loaded.memory,
        front,
        (2, 1),
        0x12
    ));
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InvertRect);
    // The draw is already committed to screen storage before any flush API.
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(0xED)
    );
    for operation in [
        PpcQuickDrawCompatibilityOperation::IsPortBuffered,
        PpcQuickDrawCompatibilityOperation::IsPortBufferDirty,
    ] {
        loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::QuickDrawCompatibility(operation),
        );
        assert_eq!(loaded.cpu.gpr[3], 0);
    }
    loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
    loaded.cpu.gpr[4] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::FlushPortBuffer,
        ),
    );
    assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_GWORLD);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(0xED)
    );
}

#[test]
fn qd_global_black_weak_import_copies_live_pattern_and_guards_destination() {
    for library in ["InterfaceLib", "CarbonLib"] {
        for symbol in ["GetQDGlobalsBlack", "getqdglobalsblack"] {
            let loader = synthetic_loader_with_symbol_class(
                library.as_bytes(),
                symbol.as_bytes(),
                0x82,
                &[run_reloc(0x23, 1)],
            );
            let mut loaded = load_pef_application(&synthetic_pef_with_loader(loader)).unwrap();
            let target = PpcImportDispatcherTarget::GetQDGlobalsBlack;
            assert!(loaded.imports[0].weak);
            assert_ne!(loaded.imports[0].address, 0);
            assert_eq!(loaded.imports[0].dispatcher_target, target);
            let destination = PPC_DATA_BASE + 0x2400;
            loaded.memory.add_region(destination - 1, vec![0xA5; 10]);
            loaded.cpu.gpr[3] = destination;
            run_test_import(&mut loaded, target.clone());
            assert_eq!(loaded.cpu.gpr[3], destination);
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, destination, 8),
                Some(vec![0xff; 8])
            );
            let globals = PPC_DATA_BASE + 0x2800;
            loaded.memory.add_region(globals - 126, vec![0; 130]);
            loaded.cpu.gpr[3] = globals;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::InitGraf);
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, globals - 16, 8),
                Some(vec![0xff; 8])
            );
            let pattern = [0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0];
            loaded.memory.write_bytes(globals - 16, &pattern).unwrap();
            loaded.cpu.gpr[3] = destination;
            run_test_import(&mut loaded, target.clone());
            assert_eq!(loaded.cpu.gpr[3], destination);
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, destination, 8),
                Some(pattern.to_vec())
            );
            assert_eq!(loaded.memory.read_u8(destination - 1), Some(0xA5));
            assert_eq!(loaded.memory.read_u8(destination + 8), Some(0xA5));
            // Reading precedes writing even when caller and global overlap.
            loaded.cpu.gpr[3] = globals - 15;
            run_test_import(&mut loaded, target.clone());
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, globals - 15, 8),
                Some(pattern.to_vec())
            );
            let short = 0x70000000;
            loaded.memory.add_region(short, vec![0x5A; 7]);
            for invalid in [0, short, u32::MAX - 3] {
                loaded.cpu.gpr[3] = invalid;
                run_test_import(&mut loaded, target.clone());
                assert_eq!(loaded.cpu.gpr[3], 0);
            }
            assert_eq!(
                ppc_memory_read_bytes(&mut loaded.memory, short, 7),
                Some(vec![0x5A; 7])
            );
        }
    }
}

#[test]
fn qd_global_white_weak_import_copies_live_pattern_and_guards_destination() {
    for library in ["InterfaceLib", "CarbonLib"] {
        for symbol in ["GetQDGlobalsWhite", "getqdglobalswhite"] {
            let loader = synthetic_loader_with_symbol_class(
                library.as_bytes(), symbol.as_bytes(), 0x82, &[run_reloc(0x23, 1)],
            );
            let mut loaded = load_pef_application(&synthetic_pef_with_loader(loader)).unwrap();
            let target = PpcImportDispatcherTarget::GetQDGlobalsWhite;
            assert!(loaded.imports[0].weak);
            assert_ne!(loaded.imports[0].address, 0);
            assert_eq!(loaded.imports[0].dispatcher_target, target);
            let destination = PPC_DATA_BASE + 0x2400;
            loaded.memory.add_region(destination - 1, vec![0xA5; 10]);
            loaded.cpu.gpr[3] = destination;
            run_test_import(&mut loaded, target.clone());
            assert_eq!(loaded.cpu.gpr[3], destination);
            assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, destination, 8), Some(vec![0; 8]));
            let globals = PPC_DATA_BASE + 0x2800;
            loaded.memory.add_region(globals - 126, vec![0; 130]);
            loaded.cpu.gpr[3] = globals;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::InitGraf);
            let pattern = [0x12, 0x34, 0x56, 0x78, 0x9A, 0xBC, 0xDE, 0xF0];
            loaded.memory.write_bytes(globals - 8, &pattern).unwrap();
            loaded.cpu.gpr[3] = destination;
            run_test_import(&mut loaded, target.clone());
            assert_eq!(loaded.cpu.gpr[3], destination);
            assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, destination, 8), Some(pattern.to_vec()));
            assert_eq!(loaded.memory.read_u8(destination - 1), Some(0xA5));
            assert_eq!(loaded.memory.read_u8(destination + 8), Some(0xA5));
            // Reading precedes writing even when caller and global overlap.
            loaded.cpu.gpr[3] = globals - 7;
            run_test_import(&mut loaded, target.clone());
            assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, globals - 7, 8), Some(pattern.to_vec()));
            let short = 0x70000000;
            loaded.memory.add_region(short, vec![0x5A; 7]);
            for invalid in [0, short, u32::MAX - 3] {
                loaded.cpu.gpr[3] = invalid;
                run_test_import(&mut loaded, target.clone());
                assert_eq!(loaded.cpu.gpr[3], 0);
            }
            assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, short, 7), Some(vec![0x5A; 7]));
        }
    }
}

#[test]
fn qd_global_light_and_dark_gray_imports_copy_live_patterns() {
    let cases = [
        (
            "GetQDGlobalsLightGray",
            "getqdglobalslightgray",
            PpcImportDispatcherTarget::GetQDGlobalsLightGray,
            32u32,
            [0x88u8, 0x22].repeat(4),
        ),
        (
            "GetQDGlobalsDarkGray",
            "getqdglobalsdarkgray",
            PpcImportDispatcherTarget::GetQDGlobalsDarkGray,
            40u32,
            [0x77u8, 0xdd].repeat(4),
        ),
    ];
    for (upper, lower, target, offset, default_pattern) in cases {
        for library in ["InterfaceLib", "CarbonLib"] {
            for symbol in [upper, lower] {
                let loader = synthetic_loader_with_symbol_class(
                    library.as_bytes(),
                    symbol.as_bytes(),
                    0x82,
                    &[run_reloc(0x23, 1)],
                );
                let mut loaded = load_pef_application(&synthetic_pef_with_loader(loader)).unwrap();
                assert_eq!(loaded.imports[0].dispatcher_target, target);
                let destination = PPC_DATA_BASE + 0x2400;
                loaded.memory.add_region(destination - 1, vec![0xA5; 10]);
                loaded.cpu.gpr[3] = destination;
                run_test_import(&mut loaded, target.clone());
                assert_eq!(loaded.cpu.gpr[3], destination);
                assert_eq!(
                    ppc_memory_read_bytes(&mut loaded.memory, destination, 8),
                    Some(default_pattern.clone())
                );
                let globals = PPC_DATA_BASE + 0x2800;
                loaded.memory.add_region(globals - 126, vec![0; 130]);
                loaded.cpu.gpr[3] = globals;
                run_test_import(&mut loaded, PpcImportDispatcherTarget::InitGraf);
                let custom = [0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88];
                loaded.memory.write_bytes(globals - offset, &custom).unwrap();
                loaded.cpu.gpr[3] = destination;
                run_test_import(&mut loaded, target.clone());
                assert_eq!(loaded.cpu.gpr[3], destination);
                assert_eq!(
                    ppc_memory_read_bytes(&mut loaded.memory, destination, 8),
                    Some(custom.to_vec())
                );
            }
        }
    }
}

#[test]
fn port_visible_region_weak_import_copies_complete_live_shape_into_caller_handle() {
    for library in ["InterfaceLib", "CarbonLib"] {
        for symbol in ["GetPortVisibleRegion", "getportvisibleregion"] {
            let loader = synthetic_loader_with_symbol_class(
                library.as_bytes(), symbol.as_bytes(), 0x82, &[run_reloc(0x23, 1)],
            );
            let mut loaded = load_pef_application(&synthetic_pef_with_loader(loader)).unwrap();
            let accessor = PpcImportDispatcherTarget::GetPortVisibleRegion;
            assert_eq!(loaded.imports[0].dispatcher_target, accessor);
            assert!(loaded.imports[0].weak);
            assert_ne!(loaded.imports[0].address, 0);
            run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
            let source = loaded.cpu.gpr[3];
            run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
            let destination = loaded.cpu.gpr[3];
            assert_ne!(source, destination);
            let words: [i16; 18] = [36, 0, 0, 4, 8, 0, 0, 8, 32767,
                2, 4, 8, 32767, 4, 0, 4, 32767, 32767];
            let shape: Vec<u8> = words.iter().flat_map(|word| word.to_be_bytes()).collect();
            let port = PPC_DATA_BASE + 0x2800;
            loaded.memory.add_region(port, vec![0; 40]);
            loaded.memory.write_u32_be(port + PPC_CGRAF_PORT_VIS_RGN_OFFSET, source).unwrap();
            for version in [0, 0xc000] {
                assert_eq!(ppc_set_handle_size(
                    &mut loaded.memory, test_heap_cursor!(loaded), test_heap_limit!(loaded),
                    test_handles!(loaded), source, shape.len() as u32,
                ), PPC_NO_ERR);
                let source_ptr = loaded.memory.read_u32_be(source).unwrap();
                loaded.memory.write_u16_be(port + 6, version).unwrap();
                loaded.memory.write_bytes(source_ptr, &shape).unwrap();
                loaded.cpu.gpr[3] = port;
                loaded.cpu.gpr[4] = destination;
                run_test_import(&mut loaded, accessor.clone());
                assert_eq!(loaded.cpu.gpr[3], destination);
                assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
                let destination_ptr = loaded.memory.read_u32_be(destination).unwrap();
                assert_ne!(source_ptr, destination_ptr);
                assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, destination_ptr, 36).unwrap(), shape);
                assert!(ppc_point_in_region(&mut loaded.memory, destination, 1, 6));
                assert!(ppc_point_in_region(&mut loaded.memory, destination, 3, 2));
                assert!(!ppc_point_in_region(&mut loaded.memory, destination, 3, 6));
                loaded.cpu.gpr[3] = source;
                run_test_import(&mut loaded, PpcImportDispatcherTarget::SetEmptyRgn);
                assert!(ppc_point_in_region(&mut loaded.memory, destination, 1, 6));
            }
            loaded.cpu.gpr[3] = 0;
            loaded.cpu.gpr[4] = destination;
            run_test_import(&mut loaded, accessor.clone());
            assert_eq!(loaded.cpu.gpr[3], 0);
            assert!(ppc_point_in_region(&mut loaded.memory, destination, 1, 6));
        }
    }
}

fn make_test_ppc_raw_color_pixpat_handle(memory: &mut PpcSectionMem, scratch_base: u32) -> u32 {
    let pp_handle = scratch_base;
    let pp_ptr = scratch_base + 16;
    memory.write_u32_be(pp_handle, pp_ptr).unwrap();
    let _ = memory.write_bytes(pp_ptr, &[0; 128]);

    const PAT_MAP_OFFSET: u32 = 28;
    const PAT_DATA_OFFSET: u32 = 78;
    const CTAB_OFFSET: u32 = 80;

    memory.write_u16_be(pp_ptr, 1).unwrap(); // patType = color
    memory.write_u32_be(pp_ptr + 2, PAT_MAP_OFFSET).unwrap();
    memory.write_u32_be(pp_ptr + 6, PAT_DATA_OFFSET).unwrap();
    memory.write_u16_be(pp_ptr + 14, 0xFFFF).unwrap(); // patXValid
    memory.write_bytes(pp_ptr + 20, &[0xAA; 8]).unwrap(); // fallback pat1Data

    let pixmap = pp_ptr + PAT_MAP_OFFSET;
    memory.write_u16_be(pixmap, 0x8001).unwrap(); // 1 byte/row, color PixMap rowBytes flag set
    memory.write_u16_be(pixmap + 2, 0).unwrap();
    memory.write_u16_be(pixmap + 4, 0).unwrap();
    memory.write_u16_be(pixmap + 6, 2).unwrap();
    memory.write_u16_be(pixmap + 8, 4).unwrap();
    memory.write_u32_be(pixmap + 14, 0x0048_0000).unwrap(); // hRes
    memory.write_u32_be(pixmap + 18, 0x0048_0000).unwrap(); // vRes
    memory.write_u16_be(pixmap + 28, 2).unwrap(); // pixelSize
    memory.write_u16_be(pixmap + 30, 1).unwrap(); // cmpCount
    memory.write_u16_be(pixmap + 32, 2).unwrap(); // cmpSize
    memory.write_u32_be(pixmap + 38, CTAB_OFFSET).unwrap();

    // Two rows of 2bpp source pixels:
    // row 0 = values 0,1,2,1 (0b00_01_10_01 = 0x19);
    // row 1 = values 2,1,0,1 (0b10_01_00_01 = 0x91).
    memory.write_u8(pp_ptr + PAT_DATA_OFFSET, 0x19).unwrap();
    memory.write_u8(pp_ptr + PAT_DATA_OFFSET + 1, 0x91).unwrap();

    let ctab = pp_ptr + CTAB_OFFSET;
    memory.write_u16_be(ctab + 6, 2).unwrap(); // 3 entries (ctSize = 2)
    let entries = [
        (0u16, [0x1111, 0x0000, 0x0000]),
        (1u16, [0x0000, 0x2222, 0x0000]),
        (2u16, [0x0000, 0x0000, 0x3333]),
    ];
    for (idx, (value, rgb)) in entries.iter().enumerate() {
        let entry = ctab + 8 + idx as u32 * 8;
        memory.write_u16_be(entry, *value).unwrap();
        memory.write_u16_be(entry + 2, rgb[0]).unwrap();
        memory.write_u16_be(entry + 4, rgb[1]).unwrap();
        memory.write_u16_be(entry + 6, rgb[2]).unwrap();
    }

    pp_handle
}

#[test]
fn fillcrgn_tiles_raw_color_pixpat_on_nonrectangular_region() {
    let mut loaded =
        load_pef_application(&synthetic_pef_with_import(b"FillCRgn")).unwrap();
    let main_ctable = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
    for (index, color) in [(7u32, [0x1111, 0, 0]), (8, [0, 0x2222, 0]), (9, [0, 0, 0x3333])] {
        let spec = main_ctable + 8 + index * 8;
        loaded.memory.write_u16_be(spec + 2, color[0]).unwrap();
        loaded.memory.write_u16_be(spec + 4, color[1]).unwrap();
        loaded.memory.write_u16_be(spec + 6, color[2]).unwrap();
    }
    loaded.screen_clut.with_mut(|clut| {
        clut[7] = [0x1111, 0x0000, 0x0000];
        clut[8] = [0x0000, 0x2222, 0x0000];
        clut[9] = [0x0000, 0x0000, 0x3333];
    });

    let scratch = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(scratch, vec![0; 0x1000]);
    let pp_handle = make_test_ppc_raw_color_pixpat_handle(&mut loaded.memory, scratch);

    // Nonrectangular stepped region: row 0 has [0, 4), row 1 has [2, 4)
    let shape_rows = vec![vec![0, 4], vec![2, 4]];
    let storage = ppc_region_storage_from_rows(0, &shape_rows).unwrap();
    let rgn_handle = scratch + 0x300;
    let rgn_ptr = scratch + 0x310;
    loaded.memory.write_u32_be(rgn_handle, rgn_ptr).unwrap();
    loaded.memory.write_bytes(rgn_ptr, &storage).unwrap();

    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let front = surface.front_buffer;
    // Clear 4x4 area to 0
    for y in 0..4 {
        for x in 0..4 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 0);
        }
    }

    loaded.cpu.gpr[3] = rgn_handle;
    loaded.cpu.gpr[4] = pp_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillCRgn);

    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    // Row 0: [0, 4) filled with pattern (val 0, 1, 2, 1 -> 7, 8, 9, 8)
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)), Some(7));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 0)), Some(8));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 0)), Some(9));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 0)), Some(8));

    // Row 1: only [2, 4) filled; (0, 1) and (1, 1) untouched
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 1)), Some(0));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 1)), Some(0));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)), Some(7)); // row 1, col 2 -> 0 -> 7
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 1)), Some(8)); // row 1, col 3 -> 1 -> 8
}

#[test]
fn fillcrgn_clips_to_port_clip_and_vis_regions() {
    let mut loaded =
        load_pef_application(&synthetic_pef_with_import(b"FillCRgn")).unwrap();
    let main_ctable = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
    for (index, color) in [(7u32, [0x1111, 0, 0]), (8, [0, 0x2222, 0]), (9, [0, 0, 0x3333])] {
        let spec = main_ctable + 8 + index * 8;
        loaded.memory.write_u16_be(spec + 2, color[0]).unwrap();
        loaded.memory.write_u16_be(spec + 4, color[1]).unwrap();
        loaded.memory.write_u16_be(spec + 6, color[2]).unwrap();
    }
    loaded.screen_clut.with_mut(|clut| {
        clut[7] = [0x1111, 0x0000, 0x0000];
        clut[8] = [0x0000, 0x2222, 0x0000];
        clut[9] = [0x0000, 0x0000, 0x3333];
    });

    let scratch = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(scratch, vec![0; 0x1000]);
    let pp_handle = make_test_ppc_raw_color_pixpat_handle(&mut loaded.memory, scratch);

    let shape_rows = vec![vec![0, 4], vec![0, 4]];
    let storage = ppc_region_storage_from_rows(0, &shape_rows).unwrap();
    let rgn_handle = scratch + 0x300;
    let rgn_ptr = scratch + 0x310;
    loaded.memory.write_u32_be(rgn_handle, rgn_ptr).unwrap();
    loaded.memory.write_bytes(rgn_ptr, &storage).unwrap();

    // Clip to x in [1, 3)
    let clip_rows = vec![vec![1, 3], vec![1, 3]];
    let clip_storage = ppc_region_storage_from_rows(0, &clip_rows).unwrap();
    let clip_handle = scratch + 0x400;
    let clip_ptr = scratch + 0x410;
    loaded.memory.write_u32_be(clip_handle, clip_ptr).unwrap();
    loaded.memory.write_bytes(clip_ptr, &clip_storage).unwrap();
    loaded
        .memory
        .write_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET, clip_handle)
        .unwrap();

    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let front = surface.front_buffer;
    for y in 0..2 {
        for x in 0..4 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 0);
        }
    }

    loaded.cpu.gpr[3] = rgn_handle;
    loaded.cpu.gpr[4] = pp_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillCRgn);

    // x=0 is clipped out (remains 0), x=1,2 are written, x=3 is clipped out
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)), Some(0));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 0)), Some(8));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 0)), Some(9));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 0)), Some(0));
}

#[test]
fn paint_erase_and_frame_rgn_are_clipped_to_clip_and_visible_regions() {
    for operation in [
        PpcImportDispatcherTarget::PaintRgn,
        PpcImportDispatcherTarget::EraseRgn,
        PpcImportDispatcherTarget::FrameRgn,
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PaintRgn")).unwrap();
        let scratch = PPC_DATA_BASE + 0x3000;
        loaded.memory.add_region(scratch, vec![0; 0x400]);
        let mut region = |offset: u32, top: i16, rows: &[Vec<i16>]| {
            let handle = scratch + offset;
            let storage = ppc_region_storage_from_rows(top, rows).unwrap();
            loaded.memory.write_u32_be(handle, handle + 0x10).unwrap();
            loaded.memory.write_bytes(handle + 0x10, &storage).unwrap();
            handle
        };
        let shape = region(0, 0, &vec![vec![0, 6]; 6]);
        // Row 2 of the visible region has a hole at x = 1.
        let visible = region(
            0x100,
            0,
            &[
                vec![0, 4],
                vec![0, 4],
                vec![0, 1, 2, 4],
                vec![0, 4],
                vec![0, 4],
                vec![0, 4],
            ],
        );
        let clip = region(0x200, 1, &vec![vec![0, 6]; 5]);
        for (offset, handle) in [
            (PPC_CGRAF_PORT_VIS_RGN_OFFSET, visible),
            (PPC_CGRAF_PORT_CLIP_RGN_OFFSET, clip),
        ] {
            loaded
                .memory
                .write_u32_be(PPC_MAIN_GWORLD + offset, handle)
                .unwrap();
        }
        let front =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                .unwrap()
                .front_buffer;
        for y in 0..6 {
            for x in 0..6 {
                ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 7);
            }
        }
        loaded.cpu.gpr[3] = shape;
        run_test_import(&mut loaded, operation.clone());

        let frame = operation == PpcImportDispatcherTarget::FrameRgn;
        for y in 0..6 {
            for x in 0..6 {
                let inside = y >= 1 && x < 4 && (x, y) != (1, 2);
                let outline = x == 0 || x == 5 || y == 0 || y == 5;
                let drawn = inside && (!frame || outline);
                let pixel = ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)).unwrap();
                assert_eq!(pixel != 7, drawn, "{operation:?} at ({x}, {y})");
            }
        }
    }
}

#[test]
fn paint_rgn_draws_the_visible_part_of_a_region_taller_than_an_i16() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PaintRgn")).unwrap();
    let handle = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(handle, vec![0; 0x20]);
    loaded.memory.write_u32_be(handle, handle + 0x10).unwrap();
    loaded.memory.write_u16_be(handle + 0x10, 10).unwrap();
    ppc_write_rect(&mut loaded.memory, handle + 0x12, -20000, 0, 20000, 4).unwrap();
    let front = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
        .unwrap()
        .front_buffer;
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (2, 30), 7);
    loaded.cpu.gpr[3] = handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRgn);
    assert_ne!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 30)), Some(7));
}

#[test]
fn fillcrgn_records_into_open_region() {
    let mut loaded =
        load_pef_application(&synthetic_pef_with_import(b"FillCRgn")).unwrap();
    let scratch = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(scratch, vec![0; 0x1000]);
    let pp_handle = make_test_ppc_raw_color_pixpat_handle(&mut loaded.memory, scratch);

    let shape_rows = vec![vec![0, 4]];
    let storage = ppc_region_storage_from_rows(0, &shape_rows).unwrap();
    let rgn_handle = scratch + 0x300;
    let rgn_ptr = scratch + 0x310;
    loaded.memory.write_u32_be(rgn_handle, rgn_ptr).unwrap();
    loaded.memory.write_bytes(rgn_ptr, &storage).unwrap();

    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let front = surface.front_buffer;
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (0, 0), 42);

    // Set open region recording
    loaded.toolbox_startup.open_region_port = PPC_MAIN_GWORLD;
    loaded.toolbox_startup.open_region_bounds = None;
    loaded.toolbox_startup.open_region_rows = None;

    loaded.cpu.gpr[3] = rgn_handle;
    loaded.cpu.gpr[4] = pp_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillCRgn);

    // Pixel was NOT painted
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)), Some(42));
    // Region was recorded into open_region_rows
    assert!(loaded.toolbox_startup.open_region_rows.as_ref().unwrap().1.len() > 0);
}

#[test]
fn fillcrect_tiles_color_pixpat_across_rectangle() {
    let mut loaded =
        load_pef_application(&synthetic_pef_with_import(b"FillCRect")).unwrap();
    let main_ctable = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
    for (index, color) in [(7u32, [0x1111, 0, 0]), (8, [0, 0x2222, 0]), (9, [0, 0, 0x3333])] {
        let spec = main_ctable + 8 + index * 8;
        loaded.memory.write_u16_be(spec + 2, color[0]).unwrap();
        loaded.memory.write_u16_be(spec + 4, color[1]).unwrap();
        loaded.memory.write_u16_be(spec + 6, color[2]).unwrap();
    }
    loaded.screen_clut.with_mut(|clut| {
        clut[7] = [0x1111, 0x0000, 0x0000];
        clut[8] = [0x0000, 0x2222, 0x0000];
        clut[9] = [0x0000, 0x0000, 0x3333];
    });

    let scratch = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(scratch, vec![0; 0x1000]);
    let pp_handle = make_test_ppc_raw_color_pixpat_handle(&mut loaded.memory, scratch);

    let rect_ptr = scratch + 0x200;
    loaded.memory.write_u16_be(rect_ptr, 0).unwrap();
    loaded.memory.write_u16_be(rect_ptr + 2, 0).unwrap();
    loaded.memory.write_u16_be(rect_ptr + 4, 2).unwrap();
    loaded.memory.write_u16_be(rect_ptr + 6, 4).unwrap();

    let surface =
        ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
            .unwrap();
    let front = surface.front_buffer;
    for y in 0..2 {
        for x in 0..4 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 0);
        }
    }

    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = pp_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::FillCRect);

    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)), Some(7));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 0)), Some(8));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 0)), Some(9));
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 0)), Some(8));
}

#[test]
fn hle_plot_cicon_handle_preserves_mask_and_applies_options() {
    let pef = synthetic_pef_with_import(b"GetCIcon");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.set_current_resource_refnum(5);
    loaded
        .process_file_system
        .push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: "Escape Velocity".to_string(),
            res_type: u32::from_be_bytes(*b"cicn"),
            res_id: 128,
            name: b"Pilot".to_vec(),
            data: test_one_bit_cicon().into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    loaded.cpu.gpr[3] = 128;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let icon_handle = loaded.cpu.gpr[3];
    let icon_ptr = loaded.memory.read_u32_be(icon_handle).unwrap();
    let color_table_handle = loaded.memory.read_u32_be(icon_ptr + 42).unwrap();
    let pixel_data_handle = loaded.memory.read_u32_be(icon_ptr + 78).unwrap();
    assert_ne!(icon_handle, 0);
    assert_ne!(color_table_handle, 0);
    assert_ne!(pixel_data_handle, 0);
    assert_eq!(
        loaded.memory.read_u32_be(icon_ptr + 50),
        Some(icon_ptr + 82)
    );
    assert_eq!(
        loaded.memory.read_u32_be(icon_ptr + 64),
        Some(icon_ptr + 83)
    );
    assert_eq!(test_handle_records!(loaded).len(), 3);

    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 1, 2, 2, 10).unwrap();
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::PlotCIconHandle;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = icon_handle;
    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, *loaded.current_gworld).unwrap();
    let red_index = pict::closest_clut_index(0xffff, 0, 0, &loaded.screen_clut);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(u16::from(red_index))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (5, 1)),
        Some(u16::from(red_index))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (6, 1)),
        Some(0)
    );

    assert_eq!(loaded.cpu.gpr[3], 0);
    for x in 2..10 {
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, 1), 0);
    }
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 0x000C; // right-align the stretched mask, not its transparent padding
    loaded.cpu.gpr[5] = 0x4000; // selected
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotCIconHandle);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let selected_index = pict::closest_clut_index(0x7FFF, 0, 0, &loaded.screen_clut);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(0)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (6, 1)),
        Some(u16::from(selected_index))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (9, 1)),
        Some(u16::from(selected_index))
    );
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 0x0010; // reserved alignment bits
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotCIconHandle);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (6, 1)),
        Some(u16::from(selected_index))
    );
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotCIconHandle);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    let clip = loaded
        .memory
        .read_u32_be(*loaded.current_gworld + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, clip, 0, 1, 1, 2).unwrap();
    ppc_write_rect(&mut loaded.memory, rect_ptr, -1, -2, 1, 6).unwrap();
    for x in 0..3 {
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, 0), 77);
    }
    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = icon_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotCIconHandle);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)),
        Some(77)
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 0)),
        Some(u16::from(red_index))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 0)),
        Some(77)
    );
}

#[test]
fn hle_plot_cicon_uses_icon_bmap_on_low_depth_destinations() {
    // Inside Macintosh Volume V (1986), p. V-76; More Macintosh Toolbox (1993),
    // p. 5-25: on 1-bit and 2-bit destinations PlotCIcon draws iconBMap (masked
    // by iconMask) instead of thresholding iconPMap's color pixels.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetCIcon")).unwrap();
    loaded.set_current_resource_refnum(5);

    // Build an 8x1 cicn where:
    // - iconMask = 0b1111_1100 (left 6 pixels opaque, right 2 transparent)
    // - iconBMap = 0b1100_1111 (bits 0,1,4,5,6,7 black; bits 2,3 white)
    // - iconPMap = all-white (0xFFFF, 0xFFFF, 0xFFFF), which would threshold to
    //   all-0 on a 1-bit/2-bit destination if iconPMap were mistakenly used.
    let mut cicn = test_one_bit_cicon();
    cicn[82] = 0b1111_1100; // iconMask
    cicn[83] = 0b1100_1111; // iconBMap
    cicn[94..96].copy_from_slice(&0xffffu16.to_be_bytes()); // white R
    cicn[96..98].copy_from_slice(&0xffffu16.to_be_bytes()); // white G
    cicn[98..100].copy_from_slice(&0xffffu16.to_be_bytes()); // white B
    cicn[100] = 0x00;

    loaded
        .process_file_system
        .push_vfs_resource(PpcVfsResourceRecord {
            ref_num: 5,
            path: "Burning Rubber".to_string(),
            res_type: u32::from_be_bytes(*b"cicn"),
            res_id: 1002,
            name: b"Speedometer".to_vec(),
            data: cicn.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    loaded.cpu.gpr[3] = 1002;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    let icon_handle = loaded.cpu.gpr[3];
    assert_ne!(icon_handle, 0);

    // 1. 1-bit GWorld destination: must draw iconBMap gated by iconMask.
    let scratch = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(scratch, vec![0; 64]);
    let rect_ptr = scratch;
    let out_gworld_1 = scratch + 16;
    let out_gworld_2 = scratch + 24;
    ppc_write_rect(&mut loaded.memory, rect_ptr, 0, 0, 1, 8).unwrap();

    loaded.cpu.gpr[3] = out_gworld_1;
    loaded.cpu.gpr[4] = 1; // 1-bit depth
    loaded.cpu.gpr[5] = rect_ptr;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let gworld_1 = loaded.memory.read_u32_be(out_gworld_1).unwrap();
    let front_1 = ppc_front_buffer_for_gworld(&loaded.gworlds, gworld_1).unwrap();
    // Seed destination with 0b0010_0001 so we verify both 0-writes and mask preservation.
    for (x, bit) in [0u16, 0, 1, 0, 0, 0, 0, 1].into_iter().enumerate() {
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front_1, (x as i32, 0), bit);
    }

    loaded.cpu.gpr[3] = gworld_1;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetGWorld);

    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = icon_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotCIcon);

    // Mask is 1111_1100, iconBMap is 1100_1111, initial dst is 0010_0001:
    // - bits 0..6 come from iconBMap -> 1, 1, 0, 0, 1, 1
    // - bits 6..8 are outside iconMask -> preserved from dst -> 0, 1
    let expected_1bit = [1u16, 1, 0, 0, 1, 1, 0, 1];
    for (x, expected) in expected_1bit.into_iter().enumerate() {
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front_1, (x as i32, 0)),
            Some(expected),
            "1-bit destination pixel {x} should come from iconBMap gated by iconMask"
        );
    }

    // 2. 2-bit GWorld destination: also uses iconBMap (black=3, white=0).
    loaded.cpu.gpr[3] = out_gworld_2;
    loaded.cpu.gpr[4] = 2; // 2-bit depth
    loaded.cpu.gpr[5] = rect_ptr;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let gworld_2 = loaded.memory.read_u32_be(out_gworld_2).unwrap();
    let front_2 = ppc_front_buffer_for_gworld(&loaded.gworlds, gworld_2).unwrap();
    for x in 0..8 {
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front_2, (x, 0), 2);
    }

    loaded.cpu.gpr[3] = gworld_2;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetGWorld);

    loaded.cpu.gpr[3] = rect_ptr;
    loaded.cpu.gpr[4] = icon_handle;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotCIcon);

    let expected_2bit = [3u16, 3, 0, 0, 3, 3, 2, 2];
    for (x, expected) in expected_2bit.into_iter().enumerate() {
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front_2, (x as i32, 0)),
            Some(expected),
            "2-bit destination pixel {x} should come from iconBMap gated by iconMask"
        );
    }
}

#[test]
fn ppc_plot_icon_suite_draws_selected_members_and_preserves_handles() {
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "PlotIconSuite"),
        PpcImportDispatcherTarget::PlotIconSuite
    );
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PlotIconSuite")).unwrap();
    let ref_num = *loaded.process_file_system.current_resource_file;
    let mut mono = vec![0; 64];
    mono[32] = 0xc0; // Two opaque pixels in the small icon's mask.
    for (kind, data) in [(*b"ics#", mono), (*b"ics8", vec![255; 256])] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num,
                path: "Icon suite fixture".to_string(),
                res_type: u32::from_be_bytes(kind),
                res_id: 128,
                name: vec![],
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = 128;
    loaded.cpu.gpr[5] = 0x0000_0500;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetIconSuite);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let suite = loaded.memory.read_u32_be(scratch).unwrap();
    let members = ppc_icon_suite_member_handles(&mut loaded.memory, suite).unwrap();
    assert_eq!(members.len(), 2);

    let rect = scratch + 8;
    ppc_write_rect(&mut loaded.memory, rect, 1, 2, 17, 18).unwrap();
    let port = *loaded.current_gworld;
    let clip = loaded
        .memory
        .read_u32_be(port + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    ppc_write_rgn_bbox(&mut loaded.memory, clip, 1, 2, 2, 3).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, port).unwrap();
    for x in 2..4 {
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, 1), 17);
    }
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = suite;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotIconSuite);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let black = pict::closest_clut_index(0, 0, 0, &loaded.screen_clut);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(u16::from(black))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 1)),
        Some(17)
    );
    assert!(test_handle_records!(loaded)
        .iter()
        .any(|r| r.handle == suite));
    assert!(members
        .iter()
        .all(|h| test_handle_records!(loaded).iter().any(|r| r.handle == *h)));

    // Center the two-pixel mask and apply selected + disabled transforms.
    ppc_write_rgn_bbox(&mut loaded.memory, clip, 0, 0, 32, 32).unwrap();
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (9, 8), 17);
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = 5;
    loaded.cpu.gpr[5] = 0x4001;
    loaded.cpu.gpr[6] = suite;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotIconSuite);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, port).unwrap();
    let transformed = ppc_quickdraw_surface_color_pixel(
        &mut loaded.memory,
        surface,
        PpcRgbColor { red: 0x3fff, green: 0x3fff, blue: 0x3fff },
    );
    assert_eq!(ppc_quickdraw_read_pixel(&mut loaded.memory, front, (9, 8)), transformed);

    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 2; // Unsupported transform in the shared suite path.
    loaded.cpu.gpr[6] = suite;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotIconSuite);
    assert_eq!(loaded.cpu.gpr[3] as i32, i32::from(PPC_PARAM_ERR));
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotIconSuite);
    assert_eq!(loaded.cpu.gpr[3] as i32, i32::from(PPC_PARAM_ERR));
}

#[test]
fn ppc_pt_in_icon_suite_hit_tests_the_aligned_mask() {
    // Quake's Options dialog hit-tests its speaker icons with PtInIconSuite;
    // the unsupported import used to halt the game on the first click.
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PtInIconSuite"),
        PpcImportDispatcherTarget::PtInIconSuite
    );
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PtInIconSuite")).unwrap();
    let ref_num = *loaded.process_file_system.current_resource_file;
    let mut mono = vec![0; 64];
    mono[32] = 0xc0; // Two opaque pixels in the top-left of the mask.
    loaded
        .process_file_system
        .push_vfs_resource(PpcVfsResourceRecord {
            ref_num,
            path: "Icon suite fixture".to_string(),
            res_type: u32::from_be_bytes(*b"ics#"),
            res_id: 128,
            name: vec![],
            data: mono.into(),
            raw_data: None,
            raw_attrs: None,
            attrs: 0,
            handle: 0,
        });
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = 128;
    loaded.cpu.gpr[5] = 0x0000_0500;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetIconSuite);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let suite = loaded.memory.read_u32_be(scratch).unwrap();
    let rect = scratch + 8;
    ppc_write_rect(&mut loaded.memory, rect, 1, 2, 17, 18).unwrap();

    let mut hit = |v: i16, h: i16, alignment: u32| {
        loaded.cpu.gpr[3] = (u32::from(v as u16) << 16) | u32::from(h as u16);
        loaded.cpu.gpr[4] = rect;
        loaded.cpu.gpr[5] = alignment;
        loaded.cpu.gpr[6] = suite;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PtInIconSuite);
        loaded.cpu.gpr[3]
    };
    // Unaligned: only the two masked pixels hit, not the rest of the rect.
    assert_eq!(hit(1, 2, 0), 1);
    assert_eq!(hit(1, 3, 0), 1);
    assert_eq!(hit(1, 4, 0), 0);
    assert_eq!(hit(2, 2, 0), 0);
    assert_eq!(hit(0, 2, 0), 0);
    // kAlignAbsoluteCenter moves the mask to the middle of the rect.
    assert_eq!(hit(1, 2, 5), 0);
    assert_eq!(hit(8, 9, 5), 1);
    assert_eq!(hit(8, 10, 5), 1);
    assert_eq!(hit(9, 9, 5), 0);
}

#[test]
fn hle_plot_icon_id_uses_current_resource_mask_and_returns_errors() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PlotIconID")).unwrap();
    loaded.set_current_resource_refnum(5);
    for (refnum, index) in [(4, 0u8), (5, 255u8)] {
        let mut mono = vec![0; 256];
        mono[128] = 0x80;
        for (kind, data) in [(*b"ICN#", mono), (*b"icl8", vec![index; 1024])] {
            loaded
                .process_file_system
                .push_vfs_resource(PpcVfsResourceRecord {
                    ref_num: refnum,
                    path: format!("map{refnum}"),
                    res_type: u32::from_be_bytes(kind),
                    res_id: 128,
                    name: vec![],
                    data: data.into(),
                    raw_data: None,
                    raw_attrs: None,
                    attrs: 0,
                    handle: 0,
                });
        }
    }
    let rect = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect, 1, 2, 33, 34).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, *loaded.current_gworld).unwrap();
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (2, 1), 17);
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (3, 1), 17);
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 128;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let black = pict::closest_clut_index(0, 0, 0, &loaded.screen_clut);
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
        Some(u16::from(black))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 1)),
        Some(17)
    );
    assert_eq!(test_handle_records!(loaded).len(), 0);
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[6] = 129;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotIconID);
    assert_eq!(loaded.cpu.gpr[3] as i32, i32::from(PPC_RES_NOT_FOUND_ERR));
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = 0x10;
    loaded.cpu.gpr[6] = 128;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotIconID);
    assert_eq!(loaded.cpu.gpr[3] as i32, i32::from(PPC_PARAM_ERR));
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 1)),
        Some(17)
    );
}

#[test]
fn hle_plot_icon_id_monochrome_families_obey_port_clip_and_reject_short_masks() {
    for (kind, width, height) in [
        (*b"ICN#", 32usize, 32usize),
        (*b"ics#", 16, 16),
        (*b"icm#", 16, 12),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PlotIconID")).unwrap();
        let plane = width * height / 8;
        let mut data = vec![0xff; plane * 2];
        data[plane] = 0xc0;
        loaded.set_current_resource_refnum(5);
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: 5,
                path: "family".into(),
                res_type: u32::from_be_bytes(kind),
                res_id: 128,
                name: vec![],
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
        let rect = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(rect, vec![0; 8]);
        ppc_write_rect(
            &mut loaded.memory,
            rect,
            1,
            2,
            1 + height as i16,
            2 + width as i16,
        )
        .unwrap();
        let port = *loaded.current_gworld;
        let clip = loaded
            .memory
            .read_u32_be(port + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
            .unwrap();
        ppc_write_rgn_bbox(&mut loaded.memory, clip, 1, 2, 2, 3).unwrap();
        let front = ppc_front_buffer_for_gworld(&loaded.gworlds, port).unwrap();
        for x in 2..4 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, 1), 17);
        }
        loaded.cpu.gpr[3] = rect;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = 128;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotIconID);
        assert_eq!(loaded.cpu.gpr[3], 0);
        let black = pict::closest_clut_index(0, 0, 0, &loaded.screen_clut);
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
            Some(u16::from(black))
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (3, 1)),
            Some(17)
        );
        loaded
            .process_file_system
            .with_resource_manager_mut(|state| {
                let data = &mut state.vfs_resources[0].data;
                *data = data.slice(0..data.len().min(plane));
            });
        loaded.cpu.gpr[3] = rect;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PlotIconID);
        assert_eq!(loaded.cpu.gpr[3] as i32, i32::from(PPC_PARAM_ERR));
    }
}

#[test]
fn hle_icon_id_to_rgn_returns_the_mask_plot_icon_id_would_draw() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"IconIDToRgn")).unwrap();
    loaded.set_current_resource_refnum(5);
    // A 16 by 16 mask with ink in rows 2 to 5, columns 3 to 9.
    let mut small = vec![0u8; 64];
    for row in 2..6 {
        small[32 + row * 2..34 + row * 2].copy_from_slice(&0x1fc0u16.to_be_bytes());
    }
    for (id, data) in [(700, small), (701, vec![0; 64]), (702, vec![0xff; 40])] {
        loaded
            .process_file_system
            .push_vfs_resource(PpcVfsResourceRecord {
                ref_num: 5,
                path: "family".into(),
                res_type: u32::from_be_bytes(*b"ics#"),
                res_id: id,
                name: vec![],
                data: data.into(),
                raw_data: None,
                raw_attrs: None,
                attrs: 0,
                handle: 0,
            });
    }
    let rect = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect, vec![0; 8]);
    let port = *loaded.current_gworld;
    let region = loaded
        .memory
        .read_u32_be(port + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    let mut run = |bounds: (i16, i16, i16, i16), alignment: u32, id: u32, region: u32| {
        let (top, left, bottom, right) = bounds;
        ppc_write_rect(&mut loaded.memory, rect, top, left, bottom, right).unwrap();
        loaded.cpu.gpr[3] = region;
        loaded.cpu.gpr[4] = rect;
        loaded.cpu.gpr[5] = alignment;
        loaded.cpu.gpr[6] = id;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::IconIDToRgn);
        (
            loaded.cpu.gpr[3] as i32,
            ppc_read_rgn_bbox(&mut loaded.memory, region),
        )
    };
    let square = (10, 20, 26, 36);
    assert_eq!(run(square, 0, 700, region), (0, Some((12, 23, 16, 30))));
    // Alignment 0xA places the inked edges at the top left.
    assert_eq!(run(square, 0xa, 700, region), (0, Some((10, 20, 14, 27))));
    // A 32 by 32 rectangle stretches the only size present.
    assert_eq!(
        run((0, 0, 32, 32), 0, 700, region),
        (0, Some((4, 6, 12, 20)))
    );
    let unchanged = Some((4, 6, 12, 20));
    for (alignment, id, error) in [
        (0, 703, PPC_RES_NOT_FOUND_ERR),
        (0, 702, PPC_PARAM_ERR),
        (0x10, 700, PPC_PARAM_ERR),
    ] {
        assert_eq!(
            run(square, alignment, id, region),
            (i32::from(error), unchanged)
        );
    }
    // An empty mask gives an empty region, not an error.
    assert_eq!(run(square, 0, 701, region), (0, Some((0, 0, 0, 0))));
    assert_eq!(run(square, 0, 700, 0).0, i32::from(PPC_PARAM_ERR));
    // The largest rectangle, plain and aligned at the bottom right.
    let largest = (i16::MIN, i16::MIN, i16::MAX, i16::MAX);
    assert_eq!(
        run(largest, 0, 700, region),
        (0, Some((-24576, -20480, -8192, 8192)))
    );
    assert_eq!(
        run(largest, 0xf, 700, region),
        (0, Some((16383, 4095, 32767, 32767)))
    );
    assert_eq!(run(largest, 0, 701, region), (0, Some((0, 0, 0, 0))));
}

#[test]
fn icon_mask_rows_match_hit_testing_at_every_scale_and_alignment() {
    use super::super::dispatch_cursor::PpcPlacedIconMask;
    // Separate runs, single pixels and both edges of a 16 by 16 mask.
    let mut mask = [0u8; 32];
    let inked = [(0, 0x8001u16), (3, 0x5a5a), (4, 0xffff), (15, 0xc003)];
    for (row, bits) in inked {
        mask[row * 2..row * 2 + 2].copy_from_slice(&bits.to_be_bytes());
    }
    for clip in [(0, 0, 16, 16), (-7, 5, 4, 42), (3, -20, 40, -13)] {
        for alignment in 0..16 {
            let placed = PpcPlacedIconMask::new(&mask, 16, 16, clip, alignment).unwrap();
            let rows = placed.rows(clip);
            assert_eq!(rows.len(), (clip.2 - clip.0) as usize);
            for (v, row) in (clip.0..clip.2).zip(&rows) {
                for h in clip.1..clip.3 {
                    let inside = row.iter().filter(|edge| **edge <= h).count() % 2 == 1;
                    assert_eq!(
                        inside,
                        placed.covers(i32::from(v), i32::from(h)),
                        "clip {clip:?}, alignment {alignment}, pixel ({v}, {h})"
                    );
                }
            }
        }
    }
}

#[test]
fn icon_mask_runs_that_touch_after_scaling_become_one_run() {
    use super::super::dispatch_cursor::PpcPlacedIconMask;
    let mut mask = [0u8; 32];
    mask[0] = 0xa0;
    let rect = (0, 0, 16, 8);
    let placed = PpcPlacedIconMask::new(&mask, 16, 16, rect, 0).unwrap();
    let rows = placed.rows(rect);
    assert_eq!(rows[0], [0, 2]);
    assert!(rows[1..].iter().all(Vec::is_empty));
    assert_eq!(
        ppc_region_storage_from_rows(0, &rows).unwrap(),
        [0, 10, 0, 0, 0, 0, 0, 1, 0, 2]
    );
}

#[test]
fn native_copybits_converts_direct_32_bit_colors_and_preserves_transparent_padding() {
    for (source_depth, destination_depth, source_pixel, expected) in [
        (32, 16, 0x80ff0000, 0x7c00),
        (16, 32, 0x001f, 0x000000ff),
        (32, 32, 0x80112233, 0x80112233),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CopyBits")).unwrap();
        let base = PPC_HEAP_BASE + 0x13000;
        loaded.memory.add_region(base, vec![0; 256]);
        let source = base + 16;
        let destination = base + 80;
        let rect = base + 144;
        ppc_write_pixmap(
            &mut loaded.memory,
            source,
            base,
            4,
            0,
            0,
            1,
            1,
            source_depth,
        )
        .unwrap();
        ppc_write_pixmap(
            &mut loaded.memory,
            destination,
            base + 8,
            4,
            0,
            0,
            1,
            1,
            destination_depth,
        )
        .unwrap();
        if source_depth == 32 {
            loaded.memory.write_u32_be(base, source_pixel).unwrap();
        } else {
            loaded
                .memory
                .write_u16_be(base, source_pixel as u16)
                .unwrap();
        }
        ppc_write_rect(&mut loaded.memory, rect, 0, 0, 1, 1).unwrap();
        loaded.cpu.gpr[3] = source;
        loaded.cpu.gpr[4] = destination;
        loaded.cpu.gpr[5] = rect;
        loaded.cpu.gpr[6] = rect;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyBits);
        let actual = if destination_depth == 32 {
            loaded.memory.read_u32_be(base + 8).unwrap()
        } else {
            u32::from(loaded.memory.read_u16_be(base + 8).unwrap())
        };
        assert_eq!(actual, expected, "{source_depth} to {destination_depth}");
        if source_depth == 32 {
            loaded.memory.write_u32_be(base, 0x80ffffff).unwrap();
            loaded.memory.write_u32_be(base + 8, 0x12345678).unwrap();
            loaded.cpu.gpr[3] = source;
            loaded.cpu.gpr[7] = 36;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyBits);
            assert_eq!(loaded.memory.read_u32_be(base + 8), Some(0x12345678));
        }
    }
}

#[test]
fn native_copybits_direct_depth_converts_indexed_black_and_white() {
    for (source_depth, destination_depth, source_pixel, expected) in [
        (32, 8, 0u32, 255u32),
        (8, 32, 255, 0),
        (32, 8, 0x00ffffff, 0),
        (8, 32, 0, 0x00ffffff),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CopyBits")).unwrap();
        let base = PPC_HEAP_BASE + 0x14000;
        loaded.memory.add_region(base, vec![0; 256]);
        let source = base + 16;
        let destination = base + 80;
        let rect = base + 144;
        ppc_write_pixmap(
            &mut loaded.memory,
            source,
            base,
            4,
            0,
            0,
            1,
            1,
            source_depth,
        )
        .unwrap();
        ppc_write_pixmap(
            &mut loaded.memory,
            destination,
            base + 8,
            4,
            0,
            0,
            1,
            1,
            destination_depth,
        )
        .unwrap();
        if source_depth == 32 {
            loaded.memory.write_u32_be(base, source_pixel).unwrap();
        } else {
            loaded.memory.write_u8(base, source_pixel as u8).unwrap();
        }
        ppc_write_rect(&mut loaded.memory, rect, 0, 0, 1, 1).unwrap();
        loaded.cpu.gpr[3] = source;
        loaded.cpu.gpr[4] = destination;
        loaded.cpu.gpr[5] = rect;
        loaded.cpu.gpr[6] = rect;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyBits);
        let actual = if destination_depth == 32 {
            loaded.memory.read_u32_be(base + 8).unwrap()
        } else {
            u32::from(loaded.memory.read_u8(base + 8).unwrap())
        };
        assert_eq!(actual, expected, "{source_depth} to {destination_depth}");
    }
}

#[test]
fn native_copybits_direct_depth_scales_and_clips_to_mask_region() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CopyBits")).unwrap();
    let base = PPC_HEAP_BASE + 0x15000;
    loaded.memory.add_region(base, vec![0; 256]);
    let source = base + 32;
    let destination = base + 88;
    let source_rect = base + 144;
    let destination_rect = base + 152;
    let region = base + 164;
    let region_data = base + 168;
    ppc_write_pixmap(&mut loaded.memory, source, base, 8, 0, 0, 1, 2, 32).unwrap();
    ppc_write_pixmap(
        &mut loaded.memory,
        destination,
        base + 16,
        8,
        0,
        0,
        1,
        4,
        16,
    )
    .unwrap();
    loaded.memory.write_u32_be(base, 0x00ff0000).unwrap();
    loaded.memory.write_u32_be(base + 4, 0x0000ff00).unwrap();
    loaded
        .memory
        .write_bytes(base + 16, &[0x12, 0x34, 0x12, 0x34, 0x12, 0x34, 0x12, 0x34])
        .unwrap();
    ppc_write_rect(&mut loaded.memory, source_rect, 0, 0, 1, 2).unwrap();
    ppc_write_rect(&mut loaded.memory, destination_rect, 0, 0, 1, 4).unwrap();
    loaded.memory.write_u32_be(region, region_data).unwrap();
    loaded.memory.write_u16_be(region_data, 10).unwrap();
    ppc_write_rect(&mut loaded.memory, region_data + 2, 0, 1, 1, 3).unwrap();
    loaded.cpu.gpr[3] = source;
    loaded.cpu.gpr[4] = destination;
    loaded.cpu.gpr[5] = source_rect;
    loaded.cpu.gpr[6] = destination_rect;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = region;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyBits);
    assert_eq!(loaded.memory.read_u16_be(base + 16), Some(0x1234));
    assert_eq!(loaded.memory.read_u16_be(base + 18), Some(0x7c00));
    assert_eq!(loaded.memory.read_u16_be(base + 20), Some(0x03e0));
    assert_eq!(loaded.memory.read_u16_be(base + 22), Some(0x1234));
}

#[test]
fn fillcrect_tiles_direct_colour_pixpat_with_padding_and_xrgb() {
    for source_depth in [16u16, 32] {
        for destination_depth in [8u32, 16] {
            let mut loaded = load_pef_application_with_config(
                &synthetic_pef_with_import(b"FillCRect"),
                PpcLoadConfig {
                    screen_depth: destination_depth,
                    ..PpcLoadConfig::default()
                },
            )
            .unwrap();
            let scratch = PPC_DATA_BASE + 0x5000;
            loaded.memory.add_region(scratch, vec![0; 0x1000]);
            let pattern = scratch + 16;
            let map = pattern + 28;
            loaded.memory.write_u32_be(scratch, pattern).unwrap();
            loaded.memory.write_u16_be(pattern, 1).unwrap();
            loaded.memory.write_u32_be(pattern + 2, 28).unwrap();
            loaded.memory.write_u32_be(pattern + 6, 78).unwrap();
            loaded.memory.write_bytes(pattern + 20, &[0xaa; 8]).unwrap();
            let stride = source_depth / 4 + 4;
            loaded
                .memory
                .write_u16_be(map + 4, 0x8000 | stride)
                .unwrap();
            loaded.memory.write_u16_be(map + 10, 2).unwrap();
            loaded.memory.write_u16_be(map + 12, 2).unwrap();
            loaded.memory.write_u16_be(map + 32, source_depth).unwrap();
            let bytes: &[u8] = if source_depth == 16 {
                &[0x7f, 0xff, 0, 0]
            } else {
                &[0x12, 0xff, 0xff, 0xff, 0xee, 0, 0, 0]
            };
            for row in 0..2 {
                loaded
                    .memory
                    .write_bytes(pattern + 78 + row * u32::from(stride), bytes)
                    .unwrap();
            }
            let rect = scratch + 0x200;
            loaded.memory.write_u16_be(rect + 4, 4).unwrap();
            loaded.memory.write_u16_be(rect + 6, 4).unwrap();
            loaded.cpu.gpr[3] = rect;
            loaded.cpu.gpr[4] = scratch;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::FillCRect);
            let front =
                ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                    .unwrap()
                    .front_buffer;
            for y in 0..4 {
                for x in 0..4 {
                    let expected = if destination_depth == 16 {
                        if x % 2 == 0 {
                            0x7fff
                        } else {
                            0
                        }
                    } else {
                        if x % 2 == 0 {
                            0
                        } else {
                            255
                        }
                    };
                    assert_eq!(
                        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                        Some(expected),
                        "source={source_depth} destination={destination_depth} x={x} y={y}"
                    );
                }
            }
        }
    }
}

#[test]
fn save_entries_grows_empty_handle_and_round_trips_device_selection() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SaveEntries")).unwrap();
    loaded.cpu.gpr[3] = 0;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::NewHandle { clear: true },
    );
    let result = loaded.cpu.gpr[3];
    assert_ne!(result, 0);
    let scratch = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(scratch, vec![0; 16]);
    loaded.memory.write_u16_be(scratch, 2).unwrap();
    for (offset, index) in [(2, 42u16), (4, 7), (6, 300)] {
        loaded.memory.write_u16_be(scratch + offset, index).unwrap();
    }
    let source = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
    let seed = loaded.memory.read_u32_be(source).unwrap();
    let clut = *loaded.screen_clut;
    let logical = *loaded.color_manager_clut;
    let mut expected = [[0u8; 8]; 2];
    loaded
        .memory
        .read_bytes_into(source + 8 + 42 * 8, &mut expected[0])
        .unwrap();
    loaded
        .memory
        .read_bytes_into(source + 8 + 7 * 8, &mut expected[1])
        .unwrap();
    let sp = loaded.cpu.gpr[1];
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = result;
    loaded.cpu.gpr[5] = scratch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SaveEntries);
    assert_eq!(loaded.cpu.gpr[1], sp);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    let packed = loaded.memory.read_u32_be(result).unwrap();
    assert_ne!(packed, 0);
    assert_eq!(loaded.memory.read_u32_be(packed), Some(seed));
    assert_eq!(loaded.memory.read_u16_be(packed + 4), Some(0));
    assert_eq!(loaded.memory.read_u16_be(packed + 6), Some(2));
    for ordinal in 0..2 {
        let mut actual = [0u8; 8];
        loaded
            .memory
            .read_bytes_into(packed + 8 + ordinal as u32 * 8, &mut actual)
            .unwrap();
        assert_eq!(actual, expected[ordinal]);
    }
    assert_eq!(loaded.memory.read_u16_be(scratch + 6), Some(u16::MAX));
    assert_eq!(*loaded.screen_clut, clut);
    assert_eq!(*loaded.color_manager_clut, logical);
    loaded
        .memory
        .write_u16_be(source + 10 + 42 * 8, 0x1234)
        .unwrap();
    loaded.cpu.gpr[3] = result;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = scratch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RestoreEntries);
    let mut restored = [0u8; 8];
    loaded
        .memory
        .read_bytes_into(source + 8 + 42 * 8, &mut restored)
        .unwrap();
    assert_eq!(restored, expected[0]);
    assert_eq!(loaded.memory.read_u32_be(source), Some(seed));
}

#[test]
fn save_entries_supplied_source_can_alias_result_without_losing_entries() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SaveEntries")).unwrap();
    loaded.cpu.gpr[3] = 24;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::NewHandle { clear: true },
    );
    let table = loaded.cpu.gpr[3];
    let pointer = loaded.memory.read_u32_be(table).unwrap();
    loaded.memory.write_u32_be(pointer, 0x12345678).unwrap();
    loaded.memory.write_u16_be(pointer + 6, 1).unwrap();
    let entries = [
        [0, 7, 0x11, 0x11, 0x22, 0x22, 0x33, 0x33],
        [0, 9, 0x44, 0x44, 0x55, 0x55, 0x66, 0x66],
    ];
    for i in 0..2 {
        loaded
            .memory
            .write_bytes(pointer + 8 + i as u32 * 8, &entries[i])
            .unwrap();
    }
    let selection = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(selection, vec![0; 6]);
    loaded.memory.write_u16_be(selection, 1).unwrap();
    loaded.memory.write_u16_be(selection + 2, 1).unwrap();
    loaded.memory.write_u16_be(selection + 4, 0).unwrap();
    let device_before = *loaded.screen_clut;
    loaded.cpu.gpr[3] = table;
    loaded.cpu.gpr[4] = table;
    loaded.cpu.gpr[5] = selection;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SaveEntries);
    assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
    let pointer = loaded.memory.read_u32_be(table).unwrap();
    assert_eq!(loaded.memory.read_u32_be(pointer), Some(0x12345678));
    for i in 0..2 {
        let mut actual = [0; 8];
        loaded
            .memory
            .read_bytes_into(pointer + 8 + i as u32 * 8, &mut actual)
            .unwrap();
        assert_eq!(actual, entries[1 - i]);
    }
    assert_eq!(*loaded.screen_clut, device_before);
}

#[test]
fn copied_color_port_bitmap_proxy_resolves_pixels_and_colour_table() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CopyBits")).unwrap();
    let scratch = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(scratch, vec![0xff; 128]);
    // Original-style 14-byte proxy: trailing bytes are deliberately not a PixMap.
    loaded
        .memory
        .write_u32_be(scratch, PPC_MAIN_PIXMAP_HANDLE)
        .unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 6, -1, -1, 0, 0).unwrap();
    let expected = ppc_read_pixmap_handle_bits(&mut loaded.memory, PPC_MAIN_PIXMAP_HANDLE).unwrap();
    for flags in [0xc000, 0xc001, 0xffff] {
        loaded.memory.write_u16_be(scratch + 4, flags).unwrap();
        let actual = ppc_resolve_pixmap_bits(&mut loaded.memory, &[], scratch).unwrap();
        assert_eq!(actual.base_addr, expected.base_addr);
        assert_eq!(actual.row_bytes, expected.row_bytes);
        assert_eq!(actual.depth, expected.depth);
        assert_eq!(
            (actual.top, actual.left, actual.bottom, actual.right),
            (expected.top, expected.left, expected.bottom, expected.right)
        );
        let table =
            ppc_resolve_pixmap_ctable_handle_with_provenance(&mut loaded.memory, &[], scratch);
        assert!(table.known);
        assert_eq!(table.handle, Some(PPC_MAIN_CTABLE_HANDLE));
    }
    assert_eq!(expected.depth, 8);
    let source_pixels = [47u8, 129, 213, 247];
    for (x, pixel) in source_pixels.iter().enumerate() {
        loaded
            .memory
            .write_u8(expected.base_addr + x as u32, *pixel)
            .unwrap();
        loaded
            .memory
            .write_u8(expected.base_addr + expected.row_bytes + x as u32, 0)
            .unwrap();
    }
    ppc_write_rect(&mut loaded.memory, scratch + 64, 0, 0, 1, 4).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 72, 1, 0, 2, 4).unwrap();
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = PPC_MAIN_PIXMAP;
    loaded.cpu.gpr[5] = scratch + 64;
    loaded.cpu.gpr[6] = scratch + 72;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyBits);
    for (x, pixel) in source_pixels.iter().enumerate() {
        assert_eq!(
            loaded
                .memory
                .read_u8(expected.base_addr + expected.row_bytes + x as u32),
            Some(*pixel)
        );
    }
    for handle in [0, 0xffff_fff0] {
        loaded.memory.write_u32_be(scratch, handle).unwrap();
        assert!(ppc_resolve_pixmap_bits(&mut loaded.memory, &[], scratch).is_none());
        let table =
            ppc_resolve_pixmap_ctable_handle_with_provenance(&mut loaded.memory, &[], scratch);
        assert!(!table.known);
        assert!(table.handle.is_none());
    }
}

#[test]
fn save_and_restore_fore_color_use_the_colorspec_rgb_field() {
    let pef = synthetic_pef_with_import(b"SaveFore");
    let mut loaded = load_pef_application(&pef).unwrap();
    let (spec, color) = (PPC_DATA_BASE + 0x1000, PPC_DATA_BASE + 0x1010);
    loaded.memory.add_region(spec, vec![0; 0x20]);
    for (index, component) in [0x1234u16, 0x5678, 0x9abc].into_iter().enumerate() {
        loaded
            .memory
            .write_u16_be(color + 2 * index as u32, component)
            .unwrap();
    }
    loaded.cpu.gpr[3] = color;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RGBForeColor);
    loaded.cpu.gpr[3] = spec;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SaveFore);
    assert_eq!(loaded.memory.read_u16_be(spec), Some(0));
    assert_eq!(loaded.memory.read_u16_be(spec + 2), Some(0x1234));
    assert_eq!(loaded.memory.read_u16_be(spec + 6), Some(0x9abc));

    loaded.memory.write_u16_be(spec + 2, 0xffff).unwrap();
    loaded.cpu.gpr[3] = spec;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RestoreFore);
    loaded.cpu.gpr[3] = color;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetForeColor);
    assert_eq!(loaded.memory.read_u16_be(color), Some(0xffff));
    assert_eq!(loaded.memory.read_u16_be(color + 2), Some(0x5678));
}

#[test]
fn draw_picture_reads_guest_get_pic_proc_until_end_without_overreading() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DrawPicture")).unwrap();
    let base = 0x1800_0000;
    loaded.memory.add_region(base, vec![0; 0x1000]);
    let descriptor = base + 0x1000;
    let rtoc = base + 0x2000;
    super::mixed_mode::install_test_powerpc_callback(
        &mut loaded,
        descriptor,
        descriptor + 64,
        base + 0x3000,
        rtoc,
        0x2c0,
        &[
            0x80a2_0000, // lwz r5,0(r2): persistent stream cursor
            0x7c89_03a6, // mtctr r4: requested byte count
            0x88c5_0000, // lbz r6,0(r5)
            0x98c3_0000, // stb r6,0(r3)
            0x38a5_0001, // addi r5,r5,1
            0x3863_0001, // addi r3,r3,1
            0x4200_fff0, // bdnz to lbz
            0x90a2_0000, // stw r5,0(r2)
            0x4e80_0020, // blr
        ],
    );
    let mut picture = vec![0, 0, 0, 0, 0, 0, 0, 2, 0, 2];
    picture.extend_from_slice(&[0x11, 1]);
    // Two long comments exceed both the signed callback count and picSize.
    // Their payload looks like EndOfPicture, but must be skipped as data.
    for count in [40_000u16, 30_000] {
        picture.extend_from_slice(&[0xa1, 0, 0]);
        picture.extend_from_slice(&count.to_be_bytes());
        picture.extend(std::iter::repeat_n(0xff, usize::from(count)));
    }
    picture.extend_from_slice(&[0x31, 0, 0, 0, 0, 0, 2, 0, 2, 0xff]);
    let stream = base + 0x1_0000;
    loaded.memory.add_region(stream, picture[10..].to_vec());
    loaded.memory.write_u32_be(rtoc, stream).unwrap();
    loaded.cpu.gpr[3] = 10;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::NewHandle { clear: true },
    );
    let handle = loaded.cpu.gpr[3];
    let data = loaded.memory.read_u32_be(handle).unwrap();
    loaded.memory.write_bytes(data, &picture[..10]).unwrap();
    loaded.memory.write_u32_be(base + 44, descriptor).unwrap();
    let port = *loaded.current_gworld;
    loaded.memory.write_u32_be(port + 104, base).unwrap();
    ppc_write_rect(&mut loaded.memory, base + 0x100, 0, 0, 2, 2).unwrap();
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, port).unwrap();
    assert_eq!(surface.front_buffer.depth, 8);
    assert_eq!(loaded.screen_clut[0], [u16::MAX; 3]);
    assert_eq!(loaded.screen_clut[255], [0; 3]);
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, surface.front_buffer, (0, 0), 0);
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = base + 0x100;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawPicture;
    let probe = loaded.run_with_hle_imports(1_000_000);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(
        loaded.memory.read_u32_be(rtoc),
        Some(stream + picture.len() as u32 - 10)
    );
    assert!(loaded.picture_callback_stack.is_empty());
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (0, 0)),
        Some(255)
    );
    assert_eq!(
        ppc_handle_bytes(&mut loaded.memory, &test_handle_records!(loaded), handle),
        Some(picture[..10].to_vec())
    );
}

/// Version 1 picture with one indexed 8-bit PackBitsRect (rowBytes < 8, so
/// unpacked) and an optional extra operation before EndOfPicture. The frame
/// is (0,0,2,4); pixels are `[1,2,3,0, 3,2,1,0]`.
fn indexed_bits_picture(extra: &[u8]) -> Vec<u8> {
    let mut bytes = vec![0, 0, 0, 0, 0, 0, 0, 2, 0, 4, 0x11, 1, 0x98];
    let mut pm = [0u8; 46];
    pm[0..2].copy_from_slice(&0x8004u16.to_be_bytes());
    pm[6..8].copy_from_slice(&2u16.to_be_bytes());
    pm[8..10].copy_from_slice(&4u16.to_be_bytes());
    pm[28..30].copy_from_slice(&8u16.to_be_bytes());
    pm[30..32].copy_from_slice(&1u16.to_be_bytes());
    pm[32..34].copy_from_slice(&8u16.to_be_bytes());
    bytes.extend_from_slice(&pm);
    bytes.extend_from_slice(&[
        0, 0, 0, 77, 0x80, 0, 0, 3, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0, 1, 0x11, 0x11,
        0x22, 0x22, 0x33, 0x33, 0, 2, 0x44, 0x44, 0x55, 0x55, 0x66, 0x66, 0, 3, 0x77, 0x77, 0x88,
        0x88, 0x99, 0x99,
    ]);
    let source_rect = [0, 0, 0, 0, 0, 2, 0, 4];
    bytes.extend_from_slice(&source_rect);
    bytes.extend_from_slice(&source_rect);
    bytes.extend_from_slice(&[0, 0]); // srcCopy
    bytes.extend_from_slice(&[1, 2, 3, 0, 3, 2, 1, 0]);
    bytes.extend_from_slice(extra);
    bytes.push(0xff);
    bytes
}

/// Install a PowerPC bitsProc that records its arguments and what they point
/// to at its rtoc, counts its calls at rtoc+52 and draws nothing.
fn install_recording_bits_proc(loaded: &mut PpcLoadedApp, procs: u32) -> u32 {
    let descriptor = procs + 0x1000;
    let rtoc = procs + 0x2000;
    super::mixed_mode::install_test_powerpc_callback(
        loaded,
        descriptor,
        descriptor + 64,
        procs + 0x3000,
        rtoc,
        0xefc0, // bitsProc: four longs and a short, Pascal
        &[
            0x9062_0000, // stw r3,0(r2): srcBits
            0x9082_0004, // stw r4,4(r2): srcRect
            0x90a2_0008, // stw r5,8(r2): dstRect
            0x90c2_000c, // stw r6,12(r2): mode
            0x90e2_0010, // stw r7,16(r2): maskRgn
            0x8103_0000, // lwz r8,0(r3): baseAddr
            0x8128_0000, // lwz r9,0(r8)
            0x9122_0014, // stw r9,20(r2)
            0x8128_0004, // lwz r9,4(r8)
            0x9122_0018, // stw r9,24(r2)
            0x8143_002a, // lwz r10,42(r3): pmTable
            0x814a_0000, // lwz r10,0(r10)
            0x816a_0000, // lwz r11,0(r10): ctSeed
            0x9162_001c, // stw r11,28(r2)
            0x816a_0010, // lwz r11,16(r10): entry 1 value and red
            0x9162_0020, // stw r11,32(r2)
            0x8184_0000, // lwz r12,0(r4)
            0x9182_0024, // stw r12,36(r2)
            0x8184_0004, // lwz r12,4(r4)
            0x9182_0028, // stw r12,40(r2)
            0x8185_0000, // lwz r12,0(r5)
            0x9182_002c, // stw r12,44(r2)
            0x8185_0004, // lwz r12,4(r5)
            0x9182_0030, // stw r12,48(r2)
            0x8182_0034, // lwz r12,52(r2)
            0x398c_0001, // addi r12,r12,1
            0x9182_0034, // stw r12,52(r2)
            0x4e80_0020, // blr
        ],
    );
    loaded.memory.write_u32_be(procs + 32, descriptor).unwrap();
    rtoc
}

fn run_draw_picture_with_bits_proc(picture: &[u8]) -> (PpcLoadedApp, u32, PpcFrontBuffer) {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DrawPicture")).unwrap();
    let procs = 0x1800_0000;
    loaded.memory.add_region(procs, vec![0; 0x1000]);
    let rtoc = install_recording_bits_proc(&mut loaded, procs);
    let handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        picture,
    );
    assert_ne!(handle, 0);
    let port = *loaded.current_gworld;
    loaded.memory.write_u32_be(port + 104, procs).unwrap();
    ppc_write_rect(&mut loaded.memory, procs + 0x100, 10, 20, 14, 28).unwrap();
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, port).unwrap();
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, surface.front_buffer, (20, 10), 0x42);
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = procs + 0x100;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DrawPicture;
    let probe = loaded.run_with_hle_imports(1_000_000);
    assert_eq!(probe.unsupported_import_index, None);
    assert!(loaded.picture_callback_stack.is_empty());
    assert_eq!(loaded.cpu.gpr[3], handle);
    assert_eq!(loaded.cpu.gpr[4], procs + 0x100);
    (loaded, rtoc, surface.front_buffer)
}

#[test]
fn draw_picture_passes_indexed_picture_bits_to_a_powerpc_bits_proc() {
    // Civilization II PPC installs a bitsProc for every picture and copies
    // the indexed pixels into its own palette's offscreen worlds. DrawPicture
    // must hand it the PixMap rather than colour-matching the pixels itself.
    let (mut loaded, rtoc, front) = run_draw_picture_with_bits_proc(&indexed_bits_picture(&[]));
    let word = |loaded: &mut PpcLoadedApp, offset: u32| loaded.memory.read_u32_be(rtoc + offset);
    assert_eq!(word(&mut loaded, 52), Some(1), "one bitsProc call");
    assert_eq!(word(&mut loaded, 12), Some(0), "srcCopy");
    assert_eq!(word(&mut loaded, 16), Some(0), "no maskRgn");
    // Source indices and the picture's own ColorTable, unmatched.
    assert_eq!(word(&mut loaded, 20), Some(0x0102_0300));
    assert_eq!(word(&mut loaded, 24), Some(0x0302_0100));
    assert_eq!(word(&mut loaded, 28), Some(77), "ctSeed");
    assert_eq!(word(&mut loaded, 32), Some(0x0001_1111), "entry 1");
    // srcRect is the bitmap's own; dstRect is mapped from the (0,0,2,4)
    // frame into DrawPicture's (10,20,14,28).
    assert_eq!(word(&mut loaded, 36), Some(0));
    assert_eq!(word(&mut loaded, 40), Some(0x0002_0004));
    assert_eq!(word(&mut loaded, 44), Some(0x000a_0014));
    assert_eq!(word(&mut loaded, 48), Some(0x000e_001c));
    // The callback owns the drawing: nothing is rendered behind its back.
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20, 10)),
        Some(0x42)
    );
    // The PixMap, its pixels and rects are released once the callback returns.
    let pixmap = word(&mut loaded, 0).unwrap();
    assert!(loaded
        .process_memory_manager
        .0
        .borrow_mut()
        .native_ptr_records()
        .iter()
        .all(|record| record.ptr != pixmap));
}

#[test]
fn draw_picture_keeps_native_rendering_for_streams_the_bits_proc_path_cannot_replay() {
    // A drawing operation beside the bitmap would need the full picture
    // interpreter; the stream must not be partially executed.
    let paint_rect = [0x31, 0, 0, 0, 0, 0, 1, 0, 1];
    let (mut loaded, rtoc, front) =
        run_draw_picture_with_bits_proc(&indexed_bits_picture(&paint_rect));
    assert_eq!(loaded.memory.read_u32_be(rtoc + 52), Some(0));
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20, 10)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)))
    );
}


#[test]
fn paintrect_not_pat_copy_paints_a_solid_pattern_in_the_background_color() {
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"PaintRect"),
        PpcLoadConfig {
            screen_depth: 8,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let rect = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(rect, vec![0; 8]);
    loaded.memory.write_u16_be(rect + 4, 2).unwrap();
    loaded.memory.write_u16_be(rect + 6, 2).unwrap();
    let front = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
        .unwrap()
        .front_buffer;
    for (mode, expected) in [(8, 255), (12, 0)] {
        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (0, 0), 17);
        loaded.cpu.gpr[3] = mode;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PenMode);
        loaded.cpu.gpr[3] = rect;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)),
            Some(expected),
            "mode={mode}"
        );
    }
}

#[test]
fn paintrect_uses_color_pen_pattern_clipping_modes_and_resets() {
    for depth in [8, 16] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"PaintRect"),
            PpcLoadConfig {
                screen_depth: depth,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let scratch = PPC_DATA_BASE + 0x5000;
        loaded.memory.add_region(scratch, vec![0; 0x1000]);
        let pattern = scratch + 16;
        let map = pattern + 28;
        loaded.memory.write_u32_be(scratch, pattern).unwrap();
        loaded.memory.write_u16_be(pattern, 1).unwrap();
        loaded.memory.write_u32_be(pattern + 2, 28).unwrap();
        loaded.memory.write_u32_be(pattern + 6, 78).unwrap();
        loaded.memory.write_u16_be(map + 4, 0x8004).unwrap();
        loaded.memory.write_u16_be(map + 10, 2).unwrap();
        loaded.memory.write_u16_be(map + 12, 2).unwrap();
        loaded.memory.write_u16_be(map + 32, 16).unwrap();
        loaded
            .memory
            .write_bytes(pattern + 78, &[0x7f, 0xff, 0, 0, 0, 0, 0x7f, 0xff])
            .unwrap();
        let rect = scratch + 0x200;
        loaded.memory.write_u16_be(rect + 4, 4).unwrap();
        loaded.memory.write_u16_be(rect + 6, 4).unwrap();
        let clip = loaded
            .memory
            .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
            .unwrap();
        ppc_write_rgn_bbox(&mut loaded.memory, clip, 1, 1, 3, 3).unwrap();
        let front =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                .unwrap()
                .front_buffer;
        for y in 0..4 {
            for x in 0..4 {
                ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 17);
            }
        }
        assert_eq!(
            ppc_port_pen_pattern(&mut loaded.memory, PPC_MAIN_GWORLD),
            [0xff; 8]
        );
        loaded.cpu.gpr[3] = scratch;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PenPixPat);
        loaded.cpu.gpr[3] = rect;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
        let white = if depth == 8 { 0 } else { 0x7fff };
        let black = if depth == 8 { 255 } else { 0 };
        for y in 0..4 {
            for x in 0..4 {
                let expected = if !(1..3).contains(&x) || !(1..3).contains(&y) {
                    17
                } else if (x + y) % 2 == 0 {
                    white
                } else {
                    black
                };
                assert_eq!(
                    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                    Some(expected),
                    "depth={depth}, ({x},{y})"
                );
            }
        }
        // Applying patXor to the same tile clears the painted pixels only.
        loaded.cpu.gpr[3] = 10;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PenMode);
        loaded.cpu.gpr[3] = rect;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 1)),
            Some(0)
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
            Some(0)
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (0, 0)),
            Some(17)
        );
        loaded.cpu.gpr[3] = 8;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PenMode);
        loaded.cpu.gpr[3] = scratch + 0x300; // all-zero monochrome pattern
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::QuickDrawCompatibility(
                PpcQuickDrawCompatibilityOperation::PenPat,
            ),
        );
        assert_eq!(
            ppc_port_pen_pattern(&mut loaded.memory, PPC_MAIN_GWORLD),
            [0; 8]
        );
        loaded.cpu.gpr[3] = rect;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 1)),
            Some(white)
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
            Some(white)
        );
        loaded.cpu.gpr[3] = scratch;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PenPixPat);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PenNormal);
        assert_eq!(loaded.memory.read_u32_be(PPC_MAIN_GWORLD + 58), Some(0));
        loaded.cpu.gpr[3] = rect;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (1, 1)),
            Some(black)
        );
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (2, 1)),
            Some(black)
        );
    }
}

#[test]
fn draw_picture_obeys_translated_port_clip_and_visibility() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"DrawPicture")).unwrap();
    let port = PPC_MAIN_GWORLD;
    ppc_set_port_origin(&mut loaded.memory, port, -80, -60).unwrap();
    let surface = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, port).unwrap();
    let scratch = 0x1800_0000;
    loaded.memory.add_region(scratch, vec![0; 0x1000]);
    let clip_handle = scratch + 0x100;
    loaded
        .memory
        .write_u32_be(clip_handle, scratch + 0x110)
        .unwrap();
    let rows = vec![vec![-70, -69, -68, -66]; 4];
    let storage = ppc_region_storage_from_rows(-50, &rows).unwrap();
    loaded
        .memory
        .write_bytes(scratch + 0x110, &storage)
        .unwrap();
    loaded
        .memory
        .write_u32_be(port + PPC_CGRAF_PORT_CLIP_RGN_OFFSET, clip_handle)
        .unwrap();
    ppc_write_rgn_bbox(
        &mut loaded.memory,
        PPC_MAIN_VIS_RGN_HANDLE,
        -49,
        -70,
        -47,
        -67,
    )
    .unwrap();
    ppc_write_rect(&mut loaded.memory, scratch, -50, -70, -46, -66).unwrap();
    let picture = [
        0, 0, 0, 0, 0, 0, 0, 4, 0, 4, 0x11, 1, 0x31, 0, 0, 0, 0, 0, 4, 0, 4, 0xff,
    ];
    for y in 10..14 {
        for x in 10..14 {
            ppc_quickdraw_write_raw_pixel(&mut loaded.memory, surface.front_buffer, (x, y), 0);
        }
    }
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = scratch;
    assert!(with_test_color_manager_clut!(
        loaded,
        |color_manager_clut| ppc_draw_picture_bytes(
            &mut loaded.cpu,
            &mut loaded.memory,
            &loaded.process_file_system.vfs_resources,
            &loaded.gworlds,
            port,
            &loaded.screen_clut,
            color_manager_clut,
            &picture
        )
    ));
    for y in 10..14 {
        for x in 10..14 {
            let expected = if (11..13).contains(&y) && (x == 10 || x == 12) {
                255
            } else {
                0
            };
            assert_eq!(
                ppc_quickdraw_read_pixel(&mut loaded.memory, surface.front_buffer, (x, y)),
                Some(expected),
                "pixel ({x},{y})"
            );
        }
    }
}

#[test]
fn picture_renderer_preserves_pixels_outside_clip_for_indexed_direct_and_quilt() {
    for depth in [8, 16] {
        for raw_quilt in [false, true] {
            let mut loaded = load_pef_application(&synthetic_pef()).unwrap();
            let pixels = 0x1800_0000;
            loaded.memory.add_region(pixels, vec![0; 128]);
            let front = PpcFrontBuffer {
                base_addr: pixels,
                row_bytes: 4 * depth / 8,
                width: 4,
                height: 4,
                depth,
            };
            let white = if depth == 8 { 0 } else { 0x7fff };
            let black = if depth == 8 { 255 } else { 0 };
            let mut picture = vec![0, 0, 0, 0, 0, 0, 0, 4, 0, 4];
            if raw_quilt {
                picture.resize(24, 0);
                picture.extend_from_slice(&[255; 16]);
            } else {
                picture.extend_from_slice(&[0x11, 1, 0x31, 0, 0, 0, 0, 0, 4, 0, 4, 0xff]);
            }
            for empty in [false, true] {
                for y in 0..4 {
                    for x in 0..4 {
                        ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), white);
                    }
                }
                let clip =
                    pict::DstClip::new(if empty { (0, 0, 0, 0) } else { (1, 1, 3, 3) }, vec![]);
                assert!(ppc_draw_pict_bytes_clipped(
                    &mut loaded.memory,
                    front,
                    &picture,
                    (0, 0, 4, 4),
                    &loaded.screen_clut,
                    0,
                    false,
                    Some(&clip)
                ));
                for y in 0..4 {
                    for x in 0..4 {
                        let expected = if !empty && (1..3).contains(&x) && (1..3).contains(&y) {
                            black
                        } else {
                            white
                        };
                        assert_eq!(
                            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                            Some(expected),
                            "depth={depth} quilt={raw_quilt} empty={empty} ({x},{y})"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn pt2rect_handles_reversed_signed_coordinates_and_preserves_return_register() {
    let target = PpcImportDispatcherTarget::Pt2Rect;
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "Pt2Rect"),
        target
    );
    assert_eq!(dispatcher_target_for_import("CarbonLib", "Pt2Rect"), target);
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"Pt2Rect")).unwrap();
    let rect = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect, vec![0; 8]);
    for (first, second, expected) in [
        ((-20i16, 30i16), (40i16, -50i16), (-20, -50, 40, 30)),
        (
            (i16::MAX, i16::MIN),
            (i16::MIN, i16::MAX),
            (i16::MIN, i16::MIN, i16::MAX, i16::MAX),
        ),
        ((4, 5), (4, 5), (4, 5, 4, 5)),
    ] {
        loaded.cpu.gpr[3] = (u32::from(first.0 as u16) << 16) | u32::from(first.1 as u16);
        loaded.cpu.gpr[4] = (u32::from(second.0 as u16) << 16) | u32::from(second.1 as u16);
        loaded.cpu.gpr[5] = rect;
        let preserved = loaded.cpu.gpr[3];
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.cpu.gpr[3], preserved);
        assert_eq!(ppc_read_rect(&mut loaded.memory, rect), Some(expected));
    }
}

#[test]
fn rectangular_region_boolean_matches_scanline_reference() {
    fn rect(top: i16, left: i16, bottom: i16, right: i16) -> Vec<u8> {
        let mut result = vec![0, 10];
        for value in [top, left, bottom, right] {
            result.extend_from_slice(&value.to_be_bytes());
        }
        result
    }
    let mut inputs = vec![rect(0, 0, 0, 0), rect(2, 2, -2, -2)];
    for top in [-2, 0, 2] {
        for bottom in [-2, 0, 2] {
            for left in [-2, 0, 2] {
                for right in [-2, 0, 2] {
                    inputs.push(rect(top, left, bottom, right));
                }
            }
        }
    }
    inputs.extend([rect(i16::MIN, i16::MIN, i16::MAX, i16::MAX), rect(-1, -1, 1, 1)]);
    for a in &inputs {
        for b in &inputs {
            let extreme = rect(i16::MIN, i16::MIN, i16::MAX, i16::MAX);
            let representative = |value: &Vec<u8>| {
                *value == extreme || *value == inputs[0] || *value == rect(-1, -1, 1, 1)
            };
            if (a == &extreme && !representative(b)) || (b == &extreme && !representative(a)) {
                continue;
            }
            let boxes = [ppc_region_storage_bbox(a), ppc_region_storage_bbox(b)];
            let top = boxes.iter().flatten().map(|bbox| bbox.0).min().unwrap_or(0);
            let bottom = boxes.iter().flatten().map(|bbox| bbox.2).max().unwrap_or(0);
            let rows_a = ppc_region_rows_for_band(a, top, bottom).unwrap();
            let rows_b = ppc_region_rows_for_band(b, top, bottom).unwrap();
            for operation in [PpcRegionBooleanOp::Intersection, PpcRegionBooleanOp::Union,
                PpcRegionBooleanOp::Difference, PpcRegionBooleanOp::Xor] {
                let rows = rows_a.iter().zip(&rows_b)
                    .map(|(lhs, rhs)| ppc_region_combine_rows(lhs, rhs, operation))
                    .collect::<Vec<_>>();
                let reference = ppc_region_storage_from_rows(top, &rows).unwrap();
                assert_eq!(ppc_rectangular_region_boolean(a, b, operation), Some(reference),
                    "a={a:?}, b={b:?}");
            }
        }
    }
}

#[test]
fn rectangular_boolean_imports_allow_either_source_as_destination() {
    let cases = [
        (PpcImportDispatcherTarget::SectRgn, PpcRegionBooleanOp::Intersection),
        (PpcImportDispatcherTarget::UnionRgn, PpcRegionBooleanOp::Union),
        (PpcImportDispatcherTarget::DiffRgn, PpcRegionBooleanOp::Difference),
        (PpcImportDispatcherTarget::XorRgn, PpcRegionBooleanOp::Xor),
    ];
    for (target, operation) in cases {
        for destination in 0..2 {
            let pef = synthetic_pef_with_import(b"NewRgn");
            let mut loaded = load_pef_application(&pef).unwrap();
            let mut handles = Vec::new();
            for _ in 0..2 {
                loaded.cpu.pc = loaded.entry_pc;
                loaded.cpu.lr = PPC_HALT_PC;
                loaded.run_with_hle_imports(64);
                handles.push(loaded.cpu.gpr[3]);
            }
            ppc_write_rgn_bbox(&mut loaded.memory, handles[0], -5, -7, 8, 9).unwrap();
            ppc_write_rgn_bbox(&mut loaded.memory, handles[1], -2, -3, 5, 4).unwrap();
            let a = ppc_region_storage(&mut loaded.memory, handles[0]).unwrap();
            let b = ppc_region_storage(&mut loaded.memory, handles[1]).unwrap();
            let expected = ppc_rectangular_region_boolean(&a, &b, operation).unwrap();
            loaded.imports[0].dispatcher_target = target.clone();
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.lr = PPC_HALT_PC;
            loaded.cpu.gpr[3] = handles[0];
            loaded.cpu.gpr[4] = handles[1];
            loaded.cpu.gpr[5] = handles[destination];
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
            assert_eq!(ppc_region_storage(&mut loaded.memory, handles[destination]), Some(expected));
        }
    }
}

#[test]
fn eraserect_uses_live_color_background_with_clipping_and_port_phase() {
    for depth in [8, 16] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"EraseRect"),
            PpcLoadConfig {
                screen_depth: depth,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let scratch = PPC_DATA_BASE + 0x5000;
        loaded.memory.add_region(scratch, vec![0; 0x1000]);
        let pattern = make_test_ppc_raw_color_pixpat_handle(&mut loaded.memory, scratch);
        let ctable = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
        for (index, rgb) in [
            (7u32, [0x1111u16, 0, 0]),
            (8, [0, 0x2222, 0]),
            (9, [0, 0, 0x3333]),
        ] {
            for channel in 0..3 {
                loaded
                    .memory
                    .write_u16_be(
                        ctable + 8 + index * 8 + 2 + channel as u32 * 2,
                        rgb[channel],
                    )
                    .unwrap();
            }
        }
        loaded.screen_clut.with_mut(|clut| {
            clut[7] = [0x1111, 0, 0];
            clut[8] = [0, 0x2222, 0];
            clut[9] = [0, 0, 0x3333];
        });
        loaded.cpu.gpr[3] = pattern;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::QuickDrawCompatibility(
                PpcQuickDrawCompatibilityOperation::BackPixPat,
            ),
        );
        ppc_set_port_origin(&mut loaded.memory, PPC_MAIN_GWORLD, -1, -1).unwrap();
        let clip = loaded
            .memory
            .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
            .unwrap();
        ppc_write_rgn_bbox(&mut loaded.memory, clip, 0, 0, 2, 2).unwrap();
        let front =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                .unwrap()
                .front_buffer;
        for y in 0..4 {
            for x in 0..4 {
                ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), 17);
            }
        }
        loaded.cpu.gpr[3] = 10;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PenMode);
        loaded.memory.add_region(scratch + 0x280, vec![0x33; 8]);
        loaded.cpu.gpr[3] = scratch + 0x280;
        run_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::QuickDrawCompatibility(
                PpcQuickDrawCompatibilityOperation::PenPat,
            ),
        );
        for (left, right) in [(-1, 1), (1, 3)] {
            ppc_write_rect(&mut loaded.memory, scratch + 0x200, -1, left, 3, right).unwrap();
            loaded.cpu.gpr[3] = scratch + 0x200;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::EraseRect);
        }
        let colors = if depth == 8 {
            [7, 8, 9]
        } else {
            [0x0800, 0x0080, 0x0006]
        };
        for y in 0..4 {
            for x in 0..4 {
                let expected = match (x, y) {
                    (1, 1) => colors[0],
                    (2, 1) | (2, 2) => colors[1],
                    (1, 2) => colors[2],
                    _ => 17,
                };
                assert_eq!(
                    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                    Some(expected),
                    "depth={depth} ({x},{y})"
                );
            }
        }
        assert_eq!(
            ppc_port_pen_pattern(&mut loaded.memory, PPC_MAIN_GWORLD),
            [0x33; 8]
        );
        assert_eq!(loaded.memory.read_u16_be(PPC_MAIN_GWORLD + 56), Some(10));
    }
}

#[test]
fn eraserect_uses_backpat_and_mono_pixpat_at_every_supported_depth() {
    for depth in [1, 2, 4, 8, 16] {
        for pixpat in [false, true] {
            let mut loaded = load_pef_application_with_config(
                &synthetic_pef_with_import(b"EraseRect"),
                PpcLoadConfig {
                    screen_depth: depth,
                    ..PpcLoadConfig::default()
                },
            )
            .unwrap();
            let scratch = PPC_DATA_BASE + 0x5000;
            loaded.memory.add_region(scratch, vec![0; 0x400]);
            let pattern = [0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55, 0xaa, 0x55];
            if pixpat {
                loaded.memory.write_u32_be(scratch, scratch + 16).unwrap();
                loaded.memory.write_bytes(scratch + 36, &pattern).unwrap();
            } else {
                loaded.memory.write_bytes(scratch, &pattern).unwrap();
            }
            loaded.cpu.gpr[3] = scratch;
            run_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::QuickDrawCompatibility(if pixpat {
                    PpcQuickDrawCompatibilityOperation::BackPixPat
                } else {
                    PpcQuickDrawCompatibilityOperation::BackPat
                }),
            );
            ppc_set_port_origin(&mut loaded.memory, PPC_MAIN_GWORLD, -1, -1).unwrap();
            let clip = loaded
                .memory
                .read_u32_be(PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
                .unwrap();
            ppc_write_rgn_bbox(&mut loaded.memory, clip, 0, 0, 2, 2).unwrap();
            let front =
                ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                    .unwrap()
                    .front_buffer;
            let sentinel = if depth == 16 { 0x1234 } else { 1 };
            for y in 0..4 {
                for x in 0..4 {
                    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (x, y), sentinel);
                }
            }
            ppc_write_rect(&mut loaded.memory, scratch + 0x200, -1, -1, 3, 3).unwrap();
            loaded.cpu.gpr[3] = scratch + 0x200;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::EraseRect);
            let black = if depth == 16 { 0 } else { (1u16 << depth) - 1 };
            let white = if depth == 16 { 0x7fff } else { 0 };
            for y in 0..4 {
                for x in 0..4 {
                    let expected = if !(1..3).contains(&x) || !(1..3).contains(&y) {
                        sentinel
                    } else if (x + y) % 2 == 0 {
                        black
                    } else {
                        white
                    };
                    assert_eq!(
                        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                        Some(expected),
                        "depth={depth} pixpat={pixpat} ({x},{y})"
                    );
                }
            }
        }
    }
}

#[test]
fn ppc_hsl2rgb_supports_overlapping_buffers_and_preserves_neighbors() {
    let mut memory = PpcSectionMem::new();
    memory.add_region(0x2000, vec![0x5a; 16]);
    for destination in [0x2002, 0x2004, 0x2008] {
        memory.write_u16_be(0x2002, 0x5555).unwrap();
        memory.write_u16_be(0x2004, 0xffff).unwrap();
        memory.write_u16_be(0x2006, 0x7fff).unwrap();
        assert!(ppc_hsl2rgb(&mut memory, 0x2002, destination));
        for (offset, value) in [(0, 0), (2, 0xfffe), (4, 0)] {
            assert_eq!(memory.read_u16_be(destination + offset), Some(value));
        }
        assert_eq!(memory.read_u16_be(0x2000), Some(0x5a5a));
        assert_eq!(memory.read_u16_be(0x200e), Some(0x5a5a));
    }
}

#[test]
fn ppc_hsl2rgb_rejects_invalid_buffers_without_partial_writes() {
    let mut memory = PpcSectionMem::new();
    memory.add_region(0x2000, vec![0x5a; 16]);
    for (source, destination) in [
        (0, 0x2008),
        (0x2000, 0),
        (u32::MAX - 2, 0x2008),
        (0x2000, u32::MAX - 2),
        (0x200c, 0x2008),
        (0x2000, 0x200c),
    ] {
        assert!(!ppc_hsl2rgb(&mut memory, source, destination));
        for offset in (0..16).step_by(2) {
            assert_eq!(memory.read_u16_be(0x2000 + offset), Some(0x5a5a));
        }
    }
}

#[test]
fn ppc_hsl2rgb_import_dispatches_and_preserves_argument_registers() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"HSL2RGB")).unwrap();
    assert_eq!(
        loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::HSL2RGB
    );
    let color = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(color, vec![0x5a; 10]);
    loaded.memory.write_u16_be(color + 2, 0xaaaa).unwrap();
    loaded.memory.write_u16_be(color + 4, 0xffff).unwrap();
    loaded.memory.write_u16_be(color + 6, 0x7fff).unwrap();
    loaded.cpu.gpr[3] = color + 2;
    loaded.cpu.gpr[4] = color + 2;
    loaded.cpu.gpr[5] = 0x12345678;
    let stack = loaded.cpu.gpr[1];
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HSL2RGB);
    assert_eq!(loaded.cpu.gpr[1], stack);
    assert_eq!(loaded.cpu.gpr[3], color + 2);
    assert_eq!(loaded.cpu.gpr[4], color + 2);
    assert_eq!(loaded.cpu.gpr[5], 0x12345678);
    assert_eq!(loaded.memory.read_u16_be(color), Some(0x5a5a));
    assert_eq!(loaded.memory.read_u16_be(color + 2), Some(0));
    assert_eq!(loaded.memory.read_u16_be(color + 4), Some(0));
    assert_eq!(loaded.memory.read_u16_be(color + 6), Some(0xfffe));
    assert_eq!(loaded.memory.read_u16_be(color + 8), Some(0x5a5a));
}

#[test]
fn color_pixpat_fill_batches_clipped_intervals_without_touching_neighbors() {
    use crate::memory::write_log;

    for depth in [8, 16] {
        let mut loaded = load_pef_application_with_config(
            &synthetic_pef_with_import(b"FillCRgn"),
            PpcLoadConfig {
                screen_depth: depth,
                ..PpcLoadConfig::default()
            },
        )
        .unwrap();
        let colors = [[0x1111, 0, 0], [0, 0x2222, 0], [0, 0, 0x3333]];
        let ctable = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
        for (i, color) in colors.iter().enumerate() {
            let index = 7 + i as u32;
            for (component, value) in color.iter().enumerate() {
                loaded
                    .memory
                    .write_u16_be(ctable + 8 + index * 8 + 2 + component as u32 * 2, *value)
                    .unwrap();
            }
            loaded
                .screen_clut
                .with_mut(|clut| clut[index as usize] = *color);
        }
        let scratch = PPC_DATA_BASE + 0x5000;
        loaded.memory.add_region(scratch, vec![0; 0x1000]);
        let pattern = make_test_ppc_raw_color_pixpat_handle(&mut loaded.memory, scratch);
        for (offset, rows) in [
            (0x300, vec![vec![0, 8], vec![1, 7]]),
            (0x500, vec![vec![1, 3, 5, 8], vec![0, 6]]),
        ] {
            let handle = scratch + offset;
            loaded.memory.write_u32_be(handle, handle + 16).unwrap();
            loaded
                .memory
                .write_bytes(
                    handle + 16,
                    &ppc_region_storage_from_rows(0, &rows).unwrap(),
                )
                .unwrap();
        }
        loaded
            .memory
            .write_u32_be(
                PPC_MAIN_GWORLD + PPC_CGRAF_PORT_CLIP_RGN_OFFSET,
                scratch + 0x500,
            )
            .unwrap();
        let front =
            ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
                .unwrap()
                .front_buffer;
        for y in 0..3 {
            for x in 0..10 {
                assert!(ppc_quickdraw_write_raw_pixel(
                    &mut loaded.memory,
                    front,
                    (x, y),
                    42
                ));
            }
        }
        loaded.cpu.gpr[3] = scratch + 0x300;
        loaded.cpu.gpr[4] = pattern;
        write_log::start();
        run_test_import(&mut loaded, PpcImportDispatcherTarget::FillCRgn);
        let writes = write_log::take();
        let pixel_values = if depth == 8 {
            [7, 8, 9]
        } else {
            [0x0800, 0x0080, 0x0006]
        };
        for y in 0..3 {
            for x in 0..10 {
                let filled = (y == 0 && ((1..3).contains(&x) || (5..8).contains(&x)))
                    || (y == 1 && (1..6).contains(&x));
                let tile = if y % 2 == 0 {
                    [0, 1, 2, 1]
                } else {
                    [2, 1, 0, 1]
                };
                let expected = if filled {
                    pixel_values[tile[x as usize % 4]]
                } else {
                    42
                };
                assert_eq!(
                    ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, y)),
                    Some(expected),
                    "depth={depth} x={x} y={y}"
                );
            }
        }
        let bytes = depth as usize / 8;
        let framebuffer_writes: Vec<_> = writes
            .into_iter()
            .filter(|(a, _)| {
                *a >= front.base_addr && *a < front.base_addr + front.row_bytes * front.height
            })
            .collect();
        assert_eq!(
            framebuffer_writes,
            vec![
                (front.base_addr + bytes as u32, 2 * bytes),
                (front.base_addr + 5 * bytes as u32, 3 * bytes),
                (front.base_addr + front.row_bytes + bytes as u32, 5 * bytes),
            ],
            "one presentation-aware store per clipped interval, depth={depth}"
        );
    }
}

#[test]
fn color_pixpat_fill_preserves_valid_pixels_around_an_unmapped_gap() {
    let mut loaded = load_pef_application_with_config(
        &synthetic_pef_with_import(b"FillCRect"),
        PpcLoadConfig {
            screen_depth: 16,
            ..PpcLoadConfig::default()
        },
    )
    .unwrap();
    let scratch = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(scratch, vec![0; 0x1000]);
    let pattern = make_test_ppc_raw_color_pixpat_handle(&mut loaded.memory, scratch);
    let base = loaded.memory.mapping_holes(0x4000_0000, 0x7000_0000)
        .into_iter().find(|(start, end)| end - start >= 16)
        .expect("fixture needs an unmapped span").0;
    loaded.memory.add_region(base, vec![0; 10]);
    loaded.memory.add_region(base + 12, vec![0; 4]);
    loaded.memory.write_u32_be(PPC_MAIN_PIXMAP, base).unwrap();
    assert_eq!(
        loaded.memory.read_u16_be(base + 10),
        None,
        "fixture gap must be unmapped before drawing"
    );
    assert!(ppc_fill_color_rect(
        &mut loaded.memory,
        &loaded.gworlds,
        PPC_MAIN_GWORLD,
        (0, 0, 1, 8),
        pattern,
        PPC_RGB_BLACK,
        None,
        PPC_RGB_WHITE,
        None,
    ));
    let front = ppc_live_quickdraw_surface(&mut loaded.memory, &loaded.gworlds, PPC_MAIN_GWORLD)
        .unwrap()
        .front_buffer;
    assert_eq!(front.base_addr, base);
    let values = [0x0800, 0x0080, 0x0006, 0x0080];
    for x in 0..8 {
        assert_eq!(
            ppc_quickdraw_read_pixel(&mut loaded.memory, front, (x, 0)),
            if x == 5 {
                None
            } else {
                Some(values[x as usize % 4])
            },
            "x={x}"
        );
    }
}

#[test]
fn opening_ports_publishes_current_port_to_qd_globals() {
    for target in [
        PpcImportDispatcherTarget::OpenPort,
        PpcImportDispatcherTarget::OpenCPort,
    ] {
        let pef = synthetic_pef_with_import(b"InitGraf");
        let mut loaded = load_pef_application(&pef).unwrap();
        let globals = PPC_DATA_BASE + 0x2000;
        let port = PPC_DATA_BASE + 0x3000;
        loaded.memory.add_region(globals - 126, vec![0; 130]);
        loaded
            .memory
            .add_region(port, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
        loaded.cpu.gpr[3] = globals;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::InitGraf);
        loaded.cpu.gpr[3] = port;
        run_test_import(&mut loaded, target);
        // Both the accessor and the direct application global must agree.
        loaded.cpu.gpr[3] = globals - 126;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPort);
        assert_eq!(loaded.memory.read_u32_be(globals - 126), Some(port));
        assert_eq!(loaded.memory.read_u32_be(globals), Some(port));
    }
}

#[test]
fn set_std_cprocs_fills_standard_bottlenecks_so_draw_picture_reads_the_handle() {
    // Doom's PowerPC title code calls SetStdCProcs on an uninitialised stack
    // CQDProcs, replaces only bitsProc, installs the record as grafProcs and
    // calls DrawPicture. SetStdCProcs must fill every bottleneck with the
    // standard routine (IM:V V-77, V-91) so DrawPicture reads the picture
    // through StdGetPic instead of jumping through stack garbage.
    let pef = synthetic_pef_with_import(b"SetStdCProcs");
    let mut loaded = load_pef_application(&pef).unwrap();
    const GATEWAY_BASE: u32 = 0x00f0_0000;
    let table = ppc_raw_trap_table_entry(0xA800, true);
    let mut entries = Vec::with_capacity(0x400 * 4);
    for index in 0..0x400u32 {
        entries.extend_from_slice(&(GATEWAY_BASE + index * 8).to_be_bytes());
    }
    loaded.memory.add_region(table, entries);
    let gateway = |trap: u16| GATEWAY_BASE + u32::from(trap & 0x3ff) * 8;

    let procs = PPC_DATA_BASE + 0x6000;
    loaded.memory.add_region(procs, vec![0xa5; 88]);
    loaded.cpu.gpr[3] = procs;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::SetStdCProcs,
        ),
    );
    for (slot, trap) in [
        0xA882u16, 0xA890, 0xA8A0, 0xA8AF, 0xA8B6, 0xA8BD, 0xA8C5, 0xA8D1, 0xA8EB, 0xA8F1,
        0xA8ED, 0xA8EE, 0xA8F0, 0xABF8,
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            loaded.memory.read_u32_be(procs + slot as u32 * 4),
            Some(gateway(trap)),
            "slot {slot}"
        );
    }
    assert_eq!(loaded.memory.read_u32_be(procs + 56), Some(gateway(0xA89F)));
    for slot in 15..20u32 {
        assert_eq!(loaded.memory.read_u32_be(procs + slot * 4), Some(0));
    }
    // CQDProcs is 80 bytes; the caller's following bytes are untouched.
    assert_eq!(loaded.memory.read_u32_be(procs + 80), Some(0xa5a5_a5a5));

    // SetStdProcs fills only the 13 QDProcs slots.
    let classic = PPC_DATA_BASE + 0x6100;
    loaded.memory.add_region(classic, vec![0xa5; 56]);
    loaded.cpu.gpr[3] = classic;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::SetStdProcs,
        ),
    );
    assert_eq!(loaded.memory.read_u32_be(classic + 44), Some(gateway(0xA8EE)));
    assert_eq!(loaded.memory.read_u32_be(classic + 48), Some(gateway(0xA8F0)));
    assert_eq!(loaded.memory.read_u32_be(classic + 52), Some(0xa5a5_a5a5));

    // A custom bitsProc beside the standard getPicProc still draws the
    // picture from its handle without calling into the guest.
    loaded.memory.write_u32_be(procs + 32, PPC_DATA_BASE + 0x6200).unwrap();
    loaded.memory.write_u32_be(PPC_MAIN_GWORLD + 104, procs).unwrap();
    let pict = test_v1_one_bit_packbits_pict();
    let handle = ppc_alloc_handle_with_bytes(
        &mut loaded.memory,
        test_heap_cursor!(loaded),
        test_heap_limit!(loaded),
        test_handles!(loaded),
        &pict,
    );
    assert_ne!(handle, 0);
    let rect_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect_ptr, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 5, 6, 6, 14).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    loaded.cpu.gpr[3] = handle;
    loaded.cpu.gpr[4] = rect_ptr;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DrawPicture);
    assert!(loaded.picture_callback_stack.is_empty());
    assert!(loaded.guest_calls().is_empty());
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (6, 5)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_BLACK)))
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (7, 5)),
        Some(u16::from(ppc_rgb_color_to_8bpp_index(PPC_RGB_WHITE)))
    );
}

#[test]
fn make_itable_after_restoring_faded_screen_ctab_matches_logical_colors() {
    // Antibody fades the screen to black with SetEntries, copies its real
    // palette back into the main device's ColorTable, calls
    // MakeITable(NIL, NIL, 0) and draws its red "Unregistered Copy" banner
    // before fading back in. ITabMatch uses the rebuilt inverse table, not
    // the faded hardware CLUT (ColorMgr.a), so red must stay red.
    let pef = synthetic_pef_with_import(b"SetEntries");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let faded = scratch;
    let rgb = scratch + 256 * 8;
    loaded.memory.add_region(scratch, vec![0; 256 * 8 + 8]);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 255;
    loaded.cpu.gpr[5] = faded;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetEntries);
    assert!(loaded.screen_clut.iter().all(|entry| *entry == [0; 3]));

    let standard = TrapDispatcher::standard_mac_8bpp_clut();
    let ctab = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
    for (index, [red, green, blue]) in standard.iter().copied().enumerate() {
        let entry = ctab + 8 + index as u32 * 8;
        loaded.memory.write_u16_be(entry + 2, red).unwrap();
        loaded.memory.write_u16_be(entry + 4, green).unwrap();
        loaded.memory.write_u16_be(entry + 6, blue).unwrap();
    }
    loaded.memory.write_u32_be(ctab, 0x0000_4321).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MakeITable);

    let red = PpcRgbColor {
        red: 0xffff,
        green: 0,
        blue: 0,
    };
    ppc_write_rgb_color(&mut loaded.memory, rgb, red).unwrap();
    loaded.cpu.gpr[3] = rgb;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RGBForeColor);

    let red_index = ppc_rgb_color_to_index_in_clut(red, &standard, 256);
    assert_eq!(
        loaded.quickdraw_fore_indices.get(&PPC_MAIN_GWORLD).copied(),
        Some(red_index)
    );
    // The hardware stays faded until the application fades it back in.
    assert!(loaded.screen_clut.iter().all(|entry| *entry == [0; 3]));
}

#[test]
fn erase_rect_records_into_an_open_picture_and_not_into_an_open_region() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"EraseRect")).unwrap();
    let rect = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect, 10, 10, 30, 30).unwrap();
    let front = ppc_front_buffer_for_gworld(&loaded.gworlds, PPC_MAIN_GWORLD).unwrap();
    ppc_quickdraw_write_raw_pixel(&mut loaded.memory, front, (20, 20), 17);

    // Imaging With QuickDraw (1994), p. A-8: eraseRect is opcode $0032.
    loaded.toolbox_startup.open_picture = Some((1, PPC_MAIN_GWORLD, (0, 0, 40, 40), Vec::new()));
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EraseRect);
    assert_eq!(
        loaded.toolbox_startup.open_picture.as_ref().unwrap().3,
        [0, 0x32, 0, 10, 0, 10, 0, 30, 0, 30]
    );
    assert_eq!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20, 20)),
        Some(17)
    );

    // p. 3-87: only lines and framed shapes affect an open region. The pen
    // stays visible here, so the rectangle is erased.
    loaded.toolbox_startup.open_picture = None;
    loaded.toolbox_startup.open_region_port = PPC_MAIN_GWORLD;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::EraseRect);
    assert!(loaded.toolbox_startup.open_region_rows.is_none());
    assert_ne!(
        ppc_quickdraw_read_pixel(&mut loaded.memory, front, (20, 20)),
        Some(17)
    );
}

#[test]
fn set_entries_bulk_path_handles_contiguous_protected_sparse_and_atomic_errors() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"SetEntries")).unwrap();
    loaded.cpu.gpr[3] = PPC_MAIN_GDEVICE;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = 1;
    loaded.cpu.gpr[6] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetDepth);

    let table = PPC_DATA_BASE + 0x2000;
    loaded.memory.add_region(table, vec![0; 6 * 8]);
    // Entries 0..=5: protect index 2 so device color_table writes split into two runs (0..2 and 3..6).
    for i in 0u16..6 {
        let addr = table + u32::from(i) * 8;
        loaded.memory.write_u16_be(addr, i).unwrap();
        loaded.memory.write_u16_be(addr + 2, 0x1000 + i).unwrap();
        loaded.memory.write_u16_be(addr + 4, 0x2000 + i).unwrap();
        loaded.memory.write_u16_be(addr + 6, 0x3000 + i).unwrap();
    }
    ppc_set_clut_entry_flag(&mut loaded.toolbox_startup.clut_protected, 2, true);
    let protected_before = loaded.screen_clut[2];

    loaded.cpu.gpr[3] = 0; // start = 0
    loaded.cpu.gpr[4] = 5; // count = 5 (6 entries)
    loaded.cpu.gpr[5] = table;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetEntries);

    assert_eq!(loaded.screen_clut[2], protected_before);
    let ctable = loaded
        .memory
        .read_u32_be(PPC_MAIN_CTABLE_HANDLE)
        .unwrap();
    for i in [0usize, 1, 3, 4, 5] {
        let expected = [0x1000 + i as u16, 0x2000 + i as u16, 0x3000 + i as u16];
        assert_eq!(loaded.screen_clut[i], expected);
        let entry = ctable + 8 + i as u32 * 8;
        assert_eq!(loaded.memory.read_u16_be(entry), Some(i as u16));
        assert_eq!(loaded.memory.read_u16_be(entry + 2), Some(expected[0]));
        assert_eq!(loaded.memory.read_u16_be(entry + 4), Some(expected[1]));
        assert_eq!(loaded.memory.read_u16_be(entry + 6), Some(expected[2]));
    }

    // Sparse `start == -1` with duplicate destination index (last write wins).
    let sparse_table = PPC_DATA_BASE + 0x2400;
    loaded.memory.add_region(sparse_table, vec![0; 3 * 8]);
    for (slot, (idx, rgb)) in [
        (9u16, [0x1111u16, 0x2222, 0x3333]),
        (4u16, [0x4444u16, 0x5555, 0x6666]),
        (9u16, [0xAAAAu16, 0xBBBB, 0xCCCC]),
    ]
    .into_iter()
    .enumerate()
    {
        let addr = sparse_table + slot as u32 * 8;
        loaded.memory.write_u16_be(addr, idx).unwrap();
        loaded.memory.write_u16_be(addr + 2, rgb[0]).unwrap();
        loaded.memory.write_u16_be(addr + 4, rgb[1]).unwrap();
        loaded.memory.write_u16_be(addr + 6, rgb[2]).unwrap();
    }
    loaded.cpu.gpr[3] = (-1i16 as u16) as u32;
    loaded.cpu.gpr[4] = 2; // 3 entries
    loaded.cpu.gpr[5] = sparse_table;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetEntries);
    assert_eq!(loaded.screen_clut[4], [0x4444, 0x5555, 0x6666]);
    assert_eq!(loaded.screen_clut[9], [0xAAAA, 0xBBBB, 0xCCCC]);
    let entry9 = ctable + 8 + 9 * 8;
    assert_eq!(loaded.memory.read_u16_be(entry9), Some(9));
    assert_eq!(loaded.memory.read_u16_be(entry9 + 2), Some(0xAAAA));
    assert_eq!(loaded.memory.read_u16_be(entry9 + 4), Some(0xBBBB));
    assert_eq!(loaded.memory.read_u16_be(entry9 + 6), Some(0xCCCC));

    // Partially unmapped table (request 10 entries when only 6 are mapped) must fail atomically.
    let clut_snapshot = *loaded.screen_clut;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 9;
    loaded.cpu.gpr[5] = table;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetEntries);
    assert_eq!(*loaded.screen_clut, clut_snapshot);
}

#[test]
fn ppc_get_pen_and_set_port_use_current_port_pn_loc() {
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 2-36, 3-44--3-45:
    // Each GrafPort owns its own pnLoc; SetPort switches the active port and
    // GetPen returns the current port's pen location in local coordinates.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetPen")).unwrap();
    let scratch = PPC_DATA_BASE + 0x2000;
    let port_a = scratch;
    let port_b = scratch + 0x100;
    let pt_out = scratch + 0x200;
    let state_out = scratch + 0x220;
    loaded.memory.add_region(scratch, vec![0; 0x300]);

    loaded.cpu.gpr[3] = port_a;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenPort);
    loaded.cpu.gpr[3] = 37;
    loaded.cpu.gpr[4] = (-14i16 as u16) as u32;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::MoveTo);

    // Opening a second port makes it current with pnLoc initialized to (0, 0).
    loaded.cpu.gpr[3] = port_b;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenPort);
    loaded.cpu.gpr[3] = pt_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPen);
    assert_eq!(loaded.memory.read_u16_be(pt_out), Some(0));
    assert_eq!(loaded.memory.read_u16_be(pt_out + 2), Some(0));

    // Relative movement in port_b must start from port_b's (0, 0), not port_a's pen.
    loaded.cpu.gpr[3] = 5;
    loaded.cpu.gpr[4] = 9;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::Move);
    loaded.cpu.gpr[3] = pt_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPen);
    assert_eq!(loaded.memory.read_u16_be(pt_out), Some(9));
    assert_eq!(loaded.memory.read_u16_be(pt_out + 2), Some(5));

    // Switching back to port_a via SetPort restores port_a's pen location,
    // including for subsequent relative movement on the fast-path dispatcher.
    loaded.cpu.gpr[3] = port_a;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
    loaded.cpu.gpr[3] = pt_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPen);
    assert_eq!(loaded.memory.read_u16_be(pt_out), Some(-14i16 as u16));
    assert_eq!(loaded.memory.read_u16_be(pt_out + 2), Some(37));

    loaded.cpu.gpr[3] = 3;
    loaded.cpu.gpr[4] = 4;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::Move);
    loaded.cpu.gpr[3] = pt_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPen);
    assert_eq!(loaded.memory.read_u16_be(pt_out), Some(-10i16 as u16));
    assert_eq!(loaded.memory.read_u16_be(pt_out + 2), Some(40));

    // Direct writes to port_a->pnLoc must be observed by both GetPen and GetPenState.
    loaded
        .memory
        .write_u16_be(port_a + PPC_CGRAF_PORT_PN_LOC_OFFSET, 123u16)
        .unwrap();
    loaded
        .memory
        .write_u16_be(port_a + PPC_CGRAF_PORT_PN_LOC_OFFSET + 2, -45i16 as u16)
        .unwrap();
    loaded.cpu.gpr[3] = pt_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPen);
    loaded.cpu.gpr[3] = state_out;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPenState);
    assert_eq!(loaded.memory.read_u16_be(pt_out), Some(123u16));
    assert_eq!(loaded.memory.read_u16_be(pt_out + 2), Some(-45i16 as u16));
    assert_eq!(
        loaded.memory.read_u16_be(pt_out),
        loaded.memory.read_u16_be(state_out)
    );
    assert_eq!(
        loaded.memory.read_u16_be(pt_out + 2),
        loaded.memory.read_u16_be(state_out + 2)
    );
}

#[test]
fn ppc_rect_rgn_and_set_rect_rgn_normalize_empty_rectangles() {
    // Inside Macintosh: Imaging With QuickDraw (1994), pp. 3-86--3-87:
    // if the specified rectangle is empty (right <= left or bottom <= top),
    // SetRectRgn and RectRgn set the region to the empty region (0, 0, 0, 0).
    let pef = synthetic_pef_with_import(b"NewRgn");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(scratch, vec![0; 0x100]);

    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
    let rgn_handle = loaded.cpu.gpr[3];
    assert_ne!(rgn_handle, 0);

    // Seed with a non-empty rectangle first.
    loaded.cpu.gpr[3..8].copy_from_slice(&[rgn_handle, 10, 20, 110, 220]);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetRectRgn);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle),
        Some((20, 10, 220, 110))
    );

    // SetRectRgn with reversed horizontal coordinates (right < left) must yield (0, 0, 0, 0).
    loaded.cpu.gpr[3..8].copy_from_slice(&[rgn_handle, 50, 15, 20, 80]);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetRectRgn);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle),
        Some((0, 0, 0, 0))
    );

    // SetRectRgn with zero height (bottom == top) must yield (0, 0, 0, 0).
    loaded.cpu.gpr[3..8].copy_from_slice(&[rgn_handle, 10, 40, 90, 40]);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetRectRgn);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle),
        Some((0, 0, 0, 0))
    );

    // RectRgn with reversed vertical coordinates (bottom < top) must yield (0, 0, 0, 0).
    loaded.cpu.gpr[3..8].copy_from_slice(&[rgn_handle, 5, 10, 25, 30]);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetRectRgn);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle),
        Some((10, 5, 30, 25))
    );
    ppc_write_rect(&mut loaded.memory, scratch, 60, 10, 20, 80).unwrap();
    loaded.cpu.gpr[3] = rgn_handle;
    loaded.cpu.gpr[4] = scratch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RectRgn);
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, rgn_handle),
        Some((0, 0, 0, 0))
    );
}

#[test]
fn ppc_show_pen_and_hide_pen_update_pn_vis_without_clamping() {
    // Inside Macintosh Volume I (1985), p. I-168; Imaging With QuickDraw (1994),
    // pp. 3-46--3-47: HidePen decrements pnVis by 1 and ShowPen increments pnVis
    // by 1 (without clamping at 0, wrapping as a signed 16-bit INTEGER).
    let pef = synthetic_pef_with_import(b"ShowPen");
    let mut loaded = load_pef_application(&pef).unwrap();
    let globals = PPC_DATA_BASE + 0x1800;
    let port = PPC_DATA_BASE + 0x1900;
    loaded.memory.add_region(globals - 126, vec![0; 130]);
    loaded.memory.add_region(port, vec![0; 108]);
    loaded.cpu.gpr[3] = globals;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::InitGraf);
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenPort);

    let pn_vis_addr = port + PPC_CGRAF_PORT_PN_VIS_OFFSET;
    assert_eq!(loaded.memory.read_u16_be(pn_vis_addr), Some(0));

    // ShowPen from 0 must increment pnVis above 0 (not clamp at 0).
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowPen);
    assert_eq!(loaded.memory.read_u16_be(pn_vis_addr), Some(1));
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowPen);
    assert_eq!(loaded.memory.read_u16_be(pn_vis_addr), Some(2));

    // HidePen balances positive pnVis down through 0 into negative values.
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HidePen);
    assert_eq!(loaded.memory.read_u16_be(pn_vis_addr), Some(1));
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HidePen);
    assert_eq!(loaded.memory.read_u16_be(pn_vis_addr), Some(0));
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HidePen);
    assert_eq!(
        loaded.memory.read_u16_be(pn_vis_addr).map(|v| v as i16),
        Some(-1)
    );

    // 16-bit signed wrap-around at extremes.
    loaded.memory.write_u16_be(pn_vis_addr, i16::MAX as u16).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ShowPen);
    assert_eq!(
        loaded.memory.read_u16_be(pn_vis_addr).map(|v| v as i16),
        Some(i16::MIN)
    );

    run_test_import(&mut loaded, PpcImportDispatcherTarget::HidePen);
    assert_eq!(
        loaded.memory.read_u16_be(pn_vis_addr).map(|v| v as i16),
        Some(i16::MAX)
    );
}
