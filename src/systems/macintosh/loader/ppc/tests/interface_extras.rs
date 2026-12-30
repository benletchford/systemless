use super::*;

const SCRATCH: u32 = PPC_DATA_BASE + 0x1000;

fn loaded_with(symbol: &[u8]) -> PpcLoadedApp {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(symbol)).unwrap();
    loaded.memory.add_region(SCRATCH, vec![0; 0x400]);
    loaded
}

#[test]
fn cmy_and_rgb_imports_complement_each_channel() {
    for symbol in ["CMY2RGB", "RGB2CMY"] {
        let mut app = loaded_with(symbol.as_bytes());
        let source = [0x00, 0x00, 0x39, 0xb2, 0xff, 0xff];
        let expected = [0xff, 0xff, 0xc6, 0x4d, 0x00, 0x00];
        app.memory.write_bytes(SCRATCH, &source).unwrap();
        app.cpu.gpr[3] = SCRATCH;
        app.cpu.gpr[4] = SCRATCH + 8;
        run_test_import(&mut app, dispatcher_target_for_import("InterfaceLib", symbol));
        for (i, byte) in expected.into_iter().enumerate() {
            assert_eq!(app.memory.read_u8(SCRATCH + 8 + i as u32), Some(byte));
            assert_eq!(app.memory.read_u8(SCRATCH + i as u32), Some(source[i]));
        }
    }
}

#[test]
fn interface_imports_resolve_to_native_targets() {
    for (symbol, target) in [
        ("HMShowBalloon", PpcImportDispatcherTarget::HMShowBalloon),
        ("SetMCEntries", PpcImportDispatcherTarget::SetMCEntries),
        (
            "LGetCellDataLocation",
            PpcImportDispatcherTarget::LGetCellDataLocation,
        ),
        ("LAddColumn", PpcImportDispatcherTarget::LAddColumn),
        ("LCellSize", PpcImportDispatcherTarget::LCellSize),
        ("LRect", PpcImportDispatcherTarget::LRect),
        (
            "TEGetStyleHandle",
            PpcImportDispatcherTarget::TEGetStyleHandle,
        ),
        ("TEReplaceStyle", PpcImportDispatcherTarget::TEReplaceStyle),
        (
            "DisposeIconSuite",
            PpcImportDispatcherTarget::DisposeIconSuite,
        ),
        ("StdText", PpcImportDispatcherTarget::StdText),
        ("StdTxMeas", PpcImportDispatcherTarget::StdTxMeas),
        ("IsOutline", PpcImportDispatcherTarget::IsOutline),
        ("OutlineMetrics", PpcImportDispatcherTarget::OutlineMetrics),
        (
            "FrameArc",
            PpcImportDispatcherTarget::QuickDrawShape(PpcQuickDrawShapeOperation::FrameArc),
        ),
        (
            "StdRect",
            PpcImportDispatcherTarget::QuickDrawShape(PpcQuickDrawShapeOperation::StdRect),
        ),
        (
            "StdRgn",
            PpcImportDispatcherTarget::QuickDrawShape(PpcQuickDrawShapeOperation::StdRgn),
        ),
        (
            "PtToAngle",
            PpcImportDispatcherTarget::ToolboxCompat(PpcToolboxCompatOperation::PtToAngle),
        ),
        (
            "IsCmdChar",
            PpcImportDispatcherTarget::ToolboxCompat(PpcToolboxCompatOperation::IsCmdChar),
        ),
        (
            "GetColor",
            PpcImportDispatcherTarget::ToolboxCompat(PpcToolboxCompatOperation::GetColor),
        ),
        (
            "FindServiceWindow",
            PpcImportDispatcherTarget::ToolboxCompat(PpcToolboxCompatOperation::FindServiceWindow),
        ),
        ("SetControlColor", PpcImportDispatcherTarget::ReturnNoErr),
        ("AddSearch", PpcImportDispatcherTarget::ReturnNoErr),
        ("DelSearch", PpcImportDispatcherTarget::ReturnNoErr),
    ] {
        assert_eq!(
            dispatcher_target_for_import("InterfaceLib", symbol),
            target,
            "{symbol}"
        );
    }
}

#[test]
fn pt_to_angle_is_scaled_to_the_rectangle() {
    let rect = (0, 0, 100, 200);
    for (point, angle) in [
        ((0, 100), 0),
        ((0, 200), 45),
        ((50, 200), 90),
        ((100, 200), 135),
        ((100, 100), 180),
        ((50, 0), 270),
        ((0, 0), 315),
    ] {
        assert_eq!(
            dispatch_toolbox_compat::ppc_pt_to_angle(rect, point),
            angle,
            "{point:?}"
        );
    }

    let mut loaded = loaded_with(b"PtToAngle");
    ppc_write_rect(&mut loaded.memory, SCRATCH, 0, 0, 100, 200).unwrap();
    loaded.cpu.gpr[3] = SCRATCH;
    loaded.cpu.gpr[4] = (50 << 16) | 200;
    loaded.cpu.gpr[5] = SCRATCH + 0x10;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::ToolboxCompat(PpcToolboxCompatOperation::PtToAngle),
    );
    assert_eq!(loaded.memory.read_u16_be(SCRATCH + 0x10), Some(90));
}

#[test]
fn is_cmd_char_requires_a_command_key_event_for_the_character() {
    let mut loaded = loaded_with(b"IsCmdChar");
    let target = PpcImportDispatcherTarget::ToolboxCompat(PpcToolboxCompatOperation::IsCmdChar);
    for (what, modifiers, test, expected) in [
        (3u16, 0x0100u16, b'q', 1),
        (5, 0x0100, b'q', 1),
        (3, 0x0100, b'w', 0),
        (3, 0, b'q', 0),
        (1, 0x0100, b'q', 0),
    ] {
        loaded.memory.write_u16_be(SCRATCH, what).unwrap();
        loaded
            .memory
            .write_u32_be(SCRATCH + 2, 0x0c00 | u32::from(b'q'))
            .unwrap();
        loaded.memory.write_u16_be(SCRATCH + 14, modifiers).unwrap();
        loaded.cpu.gpr[3] = SCRATCH;
        loaded.cpu.gpr[4] = u32::from(test);
        run_test_import(&mut loaded, target.clone());
        assert_eq!(
            loaded.cpu.gpr[3], expected,
            "what={what} modifiers={modifiers:#x}"
        );
    }
}

#[test]
fn color_picker_service_window_and_balloon_calls_report_absent_ui() {
    let mut loaded = loaded_with(b"GetColor");
    let (input, output) = (SCRATCH, SCRATCH + 8);
    loaded
        .memory
        .write_bytes(input, &[0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc])
        .unwrap();
    loaded.cpu.gpr[5] = input;
    loaded.cpu.gpr[6] = output;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::ToolboxCompat(PpcToolboxCompatOperation::GetColor),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, output, 6),
        Some(vec![0x12, 0x34, 0x56, 0x78, 0x9a, 0xbc])
    );

    loaded
        .memory
        .write_u32_be(SCRATCH + 0x20, 0xdead_beef)
        .unwrap();
    loaded.cpu.gpr[3] = (10 << 16) | 10;
    loaded.cpu.gpr[4] = SCRATCH + 0x20;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::ToolboxCompat(PpcToolboxCompatOperation::FindServiceWindow),
    );
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u32_be(SCRATCH + 0x20), Some(0));

    loaded.toolbox_startup.help_balloons_enabled = false;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HMShowBalloon);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-850));
    loaded.toolbox_startup.help_balloons_enabled = true;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::HMShowBalloon);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-853));

    run_test_import(&mut loaded, PpcImportDispatcherTarget::IsOutline);
    assert_eq!(loaded.cpu.gpr[3], 0);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OutlineMetrics);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-32615));
}

#[test]
fn std_tx_meas_matches_text_width_and_fills_font_info() {
    let mut loaded = loaded_with(b"StdTxMeas");
    let text = SCRATCH;
    loaded.memory.write_bytes(text, b"Measure me").unwrap();
    loaded.cpu.gpr[3] = text;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 10;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TextWidth);
    let width = loaded.cpu.gpr[3];
    assert!(width > 0);

    let info = SCRATCH + 0x40;
    loaded.cpu.gpr[3] = 10;
    loaded.cpu.gpr[4] = text;
    loaded.cpu.gpr[5] = SCRATCH + 0x20;
    loaded.cpu.gpr[6] = SCRATCH + 0x24;
    loaded.cpu.gpr[7] = info;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::StdTxMeas);
    assert_eq!(loaded.cpu.gpr[3], width);
    assert_ne!(loaded.memory.read_u16_be(info), Some(0), "ascent");
}

const TEXT_PEN: (i32, i32) = (40, 24);
const TEXT_FILL: u16 = 0x55;
const TEXT_PROC_RESULTS: u32 = SCRATCH + 0x300;

/// An application with a 12-point port and room for text and callbacks.
fn text_app() -> PpcLoadedApp {
    let mut loaded = loaded_with(b"StdText");
    loaded.quickdraw_text_size = 12;
    loaded.quickdraw_text_mode = PPC_QD_TEXT_MODE_SRC_OR;
    let port = *loaded.current_gworld;
    loaded.quickdraw_fore_indices.insert(port, 255);
    loaded
}

fn set_text_face(loaded: &mut PpcLoadedApp, face: u8) {
    let port = *loaded.current_gworld;
    loaded
        .memory
        .write_u8(port + PPC_CGRAF_PORT_TX_FACE_OFFSET, face)
        .unwrap();
}

fn text_pen(loaded: &PpcLoadedApp) -> (i32, i32) {
    (
        i32::from(loaded.quickdraw_pen_h),
        i32::from(loaded.quickdraw_pen_v),
    )
}

/// Fill the canvas, move the pen to `TEXT_PEN`, run `draw` and return the
/// pixels it changed with the pen advance.
fn changed_text_pixels(
    loaded: &mut PpcLoadedApp,
    draw: impl FnOnce(&mut PpcLoadedApp),
) -> (std::collections::BTreeMap<(i32, i32), u16>, i32) {
    let port = *loaded.current_gworld;
    let front =
        ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, port).unwrap();
    let canvas = || (0..48).flat_map(|y| (0..240).map(move |x| (x, y)));
    for point in canvas() {
        assert!(ppc_quickdraw_write_raw_pixel(
            &mut loaded.memory,
            front,
            point,
            TEXT_FILL
        ));
    }
    loaded.cpu.gpr[3] = TEXT_PEN.0 as u32;
    loaded.cpu.gpr[4] = TEXT_PEN.1 as u32;
    run_test_import(loaded, PpcImportDispatcherTarget::MoveTo);
    draw(loaded);
    let changed = canvas()
        .filter_map(|point| {
            let pixel = ppc_quickdraw_read_pixel(&mut loaded.memory, front, point)?;
            (pixel != TEXT_FILL).then_some((point, pixel))
        })
        .collect();
    (changed, text_pen(loaded).0 - TEXT_PEN.0)
}

/// StdText(byteCount, textAddr, numer, denom) with each Point as (v, h).
fn std_text(
    loaded: &mut PpcLoadedApp,
    text: &[u8],
    numer: (u16, u16),
    denom: (u16, u16),
) -> (std::collections::BTreeMap<(i32, i32), u16>, i32) {
    loaded.memory.write_bytes(SCRATCH, text).unwrap();
    changed_text_pixels(loaded, |loaded| {
        loaded.cpu.gpr[3] = text.len() as u32;
        loaded.cpu.gpr[4] = SCRATCH;
        loaded.cpu.gpr[5] = (u32::from(numer.0) << 16) | u32::from(numer.1);
        loaded.cpu.gpr[6] = (u32::from(denom.0) << 16) | u32::from(denom.1);
        run_test_import(loaded, PpcImportDispatcherTarget::StdText);
    })
}

/// `pixels` with each column mapped to the columns `numer/denom` gives it,
/// measured from the pen.
fn stretched_columns(
    pixels: &std::collections::BTreeMap<(i32, i32), u16>,
    numer: i32,
    denom: i32,
) -> std::collections::BTreeMap<(i32, i32), u16> {
    let map = |x: i32| TEXT_PEN.0 + ((x - TEXT_PEN.0) * numer).div_euclid(denom);
    pixels
        .iter()
        .flat_map(|(&(x, y), &pixel)| {
            (map(x)..map(x + 1).max(map(x) + 1)).map(move |column| ((column, y), pixel))
        })
        .collect()
}

#[test]
fn std_text_scales_columns_and_pen_advance_by_the_horizontal_ratio() {
    // Inside Macintosh: Imaging With QuickDraw (1994), StdText: the text is
    // drawn scaled by numer/denom, horizontally and vertically.
    for mode in [0, 1, 2, 4] {
        for face in [0, 1, 6, 0x10] {
            if mode == 2 && face != 0 {
                continue;
            }
            let mut loaded = text_app();
            loaded.quickdraw_text_mode = mode;
            set_text_face(&mut loaded, face);
            let (plain, advance) = std_text(&mut loaded, b"Wide gap", (1, 1), (1, 1));
            assert!(advance > 0 && !plain.is_empty());
            let (wide, wide_advance) = std_text(&mut loaded, b"Wide gap", (1, 2), (1, 1));
            assert_eq!(wide_advance, advance * 2, "mode={mode} face={face}");
            assert_eq!(
                wide,
                stretched_columns(&plain, 2, 1),
                "mode={mode} face={face}"
            );
            let (narrow, narrow_advance) = std_text(&mut loaded, b"Wide gap", (1, 1), (1, 2));
            assert_eq!(narrow_advance, (advance + 1) / 2, "mode={mode} face={face}");
            // Columns that share a pixel merge; the copying modes also
            // paint the cell, which ends with the halved advance.
            if matches!(mode, 1 | 2) {
                assert_eq!(
                    narrow.keys().collect::<Vec<_>>(),
                    stretched_columns(&plain, 1, 2).keys().collect::<Vec<_>>(),
                    "mode={mode} face={face}"
                );
            }
        }
    }
}

#[test]
fn std_text_keeps_the_strike_of_the_vertically_scaled_size() {
    let mut loaded = text_app();
    loaded.quickdraw_text_size = 24;
    let (large, large_advance) = std_text(&mut loaded, b"Tall", (1, 1), (1, 1));
    loaded.quickdraw_text_size = 12;
    // Equal ratios select the larger size and leave nothing to stretch.
    assert_eq!(
        std_text(&mut loaded, b"Tall", (2, 2), (1, 1)),
        (large.clone(), large_advance)
    );
    // Twice as tall and no wider: that strike at half its width.
    let (tall, tall_advance) = std_text(&mut loaded, b"Tall", (2, 1), (1, 1));
    assert_eq!(tall_advance, (large_advance + 1) / 2);
    assert_eq!(
        tall.keys().collect::<Vec<_>>(),
        stretched_columns(&large, 1, 2).keys().collect::<Vec<_>>()
    );
}

#[test]
fn std_text_vertical_scale_that_rounds_does_not_widen_the_text() {
    let mut loaded = text_app();
    // Half of one point still draws the one-point strike, at its own width.
    loaded.quickdraw_text_size = 1;
    let plain = std_text(&mut loaded, b"Tall", (1, 1), (1, 1));
    assert_eq!(std_text(&mut loaded, b"Tall", (1, 1), (2, 1)), plain);
    // 9 points at 3/2 is the 13-point strike, narrowed by 9/13.
    loaded.quickdraw_text_size = 13;
    let (_, strike_advance) = std_text(&mut loaded, b"Tall", (1, 1), (1, 1));
    loaded.quickdraw_text_size = 9;
    let (_, advance) = std_text(&mut loaded, b"Tall", (3, 1), (2, 1));
    assert_eq!(advance, (strike_advance * 9 + 6) / 13);
}

#[test]
fn std_text_narrowed_xor_inverts_each_pixel_once() {
    for face in [0, 1, 4] {
        let mut loaded = text_app();
        set_text_face(&mut loaded, face);
        loaded.quickdraw_text_mode = 1;
        let (or, _) = std_text(&mut loaded, b"Minimum fill", (1, 2), (1, 5));
        loaded.quickdraw_text_mode = 2;
        let (xor, _) = std_text(&mut loaded, b"Minimum fill", (1, 2), (1, 5));
        assert!(!or.is_empty());
        assert_eq!(
            xor.keys().collect::<Vec<_>>(),
            or.keys().collect::<Vec<_>>(),
            "face={face}"
        );
    }
}

#[test]
fn std_text_scaled_ink_stays_inside_the_clip() {
    let mut loaded = text_app();
    let (unclipped, _) = std_text(&mut loaded, b"Clipped", (1, 3), (1, 2));
    let rect = SCRATCH + 0x80;
    let (left, right) = (TEXT_PEN.0 + 9, TEXT_PEN.0 + 31);
    ppc_write_rect(&mut loaded.memory, rect, 0, left as i16, 48, right as i16).unwrap();
    loaded.cpu.gpr[3] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClipRect);
    let (clipped, _) = std_text(&mut loaded, b"Clipped", (1, 3), (1, 2));
    let expected: std::collections::BTreeMap<_, _> = unclipped
        .into_iter()
        .filter(|((x, _), _)| (left..right).contains(x))
        .collect();
    assert!(!expected.is_empty());
    assert_eq!(clipped, expected);
}

#[test]
fn std_text_with_a_huge_ratio_draws_only_the_visible_columns() {
    // At this ratio every unstretched column is wider than the port, so the
    // column at the pen fills each row to the right of it, and visiting the
    // rest of the run would take far too long to finish.
    for mode in [1, 2, 4] {
        for face in [0, 1, 4] {
            let mut loaded = text_app();
            loaded.quickdraw_text_mode = mode;
            set_text_face(&mut loaded, face);
            let text = [b'W'; 255];
            let (plain, _) = std_text(&mut loaded, &text, (1, 1), (1, 1));
            let (wide, advance) = std_text(&mut loaded, &text, (1, 0x7FFF), (1, 1));
            let expected: std::collections::BTreeMap<_, _> = plain
                .iter()
                .filter(|((x, _), _)| *x == TEXT_PEN.0)
                .flat_map(|(&(_, y), &pixel)| (TEXT_PEN.0..240).map(move |x| ((x, y), pixel)))
                .collect();
            // The underline starts at the pen.
            assert!(face != 4 || !expected.is_empty(), "mode={mode}");
            assert_eq!(wide, expected, "mode={mode},face={face}");
            assert_eq!(advance, i32::from(i16::MAX) - TEXT_PEN.0);
        }
    }
}

#[test]
fn std_text_narrows_a_run_wider_than_the_coordinate_plane_before_limiting_its_advance() {
    const LONG_TEXT: u32 = 0x0190_0000;
    let mut loaded = text_app();
    let (_, unit) = std_text(&mut loaded, b"WWWWWWWWWW", (1, 1), (1, 1));
    let count = 400_000 / unit;
    let width = count * unit / 10;
    assert!(width > i32::from(i16::MAX));
    loaded
        .memory
        .add_region(LONG_TEXT, vec![b'W'; count as usize]);
    loaded.quickdraw_pen_h = 0;
    loaded.cpu.gpr[3] = count as u32;
    loaded.cpu.gpr[4] = LONG_TEXT;
    loaded.cpu.gpr[5] = 0x0001_0001;
    loaded.cpu.gpr[6] = 0x0001_0002;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::StdText);
    assert_eq!(text_pen(&loaded).0, (width + 1) / 2);
}

#[test]
fn std_text_advance_is_std_tx_meas_width_times_the_returned_scale() {
    // Inside Macintosh: Imaging With QuickDraw (1994), StdTxMeas: the
    // function result is the unscaled width, and numer and denom return the
    // scaling the caller still applies to it and to the FontInfo.
    let text = b"Set width, 1 2 3";
    for face in [0, 1, 3] {
        for char_extra in [0u16, 0x0155, 0xff00] {
            let mut loaded = text_app();
            let port = *loaded.current_gworld;
            set_text_face(&mut loaded, face);
            loaded
                .memory
                .write_u16_be(port + PPC_CGRAF_PORT_CH_EXTRA_OFFSET, char_extra)
                .unwrap();
            loaded.memory.write_bytes(SCRATCH, text).unwrap();
            loaded.cpu.gpr[3] = SCRATCH;
            loaded.cpu.gpr[4] = 0;
            loaded.cpu.gpr[5] = text.len() as u32;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::TextWidth);
            let width = loaded.cpu.gpr[3] as i32;
            loaded.cpu.gpr[3] = SCRATCH + 0x60;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::GetFontInfo);
            let font_info = ppc_memory_read_bytes(&mut loaded.memory, SCRATCH + 0x60, 8);
            for (numer, denom) in [(3u16, 2u16), (7, 10), (13, 10), (2, 1), (1, 1)] {
                let (numer_ptr, denom_ptr, info) = (SCRATCH + 0x40, SCRATCH + 0x44, SCRATCH + 0x48);
                loaded.memory.write_u16_be(numer_ptr, 1).unwrap();
                loaded.memory.write_u16_be(numer_ptr + 2, numer).unwrap();
                loaded.memory.write_u16_be(denom_ptr, 1).unwrap();
                loaded.memory.write_u16_be(denom_ptr + 2, denom).unwrap();
                loaded.cpu.gpr[3] = text.len() as u32;
                loaded.cpu.gpr[4] = SCRATCH;
                loaded.cpu.gpr[5] = numer_ptr;
                loaded.cpu.gpr[6] = denom_ptr;
                loaded.cpu.gpr[7] = info;
                run_test_import(&mut loaded, PpcImportDispatcherTarget::StdTxMeas);
                assert_eq!(loaded.cpu.gpr[3] as i32, width);
                assert_eq!(
                    ppc_memory_read_bytes(&mut loaded.memory, info, 8),
                    font_info
                );
                let out = (
                    loaded.memory.read_u16_be(numer_ptr).unwrap(),
                    loaded.memory.read_u16_be(numer_ptr + 2).unwrap(),
                    loaded.memory.read_u16_be(denom_ptr).unwrap(),
                    loaded.memory.read_u16_be(denom_ptr + 2).unwrap(),
                );
                assert_eq!(out, (1, numer, 1, denom));
                let (_, advance) = std_text(&mut loaded, text, (out.0, out.1), (out.2, out.3));
                let (numer, denom) = (i32::from(numer), i32::from(denom));
                assert_eq!(
                    advance,
                    (width * numer + denom / 2) / denom,
                    "face={face} char_extra={char_extra:#x} scale={numer}/{denom}"
                );
            }
        }
    }
}

/// Give the port standard procs at `SCRATCH + 0x180` and return the
/// transition vector of a textProc that records its arguments and the first
/// text byte in `TEXT_PROC_RESULTS` and counts its calls.
fn install_recording_text_proc(loaded: &mut PpcLoadedApp) -> u32 {
    let (procs, vector, code) = (SCRATCH + 0x180, SCRATCH + 0x1e0, SCRATCH + 0x200);
    loaded.memory.write_u32_be(vector, code).unwrap();
    loaded.memory.write_u32_be(vector + 4, 0).unwrap();
    loaded.cpu.gpr[3] = procs;
    run_test_import(
        loaded,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::SetStdCProcs,
        ),
    );
    for (index, instruction) in [
        0x3ce0_0000 | (TEXT_PROC_RESULTS >> 16), // lis r7, results@h
        0x60e7_0000 | (TEXT_PROC_RESULTS & 0xffff), // ori r7, r7, results@l
        0x9067_0000,                             // stw r3, 0(r7): byteCount
        0x9087_0004,                             // stw r4, 4(r7): textAddr
        0x90a7_0008,                             // stw r5, 8(r7): numer
        0x90c7_000c,                             // stw r6, 12(r7): denom
        0x8904_0000,                             // lbz r8, 0(r4)
        0x9107_0010,                             // stw r8, 16(r7): first byte
        0x8107_0014,                             // lwz r8, 20(r7)
        0x3908_0001,                             // addi r8, r8, 1
        0x9107_0014,                             // stw r8, 20(r7): calls
        0x4e80_0020,                             // blr
    ]
    .into_iter()
    .enumerate()
    {
        loaded
            .memory
            .write_u32_be(code + index as u32 * 4, instruction)
            .unwrap();
    }
    let port = *loaded.current_gworld;
    loaded.memory.write_u32_be(port + 0x68, procs).unwrap();
    vector
}

fn text_proc_record(loaded: &mut PpcLoadedApp) -> [u32; 6] {
    std::array::from_fn(|index| {
        loaded
            .memory
            .read_u32_be(TEXT_PROC_RESULTS + index as u32 * 4)
            .unwrap()
    })
}

#[test]
fn text_drawing_calls_a_replaced_text_proc_with_unit_scale() {
    // Inside Macintosh: Imaging With QuickDraw (1994), QDProcs: DrawText,
    // DrawString and DrawChar draw through the port's textProc.
    const UNIT: u32 = 0x0001_0001;
    let mut loaded = text_app();
    let text = SCRATCH + 0x20;
    loaded.memory.write_bytes(text, b"\x05Hello\0").unwrap();
    let text_proc = install_recording_text_proc(&mut loaded);
    let procs = SCRATCH + 0x180;

    // The standard textProc that SetStdCProcs installed draws as before.
    let draw_text = |loaded: &mut PpcLoadedApp| {
        loaded.cpu.gpr[3] = text;
        loaded.cpu.gpr[4] = 2;
        loaded.cpu.gpr[5] = 3;
        run_test_import(loaded, PpcImportDispatcherTarget::DrawText);
    };
    let (standard, standard_advance) = changed_text_pixels(&mut loaded, draw_text);
    assert!(standard_advance > 0 && !standard.is_empty());
    assert_eq!(text_proc_record(&mut loaded), [0; 6]);

    loaded.memory.write_u32_be(procs, text_proc).unwrap();
    let (drawn, advance) = changed_text_pixels(&mut loaded, draw_text);
    assert!(
        drawn.is_empty() && advance == 0,
        "the textProc owns the drawing"
    );
    assert_eq!(
        text_proc_record(&mut loaded),
        [3, text + 2, UNIT, UNIT, u32::from(b'e'), 1]
    );

    // The proc may pass the call on to StdText, here with its own scale.
    let (scaled, scaled_advance) = changed_text_pixels(&mut loaded, |loaded| {
        loaded.cpu.gpr[3] = 3;
        loaded.cpu.gpr[4] = text + 2;
        loaded.cpu.gpr[5] = 0x0001_0002;
        loaded.cpu.gpr[6] = UNIT;
        run_test_import(loaded, PpcImportDispatcherTarget::StdText);
    });
    assert_eq!(scaled_advance, standard_advance * 2);
    assert_eq!(scaled, stretched_columns(&standard, 2, 1));
    assert_eq!(text_proc_record(&mut loaded)[5], 1);

    let (drawn, advance) = changed_text_pixels(&mut loaded, |loaded| {
        loaded.cpu.gpr[3] = text;
        run_test_import(loaded, PpcImportDispatcherTarget::DrawString);
    });
    assert!(drawn.is_empty() && advance == 0);
    assert_eq!(
        text_proc_record(&mut loaded),
        [5, text + 1, UNIT, UNIT, u32::from(b'H'), 2]
    );

    let (drawn, advance) = changed_text_pixels(&mut loaded, |loaded| {
        loaded.cpu.gpr[3] = text + 1;
        run_test_import(loaded, PpcImportDispatcherTarget::DrawCString);
    });
    assert!(drawn.is_empty() && advance == 0);
    assert_eq!(
        text_proc_record(&mut loaded),
        [5, text + 1, UNIT, UNIT, u32::from(b'H'), 3]
    );
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, text, 7),
        Some(b"\x05Hello\0".to_vec())
    );

    let (drawn, advance) = changed_text_pixels(&mut loaded, |loaded| {
        loaded.cpu.gpr[3] = u32::from(b'Q');
        run_test_import(loaded, PpcImportDispatcherTarget::DrawChar);
    });
    assert!(drawn.is_empty() && advance == 0);
    let record = text_proc_record(&mut loaded);
    assert_eq!(
        (record[0], record[2], record[3], record[4], record[5]),
        (1, UNIT, UNIT, u32::from(b'Q'), 4)
    );

    // A port without replaced procs is unaffected.
    let port = *loaded.current_gworld;
    loaded.memory.write_u32_be(port + 0x68, 0).unwrap();
    assert_eq!(
        changed_text_pixels(&mut loaded, draw_text),
        (standard, standard_advance)
    );
    assert_eq!(text_proc_record(&mut loaded)[5], 4);
}

#[test]
fn text_calls_with_a_negative_byte_count_draw_and_record_nothing() {
    let mut loaded = text_app();
    let text = SCRATCH + 0x20;
    loaded.memory.write_bytes(text, b"Hello").unwrap();
    let text_proc = install_recording_text_proc(&mut loaded);
    let procs = SCRATCH + 0x180;
    let port = *loaded.current_gworld;
    let standard = loaded.memory.read_u32_be(procs).unwrap();
    let count = 0xffff_ffff;
    let commands = vec![0, 0x0D, 0, 12];
    for proc in [standard, text_proc] {
        loaded.memory.write_u32_be(procs, proc).unwrap();
        for (target, arguments) in [
            (PpcImportDispatcherTarget::DrawText, [text, 0, count, 0]),
            (
                PpcImportDispatcherTarget::StdText,
                [count, text, 0x0002_0002, 0x0001_0001],
            ),
        ] {
            for open in [true, false] {
                loaded.toolbox_startup.open_picture =
                    open.then(|| (1, port, (0, 0, 60, 90), commands.clone()));
                let (drawn, advance) = changed_text_pixels(&mut loaded, |loaded| {
                    loaded.cpu.gpr[3..7].copy_from_slice(&arguments);
                    run_test_import(loaded, target);
                });
                assert!(drawn.is_empty() && advance == 0, "{target:?} {open}");
                let picture = loaded.toolbox_startup.open_picture.take();
                assert_eq!(
                    picture.map(|(_, _, _, recorded)| recorded),
                    open.then(|| commands.clone()),
                    "{target:?}"
                );
            }
        }
    }
    assert_eq!(text_proc_record(&mut loaded), [0; 6]);

    loaded.cpu.gpr[3..6].copy_from_slice(&[text, 0, count]);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TextWidth);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

fn new_list(loaded: &mut PpcLoadedApp) -> u32 {
    let view = SCRATCH + 0x100;
    let bounds = SCRATCH + 0x108;
    ppc_write_rect(&mut loaded.memory, view, 10, 20, 90, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, bounds, 0, 0, 2, 2).unwrap();
    loaded.cpu.gpr[3] = view;
    loaded.cpu.gpr[4] = bounds;
    loaded.cpu.gpr[5] = (20u32 << 16) | 100;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = PPC_MAIN_GWORLD;
    for register in 8..=10 {
        loaded.cpu.gpr[register] = 0;
    }
    let slot =
        ppc_parameter_area_slot_addr(loaded.cpu.gpr[1], PPC_NATIVE_PARAMETER_GPR_COUNT).unwrap();
    loaded.memory.write_u32_be(slot, 0).unwrap();
    run_test_import(loaded, PpcImportDispatcherTarget::LNew);
    loaded.cpu.gpr[3]
}

fn set_cell(loaded: &mut PpcLoadedApp, list: u32, (v, h): (i16, i16), text: &[u8]) {
    loaded.memory.write_bytes(SCRATCH + 0x180, text).unwrap();
    loaded.cpu.gpr[3] = SCRATCH + 0x180;
    loaded.cpu.gpr[4] = text.len() as u32;
    loaded.cpu.gpr[5] = (u32::from(v as u16) << 16) | u32::from(h as u16);
    loaded.cpu.gpr[6] = list;
    run_test_import(loaded, PpcImportDispatcherTarget::LSetCell);
}

#[test]
fn list_columns_cell_geometry_and_data_locations() {
    let mut loaded = loaded_with(b"LNew");
    let list = new_list(&mut loaded);
    assert_ne!(list, 0);
    set_cell(&mut loaded, list, (0, 0), b"ab");
    set_cell(&mut loaded, list, (0, 1), b"cde");
    set_cell(&mut loaded, list, (1, 0), b"f");

    loaded.cpu.gpr[3] = 1;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LAddColumn);
    assert_eq!(loaded.cpu.gpr[3], 1);
    let record = loaded.list_manager.get_record(list).unwrap();
    assert_eq!(record.data_bounds, (0, 0, 2, 3));
    assert_eq!(record.cells.get(&(0, 2)), Some(&b"cde".to_vec()));
    assert_eq!(record.cells.get(&(0, 1)), None);

    // Row-major data: (0,0) "ab", (0,1) empty, (0,2) "cde", (1,0) "f".
    let (offset, length) = (SCRATCH, SCRATCH + 2);
    for (cell, expected) in [((0i16, 2i16), (2, 3)), ((1, 0), (5, 1)), ((5, 5), (-1, -1))] {
        loaded.cpu.gpr[3] = offset;
        loaded.cpu.gpr[4] = length;
        loaded.cpu.gpr[5] = (u32::from(cell.0 as u16) << 16) | u32::from(cell.1 as u16);
        loaded.cpu.gpr[6] = list;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::LGetCellDataLocation);
        assert_eq!(
            (
                loaded.memory.read_u16_be(offset).unwrap() as i16,
                loaded.memory.read_u16_be(length).unwrap() as i16
            ),
            expected,
            "{cell:?}"
        );
    }

    loaded.cpu.gpr[3] = SCRATCH + 0x20;
    loaded.cpu.gpr[4] = (1 << 16) | 1;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LRect);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, SCRATCH + 0x20),
        Some((30, 120, 50, 220))
    );
    loaded.cpu.gpr[4] = (9 << 16) | 9;
    loaded.cpu.gpr[5] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LRect);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, SCRATCH + 0x20),
        Some((0, 0, 0, 0))
    );

    loaded.cpu.gpr[3] = (16 << 16) | 50;
    loaded.cpu.gpr[4] = list;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LCellSize);
    assert_eq!(
        loaded.list_manager.get_record(list).unwrap().cell_size,
        (16, 50)
    );
    let list_ptr = loaded.memory.read_u32_be(list).unwrap();
    assert_eq!(
        loaded
            .memory
            .read_u32_be(list_ptr + PPC_LIST_CELL_SIZE_OFFSET),
        Some((16 << 16) | 50)
    );
}

fn write_text_style(memory: &mut PpcSectionMem, address: u32, font: i16) {
    memory.write_u16_be(address, font as u16).unwrap();
    memory.write_u8(address + 2, 0).unwrap();
    memory.write_u16_be(address + 4, 12).unwrap();
    for offset in [6, 8, 10] {
        memory.write_u16_be(address + offset, 0).unwrap();
    }
}

#[test]
fn styled_text_edit_style_handle_and_replace_style() {
    let mut loaded = loaded_with(b"TEStyleNew");
    let rects = SCRATCH;
    ppc_write_rect(&mut loaded.memory, rects, 10, 20, 80, 220).unwrap();
    ppc_write_rect(&mut loaded.memory, rects + 8, 10, 20, 80, 220).unwrap();
    loaded.cpu.gpr[3] = rects;
    loaded.cpu.gpr[4] = rects + 8;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEStyleNew);
    let te = loaded.cpu.gpr[3];
    let te_ptr = loaded.memory.read_u32_be(te).unwrap();
    let style_handle = loaded
        .memory
        .read_u32_be(te_ptr + PPC_TE_TX_FONT_OFFSET)
        .unwrap();
    loaded.cpu.gpr[3] = te;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEGetStyleHandle);
    assert_eq!(loaded.cpu.gpr[3], style_handle);
    assert_ne!(style_handle, 0);
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "TESetStyleHandle"),
        PpcImportDispatcherTarget::TESetStyleHandle
    );
    let replacement = SCRATCH + 0x90;
    loaded.cpu.gpr[3] = replacement;
    loaded.cpu.gpr[4] = te;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyleHandle);
    loaded.cpu.gpr[3] = te;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEGetStyleHandle);
    assert_eq!(loaded.cpu.gpr[3], replacement);
    loaded.cpu.gpr[3] = style_handle;
    loaded.cpu.gpr[4] = te;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyleHandle);

    let text = SCRATCH + 0x20;
    let style = SCRATCH + 0x40;
    let old_style = SCRATCH + 0x60;
    loaded.memory.write_bytes(text, b"Styled").unwrap();
    loaded.cpu.gpr[3] = text;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetText);
    for (start, end, font) in [(0u32, 3u32, 3i16), (3, 6, 4)] {
        write_text_style(&mut loaded.memory, style, font);
        loaded.cpu.gpr[3] = start;
        loaded.cpu.gpr[4] = end;
        loaded.cpu.gpr[5] = te;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
        loaded.cpu.gpr[3] = 0x0001;
        loaded.cpu.gpr[4] = style;
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = te;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetStyle);
    }

    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 6;
    loaded.cpu.gpr[5] = te;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TESetSelect);
    write_text_style(&mut loaded.memory, old_style, 4);
    write_text_style(&mut loaded.memory, style, 22);
    loaded.cpu.gpr[3] = 0x0001;
    loaded.cpu.gpr[4] = old_style;
    loaded.cpu.gpr[5] = style;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = te;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEReplaceStyle);
    let runs = ppc_te_style_runs(&mut loaded.memory, &test_handle_records!(loaded), te, 6);
    assert_eq!(
        runs.iter()
            .map(|run| (run.start, run.style.font))
            .collect::<Vec<_>>(),
        vec![(0, 3), (3, 22)]
    );

    // addSize must reach the style editor instead of being masked away.
    // Only the matching font run changes; the other run retains its size.
    let previous_sizes: Vec<_> = runs.iter().map(|run| run.style.size).collect();
    write_text_style(&mut loaded.memory, old_style, 22);
    loaded.memory.write_u16_be(style + 4, 3).unwrap();
    loaded.cpu.gpr[3] = 0x0011; // doFont | addSize
    loaded.cpu.gpr[4] = old_style;
    loaded.cpu.gpr[5] = style;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = te;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::TEReplaceStyle);
    let runs = ppc_te_style_runs(&mut loaded.memory, &test_handle_records!(loaded), te, 6);
    assert_eq!(runs[0].style.size, previous_sizes[0]);
    assert_eq!(runs[1].style.size, previous_sizes[1] + 3);

    let mut plain = loaded_with(b"TENew");
    ppc_write_rect(&mut plain.memory, rects, 10, 20, 80, 220).unwrap();
    ppc_write_rect(&mut plain.memory, rects + 8, 10, 20, 80, 220).unwrap();
    plain.cpu.gpr[3] = rects;
    plain.cpu.gpr[4] = rects + 8;
    run_test_import(&mut plain, PpcImportDispatcherTarget::TENew);
    let plain_te = plain.cpu.gpr[3];
    let plain_ptr = plain.memory.read_u32_be(plain_te).unwrap();
    let font_and_face = plain.memory.read_u32_be(plain_ptr + PPC_TE_TX_FONT_OFFSET);
    plain.cpu.gpr[3] = replacement;
    plain.cpu.gpr[4] = plain_te;
    run_test_import(&mut plain, PpcImportDispatcherTarget::TESetStyleHandle);
    assert_eq!(
        plain.memory.read_u32_be(plain_ptr + PPC_TE_TX_FONT_OFFSET),
        font_and_face
    );
    plain.cpu.gpr[3] = plain_te;
    run_test_import(&mut plain, PpcImportDispatcherTarget::TEGetStyleHandle);
    assert_eq!(plain.cpu.gpr[3], 0);
}

#[test]
fn dispose_icon_suite_releases_the_suite_but_not_resource_members() {
    let mut loaded = loaded_with(b"GetIconSuite");
    let ref_num = *loaded.process_file_system.current_resource_file;
    loaded
        .process_file_system
        .extend_vfs_resources([PpcVfsResourceRecord {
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
        }]);
    loaded.cpu.gpr[3] = SCRATCH;
    loaded.cpu.gpr[4] = 128;
    loaded.cpu.gpr[5] = 0x0000_0001;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetIconSuite);
    let suite = loaded.memory.read_u32_be(SCRATCH).unwrap();
    let members = ppc_icon_suite_member_handles(&mut loaded.memory, suite).unwrap();
    assert_eq!(members.len(), 1);

    loaded.cpu.gpr[3] = suite;
    loaded.cpu.gpr[4] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeIconSuite);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(ppc_icon_suite_member_handles(&mut loaded.memory, suite).is_none());
    assert!(test_handle_records!(loaded)
        .iter()
        .any(|record| record.handle == members[0]));

    loaded.cpu.gpr[3] = SCRATCH + 0x10;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeIconSuite);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn set_mc_entries_merges_menu_color_entries() {
    let mut loaded = loaded_with(b"SetMCEntries");
    let table = SCRATCH;
    let entry = |id: i16, item: i16| {
        let mut bytes = vec![0u8; 30];
        bytes[..2].copy_from_slice(&id.to_be_bytes());
        bytes[2..4].copy_from_slice(&item.to_be_bytes());
        bytes[4] = 0x7f;
        bytes
    };
    let mut bytes = entry(128, 0);
    bytes.extend(entry(-99, 0));
    loaded.memory.write_bytes(table, &bytes).unwrap();
    loaded.cpu.gpr[3] = 2;
    loaded.cpu.gpr[4] = table;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetMCEntries);
    let handles = test_handle_records!(loaded);
    let current = ppc_menu_color_table_bytes(&mut loaded.memory, &handles);
    assert_eq!(current, entry(128, 0));
}

#[test]
fn lowercase_numtostring_writes_a_c_string() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"numtostring")).unwrap();
    let output = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(output, vec![0xaa; 32]);
    let target = dispatcher_target_for_import("InterfaceLib", "numtostring");
    assert_eq!(target, PpcImportDispatcherTarget::NumToCString);
    for number in [0, -1, i32::MIN, i32::MAX] {
        loaded.cpu.gpr[3] = number as u32;
        loaded.cpu.gpr[4] = output;
        run_test_import(&mut loaded, target.clone());
        let mut expected = number.to_string().into_bytes();
        expected.push(0);
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, output, expected.len() as u32),
            Some(expected)
        );
    }
}

#[test]
fn lowercase_stringtonum_parses_a_c_string() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"stringtonum")).unwrap();
    let string_ptr = PPC_DATA_BASE + 0x1000;
    let number_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(string_ptr, vec![0; 0x200]);
    let target = dispatcher_target_for_import("InterfaceLib", "stringtonum");
    assert_eq!(target, PpcImportDispatcherTarget::CStringToNum);
    // Read as a Pascal string, "7" would be a length byte (0x37) followed by
    // no digits, and "2147483647" would lose its first digit.
    for (text, expected) in [
        (&b"7\0"[..], 7i32),
        (b"2147483647\0", i32::MAX),
        (b" -12345x\0", -12345),
    ] {
        loaded.memory.write_bytes(string_ptr, text).unwrap();
        loaded.memory.write_u32_be(number_ptr, 0xaaaa_aaaa).unwrap();
        loaded.cpu.gpr[3] = string_ptr;
        loaded.cpu.gpr[4] = number_ptr;
        run_test_import(&mut loaded, target.clone());
        assert_eq!(loaded.memory.read_u32_be(number_ptr), Some(expected as u32));
    }
}

#[test]
fn uprtext_uses_mac_roman_uppercase_conversion() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"UprText")).unwrap();
    let text = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(text, b"caf\x8e!".to_vec());
    loaded.cpu.gpr[3] = text;
    loaded.cpu.gpr[4] = 4;
    let target = dispatcher_target_for_import("InterfaceLib", "UprText");
    assert_eq!(target, PpcImportDispatcherTarget::UpperText);
    run_test_import(&mut loaded, target);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, text, 5),
        Some(b"CAF\x83!".to_vec())
    );
}

#[test]
fn dispose_desc_restores_a_null_descriptor() {
    let mut app = loaded_with(b"AEDisposeDesc");
    let data = SCRATCH + 32;
    app.memory.write_bytes(data, b"oak").unwrap();
    app.cpu.gpr[3..7].copy_from_slice(&[u32::from_be_bytes(*b"TEXT"), data, 3, SCRATCH]);
    run_test_import(
        &mut app,
        dispatcher_target_for_import("InterfaceLib", "AECreateDesc"),
    );
    assert_eq!(app.cpu.gpr[3], 0);
    assert_ne!(app.memory.read_u32_be(SCRATCH + 4).unwrap(), 0);
    app.cpu.gpr[3] = SCRATCH;
    run_test_import(
        &mut app,
        dispatcher_target_for_import("InterfaceLib", "AEDisposeDesc"),
    );
    assert_eq!(app.cpu.gpr[3], 0);
    assert_eq!(app.memory.read_u32_be(SCRATCH + 4).unwrap(), 0);
    assert_eq!(
        app.memory.read_u32_be(SCRATCH).unwrap(),
        u32::from_be_bytes(*b"null")
    );
}

#[test]
fn resource_flag_imports_preserve_lock_and_purge_flags() {
    let mut app = loaded_with(b"NewHandle");
    app.cpu.gpr[3] = 19;
    run_test_import(&mut app, PpcImportDispatcherTarget::NewHandle { clear: false });
    let handle = app.cpu.gpr[3];
    assert_ne!(handle, 0);
    app.cpu.gpr[4] = 0xc0;
    run_test_import(&mut app, PpcImportDispatcherTarget::HSetState);

    for (name, expected) in [("HSetRBit", 0xe0), ("HClrRBit", 0xc0)] {
        let target = dispatcher_target_for_import("InterfaceLib", name);
        assert_ne!(target, PpcImportDispatcherTarget::Unsupported, "{name}");
        app.cpu.gpr[3] = handle;
        run_test_import(&mut app, target);
        run_test_import(&mut app, PpcImportDispatcherTarget::MemError);
        assert_eq!(app.cpu.gpr[3], 0);
        app.cpu.gpr[3] = handle;
        run_test_import(&mut app, PpcImportDispatcherTarget::HGetState);
        assert_eq!(app.cpu.gpr[3], expected);
    }
}

#[test]
fn clear_resource_flag_on_attached_handle() {
    let mut app = loaded_with(b"NewHandle");
    app.cpu.gpr[3] = 23;
    run_test_import(&mut app, PpcImportDispatcherTarget::NewHandle { clear: false });
    let handle = app.cpu.gpr[3];
    app.cpu.gpr[4] = u32::from_be_bytes(*b"RBIT");
    app.cpu.gpr[5] = 172;
    app.cpu.gpr[6] = 0;
    run_test_import(&mut app, PpcImportDispatcherTarget::AddResource);
    assert_eq!(app.test_resource_error(), PPC_NO_ERR);
    for expected in [0x20, 0] {
        app.cpu.gpr[3] = handle;
        run_test_import(&mut app, PpcImportDispatcherTarget::HGetState);
        assert_eq!(app.cpu.gpr[3] & 0x20, expected);
        if expected != 0 {
            app.cpu.gpr[3] = handle;
            run_test_import(&mut app, dispatcher_target_for_import("InterfaceLib", "HClrRBit"));
        }
    }
}

#[test]
fn resource_flag_errors_for_nil_master_pointers() {
    let mut app = loaded_with(b"NewEmptyHandle");
    run_test_import(&mut app, PpcImportDispatcherTarget::NewEmptyHandle);
    let empty = app.cpu.gpr[3];
    assert_ne!(empty, 0);
    for name in ["HSetRBit", "HClrRBit"] {
        for handle in [0, empty] {
            app.cpu.gpr[3] = handle;
            run_test_import(&mut app, dispatcher_target_for_import("InterfaceLib", name));
            run_test_import(&mut app, PpcImportDispatcherTarget::MemError);
            assert_eq!(app.cpu.gpr[3] as i16, -109);
        }
    }
}

#[test]
fn pb_get_fpos_returns_mark_and_clears_transfer_fields() {
    let mut app = loaded_with(b"PBGetFPosSync");
    app.push_test_vfs_file(PpcVfsFileRecord {
        path: "Notes".into(),
        data: b"Thursday".to_vec().into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"TEXT"),
        finder_flags: 0,
        dirty: false,
    });
    let pb = SCRATCH + 64;
    app.memory.write_bytes(SCRATCH, b"\x05Notes").unwrap();
    app.cpu.gpr[3..6].copy_from_slice(&[SCRATCH, 0, pb + 24]);
    run_test_import(&mut app, dispatcher_target_for_import("InterfaceLib", "FSOpen"));
    assert_eq!(app.cpu.gpr[3], 0);
    let file = app.memory.read_u16_be(pb + 24).unwrap();
    app.cpu.gpr[3..6].copy_from_slice(&[file as i16 as u32, 1, 5]);
    run_test_import(&mut app, dispatcher_target_for_import("InterfaceLib", "SetFPos"));
    assert_eq!(app.cpu.gpr[3], 0);

    app.memory.write_u32_be(pb + 36, 73).unwrap();
    app.memory.write_u32_be(pb + 40, 29).unwrap();
    app.memory.write_u16_be(pb + 44, 3).unwrap();
    app.cpu.gpr[3] = pb;
    run_test_import(&mut app, dispatcher_target_for_import("InterfaceLib", "PBGetFPosSync"));
    assert_eq!(app.cpu.gpr[3], 0);
    assert_eq!(app.memory.read_u16_be(pb + 16), Some(0));
    assert_eq!(app.memory.read_u32_be(pb + 46), Some(5));
    assert_eq!(app.memory.read_u32_be(pb + 36), Some(0));
    assert_eq!(app.memory.read_u32_be(pb + 40), Some(0));
    assert_eq!(app.memory.read_u16_be(pb + 44), Some(0));
}
