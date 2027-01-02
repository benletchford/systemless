use super::*;

fn push_quicktime_atom(bytes: &mut Vec<u8>, atom_type: &[u8; 4], payload: &[u8]) {
    let size = 8usize.checked_add(payload.len()).unwrap();
    bytes.extend_from_slice(&u32::try_from(size).unwrap().to_be_bytes());
    bytes.extend_from_slice(atom_type);
    bytes.extend_from_slice(payload);
}

fn ppc_test_push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_be_bytes());
}

fn ppc_test_push_u24(bytes: &mut Vec<u8>, value: usize) {
    assert!(value <= 0x00ff_ffff);
    bytes.push(((value >> 16) & 0xff) as u8);
    bytes.push(((value >> 8) & 0xff) as u8);
    bytes.push((value & 0xff) as u8);
}

fn test_cinepak_frame_sample(frame_flags: u8, strip_id: u8, strip_payload: &[u8]) -> Vec<u8> {
    let strip_size = 12usize.checked_add(strip_payload.len()).unwrap();
    let frame_size = 10usize.checked_add(strip_size).unwrap();
    let mut bytes = Vec::new();
    bytes.push(frame_flags);
    ppc_test_push_u24(&mut bytes, frame_size);
    ppc_test_push_u16(&mut bytes, 4);
    ppc_test_push_u16(&mut bytes, 4);
    ppc_test_push_u16(&mut bytes, 1);
    bytes.push(strip_id);
    ppc_test_push_u24(&mut bytes, strip_size);
    ppc_test_push_u16(&mut bytes, 0);
    ppc_test_push_u16(&mut bytes, 0);
    ppc_test_push_u16(&mut bytes, 4);
    ppc_test_push_u16(&mut bytes, 4);
    bytes.extend_from_slice(strip_payload);
    bytes
}

fn test_cinepak_v1_frame_sample() -> Vec<u8> {
    let mut strip_payload = Vec::new();
    strip_payload.push(0x22);
    ppc_test_push_u24(&mut strip_payload, 10);
    strip_payload.extend_from_slice(&[0, 85, 170, 255, 0, 0]);
    strip_payload.push(0x32);
    ppc_test_push_u24(&mut strip_payload, 5);
    strip_payload.push(0);
    test_cinepak_frame_sample(0, 0x10, &strip_payload)
}

fn test_cinepak_v4_frame_sample() -> Vec<u8> {
    let mut strip_payload = Vec::new();
    strip_payload.push(0x24);
    ppc_test_push_u24(&mut strip_payload, 20);
    strip_payload.extend_from_slice(&[
        10, 20, 30, 40, 50, 60, 70, 80, 90, 100, 110, 120, 130, 140, 150, 160,
    ]);
    strip_payload.push(0x30);
    ppc_test_push_u24(&mut strip_payload, 12);
    strip_payload.extend_from_slice(&0x8000_0000u32.to_be_bytes());
    strip_payload.extend_from_slice(&[0, 1, 2, 3]);
    test_cinepak_frame_sample(0, 0x10, &strip_payload)
}

fn test_cinepak_flagged_v1_update_sample() -> Vec<u8> {
    let mut strip_payload = Vec::new();
    strip_payload.push(0x23);
    ppc_test_push_u24(&mut strip_payload, 14);
    strip_payload.extend_from_slice(&0x4000_0000u32.to_be_bytes());
    strip_payload.extend_from_slice(&[255, 0, 0, 255, 0, 0]);
    strip_payload.push(0x32);
    ppc_test_push_u24(&mut strip_payload, 5);
    strip_payload.push(1);
    test_cinepak_frame_sample(0, 0x11, &strip_payload)
}

fn test_cinepak_skip_frame_sample() -> Vec<u8> {
    let mut strip_payload = Vec::new();
    strip_payload.push(0x31);
    ppc_test_push_u24(&mut strip_payload, 8);
    strip_payload.extend_from_slice(&0u32.to_be_bytes());
    test_cinepak_frame_sample(0, 0x11, &strip_payload)
}

fn ppc_test_rgb_at(frame: &PpcQuickTimeDecodedVideoFrame, x: usize, y: usize) -> [u8; 3] {
    let offset = y
        .checked_mul(frame.width)
        .and_then(|base| base.checked_add(x))
        .and_then(|pixel| pixel.checked_mul(3))
        .unwrap();
    [
        frame.rgb[offset],
        frame.rgb[offset + 1],
        frame.rgb[offset + 2],
    ]
}

fn test_quicktime_gif_bytes(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    use image::codecs::gif::GifEncoder;
    let mut bytes = Vec::new();
    let mut encoder = GifEncoder::new(&mut bytes);
    encoder
        .encode(rgba, width, height, image::ExtendedColorType::Rgba8)
        .unwrap();
    drop(encoder);
    bytes
}

fn test_quicktime_tga_bytes(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    use image::codecs::tga::TgaEncoder;
    let mut bytes = Vec::new();
    TgaEncoder::new(&mut bytes)
        .encode(rgba, width, height, image::ExtendedColorType::Rgba8)
        .unwrap();
    bytes
}

fn test_quicktime_tga_header_depth(bytes: &[u8]) -> u16 {
    u16::from(bytes[16])
}

/// Build a 16-bit truecolor TGA with the real Deimos Rising header shape:
/// 18-byte header, pixel depth 16, `image_desc` selecting the row order.
/// Pixel values are written in file order (bottom-left first by default).
fn test_quicktime_tga_16_bytes(image_type: u8, image_desc: u8, pixels: &[u16]) -> Vec<u8> {
    let width = 2u16;
    let height = 2u16;
    let mut bytes = vec![0u8; 18];
    bytes[2] = image_type;
    bytes[12..14].copy_from_slice(&width.to_le_bytes());
    bytes[14..16].copy_from_slice(&height.to_le_bytes());
    bytes[16] = 16;
    bytes[17] = image_desc;
    match image_type {
        2 => {
            for pixel in pixels {
                bytes.extend_from_slice(&pixel.to_le_bytes());
            }
        }
        10 => {
            bytes.push(((pixels.len() as u8).saturating_sub(1)) & 0x7f);
            for pixel in pixels {
                bytes.extend_from_slice(&pixel.to_le_bytes());
            }
        }
        _ => unreachable!(),
    }
    bytes
}

fn test_quicktime_tga_16_color(red: u16, green: u16, blue: u16) -> u16 {
    ((red & 0x1f) << 10) | ((green & 0x1f) << 5) | (blue & 0x1f)
}

fn test_quicktime_importer_decode_image_bytes(
    subtype: &[u8; 4],
    data: &[u8],
    expected_status: i16,
) -> Option<PpcQtGraphicsImage> {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GraphicsImportSetDataHandle");
    let mut loaded = load_pef_application(&pef).unwrap();
    let handle = PPC_DATA_BASE + 0x1800;
    let data_ptr = PPC_DATA_BASE + 0x2000;
    test_quicktime_push_importer_data_handle(&mut loaded, handle, data_ptr, data);
    loaded.quicktime.graphics_importer_open = true;
    loaded.quicktime.graphics_importer_subtype = u32::from_be_bytes(*subtype);
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(expected_status));
    loaded.quicktime.graphics_importer_image
}

fn test_quicktime_push_importer_data_handle(
    loaded: &mut PpcLoadedApp,
    handle: u32,
    data_ptr: u32,
    data: &[u8],
) {
    loaded.memory.add_region(data_ptr, data.to_vec());
    test_handles!(loaded).push(PpcHandleRecord {
        handle,
        ptr: data_ptr,
        size: u32::try_from(data.len()).unwrap(),
        capacity: u32::try_from(data.len()).unwrap(),
    });
}

fn test_quicktime_tkhd_movie(width: u16, height: u16) -> Vec<u8> {
    fn push_u16(bytes: &mut Vec<u8>, value: u16) {
        bytes.extend_from_slice(&value.to_be_bytes());
    }

    fn push_u32(bytes: &mut Vec<u8>, value: u32) {
        bytes.extend_from_slice(&value.to_be_bytes());
    }

    let mut mvhd_payload = vec![0; 100];
    mvhd_payload[12..16].copy_from_slice(&60u32.to_be_bytes());
    mvhd_payload[16..20].copy_from_slice(&120u32.to_be_bytes());
    mvhd_payload[20..24].copy_from_slice(&0x0001_0000u32.to_be_bytes());
    mvhd_payload[24..26].copy_from_slice(&0x0100u16.to_be_bytes());

    let mut tkhd_payload = vec![0; 84];
    tkhd_payload[3] = 0x07;
    tkhd_payload[12..16].copy_from_slice(&1u32.to_be_bytes());
    tkhd_payload[76..80].copy_from_slice(&(u32::from(width) << 16).to_be_bytes());
    tkhd_payload[80..84].copy_from_slice(&(u32::from(height) << 16).to_be_bytes());

    let mut video_mdhd_payload = vec![0; 24];
    video_mdhd_payload[12..16].copy_from_slice(&60u32.to_be_bytes());
    video_mdhd_payload[16..20].copy_from_slice(&120u32.to_be_bytes());

    let mut video_hdlr_payload = vec![0; 24];
    video_hdlr_payload[4..8].copy_from_slice(b"mhlr");
    video_hdlr_payload[8..12].copy_from_slice(b"vide");

    let mut video_stsd_payload = Vec::new();
    push_u32(&mut video_stsd_payload, 0);
    push_u32(&mut video_stsd_payload, 1);
    push_u32(&mut video_stsd_payload, 16);
    video_stsd_payload.extend_from_slice(b"rle ");
    video_stsd_payload.extend_from_slice(&[0; 8]);

    let mut video_stts_payload = Vec::new();
    push_u32(&mut video_stts_payload, 0);
    push_u32(&mut video_stts_payload, 1);
    push_u32(&mut video_stts_payload, 2);
    push_u32(&mut video_stts_payload, 60);

    let mut video_stsc_payload = Vec::new();
    push_u32(&mut video_stsc_payload, 0);
    push_u32(&mut video_stsc_payload, 1);
    push_u32(&mut video_stsc_payload, 1);
    push_u32(&mut video_stsc_payload, 2);
    push_u32(&mut video_stsc_payload, 1);

    let mut video_stsz_payload = Vec::new();
    push_u32(&mut video_stsz_payload, 0);
    push_u32(&mut video_stsz_payload, 4);
    push_u32(&mut video_stsz_payload, 2);

    let mut video_stco_payload = Vec::new();
    push_u32(&mut video_stco_payload, 0);
    push_u32(&mut video_stco_payload, 1);
    push_u32(&mut video_stco_payload, 8);

    let mut video_stbl_payload = Vec::new();
    push_quicktime_atom(&mut video_stbl_payload, b"stsd", &video_stsd_payload);
    push_quicktime_atom(&mut video_stbl_payload, b"stts", &video_stts_payload);
    push_quicktime_atom(&mut video_stbl_payload, b"stsc", &video_stsc_payload);
    push_quicktime_atom(&mut video_stbl_payload, b"stsz", &video_stsz_payload);
    push_quicktime_atom(&mut video_stbl_payload, b"stco", &video_stco_payload);

    let mut video_minf_payload = Vec::new();
    push_quicktime_atom(&mut video_minf_payload, b"stbl", &video_stbl_payload);

    let mut video_mdia_payload = Vec::new();
    push_quicktime_atom(&mut video_mdia_payload, b"mdhd", &video_mdhd_payload);
    push_quicktime_atom(&mut video_mdia_payload, b"hdlr", &video_hdlr_payload);
    push_quicktime_atom(&mut video_mdia_payload, b"minf", &video_minf_payload);

    let mut video_trak_payload = Vec::new();
    push_quicktime_atom(&mut video_trak_payload, b"tkhd", &tkhd_payload);
    push_quicktime_atom(&mut video_trak_payload, b"mdia", &video_mdia_payload);

    let mut audio_mdhd_payload = vec![0; 24];
    audio_mdhd_payload[12..16].copy_from_slice(&22_050u32.to_be_bytes());
    audio_mdhd_payload[16..20].copy_from_slice(&6u32.to_be_bytes());

    let mut audio_hdlr_payload = vec![0; 24];
    audio_hdlr_payload[4..8].copy_from_slice(b"mhlr");
    audio_hdlr_payload[8..12].copy_from_slice(b"soun");

    let mut audio_stsd_payload = Vec::new();
    push_u32(&mut audio_stsd_payload, 0);
    push_u32(&mut audio_stsd_payload, 1);
    push_u32(&mut audio_stsd_payload, 36);
    audio_stsd_payload.extend_from_slice(b"raw ");
    push_u32(&mut audio_stsd_payload, 0);
    push_u16(&mut audio_stsd_payload, 0);
    push_u16(&mut audio_stsd_payload, 1);
    push_u16(&mut audio_stsd_payload, 0);
    push_u16(&mut audio_stsd_payload, 0);
    push_u32(&mut audio_stsd_payload, 0);
    push_u16(&mut audio_stsd_payload, 1);
    push_u16(&mut audio_stsd_payload, 8);
    push_u16(&mut audio_stsd_payload, 0);
    push_u16(&mut audio_stsd_payload, 0);
    push_u32(&mut audio_stsd_payload, 22_050u32 << 16);

    let mut audio_stts_payload = Vec::new();
    push_u32(&mut audio_stts_payload, 0);
    push_u32(&mut audio_stts_payload, 1);
    push_u32(&mut audio_stts_payload, 6);
    push_u32(&mut audio_stts_payload, 1);

    let mut audio_stsc_payload = Vec::new();
    push_u32(&mut audio_stsc_payload, 0);
    push_u32(&mut audio_stsc_payload, 1);
    push_u32(&mut audio_stsc_payload, 1);
    push_u32(&mut audio_stsc_payload, 6);
    push_u32(&mut audio_stsc_payload, 1);

    let mut audio_stsz_payload = Vec::new();
    push_u32(&mut audio_stsz_payload, 0);
    push_u32(&mut audio_stsz_payload, 1);
    push_u32(&mut audio_stsz_payload, 6);

    let mut audio_stco_payload = Vec::new();
    push_u32(&mut audio_stco_payload, 0);
    push_u32(&mut audio_stco_payload, 1);
    push_u32(&mut audio_stco_payload, 16);

    let mut audio_stbl_payload = Vec::new();
    push_quicktime_atom(&mut audio_stbl_payload, b"stsd", &audio_stsd_payload);
    push_quicktime_atom(&mut audio_stbl_payload, b"stts", &audio_stts_payload);
    push_quicktime_atom(&mut audio_stbl_payload, b"stsc", &audio_stsc_payload);
    push_quicktime_atom(&mut audio_stbl_payload, b"stsz", &audio_stsz_payload);
    push_quicktime_atom(&mut audio_stbl_payload, b"stco", &audio_stco_payload);

    let mut audio_minf_payload = Vec::new();
    push_quicktime_atom(&mut audio_minf_payload, b"stbl", &audio_stbl_payload);

    let mut audio_mdia_payload = Vec::new();
    push_quicktime_atom(&mut audio_mdia_payload, b"mdhd", &audio_mdhd_payload);
    push_quicktime_atom(&mut audio_mdia_payload, b"hdlr", &audio_hdlr_payload);
    push_quicktime_atom(&mut audio_mdia_payload, b"minf", &audio_minf_payload);

    let mut audio_trak_payload = Vec::new();
    let mut audio_tkhd_payload = vec![0; 84];
    audio_tkhd_payload[3] = 0x07;
    audio_tkhd_payload[12..16].copy_from_slice(&2u32.to_be_bytes());
    push_quicktime_atom(&mut audio_trak_payload, b"tkhd", &audio_tkhd_payload);
    push_quicktime_atom(&mut audio_trak_payload, b"mdia", &audio_mdia_payload);

    let mut moov_payload = Vec::new();
    push_quicktime_atom(&mut moov_payload, b"mvhd", &mvhd_payload);
    push_quicktime_atom(&mut moov_payload, b"trak", &video_trak_payload);
    push_quicktime_atom(&mut moov_payload, b"trak", &audio_trak_payload);
    let mut bytes = Vec::new();
    push_quicktime_atom(
        &mut bytes,
        b"mdat",
        &[
            0x10, 0x20, 0x30, 0x40, 0x80, 0x90, 0x70, 0x60, 0x80, 0x90, 0x70, 0x60, 0x50, 0x40,
        ],
    );
    push_quicktime_atom(&mut bytes, b"moov", &moov_payload);
    bytes
}

#[test]
fn import_bindings_classify_quicktime_imports() {
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GetGraphicsImporterForFile"),
        PpcImportDispatcherTarget::QtGetGraphicsImporterForFile
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GraphicsImportGetBoundsRect"),
        PpcImportDispatcherTarget::QtGraphicsImportGetBoundsRect
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GraphicsImportSetGWorld"),
        PpcImportDispatcherTarget::QtGraphicsImportSetGWorld
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GraphicsImportDraw"),
        PpcImportDispatcherTarget::QtGraphicsImportDraw
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "OpenMovieFile"),
        PpcImportDispatcherTarget::QtOpenMovieFile
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "NewMovieFromFile"),
        PpcImportDispatcherTarget::QtNewMovieFromFile
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GetMovieBox"),
        PpcImportDispatcherTarget::QtGetMovieBox
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "SetMovieBox"),
        PpcImportDispatcherTarget::QtSetMovieBox
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "IsMovieDone"),
        PpcImportDispatcherTarget::QtIsMovieDone
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "SetMovieGWorld"),
        PpcImportDispatcherTarget::QtSetMovieGWorld
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "StartMovie"),
        PpcImportDispatcherTarget::QtStartMovie
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "StopMovie"),
        PpcImportDispatcherTarget::QtStopMovie
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "MoviesTask"),
        PpcImportDispatcherTarget::QtMoviesTask
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "DisposeMovie"),
        PpcImportDispatcherTarget::QtDisposeMovie
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GoToBeginningOfMovie"),
        PpcImportDispatcherTarget::QtGoToBeginningOfMovie
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GoToEndOfMovie"),
        PpcImportDispatcherTarget::QtGoToEndOfMovie
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GetMovieDuration"),
        PpcImportDispatcherTarget::QtGetMovieDuration
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "LoadMovieIntoRam"),
        PpcImportDispatcherTarget::QtLoadMovieIntoRam
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "CloseMovieFile"),
        PpcImportDispatcherTarget::QtCloseMovieFile
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "EnterMovies"),
        PpcImportDispatcherTarget::QtEnterMovies
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "ExitMovies"),
        PpcImportDispatcherTarget::QtExitMovies
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GetMoviesError"),
        PpcImportDispatcherTarget::QtGetMoviesError
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "GetMoviesStickyError"),
        PpcImportDispatcherTarget::QtGetMoviesStickyError
    );
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "ClearMoviesStickyError"),
        PpcImportDispatcherTarget::QtClearMoviesStickyError
    );
}

#[test]
fn carbon_multimedia_movie_imports_bind_existing_quicktime_handlers() {
    for (name, target) in [
        ("GetMovieBox", PpcImportDispatcherTarget::QtGetMovieBox),
        ("DisposeMovie", PpcImportDispatcherTarget::QtDisposeMovie),
        ("SetMovieBox", PpcImportDispatcherTarget::QtSetMovieBox),
        ("EnterMovies", PpcImportDispatcherTarget::QtEnterMovies),
        ("SetMovieGWorld", PpcImportDispatcherTarget::QtSetMovieGWorld),
        ("StopMovie", PpcImportDispatcherTarget::QtStopMovie),
        ("GetMoviesError", PpcImportDispatcherTarget::QtGetMoviesError),
        ("MoviesTask", PpcImportDispatcherTarget::QtMoviesTask),
        ("StartMovie", PpcImportDispatcherTarget::QtStartMovie),
        ("IsMovieDone", PpcImportDispatcherTarget::QtIsMovieDone),
    ] {
        assert_eq!(
            dispatcher_target_for_import("Apple;Carbon;Multimedia", name),
            target,
            "{name}"
        );
    }

    let pef = synthetic_pef_with_loader(synthetic_loader_with_symbol_class(
        b"Apple;Carbon;Multimedia",
        b"MoviesTask",
        0x82,
        &[sm_index_reloc(0x30, 0)],
    ));
    let mut weak_loaded = load_pef_application(&pef).unwrap();
    assert_eq!(
        weak_loaded.imports[0].dispatcher_target,
        PpcImportDispatcherTarget::QtMoviesTask
    );
    assert_ne!(weak_loaded.imports[0].address, 0);
    assert_eq!(
        weak_loaded.memory.read_u32_be(PPC_DATA_BASE),
        Some(weak_loaded.imports[0].address)
    );

    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"Apple;Carbon;Multimedia",
        b"MoviesTask",
    ))
    .unwrap();
    loaded.cpu.gpr[3] = 0x1234_5678;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

    assert_eq!(
        dispatcher_target_for_import("Apple;Carbon;Multimedia", "MovieImportFile"),
        PpcImportDispatcherTarget::Unsupported
    );
}

#[test]
fn tune_player_imports_resolve_and_report_a_bad_component_instance() {
    for name in [
        "TuneGetStatus",
        "TunePreroll",
        "TuneQueue",
        "TuneSetHeader",
        "TuneSetHeaderWithSize",
        "TuneSetTimeScale",
        "TuneSetVolume",
        "TuneStop",
        "TuneTask",
        "TuneUnroll",
    ] {
        assert_eq!(
            dispatcher_target_for_import("Apple;Carbon;Multimedia", name),
            PpcImportDispatcherTarget::SystemCompatibility(
                PpcSystemCompatibilityOperation::TunePlayerCall
            ),
            "{name}"
        );
        let pef = synthetic_pef_with_library_import(b"QuickTimeLib", name.as_bytes());
        let mut loaded = load_pef_application(&pef).unwrap();

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None, "{name}");
        assert_eq!(loaded.cpu.gpr[3], 0x8000_8001, "{name}");
    }
}

#[test]
fn hle_import_runner_tracks_quicktime_init_and_error_state() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"EnterMovies");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = 0xfeed_face;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.movie_toolbox_enter_count, 1);
    assert_eq!(loaded.quicktime.movie_toolbox_exit_count, 0);
    assert_eq!(loaded.quicktime.movie_toolbox_init_depth, 1);
    assert_eq!(loaded.quicktime.movie_error, PPC_NO_ERR);
    assert_eq!(loaded.quicktime.movie_sticky_error, PPC_NO_ERR);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGraphicsImportSetGWorld;
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = 0x0600_3000;
    loaded.cpu.gpr[5] = 0x0600_4000;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.quicktime.movie_error, PPC_PARAM_ERR);
    assert_eq!(loaded.quicktime.movie_sticky_error, PPC_PARAM_ERR);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGetMoviesError;
    loaded.cpu.gpr[3] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.quicktime.movie_error, PPC_NO_ERR);
    assert_eq!(loaded.quicktime.movie_sticky_error, PPC_PARAM_ERR);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGetMoviesStickyError;
    loaded.cpu.gpr[3] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.quicktime.movie_error, PPC_NO_ERR);
    assert_eq!(loaded.quicktime.movie_sticky_error, PPC_PARAM_ERR);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtClearMoviesStickyError;
    loaded.cpu.gpr[3] = 0xfeed_face;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0xfeed_face);
    assert_eq!(loaded.quicktime.movie_error, PPC_NO_ERR);
    assert_eq!(loaded.quicktime.movie_sticky_error, PPC_NO_ERR);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtExitMovies;
    loaded.cpu.gpr[3] = 0xcafe_babe;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0xcafe_babe);
    assert_eq!(loaded.quicktime.movie_toolbox_enter_count, 1);
    assert_eq!(loaded.quicktime.movie_toolbox_exit_count, 1);
    assert_eq!(loaded.quicktime.movie_toolbox_init_depth, 0);
}

#[test]
fn hle_import_runner_tracks_quicktime_movie_file_box_and_beginning_state() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"OpenMovieFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let ref_num_out_ptr = scratch;
    let rect_ptr = scratch + 16;
    let box_out_ptr = scratch + 32;
    let movie_out_ptr = scratch + 48;
    let movie_spec_ptr = scratch + 64;
    let movie_data = test_quicktime_tkhd_movie(320, 240);
    let expected_audio_samples = vec![0x80, 0x90, 0x70, 0x60, 0x50, 0x40];
    let expected_video_track = PpcQuickTimeVideoTrackRecord {
        media_time_scale: 60,
        media_duration: 120,
        sample_count: 2,
        first_sample_duration: 60,
        first_sample_size: 4,
        first_chunk_offset: 8,
        first_sample_data_len: 4,
        first_sample_checksum: 0xa0,
        first_sample_preview_len: 4,
        first_sample_preview: [0x10, 0x20, 0x30, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        first_samples_per_chunk: 2,
        sample_description_id: 1,
        codec: u32::from_be_bytes(*b"rle "),
    };
    let expected_video_samples = PpcQuickTimeVideoSampleTableRecord {
        media_time_scale: 60,
        media_duration: 120,
        sample_count: 2,
        codec: u32::from_be_bytes(*b"rle "),
        edits: Vec::new(),
        samples: vec![
            PpcQuickTimeVideoSampleRecord {
                offset: 8,
                size: 4,
                media_start_time: 0,
                duration: 60,
                data_len: 4,
                checksum: 0xa0,
                preview_len: 4,
                preview: [0x10, 0x20, 0x30, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            },
            PpcQuickTimeVideoSampleRecord {
                offset: 12,
                size: 4,
                media_start_time: 60,
                duration: 60,
                data_len: 4,
                checksum: 0x1e0,
                preview_len: 4,
                preview: [0x80, 0x90, 0x70, 0x60, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
            },
        ],
    };
    let expected_audio_track = PpcQuickTimeAudioTrackRecord {
        media_time_scale: 22_050,
        media_duration: 6,
        sample_count: 6,
        first_sample_duration: 1,
        first_sample_size: 1,
        first_chunk_offset: 16,
        first_sample_data_len: 1,
        first_sample_checksum: 0x80,
        first_sample_preview_len: 1,
        first_sample_preview: [0x80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        first_samples_per_chunk: 6,
        sample_description_id: 1,
        codec: u32::from_be_bytes(*b"raw "),
        channel_count: 1,
        sample_size_bits: 8,
        sample_rate_fixed: 22_050u32 << 16,
    };
    loaded.memory.add_region(scratch, vec![0xaa; 80]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Intro.mov".to_string(),
        data: (movie_data.clone()).into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"MooV"),
        finder_flags: 0,
        dirty: false,
    });
    write_ppc_fsspec(
        &mut loaded.memory,
        movie_spec_ptr,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"Intro.mov",
    );
    loaded.cpu.gpr[3] = movie_spec_ptr;
    loaded.cpu.gpr[4] = ref_num_out_ptr;
    loaded.cpu.gpr[5] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(ref_num_out_ptr),
        Some(PPC_FIRST_FILE_REF_NUM as u16)
    );
    assert_eq!(loaded.quicktime.movie_file_open_count, 1);
    assert_eq!(loaded.quicktime.movie_file_ref_num, PPC_FIRST_FILE_REF_NUM);
    assert_eq!(loaded.quicktime.movie_file_path, "Intro.mov");
    assert_eq!(loaded.quicktime.movie_file_data, movie_data);
    assert_eq!(loaded.quicktime.movie_file_bounds, Some((0, 0, 240, 320)));
    assert_eq!(loaded.quicktime.movie_file_time_scale, 60);
    assert_eq!(loaded.quicktime.movie_file_preferred_rate, 0x0001_0000);
    assert_eq!(loaded.quicktime.movie_file_preferred_volume, 0x0100);
    assert_eq!(loaded.quicktime.movie_file_tracks.len(), 2);
    assert_eq!(loaded.quicktime.movie_file_duration, 120);
    assert_eq!(loaded.quicktime.movie_file_tasks_until_done, 120);
    assert_eq!(
        loaded.quicktime.movie_file_video_track,
        Some(expected_video_track)
    );
    assert_eq!(
        loaded.quicktime.movie_file_video_samples,
        Some(expected_video_samples.clone())
    );
    assert_eq!(
        loaded.quicktime.movie_file_audio_track,
        Some(expected_audio_track)
    );

    loaded.quicktime.movie_gworld = 0x1122;
    loaded.quicktime.movie_gdevice = 0x3344;
    let movie_gworld = *loaded.current_gworld;
    let movie_gdevice = *loaded.current_gdevice;
    assert_ne!(movie_gworld, loaded.quicktime.movie_gworld);
    assert_ne!(movie_gdevice, loaded.quicktime.movie_gdevice);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtNewMovieFromFile;
    loaded.cpu.gpr[3] = movie_out_ptr;
    loaded.cpu.gpr[4] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[7] = 1; // newMovieActive
    loaded.cpu.gpr[8] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(movie_out_ptr), Some(PPC_QT_MOVIE));
    assert_eq!(loaded.quicktime.movie_gworld, movie_gworld);
    assert_eq!(loaded.quicktime.movie_gdevice, movie_gdevice);
    assert_eq!(loaded.quicktime.movie_time_scale, 60);
    assert_eq!(loaded.quicktime.movie_preferred_rate, 0x0001_0000);
    assert_eq!(loaded.quicktime.movie_preferred_volume, 0x0100);
    assert_eq!(loaded.quicktime.movie_volume, 0x0100);
    assert_eq!(loaded.quicktime.movie_tracks.len(), 2);
    assert!(loaded.quicktime.movie_at_beginning);
    assert_eq!(loaded.quicktime.movie_box, (0, 0, 240, 320));
    assert_eq!(loaded.quicktime.movie_tasks_until_done, 120);
    assert_eq!(
        loaded.quicktime.movie_video_track,
        Some(expected_video_track)
    );
    assert_eq!(
        loaded.quicktime.movie_video_samples,
        Some(expected_video_samples.clone())
    );
    assert_eq!(
        loaded.quicktime.movie_audio_track,
        Some(expected_audio_track)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtStartMovie;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.quicktime.movie_started);
    assert_eq!(loaded.sound.file_playbacks.len(), 1);
    let movie_audio_playback = loaded.sound.file_playbacks.last().copied().unwrap();
    assert_eq!(movie_audio_playback.channel, PPC_QT_MOVIE);
    assert_eq!(movie_audio_playback.ref_num, PPC_FIRST_FILE_REF_NUM);
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        Some(false)
    );
    assert_eq!(
        movie_audio_playback.decoded_aiff,
        Some(PpcDecodedAiffSamples {
            sample_rate_fixed: 22_050u32 << 16,
            sample_count: 6,
            preview_len: 6,
            preview: [0x80, 0x90, 0x70, 0x60, 0x50, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        })
    );
    assert_eq!(
        loaded.sound.decoded_file_playbacks,
        vec![PpcDecodedAiffPlaybackRecord {
            file_playback_index: 0,
            channel: PPC_QT_MOVIE,
            sample_rate_fixed: 22_050u32 << 16,
            samples: expected_audio_samples.clone(),
        }]
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtStopMovie;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(!loaded.quicktime.movie_started);
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        None
    );

    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_task_count = 119;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtIsMovieDone;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.quicktime.movie_task_count = 120;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);

    ppc_write_rect(&mut loaded.memory, rect_ptr, 10, 20, 80, 120).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtSetMovieBox;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = rect_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_QT_MOVIE);
    assert_eq!(loaded.quicktime.movie_box, (10, 20, 80, 120));
    assert_eq!(loaded.quicktime.movie_set_box_count, 1);
    assert_eq!(loaded.quicktime.movie_error, PPC_NO_ERR);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGetMovieBox;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = box_out_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_QT_MOVIE);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, box_out_ptr),
        Some((10, 20, 80, 120))
    );

    loaded.sound.manager.play_file_buffer(
        PPC_QT_MOVIE,
        vec![0x80],
        crate::sound::OUTPUT_RATE << 16,
        None,
    );
    assert_eq!(
        loaded.sound.manager.toggle_file_paused(PPC_QT_MOVIE),
        Some(true)
    );
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_task_count = 3;
    loaded.quicktime.movie_at_beginning = false;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGoToBeginningOfMovie;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_QT_MOVIE);
    assert_eq!(loaded.quicktime.movie_beginning_count, 1);
    assert!(loaded.quicktime.movie_at_beginning);
    assert!(!loaded.quicktime.movie_started);
    assert_eq!(loaded.quicktime.movie_task_count, 0);
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        None
    );

    loaded.quicktime.movie_duration = 240;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGetMovieDuration;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 240);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtLoadMovieIntoRam;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 240;
    loaded.cpu.gpr[6] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_at_beginning = true;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGoToEndOfMovie;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert!(!loaded.quicktime.movie_at_beginning);
    assert!(!loaded.quicktime.movie_started);
    assert!(loaded.quicktime.movie_task_count >= 1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtCloseMovieFile;
    loaded.cpu.gpr[3] = PPC_FIRST_FILE_REF_NUM as u16 as u32;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.movie_file_close_count, 1);
    assert_eq!(
        loaded.quicktime.movie_file_last_closed_ref_num,
        PPC_FIRST_FILE_REF_NUM
    );
    assert_eq!(loaded.quicktime.movie_file_ref_num, 0);
}

#[test]
fn quicktime_open_movie_file_combines_data_and_movie_resource_forks() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"OpenMovieFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let ref_num_out_ptr = PPC_DATA_BASE + 0x1000;
    let movie_spec_ptr = PPC_DATA_BASE + 0x1020;
    let movie_out_ptr = PPC_DATA_BASE + 0x1080;
    let res_id_ptr = PPC_DATA_BASE + 0x1090;
    let changed_ptr = PPC_DATA_BASE + 0x1092;
    loaded.memory.add_region(ref_num_out_ptr, vec![0; 2]);
    loaded.memory.add_region(movie_spec_ptr, vec![0; 80]);
    loaded.memory.add_region(movie_out_ptr, vec![0; 4]);
    loaded.memory.add_region(res_id_ptr, vec![0; 2]);
    loaded.memory.add_region(changed_ptr, vec![0; 1]);

    let complete_movie = test_quicktime_tkhd_movie(320, 240);
    let movie_resource = ppc_qt_top_level_atom(&complete_movie, b"moov")
        .expect("synthetic movie has a movie atom")
        .to_vec();
    let data_fork_len = complete_movie.len() - movie_resource.len();
    let data_fork = complete_movie[..data_fork_len].to_vec();
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Music/Theme".to_string(),
        data: (data_fork).into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"MooV"),
        finder_flags: 0,
        dirty: false,
    });
    let resource_fork = serialize_resource_fork(&[ResourceForkEntry {
        res_type: *b"moov",
        id: 128,
        name: Vec::new(),
        data: movie_resource,
        attrs: 0,
    }])
    .unwrap();
    loaded.push_vfs_resource_file(PpcVfsResourceFileRecord {
        path: "music/theme".to_string(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"MooV"),
        finder_flags: 0,
        resource_len: u32::try_from(resource_fork.len()).unwrap(),
        raw_data: Some(resource_fork.into()),
        map_attrs: 0,
        dirty: false,
    });
    write_ppc_fsspec(
        &mut loaded.memory,
        movie_spec_ptr,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        // A partial pathname; "Music:Theme" would name a volume "Music".
        b":Music:Theme",
    );
    loaded.cpu.gpr[3] = movie_spec_ptr;
    loaded.cpu.gpr[4] = ref_num_out_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.quicktime.movie_file_data,
        complete_movie[..data_fork_len]
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtNewMovieFromFile;
    loaded.cpu.gpr[3] = movie_out_ptr;
    loaded.cpu.gpr[4] = PPC_FIRST_FILE_REF_NUM as u32;
    loaded.cpu.gpr[5] = res_id_ptr;
    loaded.cpu.gpr[8] = changed_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u16_be(res_id_ptr), Some(128));
    assert_eq!(loaded.quicktime.movie_file_data, complete_movie);
    assert_eq!(loaded.quicktime.movie_file_bounds, Some((0, 0, 240, 320)));
    assert_eq!(loaded.quicktime.movie_file_time_scale, 60);
    assert_eq!(loaded.quicktime.movie_file_duration, 120);
    assert!(loaded.quicktime.movie_file_video_track.is_some());
    assert!(loaded.quicktime.movie_file_audio_track.is_some());

    loaded
        .memory
        .write_u32_be(movie_out_ptr, 0xdead_beef)
        .unwrap();
    loaded.memory.write_u16_be(res_id_ptr, 777).unwrap();
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = movie_out_ptr;
    loaded.cpu.gpr[4] = PPC_FIRST_FILE_REF_NUM as u32;
    loaded.cpu.gpr[5] = res_id_ptr;
    loaded.cpu.gpr[8] = changed_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_RES_NOT_FOUND_ERR));
    assert_eq!(loaded.memory.read_u32_be(movie_out_ptr), Some(0));
}

#[test]
fn quicktime_movie_resource_selection_honors_requested_id() {
    let first_movie = test_quicktime_tkhd_movie(320, 240);
    let second_movie = test_quicktime_tkhd_movie(640, 480);
    let first_moov = ppc_qt_top_level_atom(&first_movie, b"moov").unwrap();
    let second_moov = ppc_qt_top_level_atom(&second_movie, b"moov").unwrap();
    let data_fork = first_movie[..first_movie.len() - first_moov.len()].to_vec();
    let resource_fork = serialize_resource_fork(&[
        ResourceForkEntry {
            res_type: *b"moov",
            id: 128,
            name: Vec::new(),
            data: first_moov.to_vec(),
            attrs: 0,
        },
        ResourceForkEntry {
            res_type: *b"moov",
            id: 129,
            name: Vec::new(),
            data: second_moov.to_vec(),
            attrs: 0,
        },
    ])
    .unwrap();
    let resource_files = [PpcVfsResourceFileRecord {
        path: "Music/Theme".to_string(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"MooV"),
        finder_flags: 0,
        resource_len: u32::try_from(resource_fork.len()).unwrap(),
        raw_data: Some(resource_fork.into()),
        map_attrs: 0,
        dirty: false,
    }];

    let mut selected = data_fork.clone();
    assert_eq!(
        ppc_qt_append_movie_resource(
            &mut selected,
            &resource_files,
            &[],
            "music/theme",
            Some(129),
        ),
        Some(129)
    );
    assert_eq!(ppc_qt_movie_bounds(&selected), Some((0, 0, 480, 640)));
    selected = data_fork.clone();
    assert_eq!(
        ppc_qt_append_movie_resource(
            &mut selected,
            &resource_files,
            &[],
            "Music/Theme",
            Some(128),
        ),
        Some(128)
    );
    assert_eq!(ppc_qt_movie_bounds(&selected), Some((0, 0, 240, 320)));
    selected = first_movie.clone();
    assert_eq!(
        ppc_qt_append_movie_resource(
            &mut selected,
            &resource_files,
            &[],
            "Music/Theme",
            Some(129),
        ),
        Some(129)
    );
    assert_eq!(ppc_qt_movie_bounds(&selected), Some((0, 0, 480, 640)));
    selected = data_fork;
    assert_eq!(
        ppc_qt_append_movie_resource(
            &mut selected,
            &resource_files,
            &[],
            "Music/Theme",
            Some(-1),
        ),
        None
    );
}

#[test]
fn quicktime_movie_resource_follows_an_open_ended_media_atom() {
    let movie = test_quicktime_tkhd_movie(320, 240);
    let moov = ppc_qt_top_level_atom(&movie, b"moov").unwrap().to_vec();
    // The data fork holds only media in an `mdat` whose size field is zero:
    // it extends to the end of the file.
    let mut data_fork = vec![0, 0, 0, 0];
    data_fork.extend_from_slice(b"mdat");
    data_fork.extend_from_slice(&[0x5a; 24]);
    let resource_fork = serialize_resource_fork(&[ResourceForkEntry {
        res_type: *b"moov",
        id: 128,
        name: Vec::new(),
        data: moov.clone(),
        attrs: 0,
    }])
    .unwrap();
    let resource_files = [PpcVfsResourceFileRecord {
        path: "Movies/Logo".to_string(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"MooV"),
        finder_flags: 0,
        resource_len: u32::try_from(resource_fork.len()).unwrap(),
        raw_data: Some(resource_fork.into()),
        map_attrs: 0,
        dirty: false,
    }];

    let mut movie_file_data = data_fork.clone();
    assert_eq!(
        ppc_qt_append_movie_resource(
            &mut movie_file_data,
            &resource_files,
            &[],
            "Movies/Logo",
            Some(0),
        ),
        Some(128)
    );

    assert_eq!(&movie_file_data[..4], &32u32.to_be_bytes());
    assert_eq!(&movie_file_data[4..32], &data_fork[4..]);
    assert_eq!(&movie_file_data[32..], &moov[..]);
    assert_eq!(ppc_qt_movie_bounds(&movie_file_data), Some((0, 0, 240, 320)));

    // The open-ended atom need not be the first: a leading `wide` atom is
    // common before `mdat`.
    let mut widened = vec![0, 0, 0, 8];
    widened.extend_from_slice(b"wide");
    widened.extend_from_slice(&data_fork);
    assert_eq!(
        ppc_qt_append_movie_resource(&mut widened, &resource_files, &[], "Movies/Logo", Some(0)),
        Some(128)
    );
    assert_eq!(&widened[8..12], &32u32.to_be_bytes());
    assert_eq!(&widened[40..], &moov[..]);
    assert_eq!(ppc_qt_movie_bounds(&widened), Some((0, 0, 240, 320)));
}

#[test]
fn quicktime_movie_audio_decoder_downmixes_twos_16_bit_first_chunk() {
    let mut movie_file_data = vec![0; 12];
    movie_file_data.extend_from_slice(&[0x00, 0x00, 0x40, 0x00, 0xc0, 0x00]);
    let decoded = ppc_qt_decode_movie_audio_samples(&PpcQuickTimeState {
        movie_data: movie_file_data,
        movie_audio_track: Some(PpcQuickTimeAudioTrackRecord {
            media_time_scale: 44_100,
            media_duration: 3,
            sample_count: 3,
            first_sample_duration: 1,
            first_sample_size: 1,
            first_chunk_offset: 12,
            first_sample_data_len: 1,
            first_sample_checksum: 0,
            first_sample_preview_len: 0,
            first_sample_preview: [0; 16],
            first_samples_per_chunk: 3,
            sample_description_id: 1,
            codec: u32::from_be_bytes(*b"twos"),
            channel_count: 1,
            sample_size_bits: 16,
            sample_rate_fixed: 44_100u32 << 16,
        }),
        ..PpcQuickTimeState::default()
    })
    .expect("16-bit twos movie chunk decodes");

    assert_eq!(decoded.samples, vec![0x80, 0xc0, 0x40]);
    assert_eq!(
        decoded.summary,
        PpcDecodedAiffSamples {
            sample_rate_fixed: 44_100u32 << 16,
            sample_count: 3,
            preview_len: 3,
            preview: [0x80, 0xc0, 0x40, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        }
    );
}

#[test]
fn quicktime_music_track_synthesizes_note_events() {
    fn push_u32(bytes: &mut Vec<u8>, value: u32) {
        bytes.extend_from_slice(&value.to_be_bytes());
    }

    let note = (1u32 << 29) | (28 << 18) | (127 << 11) | 300;
    let mut movie_file_data = Vec::new();
    push_quicktime_atom(&mut movie_file_data, b"mdat", &note.to_be_bytes());

    let mut mdhd_payload = vec![0; 24];
    mdhd_payload[12..16].copy_from_slice(&600u32.to_be_bytes());
    mdhd_payload[16..20].copy_from_slice(&300u32.to_be_bytes());
    let mut hdlr_payload = vec![0; 24];
    hdlr_payload[4..8].copy_from_slice(b"mhlr");
    hdlr_payload[8..12].copy_from_slice(b"musi");
    let mut stsc_payload = Vec::new();
    push_u32(&mut stsc_payload, 0);
    push_u32(&mut stsc_payload, 1);
    push_u32(&mut stsc_payload, 1);
    push_u32(&mut stsc_payload, 1);
    let mut stts_payload = Vec::new();
    push_u32(&mut stts_payload, 0);
    push_u32(&mut stts_payload, 1);
    push_u32(&mut stts_payload, 1);
    push_u32(&mut stts_payload, 300);
    push_u32(&mut stsc_payload, 1);
    let mut stsd_payload = Vec::new();
    push_u32(&mut stsd_payload, 0);
    push_u32(&mut stsd_payload, 1);
    push_u32(&mut stsd_payload, 20);
    stsd_payload.extend_from_slice(b"musi");
    stsd_payload.extend_from_slice(&[0; 12]);
    let mut stsz_payload = Vec::new();
    push_u32(&mut stsz_payload, 0);
    push_u32(&mut stsz_payload, 4);
    push_u32(&mut stsz_payload, 1);
    let mut stco_payload = Vec::new();
    push_u32(&mut stco_payload, 0);
    push_u32(&mut stco_payload, 1);
    push_u32(&mut stco_payload, 8);
    let mut stbl_payload = Vec::new();
    push_quicktime_atom(&mut stbl_payload, b"stsd", &stsd_payload);
    push_quicktime_atom(&mut stbl_payload, b"stts", &stts_payload);
    push_quicktime_atom(&mut stbl_payload, b"stsc", &stsc_payload);
    push_quicktime_atom(&mut stbl_payload, b"stsz", &stsz_payload);
    push_quicktime_atom(&mut stbl_payload, b"stco", &stco_payload);
    let mut minf_payload = Vec::new();
    push_quicktime_atom(&mut minf_payload, b"stbl", &stbl_payload);
    let mut mdia_payload = Vec::new();
    push_quicktime_atom(&mut mdia_payload, b"mdhd", &mdhd_payload);
    push_quicktime_atom(&mut mdia_payload, b"hdlr", &hdlr_payload);
    push_quicktime_atom(&mut mdia_payload, b"minf", &minf_payload);
    let mut trak_payload = Vec::new();
    push_quicktime_atom(&mut trak_payload, b"mdia", &mdia_payload);
    let mut moov_payload = Vec::new();
    push_quicktime_atom(&mut moov_payload, b"trak", &trak_payload);
    push_quicktime_atom(&mut movie_file_data, b"moov", &moov_payload);

    let decoded = ppc_qt_movie_audio_samples(&movie_file_data).expect("music track decodes");

    assert_eq!(decoded.summary.sample_rate_fixed, 22_050u32 << 16);
    assert_eq!(decoded.samples.len(), 11_025);
    assert!(decoded.samples.iter().any(|sample| *sample != 0x80));
}

#[test]
fn quicktime_music_sample_description_maps_parts_to_gm_instruments() {
    let mut note_request = vec![0; 84];
    note_request[76..80].copy_from_slice(&40u32.to_be_bytes());
    note_request[80..84].copy_from_slice(&82u32.to_be_bytes());
    let mut entry = Vec::new();
    entry.extend_from_slice(&112u32.to_be_bytes());
    entry.extend_from_slice(b"musi");
    entry.extend_from_slice(&[0; 6]);
    entry.extend_from_slice(&1u16.to_be_bytes());
    entry.extend_from_slice(&0u32.to_be_bytes());
    entry.extend_from_slice(&0xf005_0017u32.to_be_bytes());
    entry.extend_from_slice(&note_request);
    entry.extend_from_slice(&0xc001_0017u32.to_be_bytes());
    let mut stsd = vec![0; 4];
    stsd.extend_from_slice(&1u32.to_be_bytes());
    stsd.extend_from_slice(&entry);

    let descriptions = ppc_qt_music_sample_descriptions(&stsd, 0, stsd.len()).unwrap();

    assert_eq!(
        descriptions,
        vec![vec![PpcQuickTimeMusicPart {
            part: 5,
            instrument_number: 40,
            gm_number: 82,
        }]]
    );
    let last = stsd.len() - 4;
    stsd[last..].copy_from_slice(&0xc001_0016u32.to_be_bytes());
    assert!(ppc_qt_music_sample_descriptions(&stsd, 0, stsd.len()).is_none());
    stsd[4..8].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(ppc_qt_music_sample_descriptions(&stsd, 0, stsd.len()).is_none());
    stsd[4..8].copy_from_slice(&1u32.to_be_bytes());
    stsd[12..16].copy_from_slice(b"soun");
    assert!(ppc_qt_music_sample_descriptions(&stsd, 0, stsd.len()).is_none());
}

#[test]
fn quicktime_music_uses_stts_sample_starts_and_controller_volume() {
    let note = (1u32 << 29) | (28 << 18) | (127 << 11) | 10;
    let data = [note.to_be_bytes(), note.to_be_bytes()].concat();
    let mut info = PpcQuickTimeMusicDecodeInfo {
        handler_subtype: u32::from_be_bytes(*b"musi"),
        media_time_scale: 100,
        media_duration: 200,
        sample_durations: vec![100, 100],
        sample_sizes: vec![4, 4],
        stsc_entries: vec![PpcQuickTimeStscEntry {
            first_chunk: 1,
            samples_per_chunk: 2,
            sample_description_id: 1,
        }],
        chunk_offsets: vec![0],
        sample_descriptions: vec![vec![PpcQuickTimeMusicPart {
            part: 0,
            instrument_number: 40,
            gm_number: 40,
        }]],
    };

    let decoded = ppc_qt_synthesize_music_track(&data, &info).unwrap();

    assert!(decoded.samples[..2_205]
        .iter()
        .any(|sample| *sample != 0x80));
    assert!(decoded.samples[2_205..22_050]
        .iter()
        .all(|sample| *sample == 0x80));
    assert!(decoded.samples[22_050..24_255]
        .iter()
        .any(|sample| *sample != 0x80));

    let mute = (2u32 << 29) | (7 << 16);
    let mut mixed = vec![0; 4_000];
    let mut parts = vec![PpcQuickTimeMusicPartState {
        part: 0,
        instrument: 40,
        volume: i16::MAX,
        pitch_bend: 0,
        sustain: false,
    }];
    let events = [mute.to_be_bytes(), note.to_be_bytes()].concat();
    assert!(
        ppc_qt_synthesize_music_events(&events, 600, 0, &mut mixed, 22_050, &mut parts,)
            .is_some()
    );
    assert!(mixed.iter().all(|sample| *sample == 0));

    let malformed_extended_note = [0x9000_003cu32.to_be_bytes(), 0u32.to_be_bytes()].concat();
    assert!(ppc_qt_synthesize_music_events(
        &malformed_extended_note,
        600,
        0,
        &mut mixed,
        22_050,
        &mut parts,
    )
    .is_none());

    let invalid_end_value = 0x6000_0001u32.to_be_bytes();
    assert!(ppc_qt_synthesize_music_events(
        &invalid_end_value,
        600,
        0,
        &mut mixed,
        22_050,
        &mut parts,
    )
    .is_none());
    let end_with_trailing_data = [0x6000_0000u32.to_be_bytes(), note.to_be_bytes()].concat();
    assert!(ppc_qt_synthesize_music_events(
        &end_with_trailing_data,
        600,
        0,
        &mut mixed,
        22_050,
        &mut parts,
    )
    .is_none());

    info.stsc_entries[0].sample_description_id = 2;
    assert!(ppc_qt_synthesize_music_track(&data, &info).is_none());

    let invalid_stsc = [
        0u32, 2, // version/flags, entry count
        1, 1, 1, // first entry
        1, 1, 1, // non-increasing second entry
    ]
    .into_iter()
    .flat_map(u32::to_be_bytes)
    .collect::<Vec<_>>();
    assert!(ppc_qt_stsc_entries(&invalid_stsc, 0, invalid_stsc.len()).is_none());
}

#[test]
fn quicktime_music_timbre_follows_instrument_not_part_number() {
    let mut first = vec![0; 2_000];
    let mut same = vec![0; 2_000];
    let mut different = vec![0; 2_000];
    let state = PpcQuickTimeMusicPartState {
        part: 0,
        instrument: 40,
        volume: i16::MAX,
        pitch_bend: 0,
        sustain: false,
    };
    ppc_qt_mix_music_note(&mut first, 0, 30, 60.0, 100, state, 600, 22_050).unwrap();
    ppc_qt_mix_music_note(
        &mut same,
        0,
        30,
        60.0,
        100,
        PpcQuickTimeMusicPartState { part: 5, ..state },
        600,
        22_050,
    )
    .unwrap();
    ppc_qt_mix_music_note(
        &mut different,
        0,
        30,
        60.0,
        100,
        PpcQuickTimeMusicPartState {
            instrument: 82,
            ..state
        },
        600,
        22_050,
    )
    .unwrap();

    assert_eq!(first, same);
    assert_ne!(first, different);
}

#[test]
fn quicktime_movie_frame_salt_uses_current_video_sample_payload() {
    let mut quicktime = PpcQuickTimeState {
        movie_tasks_until_done: 2,
        movie_video_samples: Some(PpcQuickTimeVideoSampleTableRecord {
            media_time_scale: 60,
            media_duration: 2,
            sample_count: 2,
            codec: u32::from_be_bytes(*b"rle "),
            edits: Vec::new(),
            samples: vec![
                PpcQuickTimeVideoSampleRecord {
                    offset: 8,
                    size: 4,
                    media_start_time: 0,
                    duration: 1,
                    data_len: 4,
                    checksum: 0x10,
                    preview_len: 1,
                    preview: [0x10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                },
                PpcQuickTimeVideoSampleRecord {
                    offset: 12,
                    size: 5,
                    media_start_time: 1,
                    duration: 1,
                    data_len: 5,
                    checksum: 0x2f,
                    preview_len: 1,
                    preview: [0x2f, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
                },
            ],
        }),
        ..PpcQuickTimeState::default()
    };

    let first_salt = ppc_qt_movie_frame_salt(&quicktime, 0x21);
    quicktime.movie_task_count = 1;
    let second_salt = ppc_qt_movie_frame_salt(&quicktime, 0x21);

    assert_ne!(first_salt, second_salt);
}

#[test]
fn quicktime_stts_expands_sample_durations() {
    let mut payload = Vec::new();
    payload.extend_from_slice(&0u32.to_be_bytes());
    payload.extend_from_slice(&2u32.to_be_bytes());
    payload.extend_from_slice(&1u32.to_be_bytes());
    payload.extend_from_slice(&10u32.to_be_bytes());
    payload.extend_from_slice(&2u32.to_be_bytes());
    payload.extend_from_slice(&20u32.to_be_bytes());

    assert_eq!(
        ppc_qt_stts_sample_durations(&payload, 0, payload.len()),
        Some(vec![10, 20, 20])
    );
}

#[test]
fn quicktime_movie_timed_sample_index_uses_media_time() {
    let mut quicktime = PpcQuickTimeState {
        movie_tasks_until_done: 4,
        ..PpcQuickTimeState::default()
    };
    let samples = PpcQuickTimeVideoSampleTableRecord {
        media_time_scale: 4,
        media_duration: 4,
        sample_count: 2,
        codec: u32::from_be_bytes(*b"cvid"),
        edits: Vec::new(),
        samples: vec![
            PpcQuickTimeVideoSampleRecord {
                offset: 0,
                size: 1,
                media_start_time: 0,
                duration: 1,
                data_len: 1,
                checksum: 0,
                preview_len: 0,
                preview: [0; 16],
            },
            PpcQuickTimeVideoSampleRecord {
                offset: 1,
                size: 1,
                media_start_time: 1,
                duration: 3,
                data_len: 1,
                checksum: 0,
                preview_len: 0,
                preview: [0; 16],
            },
        ],
    };

    assert_eq!(
        ppc_qt_movie_timed_sample_index(&quicktime, &samples),
        Some(0)
    );
    quicktime.movie_task_count = 1;
    assert_eq!(
        ppc_qt_movie_timed_sample_index(&quicktime, &samples),
        Some(1)
    );
    quicktime.movie_task_count = 3;
    assert_eq!(
        ppc_qt_movie_timed_sample_index(&quicktime, &samples),
        Some(1)
    );
}

#[test]
fn quicktime_cinepak_decoder_expands_v1_blocks() {
    let sample = test_cinepak_v1_frame_sample();
    let mut decoder = PpcQuickTimeCinepakDecoder::new(4, 4).unwrap();

    decoder.decode_sample(&sample).unwrap();
    let frame = decoder.decoded_frame();

    assert_eq!(ppc_test_rgb_at(&frame, 0, 0), [0, 0, 0]);
    assert_eq!(ppc_test_rgb_at(&frame, 2, 0), [85, 85, 85]);
    assert_eq!(ppc_test_rgb_at(&frame, 0, 2), [170, 170, 170]);
    assert_eq!(ppc_test_rgb_at(&frame, 3, 3), [255, 255, 255]);
}

#[test]
fn quicktime_cinepak_decoder_expands_v4_blocks() {
    let sample = test_cinepak_v4_frame_sample();
    let mut decoder = PpcQuickTimeCinepakDecoder::new(4, 4).unwrap();

    decoder.decode_sample(&sample).unwrap();
    let frame = decoder.decoded_frame();

    assert_eq!(ppc_test_rgb_at(&frame, 0, 0), [10, 10, 10]);
    assert_eq!(ppc_test_rgb_at(&frame, 1, 0), [20, 20, 20]);
    assert_eq!(ppc_test_rgb_at(&frame, 2, 0), [50, 50, 50]);
    assert_eq!(ppc_test_rgb_at(&frame, 3, 0), [60, 60, 60]);
    assert_eq!(ppc_test_rgb_at(&frame, 0, 2), [90, 90, 90]);
    assert_eq!(ppc_test_rgb_at(&frame, 3, 3), [160, 160, 160]);
}

#[test]
fn quicktime_cinepak_decoder_applies_flagged_codebook_updates() {
    let mut decoder = PpcQuickTimeCinepakDecoder::new(4, 4).unwrap();
    decoder
        .decode_sample(&test_cinepak_v1_frame_sample())
        .unwrap();

    decoder
        .decode_sample(&test_cinepak_flagged_v1_update_sample())
        .unwrap();
    let frame = decoder.decoded_frame();

    assert_eq!(ppc_test_rgb_at(&frame, 0, 0), [255, 255, 255]);
    assert_eq!(ppc_test_rgb_at(&frame, 2, 0), [0, 0, 0]);
    assert_eq!(ppc_test_rgb_at(&frame, 0, 2), [0, 0, 0]);
    assert_eq!(ppc_test_rgb_at(&frame, 3, 3), [255, 255, 255]);
}

#[test]
fn quicktime_cinepak_decoder_preserves_skipped_interframe_blocks() {
    let mut decoder = PpcQuickTimeCinepakDecoder::new(4, 4).unwrap();
    decoder
        .decode_sample(&test_cinepak_v1_frame_sample())
        .unwrap();
    let before = decoder.decoded_frame().rgb;

    decoder
        .decode_sample(&test_cinepak_skip_frame_sample())
        .unwrap();
    let after = decoder.decoded_frame().rgb;

    assert_eq!(before, after);
}

#[test]
fn quicktime_movie_video_decode_cache_advances_without_redecoding_prior_samples() {
    let first_sample = test_cinepak_v1_frame_sample();
    let second_sample = test_cinepak_skip_frame_sample();
    let second_offset = u64::try_from(first_sample.len()).unwrap();
    let mut movie_file_data = first_sample.clone();
    movie_file_data.extend_from_slice(&second_sample);
    let mut quicktime = PpcQuickTimeState {
        movie_data: movie_file_data,
        movie_tasks_until_done: 2,
        movie_video_samples: Some(PpcQuickTimeVideoSampleTableRecord {
            media_time_scale: 1,
            media_duration: 2,
            sample_count: 2,
            codec: u32::from_be_bytes(*b"cvid"),
            edits: Vec::new(),
            samples: vec![
                PpcQuickTimeVideoSampleRecord {
                    offset: 0,
                    size: u32::try_from(first_sample.len()).unwrap(),
                    media_start_time: 0,
                    duration: 1,
                    data_len: u32::try_from(first_sample.len()).unwrap(),
                    checksum: 0,
                    preview_len: 0,
                    preview: [0; 16],
                },
                PpcQuickTimeVideoSampleRecord {
                    offset: second_offset,
                    size: u32::try_from(second_sample.len()).unwrap(),
                    media_start_time: 1,
                    duration: 1,
                    data_len: u32::try_from(second_sample.len()).unwrap(),
                    checksum: 0,
                    preview_len: 0,
                    preview: [0; 16],
                },
            ],
        }),
        ..PpcQuickTimeState::default()
    };

    let first_frame = ppc_qt_decode_current_movie_video_frame(&mut quicktime).unwrap();
    assert_eq!(
        quicktime
            .movie_video_decode_cache
            .as_ref()
            .map(|cache| cache.sample_index),
        Some(0)
    );
    quicktime.movie_data[10] = 0xff;
    quicktime.movie_task_count = 1;

    let second_frame = ppc_qt_decode_current_movie_video_frame(&mut quicktime).unwrap();

    assert_eq!(second_frame.rgb, first_frame.rgb);
    assert_eq!(
        quicktime
            .movie_video_decode_cache
            .as_ref()
            .map(|cache| cache.sample_index),
        Some(1)
    );
}

#[test]
fn quicktime_go_to_beginning_resets_video_decode_cache() {
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = PPC_QT_MOVIE;
    let mut sound = PpcSoundState::default();
    let mut quicktime = PpcQuickTimeState {
        movie_started: true,
        movie_task_count: 1,
        movie_video_decode_cache: Some(PpcQuickTimeVideoDecodeCacheRecord {
            codec: u32::from_be_bytes(*b"cvid"),
            width: 4,
            height: 4,
            sample_index: 1,
            rgb: vec![0; 4 * 4 * 3],
            cinepak_strips: vec![
                PpcQuickTimeCinepakStripState::default();
                PpcQuickTimeCinepakDecoder::MAX_STRIPS
            ],
            described_state: None,
        }),
        ..PpcQuickTimeState::default()
    };

    assert_eq!(
        ppc_qt_go_to_beginning_of_movie(&mut cpu, &mut quicktime, &mut sound),
        PPC_NO_ERR
    );

    assert!(!quicktime.movie_started);
    assert_eq!(quicktime.movie_task_count, 0);
    assert!(quicktime.movie_video_decode_cache.is_none());
}

fn external_ppc_fixture_archive() -> Option<std::path::PathBuf> {
    let Some(path) = std::env::var_os("SYSTEMLESS_PPC_TEST_ARCHIVE") else {
        eprintln!(
            "[TEST] skipping external PPC archive fixture: set SYSTEMLESS_PPC_TEST_ARCHIVE"
        );
        return None;
    };
    let archive_path = std::path::PathBuf::from(path);
    if !archive_path.is_file() {
        eprintln!(
            "[TEST] skipping external PPC archive fixture: missing {}",
            archive_path.display()
        );
        return None;
    }
    Some(archive_path)
}

#[test]
fn quicktime_decodes_cinepak_movie_prefixes_from_external_archive_when_configured() {
    let Some(archive_path) = external_ppc_fixture_archive() else {
        return;
    };
    let archive_bytes = std::fs::read(&archive_path).unwrap();
    let archive = stuffit::SitArchive::parse(&archive_bytes).unwrap();

    for movie_path in ["Data/Movies/Win.mov", "Data/Movies/Lose.mov"] {
        let entry = archive
            .entries
            .iter()
            .find(|entry| entry.name == movie_path)
            .unwrap_or_else(|| panic!("missing {movie_path} in {}", archive_path.display()));
        let (movie_file_data, _) = entry.decompressed_forks().unwrap();
        let video_samples = ppc_qt_movie_video_samples(&movie_file_data)
            .unwrap_or_else(|| panic!("{movie_path}: missing video sample table"));
        assert_eq!(video_samples.codec, u32::from_be_bytes(*b"cvid"));
        assert!(video_samples.sample_count >= 4);
        let mut quicktime = PpcQuickTimeState {
            movie_data: movie_file_data,
            movie_tasks_until_done: u32::try_from(video_samples.media_duration).unwrap(),
            movie_video_samples: Some(video_samples.clone()),
            ..PpcQuickTimeState::default()
        };

        for sample_index in 0..4usize {
            quicktime.movie_task_count =
                u32::try_from(video_samples.samples[sample_index].media_start_time).unwrap();
            let frame = ppc_qt_decode_current_movie_video_frame(&mut quicktime)
                .unwrap_or_else(|| panic!("{movie_path}: decode sample {sample_index}"));
            assert_eq!(
                frame.rgb.len(),
                frame.width * frame.height * 3,
                "{movie_path}: decoded RGB buffer size"
            );
            assert!(frame.width > 0 && frame.height > 0);
            assert_eq!(
                quicktime
                    .movie_video_decode_cache
                    .as_ref()
                    .map(|cache| cache.sample_index),
                Some(sample_index),
                "{movie_path}: cache should advance to decoded sample"
            );
        }
    }
}

#[test]
fn quicktime_draws_boot_picts_from_external_archive_when_configured() {
    let Some(archive_path) = external_ppc_fixture_archive() else {
        return;
    };
    let archive_bytes = std::fs::read(&archive_path).unwrap();
    let archive = stuffit::SitArchive::parse(&archive_bytes).unwrap();

    for pict_path in ["Data/Images/Boot1.PICT", "Data/Images/Boot2.PICT"] {
        let entry = archive
            .entries
            .iter()
            .find(|entry| entry.name == pict_path)
            .unwrap_or_else(|| panic!("missing {pict_path} in {}", archive_path.display()));
        let (pict_data, _) = entry.decompressed_forks().unwrap();
        let mut memory = PpcSectionMem::new();
        let base = PPC_HEAP_BASE + 0x8000;
        memory.add_region(base, vec![0; 640 * 480 * 2]);
        let front_buffer = PpcFrontBuffer {
            base_addr: base,
            row_bytes: 640 * 2,
            width: 640,
            height: 480,
            depth: 16,
        };

        assert!(
            ppc_qt_draw_pict_source_to_16bpp(&mut memory, front_buffer, &pict_data),
            "{pict_path}: source PICT should render instead of falling back"
        );
        assert_ne!(
            memory.read_u16_be(base),
            Some(0),
            "{pict_path}: first destination pixel should be populated"
        );
    }
}

fn cinepak_movie_draw_fixture() -> (PpcLoadedApp, u32, u32) {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"StartMovie");
    let mut loaded = load_pef_application(&pef).unwrap();
    let gworld = 0x0600_3000;
    let gdevice = 0x0600_4000;
    let base = PPC_HEAP_BASE + 0x8000;
    let sample_offset = 12u64;
    let sample = test_cinepak_v1_frame_sample();
    let mut movie_file_data = vec![0; usize::try_from(sample_offset).unwrap()];
    movie_file_data.extend_from_slice(&sample);
    loaded.memory.add_region(base, vec![0xee; 4 * 4 * 2]);
    loaded.gworlds = vec![PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: base,
        gdevice,
        width: 4,
        height: 4,
        depth: 16,
        row_bytes: 8,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    }];
    loaded.quicktime = PpcQuickTimeState {
        movie_data: movie_file_data,
        movie_box: (0, 0, 4, 4),
        movie_tasks_until_done: 1,
        movie_active: true,
        movie_video_samples: Some(PpcQuickTimeVideoSampleTableRecord {
            media_time_scale: 1,
            media_duration: 1,
            sample_count: 1,
            codec: u32::from_be_bytes(*b"cvid"),
            edits: Vec::new(),
            samples: vec![PpcQuickTimeVideoSampleRecord {
                offset: sample_offset,
                size: u32::try_from(sample.len()).unwrap(),
                media_start_time: 0,
                duration: 1,
                data_len: u32::try_from(sample.len()).unwrap(),
                checksum: sample.iter().copied().map(u32::from).sum(),
                preview_len: 0,
                preview: [0; 16],
            }],
        }),
        ..PpcQuickTimeState::default()
    };

    (loaded, gworld, base)
}

#[test]
fn quicktime_nil_movie_gworld_keeps_the_port_selected_at_call_time() {
    let (mut loaded, gworld, base) = cinepak_movie_draw_fixture();
    loaded.current_gworld.with_mut(|port| *port = gworld);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtSetMovieGWorld);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    loaded.current_gworld.with_mut(|port| *port = PPC_MAIN_GWORLD);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtStartMovie);

    assert_eq!(loaded.memory.read_u16_be(base), Some(0x0000));
    assert_eq!(loaded.memory.read_u16_be(base + 30), Some(0x7fff));
}

#[test]
fn quicktime_movie_frame_draw_uses_cinepak_sample_pixels() {
    let (mut loaded, gworld, base) = cinepak_movie_draw_fixture();

    assert!(ppc_qt_draw_movie_frame(
        &mut loaded.memory,
        &loaded.gworlds,
        gworld,
        &mut loaded.quicktime,
        0x21,
    ));

    assert_eq!(loaded.memory.read_u16_be(base), Some(0x0000));
    assert_eq!(
        loaded.memory.read_u16_be(base + 4),
        Some(ppc_qt_rgb555_from_u8(85, 85, 85))
    );
    assert_eq!(
        loaded.memory.read_u16_be(base + 16),
        Some(ppc_qt_rgb555_from_u8(170, 170, 170))
    );
    assert_eq!(loaded.memory.read_u16_be(base + 30), Some(0x7fff));
    // The same decoded frame must be usable on direct and indexed GWorlds.
    for (depth, row_bytes, expected_last) in [
        (1, 1, 0x00u32),
        (2, 1, 0x00),
        (4, 2, 0x00),
        (8, 4, 0x00),
        (32, 16, 0x00ff_ffff),
    ] {
        loaded.gworlds[0].depth = depth;
        loaded.gworlds[0].row_bytes = row_bytes;
        let destination = base + 0x1000 + depth * 0x100;
        loaded.gworlds[0].base_addr = destination;
        loaded
            .memory
            .add_region(destination, vec![0xee; row_bytes as usize * 4]);
        assert!(ppc_qt_draw_movie_frame(
            &mut loaded.memory,
            &loaded.gworlds,
            gworld,
            &mut loaded.quicktime,
            0x21
        ));
        let last_row = destination + row_bytes * 3;
        let last_pixel = match depth {
            1 => u32::from(loaded.memory.read_u8(last_row).unwrap() >> 4 & 1),
            2 => u32::from(loaded.memory.read_u8(last_row).unwrap() & 3),
            4 => u32::from(loaded.memory.read_u8(last_row + 1).unwrap() & 15),
            8 => u32::from(loaded.memory.read_u8(last_row + 3).unwrap()),
            32 => loaded.memory.read_u32_be(last_row + 12).unwrap(),
            _ => unreachable!(),
        };
        assert_eq!(last_pixel, expected_last, "depth {depth}");
        if depth == 32 {
            assert_eq!(loaded.memory.read_u32_be(destination), Some(0));
            assert_eq!(
                loaded.memory.read_u32_be(destination + 8),
                Some(0x0055_5555)
            );
            assert_eq!(
                loaded.memory.read_u32_be(destination + 32),
                Some(0x00aa_aaaa)
            );
        }
    }
    // Resolve a live port PixMap, including a nonzero coordinate origin.
    let pixmap = base + 0x8000;
    let pixmap_handle = pixmap + 0x100;
    let destination = pixmap + 0x200;
    loaded.memory.add_region(gworld, vec![0; 64]);
    loaded.memory.add_region(pixmap, vec![0; 0x300]);
    loaded.memory.write_u16_be(gworld + 6, 0xc000).unwrap();
    loaded
        .memory
        .write_u32_be(gworld + 2, pixmap_handle)
        .unwrap();
    loaded.memory.write_u32_be(pixmap_handle, pixmap).unwrap();
    loaded.memory.write_u32_be(pixmap, destination).unwrap();
    loaded.memory.write_u16_be(pixmap + 4, 0x8010).unwrap();
    loaded.memory.write_u16_be(pixmap + 32, 32).unwrap();
    ppc_write_rect(&mut loaded.memory, pixmap + 6, 10, 20, 14, 24).unwrap();
    loaded.quicktime.movie_box = (10, 20, 14, 24);
    assert!(ppc_qt_draw_movie_frame(
        &mut loaded.memory,
        &loaded.gworlds,
        gworld,
        &mut loaded.quicktime,
        0x21
    ));
    assert_eq!(
        loaded.memory.read_u32_be(destination + 8),
        Some(0x0055_5555)
    );
    assert_eq!(
        loaded.memory.read_u32_be(destination + 60),
        Some(0x00ff_ffff)
    );

    // A custom indexed table maps white to 7 rather than the standard 0.
    let table_handle = pixmap + 0x400;
    let table = table_handle + 4;
    loaded.memory.add_region(table_handle, vec![0; 12 + 8 * 8]);
    loaded.memory.write_u32_be(table_handle, table).unwrap();
    loaded.memory.write_u16_be(table + 6, 7).unwrap();
    for index in 0..8u32 {
        let entry = table + 8 + index * 8;
        loaded.memory.write_u16_be(entry, index as u16).unwrap();
        for component in [2, 4, 6] {
            loaded
                .memory
                .write_u16_be(entry + component, if index == 7 { 0xffff } else { 0 })
                .unwrap();
        }
    }
    loaded
        .memory
        .write_u32_be(pixmap + 42, table_handle)
        .unwrap();
    loaded.memory.write_u16_be(pixmap + 32, 8).unwrap();
    loaded.memory.write_u16_be(pixmap + 4, 0x8004).unwrap();
    assert!(ppc_qt_draw_movie_frame(
        &mut loaded.memory,
        &loaded.gworlds,
        gworld,
        &mut loaded.quicktime,
        0x21
    ));
    assert_eq!(loaded.memory.read_u8(destination + 15), Some(7));
    // Rotate the four known Cinepak quadrants clockwise about the movie box.
    loaded.memory.write_u16_be(pixmap + 32, 32).unwrap();
    loaded.memory.write_u16_be(pixmap + 4, 0x8010).unwrap();
    loaded.quicktime.movie_natural_bounds = Some((0, 0, 4, 4));
    loaded.quicktime.movie_matrix = Some([
        0,
        0x0001_0000,
        0,
        0xffff_0000,
        0,
        0,
        24 << 16,
        10 << 16,
        0x4000_0000,
    ]);
    assert!(ppc_qt_draw_movie_frame(
        &mut loaded.memory,
        &loaded.gworlds,
        gworld,
        &mut loaded.quicktime,
        0x21
    ));
    assert_eq!(loaded.memory.read_u32_be(destination), Some(0x00aa_aaaa));
    assert_eq!(loaded.memory.read_u32_be(destination + 12), Some(0));
    assert_eq!(
        loaded.memory.read_u32_be(destination + 48),
        Some(0x00ff_ffff)
    );
    assert_eq!(
        loaded.memory.read_u32_be(destination + 60),
        Some(0x0055_5555)
    );

    // A valid decoded frame with no visible pixels must not paint a fallback.
    loaded.memory.write_u16_be(pixmap + 32, 16).unwrap();
    loaded.memory.write_u16_be(pixmap + 4, 0x8008).unwrap();
    loaded.quicktime.movie_display_clip = Some(vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]);
    for index in 0..16 {
        loaded
            .memory
            .write_u16_be(destination + index * 2, 0x1234)
            .unwrap();
    }
    assert!(!ppc_qt_draw_movie_frame(
        &mut loaded.memory,
        &loaded.gworlds,
        gworld,
        &mut loaded.quicktime,
        0x21
    ));
    for index in 0..16 {
        assert_eq!(
            loaded.memory.read_u16_be(destination + index * 2),
            Some(0x1234)
        );
    }
}

#[test]
fn quicktime_attached_controller_bounds_position_movie_pixels() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"StartMovie");
    let mut loaded = load_pef_application(&pef).unwrap();
    let gworld = 0x0600_3000;
    let base = PPC_HEAP_BASE + 0x8000;
    let sample_offset = 12u64;
    let sample = test_cinepak_v1_frame_sample();
    let mut movie_file_data = vec![0; sample_offset as usize];
    movie_file_data.extend_from_slice(&sample);
    loaded.memory.add_region(base, vec![0xee; 8 * 8 * 2]);
    loaded.gworlds = vec![PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: base,
        gdevice: 0x0600_4000,
        width: 8,
        height: 8,
        depth: 16,
        row_bytes: 16,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    }];
    loaded.quicktime = PpcQuickTimeState {
        movie_data: movie_file_data,
        movie_box: (0, 0, 4, 4),
        movie_video_samples: Some(PpcQuickTimeVideoSampleTableRecord {
            media_time_scale: 1,
            media_duration: 1,
            sample_count: 1,
            codec: u32::from_be_bytes(*b"cvid"),
            edits: Vec::new(),
            samples: vec![PpcQuickTimeVideoSampleRecord {
                offset: sample_offset,
                size: sample.len() as u32,
                media_start_time: 0,
                duration: 1,
                data_len: sample.len() as u32,
                checksum: sample.iter().copied().map(u32::from).sum(),
                preview_len: 0,
                preview: [0; 16],
            }],
        }),
        movie_controllers: vec![PpcQuickTimeControllerRecord {
            handle: 0x4000_0010,
            movie: PPC_QT_MOVIE,
            rect: (2, 2, 6, 6),
            flags: 0,
            window: gworld,
            origin: 0,
            action_filter: 0,
            action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
        }],
        ..PpcQuickTimeState::default()
    };

    assert!(ppc_qt_draw_movie_frame(
        &mut loaded.memory,
        &loaded.gworlds,
        gworld,
        &mut loaded.quicktime,
        0x21,
    ));
    assert_eq!(loaded.memory.read_u16_be(base), Some(0xeeee));
    assert_eq!(loaded.memory.read_u16_be(base + 2 * 16 + 2 * 2), Some(0));
    assert_eq!(loaded.memory.read_u16_be(base + 5 * 16 + 5 * 2), Some(0x7fff));
}

#[test]
fn quicktime_movie_audio_decoder_iterates_sample_table_chunks() {
    fn push_u16(bytes: &mut Vec<u8>, value: u16) {
        bytes.extend_from_slice(&value.to_be_bytes());
    }

    fn push_u32(bytes: &mut Vec<u8>, value: u32) {
        bytes.extend_from_slice(&value.to_be_bytes());
    }

    let mut mdhd_payload = vec![0; 24];
    mdhd_payload[12..16].copy_from_slice(&22_050u32.to_be_bytes());
    mdhd_payload[16..20].copy_from_slice(&4u32.to_be_bytes());

    let mut hdlr_payload = vec![0; 24];
    hdlr_payload[4..8].copy_from_slice(b"mhlr");
    hdlr_payload[8..12].copy_from_slice(b"soun");

    let mut stsd_payload = Vec::new();
    push_u32(&mut stsd_payload, 0);
    push_u32(&mut stsd_payload, 1);
    push_u32(&mut stsd_payload, 36);
    stsd_payload.extend_from_slice(b"raw ");
    push_u32(&mut stsd_payload, 0);
    push_u16(&mut stsd_payload, 0);
    push_u16(&mut stsd_payload, 1);
    push_u16(&mut stsd_payload, 0);
    push_u16(&mut stsd_payload, 0);
    push_u32(&mut stsd_payload, 0);
    push_u16(&mut stsd_payload, 1);
    push_u16(&mut stsd_payload, 8);
    push_u16(&mut stsd_payload, 0);
    push_u16(&mut stsd_payload, 0);
    push_u32(&mut stsd_payload, 22_050u32 << 16);

    let mut stts_payload = Vec::new();
    push_u32(&mut stts_payload, 0);
    push_u32(&mut stts_payload, 1);
    push_u32(&mut stts_payload, 4);
    push_u32(&mut stts_payload, 1);

    let mut stsc_payload = Vec::new();
    push_u32(&mut stsc_payload, 0);
    push_u32(&mut stsc_payload, 1);
    push_u32(&mut stsc_payload, 1);
    push_u32(&mut stsc_payload, 2);
    push_u32(&mut stsc_payload, 1);

    let mut stsz_payload = Vec::new();
    push_u32(&mut stsz_payload, 0);
    push_u32(&mut stsz_payload, 1);
    push_u32(&mut stsz_payload, 4);

    let mut stco_payload = Vec::new();
    push_u32(&mut stco_payload, 0);
    push_u32(&mut stco_payload, 2);
    push_u32(&mut stco_payload, 8);
    push_u32(&mut stco_payload, 10);

    let mut stbl_payload = Vec::new();
    push_quicktime_atom(&mut stbl_payload, b"stsd", &stsd_payload);
    push_quicktime_atom(&mut stbl_payload, b"stts", &stts_payload);
    push_quicktime_atom(&mut stbl_payload, b"stsc", &stsc_payload);
    push_quicktime_atom(&mut stbl_payload, b"stsz", &stsz_payload);
    push_quicktime_atom(&mut stbl_payload, b"stco", &stco_payload);

    let mut minf_payload = Vec::new();
    push_quicktime_atom(&mut minf_payload, b"stbl", &stbl_payload);

    let mut mdia_payload = Vec::new();
    push_quicktime_atom(&mut mdia_payload, b"mdhd", &mdhd_payload);
    push_quicktime_atom(&mut mdia_payload, b"hdlr", &hdlr_payload);
    push_quicktime_atom(&mut mdia_payload, b"minf", &minf_payload);

    let mut trak_payload = Vec::new();
    push_quicktime_atom(&mut trak_payload, b"mdia", &mdia_payload);

    let mut moov_payload = Vec::new();
    push_quicktime_atom(&mut moov_payload, b"trak", &trak_payload);

    let mut movie_file_data = Vec::new();
    push_quicktime_atom(&mut movie_file_data, b"mdat", &[0x80, 0x90, 0x70, 0x60]);
    push_quicktime_atom(&mut movie_file_data, b"moov", &moov_payload);

    let decoded = ppc_qt_decode_movie_audio_samples(&PpcQuickTimeState {
        movie_data: movie_file_data,
        movie_audio_track: Some(PpcQuickTimeAudioTrackRecord {
            media_time_scale: 22_050,
            media_duration: 4,
            sample_count: 4,
            first_sample_duration: 1,
            first_sample_size: 1,
            first_chunk_offset: 8,
            first_sample_data_len: 1,
            first_sample_checksum: 0,
            first_sample_preview_len: 0,
            first_sample_preview: [0; 16],
            first_samples_per_chunk: 2,
            sample_description_id: 1,
            codec: u32::from_be_bytes(*b"raw "),
            channel_count: 1,
            sample_size_bits: 8,
            sample_rate_fixed: 22_050u32 << 16,
        }),
        ..PpcQuickTimeState::default()
    })
    .expect("all audio chunks decode");

    assert_eq!(decoded.samples, vec![0x80, 0x90, 0x70, 0x60]);
}

#[test]
fn quicktime_movie_audio_decoder_decodes_ima4_first_chunk() {
    let mut movie_file_data = vec![0; 12];
    movie_file_data.extend_from_slice(&[0x40, 0x00]);
    movie_file_data.extend_from_slice(&[0; 32]);
    let decoded = ppc_qt_decode_movie_audio_samples(&PpcQuickTimeState {
        movie_data: movie_file_data,
        movie_audio_track: Some(PpcQuickTimeAudioTrackRecord {
            media_time_scale: 44_100,
            media_duration: 64,
            sample_count: 64,
            first_sample_duration: 1,
            first_sample_size: 1,
            first_chunk_offset: 12,
            first_sample_data_len: 1,
            first_sample_checksum: 0,
            first_sample_preview_len: 0,
            first_sample_preview: [0; 16],
            first_samples_per_chunk: 64,
            sample_description_id: 1,
            codec: u32::from_be_bytes(*b"ima4"),
            channel_count: 1,
            sample_size_bits: 16,
            sample_rate_fixed: 44_100u32 << 16,
        }),
        ..PpcQuickTimeState::default()
    })
    .expect("IMA4 movie chunk decodes");

    assert_eq!(decoded.samples, vec![0xc0; 64]);
    assert_eq!(
        decoded.summary,
        PpcDecodedAiffSamples {
            sample_rate_fixed: 44_100u32 << 16,
            sample_count: 64,
            preview_len: 16,
            preview: [0xc0; 16],
        }
    );
}

#[test]
fn quicktime_start_movie_audio_hands_off_ima4_to_sound_state() {
    let mut movie_file_data = vec![0; 12];
    movie_file_data.extend_from_slice(&[0x00, 0x00]);
    movie_file_data.extend_from_slice(&[0; 32]);
    let quicktime = PpcQuickTimeState {
        movie_ref_num: PPC_FIRST_FILE_REF_NUM,
        movie_data: movie_file_data,
        movie_audio_track: Some(PpcQuickTimeAudioTrackRecord {
            media_time_scale: 44_100,
            media_duration: 64,
            sample_count: 64,
            first_sample_duration: 1,
            first_sample_size: 1,
            first_chunk_offset: 12,
            first_sample_data_len: 1,
            first_sample_checksum: 0,
            first_sample_preview_len: 0,
            first_sample_preview: [0; 16],
            first_samples_per_chunk: 64,
            sample_description_id: 1,
            codec: u32::from_be_bytes(*b"ima4"),
            channel_count: 1,
            sample_size_bits: 16,
            sample_rate_fixed: 44_100u32 << 16,
        }),
        ..PpcQuickTimeState::default()
    };
    let mut sound = PpcSoundState::default();

    assert!(ppc_qt_start_movie_audio(&quicktime, &mut sound));
    assert_eq!(sound.file_playbacks.len(), 1);
    assert_eq!(
        sound.file_playbacks[0].decoded_aiff,
        Some(PpcDecodedAiffSamples {
            sample_rate_fixed: 44_100u32 << 16,
            sample_count: 64,
            preview_len: 16,
            preview: [0x80; 16],
        })
    );
    assert_eq!(
        sound.decoded_file_playbacks,
        vec![PpcDecodedAiffPlaybackRecord {
            file_playback_index: 0,
            channel: PPC_QT_MOVIE,
            sample_rate_fixed: 44_100u32 << 16,
            samples: vec![0x80; 64],
        }]
    );
}

#[test]
fn hle_import_runner_handles_quicktime_importer_and_movie_outputs() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetGraphicsImporterForFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let importer_out_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(importer_out_ptr, vec![0; 4]);
    loaded.cpu.gpr[3] = PPC_DATA_BASE;
    loaded.cpu.gpr[4] = importer_out_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(importer_out_ptr),
        Some(PPC_QT_GRAPHICS_IMPORTER)
    );
    assert!(loaded.quicktime.graphics_importer_open);

    let pef =
        synthetic_pef_with_library_import(b"QuickTimeLib", b"GraphicsImportGetBoundsRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 8]);
    loaded.quicktime.graphics_importer_open = true;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = bounds_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, bounds_ptr),
        Some((
            0,
            0,
            ppc_main_screen_height() as i16,
            ppc_main_screen_width() as i16
        ))
    );

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"OpenMovieFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let ref_num_out_ptr = PPC_DATA_BASE + 0x1000;
    let spec_ptr = PPC_DATA_BASE + 0x1100;
    loaded.memory.add_region(ref_num_out_ptr, vec![0; 2]);
    loaded.memory.add_region(spec_ptr, vec![0; 80]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Intro.mov".into(),
        data: b"movie".to_vec().into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"MooV"),
        finder_flags: 0,
        dirty: false,
    });
    write_ppc_fsspec(
        &mut loaded.memory,
        spec_ptr,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"Intro.mov",
    );
    loaded.cpu.gpr[3] = spec_ptr;
    loaded.cpu.gpr[4] = ref_num_out_ptr;
    loaded.cpu.gpr[5] = 1;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u16_be(ref_num_out_ptr),
        Some(PPC_FIRST_FILE_REF_NUM as u16)
    );

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"NewMovieFromFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let movie_out_ptr = scratch;
    let res_id_ptr = scratch + 4;
    let data_ref_changed_ptr = scratch + 6;
    loaded.memory.add_region(scratch, vec![0xaa; 16]);
    loaded.cpu.gpr[3] = movie_out_ptr;
    loaded.cpu.gpr[4] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
    loaded.cpu.gpr[5] = res_id_ptr;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = data_ref_changed_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(movie_out_ptr), Some(PPC_QT_MOVIE));
    assert_eq!(loaded.memory.read_u16_be(res_id_ptr), Some(0));
    assert_eq!(loaded.memory.read_u8(data_ref_changed_ptr), Some(0));

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetMovieBox");
    let mut loaded = load_pef_application(&pef).unwrap();
    let box_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(box_ptr, vec![0; 8]);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = box_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_QT_MOVIE);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, box_ptr),
        Some((
            0,
            0,
            ppc_main_screen_height() as i16,
            ppc_main_screen_width() as i16
        ))
    );

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"IsMovieDone");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);
}

#[test]
fn hle_import_runner_quicktime_new_movie_from_file_quiets_previous_movie_audio() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"NewMovieFromFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let movie_out_ptr = scratch;
    let res_id_ptr = scratch + 4;
    let data_ref_changed_ptr = scratch + 6;
    loaded.memory.add_region(scratch, vec![0xaa; 16]);
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_task_count = 9;
    loaded
        .sound
        .file_playbacks
        .push(test_sound_file_playback(PPC_QT_MOVIE));
    loaded
        .sound
        .file_playbacks
        .push(test_sound_file_playback(0x1234_5678));
    loaded.sound.manager.play_file_buffer(
        PPC_QT_MOVIE,
        vec![0x80],
        crate::sound::OUTPUT_RATE << 16,
        None,
    );
    loaded.sound.manager.play_file_buffer(
        0x1234_5678,
        vec![0x80],
        crate::sound::OUTPUT_RATE << 16,
        None,
    );
    loaded.cpu.gpr[3] = movie_out_ptr;
    loaded.cpu.gpr[4] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
    loaded.cpu.gpr[5] = res_id_ptr;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = data_ref_changed_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(movie_out_ptr), Some(PPC_QT_MOVIE));
    assert_eq!(loaded.memory.read_u16_be(res_id_ptr), Some(0));
    assert_eq!(loaded.memory.read_u8(data_ref_changed_ptr), Some(0));
    assert!(!loaded.quicktime.movie_started);
    assert_eq!(loaded.quicktime.movie_task_count, 0);
    assert!(loaded.quicktime.movie_at_beginning);
    assert_eq!(
        loaded.sound.file_playbacks[0],
        test_sound_file_playback(PPC_QT_MOVIE)
    );
    assert_eq!(
        loaded.sound.file_playbacks[1],
        test_sound_file_playback(0x1234_5678)
    );
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        None
    );
    assert_eq!(
        loaded.sound.manager.file_playback_paused(0x1234_5678),
        Some(false)
    );
}

#[test]
fn hle_import_runner_prevalidates_quicktime_output_buffers() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetGraphicsImporterForFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let importer_out_ptr = PPC_DATA_BASE + 0x1000;
    let bounds_ptr = PPC_DATA_BASE + 0x1100;
    let ref_num_out_ptr = PPC_DATA_BASE + 0x1200;
    let movie_out_ptr = PPC_DATA_BASE + 0x1300;
    let res_id_ptr = PPC_DATA_BASE + 0x1400;
    let data_ref_changed_ptr = PPC_DATA_BASE + 0x1500;
    let box_ptr = PPC_DATA_BASE + 0x1600;
    loaded.memory.add_region(importer_out_ptr, vec![0xd1; 3]);
    loaded.memory.add_region(bounds_ptr, vec![0xd2; 7]);
    loaded.memory.add_region(ref_num_out_ptr, vec![0xd3; 1]);
    loaded.memory.add_region(movie_out_ptr, vec![0xd4; 4]);
    loaded.memory.add_region(res_id_ptr, vec![0xd5; 1]);
    loaded
        .memory
        .add_region(data_ref_changed_ptr, vec![0xd6; 1]);
    loaded.memory.add_region(box_ptr, vec![0xd7; 7]);
    loaded.quicktime.graphics_importer_path = "Previous PICT".to_string();
    loaded.quicktime.graphics_importer_data = b"previous".to_vec();
    loaded.quicktime.graphics_importer_bounds = Some((1, 2, 3, 4));
    loaded.quicktime.graphics_importer_open = true;
    let previous_video_track = PpcQuickTimeVideoTrackRecord {
        media_time_scale: 30,
        media_duration: 90,
        sample_count: 3,
        first_sample_duration: 30,
        first_sample_size: 12,
        first_chunk_offset: 0x44,
        first_sample_data_len: 0,
        first_sample_checksum: 0,
        first_sample_preview_len: 0,
        first_sample_preview: [0; 16],
        first_samples_per_chunk: 3,
        sample_description_id: 1,
        codec: u32::from_be_bytes(*b"jpeg"),
    };
    let previous_video_samples = PpcQuickTimeVideoSampleTableRecord {
        media_time_scale: 30,
        media_duration: 90,
        sample_count: 1,
        codec: u32::from_be_bytes(*b"jpeg"),
        edits: Vec::new(),
        samples: vec![PpcQuickTimeVideoSampleRecord {
            offset: 0x44,
            size: 12,
            media_start_time: 0,
            duration: 90,
            data_len: 0,
            checksum: 0,
            preview_len: 0,
            preview: [0; 16],
        }],
    };
    let previous_audio_track = PpcQuickTimeAudioTrackRecord {
        media_time_scale: 11_025,
        media_duration: 2205,
        sample_count: 2205,
        first_sample_duration: 1,
        first_sample_size: 1,
        first_chunk_offset: 0x88,
        first_sample_data_len: 0,
        first_sample_checksum: 0,
        first_sample_preview_len: 0,
        first_sample_preview: [0; 16],
        first_samples_per_chunk: 2205,
        sample_description_id: 1,
        codec: u32::from_be_bytes(*b"twos"),
        channel_count: 1,
        sample_size_bits: 8,
        sample_rate_fixed: 11_025u32 << 16,
    };
    loaded.quicktime.movie_file_path = "Previous.mov".to_string();
    loaded.quicktime.movie_file_data = b"previous movie".to_vec();
    loaded.quicktime.movie_file_bounds = Some((5, 6, 7, 8));
    loaded.quicktime.movie_file_time_scale = 30;
    loaded.quicktime.movie_file_duration = 90;
    loaded.quicktime.movie_file_tasks_until_done = 180;
    loaded.quicktime.movie_file_video_track = Some(previous_video_track);
    loaded.quicktime.movie_file_video_samples = Some(previous_video_samples.clone());
    loaded.quicktime.movie_file_audio_track = Some(previous_audio_track);
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = importer_out_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    for offset in 0..3 {
        assert_eq!(loaded.memory.read_u8(importer_out_ptr + offset), Some(0xd1));
    }
    assert_eq!(loaded.quicktime.graphics_importer_path, "Previous PICT");
    assert_eq!(loaded.quicktime.graphics_importer_data, b"previous");
    assert_eq!(
        loaded.quicktime.graphics_importer_bounds,
        Some((1, 2, 3, 4))
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target =
        PpcImportDispatcherTarget::QtGraphicsImportGetBoundsRect;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = bounds_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    for offset in 0..7 {
        assert_eq!(loaded.memory.read_u8(bounds_ptr + offset), Some(0xd2));
    }

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtOpenMovieFile;
    loaded.cpu.gpr[3] = PPC_DATA_BASE;
    loaded.cpu.gpr[4] = ref_num_out_ptr;
    loaded.cpu.gpr[5] = 0;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.memory.read_u8(ref_num_out_ptr), Some(0xd3));
    assert_eq!(loaded.quicktime.movie_file_open_count, 0);
    assert_eq!(loaded.quicktime.movie_file_ref_num, 0);
    assert_eq!(loaded.quicktime.movie_file_path, "Previous.mov");
    assert_eq!(loaded.quicktime.movie_file_data, b"previous movie");
    assert_eq!(loaded.quicktime.movie_file_bounds, Some((5, 6, 7, 8)));
    assert_eq!(loaded.quicktime.movie_file_time_scale, 30);
    assert_eq!(loaded.quicktime.movie_file_duration, 90);
    assert_eq!(loaded.quicktime.movie_file_tasks_until_done, 180);
    assert_eq!(
        loaded.quicktime.movie_file_video_track,
        Some(previous_video_track)
    );
    assert_eq!(
        loaded.quicktime.movie_file_video_samples,
        Some(previous_video_samples.clone())
    );
    assert_eq!(
        loaded.quicktime.movie_file_audio_track,
        Some(previous_audio_track)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtNewMovieFromFile;
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_task_count = 7;
    loaded.quicktime.movie_disposed = true;
    loaded.quicktime.movie_at_beginning = false;
    loaded.quicktime.movie_tasks_until_done = 42;
    loaded.quicktime.movie_video_track = Some(previous_video_track);
    loaded.quicktime.movie_video_samples = Some(previous_video_samples.clone());
    loaded.quicktime.movie_audio_track = Some(previous_audio_track);
    loaded
        .sound
        .file_playbacks
        .push(test_sound_file_playback(PPC_QT_MOVIE));
    loaded.cpu.gpr[3] = movie_out_ptr;
    loaded.cpu.gpr[4] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
    loaded.cpu.gpr[5] = res_id_ptr;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = data_ref_changed_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.memory.read_u32_be(movie_out_ptr), Some(0xd4d4_d4d4));
    assert_eq!(loaded.memory.read_u8(res_id_ptr), Some(0xd5));
    assert_eq!(loaded.memory.read_u8(data_ref_changed_ptr), Some(0xd6));
    assert!(loaded.quicktime.movie_started);
    assert_eq!(loaded.quicktime.movie_task_count, 7);
    assert!(loaded.quicktime.movie_disposed);
    assert!(!loaded.quicktime.movie_at_beginning);
    assert_eq!(loaded.quicktime.movie_tasks_until_done, 42);
    assert_eq!(
        loaded.quicktime.movie_video_track,
        Some(previous_video_track)
    );
    assert_eq!(
        loaded.quicktime.movie_video_samples,
        Some(previous_video_samples)
    );
    assert_eq!(
        loaded.quicktime.movie_audio_track,
        Some(previous_audio_track)
    );
    assert_eq!(
        loaded.sound.file_playbacks[0],
        test_sound_file_playback(PPC_QT_MOVIE)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGetMovieBox;
    loaded.quicktime.movie_disposed = false;
    loaded.quicktime.movie_box = (10, 20, 30, 40);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = box_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], PPC_QT_MOVIE);
    for offset in 0..7 {
        assert_eq!(loaded.memory.read_u8(box_ptr + offset), Some(0xd7));
    }
    assert_eq!(loaded.quicktime.movie_box, (10, 20, 30, 40));
    assert_eq!(loaded.quicktime.movie_error, PPC_PARAM_ERR);
}

#[test]
fn hle_import_runner_tracks_quicktime_gworld_targets_and_visible_draws() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GraphicsImportSetGWorld");
    let mut loaded = load_pef_application(&pef).unwrap();
    let gworld = 0x0600_1000;
    let gdevice = 0x0600_2000;
    let base = PPC_HEAP_BASE + 0x6000;
    loaded.memory.add_region(base, vec![0; 4 * 3 * 2]);
    loaded.gworlds = vec![PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: base,
        gdevice,
        width: 4,
        height: 3,
        depth: 16,
        row_bytes: 8,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    }];
    loaded.quicktime.graphics_importer_open = true;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = gworld;
    loaded.cpu.gpr[5] = gdevice;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.graphics_importer_gworld, gworld);
    assert_eq!(loaded.quicktime.graphics_importer_gdevice, gdevice);
    assert_eq!(loaded.memory.read_u16_be(base), Some(0));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGraphicsImportDraw;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.graphics_import_draw_count, 1);
    assert_ne!(loaded.memory.read_u16_be(base), Some(0));
    assert_ne!(loaded.memory.read_u16_be(base + 4 * 3 * 2 - 2), Some(0));

    let _ = loaded.memory.write_u16_be(base, 0);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtSetMovieGWorld;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = gworld;
    loaded.cpu.gpr[5] = gdevice;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.movie_gworld, gworld);
    assert_eq!(loaded.quicktime.movie_gdevice, gdevice);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtStartMovie;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.quicktime.movie_active = true;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(loaded.quicktime.movie_started);
    assert_ne!(loaded.memory.read_u16_be(base), Some(0));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtIsMovieDone;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_error, PPC_NO_ERR);

    loaded
        .sound
        .file_playbacks
        .push(test_sound_file_playback(PPC_QT_MOVIE));
    loaded.sound.manager.play_file_buffer(
        PPC_QT_MOVIE,
        vec![0x80],
        crate::sound::OUTPUT_RATE << 16,
        None,
    );
    assert_eq!(
        loaded.sound.manager.toggle_file_paused(PPC_QT_MOVIE),
        Some(true)
    );

    loaded.cpu.pc = loaded.entry_pc;
    advance_quicktime_test_clock(&mut loaded, 20_000_000);
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtMoviesTask;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.movie_task_count, 1);
    assert!(loaded.quicktime.movie_started);
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        Some(true)
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtIsMovieDone;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);

    for expected_count in 2..=PPC_QT_FALLBACK_MOVIE_TASKS_UNTIL_DONE {
        loaded.cpu.pc = loaded.entry_pc;
        advance_quicktime_test_clock(&mut loaded, 20_000_000);
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtMoviesTask;
        loaded.cpu.gpr[3] = PPC_QT_MOVIE;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.quicktime.movie_task_count, expected_count);
    }
    assert!(!loaded.quicktime.movie_started);
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        None
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtIsMovieDone;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtStopMovie;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(!loaded.quicktime.movie_started);
}

#[test]
fn hle_import_runner_close_component_closes_quicktime_importer() {
    let pef = synthetic_pef_with_import(b"CloseComponent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0xcc; 8]);
    loaded.quicktime.graphics_importer_open = true;
    loaded.quicktime.graphics_importer_gworld = 0x0600_1000;
    loaded.quicktime.graphics_importer_gdevice = 0x0600_2000;
    loaded.quicktime.graphics_importer_path = "Splash Pict".to_string();
    loaded.quicktime.graphics_importer_data = b"pict".to_vec();
    loaded.quicktime.graphics_importer_bounds = Some((1, 2, 3, 4));
    loaded.quicktime.graphics_import_draw_count = 7;
    loaded.quicktime.graphics_import_source_draw_count = 3;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(!loaded.quicktime.graphics_importer_open);
    assert_eq!(loaded.quicktime.graphics_importer_gworld, 0);
    assert_eq!(loaded.quicktime.graphics_importer_gdevice, 0);
    assert!(loaded.quicktime.graphics_importer_path.is_empty());
    assert!(loaded.quicktime.graphics_importer_data.is_empty());
    assert_eq!(loaded.quicktime.graphics_importer_bounds, None);
    assert_eq!(loaded.quicktime.graphics_import_draw_count, 7);
    assert_eq!(loaded.quicktime.graphics_import_source_draw_count, 3);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target =
        PpcImportDispatcherTarget::QtGraphicsImportGetBoundsRect;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = bounds_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    for offset in 0..8 {
        assert_eq!(loaded.memory.read_u8(bounds_ptr + offset), Some(0xcc));
    }
}

#[test]
fn hle_import_runner_close_component_rejects_unknown_instances() {
    let pef = synthetic_pef_with_import(b"CloseComponent");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.graphics_importer_open = true;
    loaded.quicktime.graphics_importer_path = "Still Open".to_string();
    loaded.cpu.gpr[3] = 0x0bad_cafe;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));
    assert!(loaded.quicktime.graphics_importer_open);
    assert_eq!(loaded.quicktime.graphics_importer_path, "Still Open");

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert!(!loaded.quicktime.graphics_importer_open);
}

#[test]
fn hle_import_runner_draws_quicktime_pict_file_into_gworld() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetGraphicsImporterForFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let importer_out_ptr = scratch + 80;
    let bounds_ptr = scratch + 96;
    let gworld = 0x0600_3000;
    let gdevice = 0x0600_4000;
    let base = PPC_HEAP_BASE + 0x7000;
    loaded.memory.add_region(scratch, vec![0; 128]);
    loaded.memory.add_region(base, vec![0xff; 8 * 2]);
    loaded.gworlds = vec![PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: base,
        gdevice,
        width: 8,
        height: 1,
        depth: 16,
        row_bytes: 16,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    }];
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Splash Pict".to_string(),
        data: (test_v1_one_bit_packbits_pict()).into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"PICT"),
        finder_flags: 0,
        dirty: false,
    });
    write_ppc_fsspec(
        &mut loaded.memory,
        scratch,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"Splash Pict",
    );
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = importer_out_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(importer_out_ptr),
        Some(PPC_QT_GRAPHICS_IMPORTER)
    );
    assert_eq!(loaded.quicktime.graphics_importer_path, "Splash Pict");
    assert_eq!(
        loaded.quicktime.graphics_importer_bounds,
        Some((0, 0, 1, 8))
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target =
        PpcImportDispatcherTarget::QtGraphicsImportGetBoundsRect;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = bounds_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, bounds_ptr),
        Some((0, 0, 1, 8))
    );

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGraphicsImportSetGWorld;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = gworld;
    loaded.cpu.gpr[5] = gdevice;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGraphicsImportDraw;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.graphics_import_draw_count, 1);
    assert_eq!(loaded.quicktime.graphics_import_source_draw_count, 1);
    let pixels: Vec<u16> = (0..8)
        .map(|x| loaded.memory.read_u16_be(base + x * 2).unwrap())
        .collect();
    assert_eq!(
        pixels,
        vec![0x0000, 0x7fff, 0x0000, 0x7fff, 0x7fff, 0x7fff, 0x7fff, 0x7fff]
    );
}

#[test]
fn hle_import_runner_quicktime_importer_does_not_search_the_volume() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetGraphicsImporterForFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let importer_out_ptr = scratch + 80;
    let images_dir_id = PPC_FIRST_DYNAMIC_DIR_ID;
    let mut directories = initial_ppc_vfs_directories();
    directories.push(PpcVfsDirectory {
        dir_id: images_dir_id,
        parent_dir_id: PPC_ROOT_DIR_ID,
        path: "Images".to_string(),
        creator: PPC_DIRECTORY_CREATOR,
        file_type: PPC_DIRECTORY_FILE_TYPE,
        finder_flags: 0,
        dirty: false,
    });
    loaded.seed_vfs_directories(directories, PPC_ROOT_DIR_ID, images_dir_id + 1);
    loaded.memory.add_region(scratch, vec![0; 128]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Data/Images/Boot1.PICT".to_string(),
        data: (test_v1_one_bit_packbits_pict()).into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"PICT"),
        finder_flags: 0,
        dirty: false,
    });
    write_ppc_fsspec(
        &mut loaded.memory,
        scratch,
        PPC_BOOT_VOLUME_REF_NUM,
        images_dir_id,
        b"Boot1.pict",
    );
    loaded.cpu.gpr[3] = scratch;
    loaded.cpu.gpr[4] = importer_out_ptr;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    // The FSSpec names Images:Boot1.pict under the root; the copy under
    // Data:Images is not found by searching the volume.
    assert_ne!(
        loaded.quicktime.graphics_importer_path,
        "Data/Images/Boot1.PICT"
    );
}

#[test]
fn import_bindings_classify_quicktime_compatibility_imports() {
    for (symbol, operation) in [
        ("GetMovieActive", PpcQuickTimeCompatibilityOperation::GetMovieActive),
        (
            "GetMovieTimeBase",
            PpcQuickTimeCompatibilityOperation::GetMovieTimeBase,
        ),
        (
            "GetMovieTimeScale",
            PpcQuickTimeCompatibilityOperation::GetMovieTimeScale,
        ),
        (
            "GetMoviePreferredRate",
            PpcQuickTimeCompatibilityOperation::GetMoviePreferredRate,
        ),
        (
            "GetMoviePreferredVolume",
            PpcQuickTimeCompatibilityOperation::GetMoviePreferredVolume,
        ),
        (
            "GetMovieIndTrackType",
            PpcQuickTimeCompatibilityOperation::GetMovieIndTrackType,
        ),
        (
            "GetMovieUserData",
            PpcQuickTimeCompatibilityOperation::GetMovieUserData,
        ),
        ("GetUserData", PpcQuickTimeCompatibilityOperation::GetUserData),
        ("GetTrackMedia", PpcQuickTimeCompatibilityOperation::GetTrackMedia),
        (
            "GetMediaSampleDescription",
            PpcQuickTimeCompatibilityOperation::GetMediaSampleDescription,
        ),
        ("MCDoAction", PpcQuickTimeCompatibilityOperation::MCDoAction),
        (
            "NewMovieController",
            PpcQuickTimeCompatibilityOperation::NewMovieController,
        ),
        (
            "DisposeMovieController",
            PpcQuickTimeCompatibilityOperation::DisposeMovieController,
        ),
        ("MCSetMovie", PpcQuickTimeCompatibilityOperation::MCSetMovie),
        (
            "MCGetControllerBoundsRect",
            PpcQuickTimeCompatibilityOperation::MCGetControllerBoundsRect,
        ),
        (
            "MCSetActionFilterWithRefCon",
            PpcQuickTimeCompatibilityOperation::MCSetActionFilterWithRefCon,
        ),
        (
            "MCSetControllerBoundsRect",
            PpcQuickTimeCompatibilityOperation::MCSetControllerBoundsRect,
        ),
        ("MCIdle", PpcQuickTimeCompatibilityOperation::MCIdle),
        (
            "MCGetCurrentTime",
            PpcQuickTimeCompatibilityOperation::MCGetCurrentTime,
        ),
        (
            "GetMovieVolume",
            PpcQuickTimeCompatibilityOperation::GetMovieVolume,
        ),
        (
            "NewMovieFromDataFork",
            PpcQuickTimeCompatibilityOperation::NewMovieFromDataFork,
        ),
        ("PrerollMovie", PpcQuickTimeCompatibilityOperation::PrerollMovie),
        ("SetMovieActive", PpcQuickTimeCompatibilityOperation::SetMovieActive),
        (
            "SetMovieVolume",
            PpcQuickTimeCompatibilityOperation::SetMovieVolume,
        ),
        (
            "SetTimeBaseFlags",
            PpcQuickTimeCompatibilityOperation::SetTimeBaseFlags,
        ),
        ("UpdateMovie", PpcQuickTimeCompatibilityOperation::UpdateMovie),
    ] {
        assert_eq!(
            dispatcher_target_for_import("QuickTimeLib", symbol),
            PpcImportDispatcherTarget::QuickTimeCompatibility(operation),
        );
    }
}

#[test]
fn quicktime_movie_activation_controls_task_progress() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"SetMovieActive");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 1;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert!(loaded.quicktime.movie_active);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QuickTimeCompatibility(
        PpcQuickTimeCompatibilityOperation::GetMovieActive,
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QuickTimeCompatibility(
        PpcQuickTimeCompatibilityOperation::SetMovieActive,
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 0;
    loaded.run_with_hle_imports(64);
    assert!(!loaded.quicktime.movie_active);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtMoviesTask;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quicktime.movie_task_count, 0);
}

#[test]
fn quicktime_movie_time_scale_uses_loaded_metadata_and_rejects_invalid_movies() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetMovieTimeScale");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_time_scale = 30;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 30);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_error, -2010);
}

#[test]
fn quicktime_movie_preferred_rate_reads_mvhd_and_rejects_invalid_movies() {
    let mut mvhd = vec![0; 24];
    mvhd[12..16].copy_from_slice(&60u32.to_be_bytes());
    mvhd[16..20].copy_from_slice(&120u32.to_be_bytes());
    mvhd[20..24].copy_from_slice(&0x0001_8000u32.to_be_bytes());
    let mut moov = Vec::new();
    push_quicktime_atom(&mut moov, b"mvhd", &mvhd);
    let mut movie = Vec::new();
    push_quicktime_atom(&mut movie, b"moov", &moov);
    assert_eq!(ppc_qt_movie_preferred_rate(&movie), Some(0x0001_8000));
    assert_eq!(ppc_qt_movie_preferred_rate(&movie[..movie.len() - 1]), None);

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetMoviePreferredRate");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_preferred_rate = 0x0001_8000;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x0001_8000);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_error, -2010);
}

#[test]
fn quicktime_movie_preferred_volume_reads_mvhd_and_rejects_invalid_movies() {
    let mut mvhd = vec![0; 26];
    mvhd[12..16].copy_from_slice(&60u32.to_be_bytes());
    mvhd[16..20].copy_from_slice(&120u32.to_be_bytes());
    mvhd[20..24].copy_from_slice(&0x0001_0000u32.to_be_bytes());
    mvhd[24..26].copy_from_slice(&0x0080u16.to_be_bytes());
    let mut moov = Vec::new();
    push_quicktime_atom(&mut moov, b"mvhd", &mvhd);
    let mut movie = Vec::new();
    push_quicktime_atom(&mut movie, b"moov", &moov);
    assert_eq!(ppc_qt_movie_preferred_volume(&movie), Some(0x0080));
    assert_eq!(ppc_qt_movie_preferred_volume(&movie[..movie.len() - 1]), None);

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetMoviePreferredVolume");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_preferred_volume = 0x0080;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0x0080);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_error, -2010);
}

#[test]
fn quicktime_movie_track_type_filters_media_and_enabled_tracks() {
    let movie = test_quicktime_tkhd_movie(320, 240);
    let tracks = ppc_qt_movie_tracks(&movie);
    assert_eq!(tracks.len(), 2);
    assert_eq!(tracks[0].id, 1);
    assert_eq!(tracks[0].media_type, u32::from_be_bytes(*b"vide"));
    assert!(tracks[0].enabled);
    assert_eq!(tracks[1].id, 2);
    assert_eq!(tracks[1].media_type, u32::from_be_bytes(*b"soun"));

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetMovieIndTrackType");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_tracks = tracks;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"vide");
    loaded.cpu.gpr[6] = 1 | 4; // movieTrackMediaType | movieTrackEnabledOnly
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], loaded.quicktime.movie_tracks[0].handle);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"ears");
    loaded.cpu.gpr[6] = 2 | 4; // movieTrackCharacteristic | movieTrackEnabledOnly
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], loaded.quicktime.movie_tracks[1].handle);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 2;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.quicktime.movie_tracks[1].enabled = false;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 1;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_error, -2010);
}

#[test]
fn quicktime_get_movie_user_data_reflects_udta_atom() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetMovieUserData");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_data = [
        0, 0, 0, 16, b'm', b'o', b'o', b'v', 0, 0, 0, 8, b'u', b'd', b't', b'a',
    ]
    .to_vec();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let reference = loaded.cpu.gpr[3];
    assert_ne!(reference, 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], reference);

    loaded.quicktime.movie_data = vec![0, 0, 0, 8, b'm', b'o', b'o', b'v'];
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_error, -2010);
}

#[test]
fn quicktime_get_user_data_reads_indexed_items_into_handle() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetUserData");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_data = [
        0, 0, 0, 40, b'm', b'o', b'o', b'v',
        0, 0, 0, 32, b'u', b'd', b't', b'a',
        0, 0, 0, 12, b'n', b'a', b'm', b'e', b'A', b'B', b'C', b'D',
        0, 0, 0, 12, b'n', b'a', b'm', b'e', b'E', b'F', b'G', b'H',
    ].to_vec();
    let handle = loaded.process_memory_manager.0.borrow_mut().new_native_handle(&mut loaded.memory, 0, false);
    assert_ne!(handle, 0);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE + 0x20;
    loaded.cpu.gpr[4] = handle;
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"name");
    loaded.cpu.gpr[6] = 2;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let ptr = loaded.memory.read_u32_be(handle).unwrap();
    assert_eq!((0..4).map(|i| loaded.memory.read_u8(ptr + i).unwrap()).collect::<Vec<_>>(), b"EFGH");

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE + 0x20;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = u32::from_be_bytes(*b"name");
    loaded.cpu.gpr[6] = 1;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE + 0x20;
    loaded.cpu.gpr[6] = 3;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-2026));

    loaded.quicktime.movie_data = vec![
        0, 0, 0, 20, b'm', b'o', b'o', b'v',
        0, 0, 0, 12, b'u', b'd', b't', b'a',
        0, 0, 0, 40,
    ];
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE + 0x20;
    loaded.cpu.gpr[6] = 1;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-2026));
}

#[test]
fn quicktime_get_track_media_returns_stable_media_reference() {
    let tracks = ppc_qt_movie_tracks(&test_quicktime_tkhd_movie(320, 240));
    assert!(!tracks.is_empty());
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetTrackMedia");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_tracks = tracks;
    loaded.cpu.gpr[3] = loaded.quicktime.movie_tracks[0].handle;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let media = loaded.cpu.gpr[3];
    assert_ne!(media, 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = loaded.quicktime.movie_tracks[0].handle;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], media);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_error, -2009);
}

#[test]
fn quicktime_get_media_sample_description_copies_stsd_entry() {
    let movie = test_quicktime_tkhd_movie(320, 240);
    let tracks = ppc_qt_movie_tracks(&movie);
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GetMediaSampleDescription");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_data = movie;
    loaded.quicktime.movie_tracks = tracks;
    let handle = loaded.process_memory_manager.0.borrow_mut().new_native_handle(&mut loaded.memory, 0, false);
    let media = loaded.quicktime.movie_tracks[0].handle + 1;
    loaded.cpu.gpr[3] = media;
    loaded.cpu.gpr[4] = 1;
    loaded.cpu.gpr[5] = handle;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quicktime.movie_error, 0);
    let ptr = loaded.memory.read_u32_be(handle).unwrap();
    assert_eq!(loaded.memory.read_u32_be(ptr), Some(16));
    assert_eq!(loaded.memory.read_u32_be(ptr + 4), Some(u32::from_be_bytes(*b"rle ")));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = media;
    loaded.cpu.gpr[4] = 2;
    loaded.cpu.gpr[5] = handle;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.memory.read_u32_be(handle), Some(ptr));
    assert_eq!(loaded.memory.read_u32_be(ptr + 4), Some(u32::from_be_bytes(*b"rle ")));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quicktime.movie_error, -2008);
}

#[test]
fn quicktime_mc_do_action_rejects_unknown_controller() {
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let pef = synthetic_pef_with_library_import(library, b"MCDoAction");
        let mut loaded = load_pef_application(&pef).unwrap();
        let params = PPC_DATA_BASE + 0x1800;
        loaded.memory.add_region(params, vec![0x5a; 16]);
        loaded.cpu.gpr[3] = 0;
        loaded.cpu.gpr[4] = 29; // mcActionSetSelectionBegin
        loaded.cpu.gpr[5] = params;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));
        assert_eq!(loaded.memory.read_u32_be(params), Some(0x5a5a_5a5a));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = 0x1234_5678;
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));
    }
}

#[test]
fn quicktime_mc_do_action_play_starts_and_stops_controller_movie() {
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let pef = synthetic_pef_with_library_import(library, b"MCDoAction");
        let mut loaded = load_pef_application(&pef).unwrap();
        let controller = 0x4001_3010;
        loaded
            .quicktime
            .movie_controllers
            .push(PpcQuickTimeControllerRecord {
                handle: controller,
                movie: PPC_QT_MOVIE,
                rect: (0, 0, 100, 100),
                flags: 0,
                window: 0,
                origin: 0,
                action_filter: 0,
                action_ref_con: 0,
                action_filter_rtoc: 0,
                keys_enabled: false,
                control_flags: 0,
            });
        loaded.cpu.gpr[3] = controller;
        loaded.cpu.gpr[4] = 8; // mcActionPlay
        loaded.cpu.gpr[5] = 0x0001_0000; // normal forward playback
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert!(loaded.quicktime.movie_started);

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = controller;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = 0; // stop
        loaded.run_with_hle_imports(64);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert!(!loaded.quicktime.movie_started);
    }
}

#[test]
fn quicktime_mc_do_action_idle_tasks_associated_movie() {
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let pef = synthetic_pef_with_library_import(library, b"MCDoAction");
        let mut loaded = load_pef_application(&pef).unwrap();
        let controller = 0x4001_3010;
        loaded
            .quicktime
            .movie_controllers
            .push(PpcQuickTimeControllerRecord {
                handle: controller,
                movie: PPC_QT_MOVIE,
                rect: (0, 0, 100, 100),
                flags: 0,
                window: 0,
                origin: 0,
                action_filter: 0,
                action_ref_con: 0,
                action_filter_rtoc: 0,
                keys_enabled: false,
                control_flags: 0,
            });
        loaded.quicktime.movie_active = true;
        loaded.quicktime.movie_started = true;
        loaded.quicktime.movie_tasks_until_done = 10;
        loaded.cpu.gpr[3] = controller;
        loaded.cpu.gpr[4] = 1; // mcActionIdle
        loaded.cpu.gpr[5] = 0;

        advance_quicktime_test_clock(&mut loaded, 6_000_000);
        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
        assert_eq!(loaded.quicktime.movie_task_count, 1);
        assert!(loaded.quicktime.movie_started);
    }
}

#[test]
fn quicktime_new_movie_controller_records_movie_and_bounds() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"NewMovieController");
    let mut loaded = load_pef_application(&pef).unwrap();
    // This fixture checks recording/ownership, with a movie matching the
    // requested display rectangle's dimensions (no letterboxing required).
    loaded.quicktime.movie_box = (0, 0, 290, 580);
    let rect_ptr = PPC_DATA_BASE + 0x1a00;
    loaded.memory.add_region(rect_ptr, vec![0, 10, 0, 20, 1, 44, 2, 88]);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = rect_ptr;
    loaded.cpu.gpr[5] = 1;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    let controller = loaded.cpu.gpr[3];
    assert_ne!(controller, 0);
    assert_eq!(loaded.quicktime.movie_controllers[0].handle, controller);
    assert_eq!(loaded.quicktime.movie_controllers[0].movie, PPC_QT_MOVIE);
    assert_eq!(loaded.quicktime.movie_controllers[0].rect, (10, 20, 300, 600));
    assert_eq!(loaded.quicktime.movie_controllers[0].flags, 1);
    assert!(!loaded.quicktime.movie_controllers[0].keys_enabled);
    assert_eq!(loaded.quicktime.movie_controllers[0].control_flags, 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.run_with_hle_imports(64);
    assert_ne!(loaded.cpu.gpr[3], controller);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_controllers.len(), 2);
}

#[test]
fn quicktime_dispose_movie_controller_preserves_associated_movie() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"DisposeMovieController");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = 0x4001_3010;
    loaded.quicktime.movie_controllers.push(PpcQuickTimeControllerRecord {
        handle: controller,
        movie: PPC_QT_MOVIE,
        rect: (0, 0, 100, 100),
        flags: 0,
        window: 0,
        origin: 0,
        action_filter: 0,
        action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
    });
    loaded.quicktime.movie_started = true;
    loaded.cpu.gpr[3] = controller;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert!(loaded.quicktime.movie_controllers.is_empty());
    assert!(!loaded.quicktime.movie_disposed);
    assert!(loaded.quicktime.movie_started);
}

#[test]
fn quicktime_mc_set_movie_updates_controller_association() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"MCSetMovie");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = PPC_QT_MOVIE + 0x1_0000;
    loaded.quicktime.movie_controllers.push(PpcQuickTimeControllerRecord {
        handle: controller,
        movie: PPC_QT_MOVIE,
        rect: (0, 0, 100, 100),
        flags: 0,
        window: 0,
        origin: 0,
        action_filter: 0,
        action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
    });
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = PPC_QT_MOVIE;
    loaded.cpu.gpr[5] = 0x1234;
    loaded.cpu.gpr[6] = 0x000a_0014;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_controllers[0].window, 0x1234);
    assert_eq!(loaded.quicktime.movie_controllers[0].origin, 0x000a_0014);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quicktime.movie_controllers[0].movie, 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = 0x1234_5678;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(-2010));
    assert_eq!(loaded.quicktime.movie_controllers[0].movie, 0);
}

#[test]
fn quicktime_mc_get_controller_bounds_writes_recorded_rect() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"MCGetControllerBoundsRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = PPC_QT_MOVIE + 0x1_0000;
    loaded.quicktime.movie_controllers.push(PpcQuickTimeControllerRecord {
        handle: controller,
        movie: PPC_QT_MOVIE,
        rect: (10, 20, 300, 600),
        flags: 0,
        window: 0,
        origin: 0,
        action_filter: 0,
        action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
    });
    let out = PPC_DATA_BASE + 0x1b00;
    loaded.memory.add_region(out, vec![0; 8]);
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = out;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(ppc_read_rect(&mut loaded.memory, out), Some((10, 20, 300, 600)));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
}

#[test]
fn quicktime_mc_set_action_filter_records_and_removes_callback() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"MCSetActionFilterWithRefCon");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = PPC_QT_MOVIE + 0x1_0000;
    loaded.quicktime.movie_controllers.push(PpcQuickTimeControllerRecord {
        handle: controller,
        movie: PPC_QT_MOVIE,
        rect: (0, 0, 100, 100),
        flags: 0,
        window: 0,
        origin: 0,
        action_filter: 0,
        action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
    });
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = 0x1234_5678;
    loaded.cpu.gpr[5] = 0x9abc_def0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_controllers[0].action_filter, 0x1234_5678);
    assert_eq!(loaded.quicktime.movie_controllers[0].action_ref_con, 0x9abc_def0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quicktime.movie_controllers[0].action_filter, 0);
    assert_eq!(loaded.quicktime.movie_controllers[0].action_ref_con, 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));
}

#[test]
fn quicktime_mc_set_controller_bounds_updates_rect() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"MCSetControllerBoundsRect");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = PPC_QT_MOVIE + 0x1_0000;
    loaded.quicktime.movie_controllers.push(PpcQuickTimeControllerRecord {
        handle: controller,
        movie: PPC_QT_MOVIE,
        rect: (0, 0, 100, 100),
        flags: 0,
        window: 0,
        origin: 0,
        action_filter: 0,
        action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
    });
    let rect_ptr = PPC_DATA_BASE + 0x1c00;
    loaded.memory.add_region(rect_ptr, vec![0, 10, 0, 20, 1, 44, 2, 88]);
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = rect_ptr;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_controllers[0].rect, (10, 20, 300, 600));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert_eq!(loaded.quicktime.movie_controllers[0].rect, (10, 20, 300, 600));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));
}

#[test]
fn quicktime_mc_idle_services_attached_movie() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"MCIdle");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = PPC_QT_MOVIE + 0x1_0000;
    loaded.quicktime.movie_controllers.push(PpcQuickTimeControllerRecord {
        handle: controller,
        movie: PPC_QT_MOVIE,
        rect: (0, 0, 100, 100),
        flags: 0,
        window: 0,
        origin: 0,
        action_filter: 0,
        action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
    });
    loaded.quicktime.movie_active = true;
    loaded.cpu.gpr[3] = controller;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_task_count, 0);

    loaded.quicktime.movie_started = true;
    advance_quicktime_test_clock(&mut loaded, 20_000_000);
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quicktime.movie_task_count, 1);

    loaded.quicktime.movie_controllers[0].movie = 0;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.quicktime.movie_task_count, 1);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = 0;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));
}

#[test]
fn quicktime_mc_get_current_time_returns_value_and_scale() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"MCGetCurrentTime");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = PPC_QT_MOVIE + 0x1_0000;
    loaded.quicktime.movie_controllers.push(PpcQuickTimeControllerRecord {
        handle: controller,
        movie: PPC_QT_MOVIE,
        rect: (0, 0, 100, 100),
        flags: 0,
        window: 0,
        origin: 0,
        action_filter: 0,
        action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
    });
    loaded.quicktime.movie_time_scale = 600;
    loaded.quicktime.movie_duration = 100;
    loaded.quicktime.movie_tasks_until_done = 10;
    loaded.quicktime.movie_task_count = 5;
    let out = PPC_DATA_BASE + 0x1d00;
    loaded.memory.add_region(out, vec![0; 4]);
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = out;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 50);
    assert_eq!(loaded.memory.read_u32_be(out), Some(600));

    loaded.quicktime.movie_task_count = 20;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 100);

    loaded.quicktime.movie_controllers[0].movie = 0;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.gpr[3] = controller;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);
}

#[test]
fn quicktime_new_movie_from_data_fork_reads_atom_at_requested_offset() {
    let movie = test_quicktime_tkhd_movie(320, 240);
    let movie_offset = movie.windows(4).position(|bytes| bytes == b"moov").unwrap() - 4;
    let mut fork = vec![0xAA; 13];
    fork[8..12].copy_from_slice(&[0x10, 0x20, 0x30, 0x40]);
    fork.extend_from_slice(&movie[movie_offset..]);

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"NewMovieFromDataFork");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Data/movie.mhk".to_string(),
        data: fork.clone().into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Data/movie.mhk".to_string(),
        position: 0,
    });
    let movie_out = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(movie_out, vec![0; 4]);
    loaded.cpu.gpr[3] = movie_out;
    loaded.cpu.gpr[4] = PPC_FIRST_FILE_REF_NUM as u16 as u32;
    loaded.cpu.gpr[5] = 13;
    loaded.cpu.gpr[6] = 1; // newMovieActive
    loaded.cpu.gpr[7] = 0;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(movie_out), Some(PPC_QT_MOVIE));
    assert_eq!(loaded.quicktime.movie_file_path, "Data/movie.mhk");
    let sample_fork = loaded.quicktime.movie_sample_fork.as_ref().unwrap();
    assert_eq!(sample_fork.as_slice(), fork.as_slice());
    let samples = loaded.quicktime.movie_video_samples.as_ref().unwrap();
    assert_eq!(
        ppc_qt_movie_video_sample_bytes(sample_fork.as_slice(), samples, 0),
        Some(&[0x10, 0x20, 0x30, 0x40][..])
    );
    assert_eq!(loaded.quicktime.movie_time_scale, 60);
    assert_eq!(loaded.quicktime.movie_tracks.len(), 2);
    assert_eq!(loaded.quicktime.movie_tracks[0].media_type, u32::from_be_bytes(*b"vide"));
    assert!(loaded.quicktime.movie_active);
}

#[test]
fn hle_import_runner_quicktime_open_default_component_routes_by_type() {
    let pef = synthetic_pef_with_library_import(b"InterfaceLib", b"OpenADefaultComponent");
    let mut loaded = load_pef_application(&pef).unwrap();
    let instance_out = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(instance_out, vec![0; 4]);
    loaded.cpu.gpr[3] = u32::from_be_bytes(*b"grip");
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"GIF ");
    loaded.cpu.gpr[5] = instance_out;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.memory.read_u32_be(instance_out),
        Some(PPC_QT_GRAPHICS_IMPORTER)
    );
    assert!(loaded.quicktime.graphics_importer_open);
    assert_eq!(
        loaded.quicktime.graphics_importer_subtype,
        u32::from_be_bytes(*b"GIF ")
    );

    // A different component type must not be silently mapped onto the
    // graphics importer.
    loaded.cpu.pc = loaded.entry_pc;
    loaded.quicktime.graphics_importer_open = false;
    loaded.cpu.gpr[3] = u32::from_be_bytes(*b"snd ");
    loaded.cpu.gpr[4] = u32::from_be_bytes(*b"????");
    loaded.cpu.gpr[5] = instance_out;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_INVALID_COMPONENT_ID));
    assert!(!loaded.quicktime.graphics_importer_open);
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_decodes_gif() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GraphicsImportSetDataHandle");
    let mut loaded = load_pef_application(&pef).unwrap();
    let gif_rgba = [
        255, 0, 0, 255, //
        0, 255, 0, 255, //
        0, 0, 255, 255, //
        255, 255, 255, 255,
    ];
    let gif = test_quicktime_gif_bytes(2, 2, &gif_rgba);
    let handle = PPC_DATA_BASE + 0x1800;
    let data_ptr = PPC_DATA_BASE + 0x2000;
    test_quicktime_push_importer_data_handle(&mut loaded, handle, data_ptr, &gif);
    loaded.quicktime.graphics_importer_open = true;
    loaded.quicktime.graphics_importer_subtype = u32::from_be_bytes(*b"GIF ");
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.graphics_importer_depth, 8);
    assert_eq!(
        loaded.quicktime.graphics_importer_bounds,
        Some((0, 0, 2, 2))
    );
    assert_eq!(loaded.quicktime.graphics_importer_data, gif);
    let image = loaded
        .quicktime
        .graphics_importer_image
        .as_ref()
        .expect("GIF decoded");
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(image.rgba, gif_rgba);

    // GetImageDescription reports the decoded dimensions and depth.
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target =
        PpcImportDispatcherTarget::QtGraphicsImportGetImageDescription;
    let description_out = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(description_out, vec![0; 4]);
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = description_out;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    let description_handle = loaded.memory.read_u32_be(description_out).unwrap();
    let description_ptr = loaded.memory.read_u32_be(description_handle).unwrap();
    let mut description = [0u8; 86];
    loaded
        .memory
        .read_bytes_into(description_ptr, &mut description)
        .unwrap();
    assert_eq!(
        u32::from_be_bytes(description[..4].try_into().unwrap()),
        86
    );
    assert_eq!(&description[4..8], b"GIF ");
    assert_eq!(
        i16::from_be_bytes(description[32..34].try_into().unwrap()),
        2
    );
    assert_eq!(
        i16::from_be_bytes(description[34..36].try_into().unwrap()),
        2
    );
    assert_eq!(&description[51..54], b"GIF");
    assert_eq!(
        i16::from_be_bytes(description[82..84].try_into().unwrap()),
        8
    );

    // Draw converts the decoded pixels into the 16-bit destination.
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGraphicsImportDraw;
    let gworld = 0x0600_1000;
    let base = PPC_HEAP_BASE + 0x6000;
    loaded.memory.add_region(base, vec![0; 2 * 2 * 2]);
    loaded.gworlds = vec![PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: base,
        gdevice: 0x0600_2000,
        width: 2,
        height: 2,
        depth: 16,
        row_bytes: 4,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    }];
    loaded.quicktime.graphics_importer_gworld = gworld;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.graphics_import_source_draw_count, 1);
    let pixels: Vec<u16> = (0..4)
        .map(|index| loaded.memory.read_u16_be(base + index * 2).unwrap())
        .collect();
    assert_eq!(
        pixels,
        vec![
            ppc_qt_rgb555_from_u8(255, 0, 0),
            ppc_qt_rgb555_from_u8(0, 255, 0),
            ppc_qt_rgb555_from_u8(0, 0, 255),
            ppc_qt_rgb555_from_u8(255, 255, 255),
        ]
    );
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_decodes_16_bit_tga_uncompressed() {
    // Real Interface.pak shape: image type 2, pixel depth 16, image_desc 0x01
    // (one attribute bit, bottom-left origin). File order is the bottom row
    // first, so the decoder must flip the rows.
    let blue = test_quicktime_tga_16_color(0, 0, 31);
    let white = test_quicktime_tga_16_color(31, 31, 31);
    let red = test_quicktime_tga_16_color(31, 0, 0);
    let green = test_quicktime_tga_16_color(0, 31, 0);
    let tga = test_quicktime_tga_16_bytes(2, 0x01, &[blue, white, red, green]);

    let image = test_quicktime_importer_decode_image_bytes(b"TGA ", &tga, PPC_NO_ERR)
        .expect("16-bit TGA decoded");
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(
        image.rgba,
        [
            255, 0, 0, 255, // red
            0, 255, 0, 255, // green
            0, 0, 255, 255, // blue
            255, 255, 255, 255, // white
        ]
    );
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_decodes_16_bit_tga_rle() {
    // One RLE run packet (blue x2) followed by one raw packet (red, green),
    // in bottom-left file order.
    let blue = test_quicktime_tga_16_color(0, 0, 31);
    let red = test_quicktime_tga_16_color(31, 0, 0);
    let green = test_quicktime_tga_16_color(0, 31, 0);
    let mut tga = test_quicktime_tga_16_bytes(10, 0x01, &[blue, blue, red, green]);
    // Rewrite the payload as: run packet 0x81 + blue, raw packet 0x01 + red + green.
    tga.truncate(18);
    tga.push(0x81);
    tga.extend_from_slice(&blue.to_le_bytes());
    tga.push(0x01);
    tga.extend_from_slice(&red.to_le_bytes());
    tga.extend_from_slice(&green.to_le_bytes());

    let image = test_quicktime_importer_decode_image_bytes(b"TGA ", &tga, PPC_NO_ERR)
        .expect("RLE 16-bit TGA decoded");
    assert_eq!(image.rgba[..8], [255, 0, 0, 255, 0, 255, 0, 255]);
    assert_eq!(
        image.rgba[8..],
        [0, 0, 255, 255, 0, 0, 255, 255]
    );
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_16_bit_tga_honors_origin_bit() {
    // Top-left origin: image_desc bit 5 set, so the first file row is the top
    // row and the decoded bytes keep file order.
    let red = test_quicktime_tga_16_color(31, 0, 0);
    let green = test_quicktime_tga_16_color(0, 31, 0);
    let blue = test_quicktime_tga_16_color(0, 0, 31);
    let white = test_quicktime_tga_16_color(31, 31, 31);
    let tga = test_quicktime_tga_16_bytes(2, 0x20, &[red, green, blue, white]);

    let image = test_quicktime_importer_decode_image_bytes(b"TGA ", &tga, PPC_NO_ERR)
        .expect("top-left TGA decoded");
    assert_eq!(
        image.rgba,
        [
            255, 0, 0, 255, // red
            0, 255, 0, 255, // green
            0, 0, 255, 255, // blue
            255, 255, 255, 255, // white
        ]
    );
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_rejects_truncated_16_bit_tga() {
    let blue = test_quicktime_tga_16_color(0, 0, 31);
    let mut tga = test_quicktime_tga_16_bytes(2, 0x01, &[blue, blue, blue, blue]);
    tga.truncate(20);

    let image = test_quicktime_importer_decode_image_bytes(b"TGA ", &tga, PPC_PARAM_ERR);
    assert!(image.is_none());
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_decodes_tga() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GraphicsImportSetDataHandle");
    let mut loaded = load_pef_application(&pef).unwrap();
    let tga_rgba = [
        10, 20, 30, 255, //
        40, 50, 60, 255, //
        70, 80, 90, 255, //
        100, 110, 120, 255,
    ];
    let tga = test_quicktime_tga_bytes(2, 2, &tga_rgba);
    let handle = PPC_DATA_BASE + 0x1800;
    let data_ptr = PPC_DATA_BASE + 0x2000;
    test_quicktime_push_importer_data_handle(&mut loaded, handle, data_ptr, &tga);
    loaded.quicktime.graphics_importer_open = true;
    loaded.quicktime.graphics_importer_subtype = u32::from_be_bytes(*b"TGA ");
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(
        loaded.quicktime.graphics_importer_depth,
        test_quicktime_tga_header_depth(&tga)
    );
    assert_eq!(
        loaded.quicktime.graphics_importer_bounds,
        Some((0, 0, 2, 2))
    );
    let image = loaded
        .quicktime
        .graphics_importer_image
        .as_ref()
        .expect("TGA decoded");
    assert_eq!((image.width, image.height), (2, 2));
    assert_eq!(image.rgba, tga_rgba);
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_rejects_undecodable_data() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GraphicsImportSetDataHandle");
    let mut loaded = load_pef_application(&pef).unwrap();
    let handle = PPC_DATA_BASE + 0x1800;
    let data_ptr = PPC_DATA_BASE + 0x2000;
    test_quicktime_push_importer_data_handle(&mut loaded, handle, data_ptr, b"not a gif");
    loaded.quicktime.graphics_importer_open = true;
    loaded.quicktime.graphics_importer_subtype = u32::from_be_bytes(*b"GIF ");
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = handle;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    assert!(loaded.quicktime.graphics_importer_image.is_none());
    assert_eq!(loaded.quicktime.graphics_importer_bounds, None);
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_maps_gif_through_destination_clut() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GraphicsImportSetDataHandle");
    let mut loaded = load_pef_application(&pef).unwrap();
    let gif_rgba = [
        255, 0, 0, 255, //
        0, 255, 0, 255, //
        0, 0, 255, 255, //
        255, 255, 255, 255,
    ];
    let gif = test_quicktime_gif_bytes(2, 2, &gif_rgba);
    let handle = PPC_DATA_BASE + 0x1800;
    let data_ptr = PPC_DATA_BASE + 0x2000;
    test_quicktime_push_importer_data_handle(&mut loaded, handle, data_ptr, &gif);
    loaded.quicktime.graphics_importer_open = true;
    loaded.quicktime.graphics_importer_subtype = u32::from_be_bytes(*b"GIF ");
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = handle;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGraphicsImportDraw;
    let gworld = 0x0600_1000;
    let base = PPC_HEAP_BASE + 0x6000;
    loaded.memory.add_region(base, vec![0; 2 * 2]);
    loaded.gworlds = vec![PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: base,
        gdevice: 0x0600_2000,
        width: 2,
        height: 2,
        depth: 8,
        row_bytes: 2,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    }];
    loaded.quicktime.graphics_importer_gworld = gworld;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    let surface = PpcQuickDrawSurface {
        front_buffer: PpcFrontBuffer {
            base_addr: base,
            row_bytes: 2,
            width: 2,
            height: 2,
            depth: 8,
        },
        top: 0,
        left: 0,
        ctable_handle: None,
    };
    let colors = [
        PpcRgbColor {
            red: 0xffff,
            green: 0,
            blue: 0,
        },
        PpcRgbColor {
            red: 0,
            green: 0xffff,
            blue: 0,
        },
        PpcRgbColor {
            red: 0,
            green: 0,
            blue: 0xffff,
        },
        PPC_RGB_WHITE,
    ];
    let expected: Vec<u8> = colors
        .iter()
        .map(|color| {
            ppc_quickdraw_surface_color_pixel(&mut loaded.memory, surface, *color).unwrap() as u8
        })
        .collect();
    let drawn: Vec<u8> = (0..4)
        .map(|index| loaded.memory.read_u8(base + index).unwrap())
        .collect();
    assert_eq!(drawn, expected);
    // The three sprite colours must remain distinguishable from the cleared
    // background index once mapped through the destination ColorTable.
    assert_ne!(expected[0], 0);
    assert_ne!(expected[1], 0);
    assert_ne!(expected[2], 0);
    assert_ne!(expected[0], expected[1]);
    assert_ne!(expected[1], expected[2]);
}

#[test]
fn hle_import_runner_quicktime_graphics_importer_draws_gif_into_32_bit_gworld() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"GraphicsImportSetDataHandle");
    let mut loaded = load_pef_application(&pef).unwrap();
    let gif_rgba = [
        255, 0, 0, 255, //
        0, 255, 0, 255, //
        0, 0, 255, 255, //
        255, 255, 255, 255,
    ];
    let gif = test_quicktime_gif_bytes(2, 2, &gif_rgba);
    let handle = PPC_DATA_BASE + 0x1800;
    let data_ptr = PPC_DATA_BASE + 0x2000;
    test_quicktime_push_importer_data_handle(&mut loaded, handle, data_ptr, &gif);
    loaded.quicktime.graphics_importer_open = true;
    loaded.quicktime.graphics_importer_subtype = u32::from_be_bytes(*b"GIF ");
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;
    loaded.cpu.gpr[4] = handle;

    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QtGraphicsImportDraw;
    let gworld = 0x0600_1000;
    let base = PPC_HEAP_BASE + 0x6000;
    loaded.memory.add_region(base, vec![0; 2 * 2 * 4]);
    loaded.gworlds = vec![PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: gworld,
        pixmap_handle: 0,
        pixmap: 0,
        base_addr: base,
        gdevice: 0x0600_2000,
        width: 2,
        height: 2,
        depth: 32,
        row_bytes: 8,
        pixels_locked: false,
        pixels_no_purge: false,
        private_gdevice: false,
    }];
    loaded.quicktime.graphics_importer_gworld = gworld;
    loaded.cpu.gpr[3] = PPC_QT_GRAPHICS_IMPORTER;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.quicktime.graphics_import_source_draw_count, 1);
    let pixels: Vec<u32> = (0..4)
        .map(|index| loaded.memory.read_u32_be(base + index * 4).unwrap())
        .collect();
    assert_eq!(
        pixels,
        vec![0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0x00ff_ffff]
    );
}

#[test]
fn quicktime_carbon_movie_rewind_uses_existing_movie_state_and_void_return() {
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            library,
            b"GoToBeginningOfMovie",
        ))
        .unwrap();
        loaded.quicktime.movie_started = true;
        loaded.quicktime.movie_at_beginning = false;
        loaded.quicktime.movie_task_count = 7;
        loaded.cpu.gpr[3] = PPC_QT_MOVIE;
        loaded.cpu.lr = PPC_HALT_PC;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert!(matches!(
            probe.result,
            PpcRunResult::Halted {
                pc: PPC_HALT_PC,
                ..
            }
        ));
        assert_eq!(loaded.cpu.gpr[3], PPC_QT_MOVIE);
        assert_eq!(loaded.quicktime.movie_task_count, 0);
        assert_eq!(loaded.quicktime.movie_beginning_count, 1);
        assert!(loaded.quicktime.movie_at_beginning);
        assert!(!loaded.quicktime.movie_started);
    }
}

#[test]
fn quicktime_callback_lifecycle_delivers_guest_arguments_and_honours_cancel_dispose() {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"Apple;Carbon;Multimedia", b"NewCallBack",
    )).unwrap();
    let operation = |op| PpcImportDispatcherTarget::QuickTimeCompatibility(op);
    use PpcQuickTimeCompatibilityOperation as Op;
    let code = PPC_CODE_BASE + 0x4000;
    let vector = PPC_DATA_BASE + 0x1000;
    let observed = PPC_DATA_BASE + 0x1200;
    loaded.memory.add_region(code, [0x90620000u32, 0x90820004, 0x4e800020]
        .into_iter().flat_map(u32::to_be_bytes).collect());
    loaded.memory.add_region(vector, [code, observed].into_iter().flat_map(u32::to_be_bytes).collect());
    loaded.memory.add_region(observed, vec![0; 8]);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE + 0x10;
    loaded.cpu.gpr[4] = 1;
    run_quicktime_callback_test_import(&mut loaded, operation(Op::NewCallBack));
    let callback = loaded.cpu.gpr[3];
    assert_ne!(callback, 0);
    assert!(loaded.quicktime.callbacks.get(callback).is_some());
    loaded.quicktime.movie_active = true;
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_duration = 600;
    loaded.quicktime.movie_time_scale = 600;
    loaded.quicktime.movie_tasks_until_done = 6;
    let arm = |loaded: &mut PpcLoadedApp| {
        loaded.cpu.gpr[3] = callback;
        loaded.cpu.gpr[4] = vector;
        loaded.cpu.gpr[5] = 0xdeadbeef;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = 50;
        loaded.cpu.gpr[8] = 600;
        run_quicktime_callback_test_import(loaded, operation(Op::CallMeWhen));
        assert_eq!(loaded.cpu.gpr[3], 0);
    };
    arm(&mut loaded);
    loaded.cpu.gpr[3] = callback;
    run_quicktime_callback_test_import(&mut loaded, operation(Op::CancelCallBack));
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    advance_quicktime_test_clock(&mut loaded, 10_000_000);
    run_quicktime_callback_test_import(&mut loaded, PpcImportDispatcherTarget::QtMoviesTask);
    assert_eq!(loaded.memory.read_u32_be(observed), Some(0));
    loaded.quicktime.movie_task_count = 0;
    arm(&mut loaded);
    let original_rtoc = loaded.cpu.gpr[2];
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    advance_quicktime_test_clock(&mut loaded, 10_000_000);
    run_quicktime_callback_test_import(&mut loaded, PpcImportDispatcherTarget::QtMoviesTask);
    assert_eq!(loaded.memory.read_u32_be(observed), Some(callback));
    assert_eq!(loaded.memory.read_u32_be(observed + 4), Some(0xdeadbeef));
    assert_eq!(loaded.cpu.gpr[2], original_rtoc);
    assert_eq!(loaded.cpu.gpr[3], 0);
    loaded.memory.write_u32_be(observed, 0).unwrap();
    loaded.quicktime.movie_task_count = 0;
    arm(&mut loaded);
    loaded.cpu.gpr[3] = callback;
    run_quicktime_callback_test_import(&mut loaded, operation(Op::DisposeCallBack));
    assert!(loaded.quicktime.callbacks.get(callback).is_none());
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    advance_quicktime_test_clock(&mut loaded, 10_000_000);
    run_quicktime_callback_test_import(&mut loaded, PpcImportDispatcherTarget::QtMoviesTask);
    assert_eq!(loaded.memory.read_u32_be(observed), Some(0));
}

fn run_quicktime_callback_test_import(loaded: &mut PpcLoadedApp, target: PpcImportDispatcherTarget) {
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = target;
    let probe = loaded.run_with_hle_imports(512);
    assert_eq!(probe.unsupported_import_index, None);
    assert!(matches!(probe.result, PpcRunResult::Halted { pc: PPC_HALT_PC, .. }), "{probe:?}");
    assert!(loaded.guest_calls().is_empty());
    assert!(loaded.quicktime.callback_frames.is_empty());
}

#[test]
fn quicktime_callback_end_delivers_all_due_events_and_disposal_callback() {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"Apple;Carbon;Multimedia", b"NewCallBack",
    )).unwrap();
    use PpcQuickTimeCompatibilityOperation as Op;
    let operation = |op| PpcImportDispatcherTarget::QuickTimeCompatibility(op);
    let code = PPC_CODE_BASE + 0x4000;
    let vector = PPC_DATA_BASE + 0x1000;
    let observed = PPC_DATA_BASE + 0x1200;
    loaded.memory.add_region(code, [0x80a20000u32, 0x38a50001, 0x90a20000, 0x90820004, 0x4e800020]
        .into_iter().flat_map(u32::to_be_bytes).collect());
    loaded.memory.add_region(vector, [code, observed].into_iter().flat_map(u32::to_be_bytes).collect());
    loaded.memory.add_region(observed, vec![0; 8]);
    for kind in [2, 4, 5] {
        loaded.cpu.gpr[3] = PPC_QT_MOVIE + 0x10;
        loaded.cpu.gpr[4] = kind;
        run_quicktime_callback_test_import(&mut loaded, operation(Op::NewCallBack));
        let reference = loaded.cpu.gpr[3];
        assert_ne!(reference, 0);
        loaded.cpu.gpr[3] = reference;
        loaded.cpu.gpr[4] = vector;
        loaded.cpu.gpr[5] = kind;
        loaded.cpu.gpr[6] = if kind == 2 { 16 } else { 2 };
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_quicktime_callback_test_import(&mut loaded, operation(Op::CallMeWhen));
        assert_eq!(loaded.cpu.gpr[3], 0);
    }
    loaded.quicktime.movie_active = true;
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_duration = 600;
    loaded.quicktime.movie_time_scale = 600;
    loaded.quicktime.movie_tasks_until_done = 6;
    loaded.quicktime.movie_task_count = 5;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    advance_quicktime_test_clock(&mut loaded, 10_000_000);
    run_quicktime_callback_test_import(&mut loaded, PpcImportDispatcherTarget::QtMoviesTask);
    assert_eq!(loaded.memory.read_u32_be(observed), Some(2));
    assert_eq!(loaded.memory.read_u32_be(observed + 4), Some(4));
    assert!(!loaded.quicktime.movie_disposed);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_quicktime_callback_test_import(&mut loaded, PpcImportDispatcherTarget::QtDisposeMovie);
    assert_eq!(loaded.memory.read_u32_be(observed), Some(3));
    assert_eq!(loaded.memory.read_u32_be(observed + 4), Some(5));
    assert!(loaded.quicktime.movie_disposed);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_quicktime_callback_test_import(&mut loaded, PpcImportDispatcherTarget::QtDisposeMovie);
    assert_eq!(loaded.memory.read_u32_be(observed), Some(3));
}


#[test]
fn quicktime_controller_idle_delivers_due_guest_callback_once() {
    use PpcQuickTimeCompatibilityOperation as Op;
    for operation in [Op::MCIdle, Op::MCDoAction] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            b"Apple;Carbon;Multimedia",
            b"NewCallBack",
        ))
        .unwrap();
        let code = PPC_CODE_BASE + 0x4000;
        let vector = PPC_DATA_BASE + 0x1000;
        let observed = PPC_DATA_BASE + 0x1200;
        loaded.memory.add_region(
            code,
            [
                0x80a20000u32,
                0x38a50001,
                0x90a20000,
                0x90620004,
                0x90820008,
                0x4e800020,
            ]
            .into_iter()
            .flat_map(u32::to_be_bytes)
            .collect(),
        );
        loaded.memory.add_region(
            vector,
            [code, observed]
                .into_iter()
                .flat_map(u32::to_be_bytes)
                .collect(),
        );
        loaded.memory.add_region(observed, vec![0; 12]);
        loaded.cpu.gpr[3] = PPC_QT_MOVIE + 0x10;
        loaded.cpu.gpr[4] = 1;
        run_quicktime_callback_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::QuickTimeCompatibility(Op::NewCallBack),
        );
        let callback = loaded.cpu.gpr[3];
        assert_ne!(callback, 0);
        loaded.cpu.gpr[3] = callback;
        loaded.cpu.gpr[4] = vector;
        loaded.cpu.gpr[5] = 0xdeadbeef;
        loaded.cpu.gpr[6] = 1;
        loaded.cpu.gpr[7] = 50;
        loaded.cpu.gpr[8] = 600;
        run_quicktime_callback_test_import(
            &mut loaded,
            PpcImportDispatcherTarget::QuickTimeCompatibility(Op::CallMeWhen),
        );
        loaded.quicktime.movie_active = true;
        loaded.quicktime.movie_started = true;
        loaded.quicktime.movie_duration = 600;
        loaded.quicktime.movie_time_scale = 600;
        loaded.quicktime.movie_tasks_until_done = 6;
        let controller = 0x5000;
        loaded
            .quicktime
            .movie_controllers
            .push(PpcQuickTimeControllerRecord {
                handle: controller,
                movie: PPC_QT_MOVIE,
                rect: (0, 0, 100, 100),
                flags: 0,
                window: 0,
                origin: 0,
                action_filter: 0,
                action_ref_con: 0,
                action_filter_rtoc: 0,
                keys_enabled: false,
                control_flags: 0,
            });
        let rtoc = loaded.cpu.gpr[2];
        advance_quicktime_test_clock(&mut loaded, 10_000_000);
        for _ in 0..2 {
            loaded.cpu.gpr[3] = controller;
            loaded.cpu.gpr[4] = 1;
            run_quicktime_callback_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::QuickTimeCompatibility(operation),
            );
            assert_eq!(loaded.cpu.gpr[2], rtoc);
            assert_eq!(loaded.cpu.gpr[3], 0);
        }
        assert_eq!(loaded.memory.read_u32_be(observed), Some(1));
        assert_eq!(loaded.memory.read_u32_be(observed + 4), Some(callback));
        assert_eq!(loaded.memory.read_u32_be(observed + 8), Some(0xdeadbeef));
    }
}


#[test]
fn quicktime_callback_type_returns_signed_short_flags_and_preserves_time_base() {
    use PpcQuickTimeCompatibilityOperation as Op;
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let mut loaded =
            load_pef_application(&synthetic_pef_with_library_import(library, b"NewCallBack"))
                .unwrap();
        for (kind, result) in [(1, 1), (0x4001, 0x4001), (0x8001, 0xffff8001)] {
            loaded.cpu.gpr[3] = PPC_QT_MOVIE + 0x10;
            loaded.cpu.gpr[4] = kind;
            run_quicktime_callback_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::QuickTimeCompatibility(Op::NewCallBack),
            );
            let callback = loaded.cpu.gpr[3];
            assert_ne!(callback, 0);
            loaded.cpu.gpr[3] = callback;
            run_quicktime_callback_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::QuickTimeCompatibility(Op::GetCallBackType),
            );
            assert_eq!(loaded.cpu.gpr[3], result);
            loaded.cpu.gpr[3] = callback;
            run_quicktime_callback_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::QuickTimeCompatibility(Op::GetCallBackTimeBase),
            );
            assert_eq!(loaded.cpu.gpr[3], PPC_QT_MOVIE + 0x10);
            loaded.cpu.gpr[3] = callback;
            run_quicktime_callback_test_import(
                &mut loaded,
                PpcImportDispatcherTarget::QuickTimeCompatibility(Op::DisposeCallBack),
            );
            assert!(loaded.quicktime.callbacks.get(callback).is_none());
        }
    }
}

#[test]
fn movie_active_segment_bounds_playback_and_time_record_seeking() {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"QuickTimeLib",
        b"SetMovieActiveSegment",
    ))
    .unwrap();
    loaded.quicktime.movie_duration = 6000;
    loaded.quicktime.movie_creation_time_scale = 600;
    loaded.quicktime.movie_time_scale = 600;
    loaded.quicktime.movie_tasks_until_done = 600;
    let op = |operation| PpcImportDispatcherTarget::QuickTimeCompatibility(operation);
    let record = PPC_STACK_TOP - 64;
    for (symbol, operation) in [
        (
            "SetMovieActiveSegment",
            PpcQuickTimeCompatibilityOperation::SetMovieActiveSegment,
        ),
        (
            "GetMovieActiveSegment",
            PpcQuickTimeCompatibilityOperation::GetMovieActiveSegment,
        ),
        (
            "SetMovieTime",
            PpcQuickTimeCompatibilityOperation::SetMovieTime,
        ),
    ] {
        assert_eq!(
            dispatcher_target_for_import("QuickTimeLib", symbol),
            op(operation)
        );
    }
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 1200;
    loaded.cpu.gpr[5] = 1800;
    run_test_import(
        &mut loaded,
        op(PpcQuickTimeCompatibilityOperation::SetMovieActiveSegment),
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = record;
    loaded.cpu.gpr[5] = record + 4;
    run_test_import(
        &mut loaded,
        op(PpcQuickTimeCompatibilityOperation::GetMovieActiveSegment),
    );
    assert_eq!(loaded.memory.read_u32_be(record), Some(1200));
    assert_eq!(loaded.memory.read_u32_be(record + 4), Some(1800));

    loaded.memory.write_u64_be(record, 4).unwrap();
    loaded.memory.write_u32_be(record + 8, 1).unwrap();
    loaded.memory.write_u32_be(record + 12, 0).unwrap();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = record;
    run_test_import(
        &mut loaded,
        op(PpcQuickTimeCompatibilityOperation::SetMovieTime),
    );
    assert_eq!(
        dispatch_quicktime::quicktime_callback_time(&loaded.quicktime),
        2400
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_test_import(
        &mut loaded,
        PpcImportDispatcherTarget::QtGoToBeginningOfMovie,
    );
    assert_eq!(
        dispatch_quicktime::quicktime_callback_time(&loaded.quicktime),
        1200
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtGoToEndOfMovie);
    assert_eq!(
        dispatch_quicktime::quicktime_callback_time(&loaded.quicktime),
        3000
    );
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_active = true;
    loaded.quicktime.movie_playback_rate = -0x10000;
    let mut sound = PpcSoundState::default();
    loaded.quicktime.movie_clock_subtick = None;
    ppc_qt_service_clock(&mut loaded.quicktime, &mut sound, 0);
    ppc_qt_service_clock(&mut loaded.quicktime, &mut sound, 600_000_000);
    assert_eq!(
        dispatch_quicktime::quicktime_callback_time(&loaded.quicktime),
        1200
    );
    assert!(!loaded.quicktime.movie_started);
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_playback_rate = 0x10000;
    loaded.quicktime.movie_clock_subtick = None;
    ppc_qt_service_clock(&mut loaded.quicktime, &mut sound, 0);
    ppc_qt_service_clock(&mut loaded.quicktime, &mut sound, 600_000_000);
    assert_eq!(
        dispatch_quicktime::quicktime_callback_time(&loaded.quicktime),
        3000
    );
    assert!(!loaded.quicktime.movie_started);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 1200;
    run_test_import(
        &mut loaded,
        op(PpcQuickTimeCompatibilityOperation::SetMovieTimeScale),
    );
    assert_eq!(loaded.quicktime.movie_active_segment, Some((2400, 3600)));
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 100;
    loaded.cpu.gpr[5] = u32::MAX;
    run_test_import(
        &mut loaded,
        op(PpcQuickTimeCompatibilityOperation::SetMovieActiveSegment),
    );
    assert_eq!(loaded.quicktime.movie_error, -2014);
    assert_eq!(loaded.quicktime.movie_active_segment, Some((2400, 3600)));
    loaded.memory.write_u32_be(record + 8, 0).unwrap();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = record;
    let before = dispatch_quicktime::quicktime_callback_time(&loaded.quicktime);
    run_test_import(
        &mut loaded,
        op(PpcQuickTimeCompatibilityOperation::SetMovieTime),
    );
    assert_eq!(loaded.quicktime.movie_error, PPC_PARAM_ERR);
    assert_eq!(dispatch_quicktime::quicktime_callback_time(&loaded.quicktime), before);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = u32::MAX;
    run_test_import(
        &mut loaded,
        op(PpcQuickTimeCompatibilityOperation::SetMovieActiveSegment),
    );
    assert_eq!(loaded.quicktime.movie_active_segment, None);
    loaded.memory.write_u32_be(record + 4, 0x12345678).unwrap();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = record;
    loaded.cpu.gpr[5] = record + 4;
    run_test_import(
        &mut loaded,
        op(PpcQuickTimeCompatibilityOperation::GetMovieActiveSegment),
    );
    assert_eq!(loaded.memory.read_u32_be(record), Some(u32::MAX));
    assert_eq!(loaded.memory.read_u32_be(record + 4), Some(0x12345678));
}

#[test]
fn movie_time_follows_set_movie_time_value() {
    let pef = synthetic_pef_with_import(b"SetMovieTimeValue");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.quicktime.movie_duration = 600;
    loaded.quicktime.movie_tasks_until_done = 4;
    assert_eq!(
        dispatcher_target_for_import("QuickTimeLib", "SetMovieTimeValue"),
        PpcImportDispatcherTarget::QuickTimeCompatibility(
            PpcQuickTimeCompatibilityOperation::SetMovieTimeValue
        )
    );
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QuickTimeCompatibility(
        PpcQuickTimeCompatibilityOperation::SetMovieTimeValue,
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = 300;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.quicktime.movie_task_count, 2);
    assert!(!loaded.quicktime.movie_at_beginning);

    let record = PPC_STACK_TOP - 64;
    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QuickTimeCompatibility(
        PpcQuickTimeCompatibilityOperation::GetMovieTime,
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = record;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], 300);
    assert_eq!(loaded.memory.read_u32_be(record + 4), Some(300));
    assert_eq!(
        loaded.memory.read_u32_be(record + 8),
        Some(loaded.quicktime.movie_time_scale)
    );
}

#[test]
fn movie_color_table_is_nil_and_component_version_rejects_instances() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetComponentVersion"),
        PpcImportDispatcherTarget::SystemCompatibility(
            PpcSystemCompatibilityOperation::GetComponentVersion
        )
    );
    let pef = synthetic_pef_with_import(b"GetMovieColorTable");
    let mut loaded = load_pef_application(&pef).unwrap();
    let out = PPC_STACK_TOP - 64;
    loaded.memory.write_u32_be(out, 0xDEAD_BEEF).unwrap();
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QuickTimeCompatibility(
        PpcQuickTimeCompatibilityOperation::GetMovieColorTable,
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = out;

    let probe = loaded.run_with_hle_imports(64);

    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_NO_ERR));
    assert_eq!(loaded.memory.read_u32_be(out), Some(0));
}

#[test]
fn quicktime_mc_controller_port_round_trips() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"MCSetControllerPort");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = PPC_QT_MOVIE + 0x1_0000;
    loaded.quicktime.movie_controllers.push(PpcQuickTimeControllerRecord {
        handle: controller,
        movie: PPC_QT_MOVIE,
        rect: (0, 0, 100, 100),
        flags: 0,
        window: 0,
        origin: 0,
        action_filter: 0,
        action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
    });
    loaded.cpu.gpr[3] = controller;
    loaded.cpu.gpr[4] = 0x0204_0000;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0);

    loaded.cpu.pc = loaded.entry_pc;
    loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::QuickTimeCompatibility(
        PpcQuickTimeCompatibilityOperation::MCGetControllerPort,
    );
    loaded.cpu.gpr[3] = controller;
    loaded.run_with_hle_imports(64);
    assert_eq!(loaded.cpu.gpr[3], 0x0204_0000);
}

fn quicktime_audio_file_fixture(compressed: bool) -> Vec<u8> {
    let (channels, frames, bits, rate, samples) = if compressed {
        let mut packet = vec![0x77; 34];
        packet[..2].copy_from_slice(&0i16.to_be_bytes());
        (
            2u16,
            2u32,
            16u16,
            [0x40, 0x0e, 0xac, 0x44, 0, 0, 0, 0, 0, 0],
            packet.repeat(4),
        )
    } else {
        (
            1u16,
            8000u32,
            8u16,
            [0x40, 0x0b, 0xfa, 0, 0, 0, 0, 0, 0, 0],
            vec![0x40; 8000],
        )
    };
    let mut comm = Vec::new();
    comm.extend_from_slice(&channels.to_be_bytes());
    comm.extend_from_slice(&frames.to_be_bytes());
    comm.extend_from_slice(&bits.to_be_bytes());
    comm.extend_from_slice(&rate);
    if compressed {
        comm.extend_from_slice(b"ima4\0\0");
    }
    let mut body = if compressed {
        b"AIFC".to_vec()
    } else {
        b"AIFF".to_vec()
    };
    body.extend_from_slice(b"COMM");
    body.extend_from_slice(&(comm.len() as u32).to_be_bytes());
    body.extend_from_slice(&comm);
    body.extend_from_slice(b"SSND");
    body.extend_from_slice(&(samples.len() as u32 + 8).to_be_bytes());
    body.extend_from_slice(&[0; 8]);
    body.extend_from_slice(&samples);
    let mut file = b"FORM".to_vec();
    file.extend_from_slice(&(body.len() as u32).to_be_bytes());
    file.extend_from_slice(&body);
    file
}

#[test]
fn quicktime_imports_aiff_and_compressed_aifc_as_audio_movies() {
    for compressed in [false, true] {
        let data = quicktime_audio_file_fixture(compressed);
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            b"QuickTimeLib",
            b"OpenMovieFile",
        ))
        .unwrap();
        const SCRATCH: u32 = PPC_HEAP_BASE + 0x1000;
        loaded.memory.add_region(SCRATCH, vec![0; 128]);
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: "Music.aif".into(),
            data: data.into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"AIFF"),
            finder_flags: 0,
            dirty: false,
        });
        write_ppc_fsspec(
            &mut loaded.memory,
            SCRATCH,
            PPC_BOOT_VOLUME_REF_NUM,
            PPC_ROOT_DIR_ID,
            b"Music.aif",
        );
        loaded.cpu.gpr[3] = SCRATCH;
        loaded.cpu.gpr[4] = SCRATCH + 80;
        loaded.cpu.gpr[5] = 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QtOpenMovieFile);
        assert_eq!(loaded.cpu.gpr[3], 0);
        let file_ref = loaded.memory.read_u16_be(SCRATCH + 80).unwrap();
        loaded.cpu.gpr[3] = SCRATCH + 84;
        loaded.cpu.gpr[4] = u32::from(file_ref);
        loaded.cpu.gpr[5] = 0;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 1;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QtNewMovieFromFile);
        assert_eq!(loaded.cpu.gpr[3], 0, "compressed={compressed}");
        assert_eq!(loaded.memory.read_u32_be(SCRATCH + 84), Some(PPC_QT_MOVIE));
        let (rate, count) = if compressed {
            (44_100, 128)
        } else {
            (8000, 8000)
        };
        assert_eq!(loaded.quicktime.movie_time_scale, rate);
        assert_eq!(loaded.quicktime.movie_file_duration, count);
        assert!(loaded.quicktime.movie_video_track.is_none());
        assert_eq!(loaded.quicktime.movie_tracks.len(), 1);
        assert_eq!(
            loaded.quicktime.movie_tracks[0].media_type,
            u32::from_be_bytes(*b"soun")
        );
        loaded.cpu.gpr[3] = PPC_QT_MOVIE;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QtStartMovie);
        let playback = loaded
            .sound
            .decoded_file_playbacks
            .last()
            .expect("audio playback");
        assert_eq!(playback.samples.len(), count as usize);
        assert_eq!(playback.sample_rate_fixed, rate << 16);
        assert!(playback.samples.iter().any(|sample| *sample != 128));
        let initial_samples = playback.samples.clone();
        let midpoint = (count / 2) as u32;
        // Seek through a movie controller, using a different time scale.
        ppc_write_rect(&mut loaded.memory, SCRATCH + 100, 0, 0, 4, 4).unwrap();
        let controller = call_movie_toolbox(
            &mut loaded,
            "NewMovieController",
            &[PPC_QT_MOVIE, SCRATCH + 100, 0],
        );
        loaded
            .memory
            .write_u64_be(SCRATCH + 120, u64::from(midpoint) * 2)
            .unwrap();
        loaded.memory.write_u32_be(SCRATCH + 128, rate * 2).unwrap();
        loaded.memory.write_u32_be(SCRATCH + 132, 0).unwrap();
        assert_eq!(
            call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 12, SCRATCH + 120]),
            0
        );
        assert_eq!(
            call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
            midpoint
        );
        assert_eq!(
            loaded.sound.decoded_file_playbacks.last().unwrap().samples,
            initial_samples[midpoint as usize..]
        );
        call_movie_toolbox(&mut loaded, "SetMovieRate", &[PPC_QT_MOVIE, 0x8000]);
        assert_eq!(
            loaded
                .sound
                .decoded_file_playbacks
                .last()
                .unwrap()
                .sample_rate_fixed,
            rate << 15
        );
        call_movie_toolbox(
            &mut loaded,
            "SetMovieRate",
            &[PPC_QT_MOVIE, (-0x10000i32) as u32],
        );
        assert_eq!(
            loaded.sound.decoded_file_playbacks.last().unwrap().samples,
            initial_samples[..midpoint as usize]
                .iter()
                .rev()
                .copied()
                .collect::<Vec<_>>()
        );
        advance_quicktime_test_clock(&mut loaded, 120_000_000);
        assert_eq!(
            call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
            0
        );
        assert!(!loaded.quicktime.movie_started);
        let base = SCRATCH + 0x200;
        let port = SCRATCH + 0x400;
        loaded.memory.add_region(base, vec![0xee; 32]);
        loaded.gworlds = vec![PpcGWorldRecord {
            ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
            port,
            pixmap_handle: 0,
            pixmap: 0,
            base_addr: base,
            gdevice: 0,
            width: 4,
            height: 4,
            depth: 16,
            row_bytes: 8,
            pixels_locked: false,
            pixels_no_purge: false,
            private_gdevice: false,
        }];
        loaded.quicktime.movie_box = (0, 0, 4, 4);
        assert!(
            ppc_live_front_buffer_for_gworld(&mut loaded.memory, &loaded.gworlds, port).is_some()
        );
        assert!(!ppc_qt_draw_movie_frame(
            &mut loaded.memory,
            &loaded.gworlds,
            port,
            &mut loaded.quicktime,
            0
        ));
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, base, 32),
            Some(vec![0xee; 32])
        );
    }
}

#[test]
fn quicktime_aiff_import_preserves_resource_selection_and_rejects_bad_data() {
    let original = quicktime_audio_file_fixture(true);
    for requested in [None, Some(0), Some(-1)] {
        let mut data = original.clone();
        assert_eq!(
            ppc_qt_append_movie_resource(&mut data, &[], &[], "Music.aif", requested),
            Some(-1)
        );
        assert_eq!(data, original);
    }
    let mut data = original.clone();
    assert_eq!(
        ppc_qt_append_movie_resource(&mut data, &[], &[], "Music.aif", Some(128)),
        None
    );
    assert_eq!(data, original);
    let mut truncated = original.clone();
    truncated.pop();
    let mut unknown_codec = original.clone();
    unknown_codec[38..42].copy_from_slice(b"????");
    for mut invalid in [truncated, unknown_codec, b"FORM\0\0\0\x04AIFF".to_vec()] {
        assert_eq!(
            ppc_qt_append_movie_resource(&mut invalid, &[], &[], "Music.aif", None),
            None
        );
        assert!(ppc_qt_movie_first_audio_track(&invalid).is_none());
    }
}

fn movie_toolbox_fixture() -> PpcLoadedApp {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"QuickTimeLib",
        b"GetMovieTrackCount",
    ))
    .unwrap();
    let mut movie = test_quicktime_tkhd_movie(320, 240);
    // Supply valid tkhd duration and identity matrices; the older fixture
    // leaves these fields zero because it only probes dimensions and media.
    let headers: Vec<_> = movie
        .windows(4)
        .enumerate()
        .filter_map(|(index, kind)| (kind == b"tkhd").then_some(index + 4))
        .collect();
    for header in headers {
        movie[header + 20..header + 24].copy_from_slice(&120u32.to_be_bytes());
        for (offset, value) in [(40, 0x10000u32), (56, 0x10000), (72, 0x40000000)] {
            movie[header + offset..header + offset + 4].copy_from_slice(&value.to_be_bytes());
        }
        movie[header + 32..header + 34].copy_from_slice(&(-2i16).to_be_bytes());
        movie[header + 36..header + 38].copy_from_slice(&0x100u16.to_be_bytes());
    }
    loaded.quicktime.movie_tracks = ppc_qt_movie_tracks(&movie);
    loaded.quicktime.movie_data = movie;
    loaded.quicktime.movie_creation_time_scale = 60;
    loaded.quicktime.movie_time_scale = 60;
    loaded.quicktime.movie_duration = 120;
    loaded.quicktime.movie_natural_bounds = Some((0, 0, 240, 320));
    loaded.quicktime.movie_box = (0, 0, 240, 320);
    loaded
        .memory
        .add_region(PPC_DATA_BASE + 0x4000, vec![0; 0x400]);
    loaded
}

fn call_movie_toolbox(loaded: &mut PpcLoadedApp, symbol: &str, args: &[u32]) -> u32 {
    let target = dispatcher_target_for_import("QuickTimeLib", symbol);
    assert!(
        matches!(target, PpcImportDispatcherTarget::QuickTimeCompatibility(_)),
        "{symbol}"
    );
    loaded.cpu.gpr[3..3 + args.len()].copy_from_slice(args);
    run_test_import(loaded, target);
    loaded.cpu.gpr[3]
}

#[test]
fn quicktime_toolbox_track_metadata_scales_and_rejects_bad_indices() {
    let mut loaded = movie_toolbox_fixture();
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTrackCount", &[PPC_QT_MOVIE]),
        2
    );
    let track = call_movie_toolbox(&mut loaded, "GetMovieIndTrack", &[PPC_QT_MOVIE, 1]);
    assert_eq!(track, loaded.quicktime.movie_tracks[0].handle);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTrackDuration", &[track]),
        120
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTrackLayer", &[track]) as i16,
        -2
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTrackVolume", &[track]),
        0x100
    );
    call_movie_toolbox(&mut loaded, "SetMovieTimeScale", &[PPC_QT_MOVIE, 600]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTrackDuration", &[track]),
        1200
    );
    call_movie_toolbox(&mut loaded, "SetTrackOffset", &[track, 300]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTrackOffset", &[track]),
        300
    );
    call_movie_toolbox(&mut loaded, "SetTrackEnabled", &[track, 0]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTrackEnabled", &[track]),
        0
    );
    for index in [0, 3, u32::MAX, i32::MIN as u32] {
        assert_eq!(
            call_movie_toolbox(&mut loaded, "GetMovieIndTrack", &[PPC_QT_MOVIE, index]),
            0
        );
        assert_eq!(loaded.quicktime.movie_error, -2028);
    }
    assert_eq!(call_movie_toolbox(&mut loaded, "GetTrackDuration", &[0]), 0);
    assert_eq!(loaded.quicktime.movie_error, -2009);
}

#[test]
fn quicktime_toolbox_media_characteristics_write_boolean_output() {
    let mut loaded = movie_toolbox_fixture();
    let out = PPC_DATA_BASE + 0x4000;
    let track = loaded.quicktime.movie_tracks[1].handle;
    let handler = call_movie_toolbox(&mut loaded, "GetMediaHandler", &[track + 1]);
    for (kind, expected) in [(b"ears", 1), (b"eyes", 0)] {
        loaded.memory.write_u32_be(out, 0xa5a5a5a5).unwrap();
        assert_eq!(
            call_movie_toolbox(
                &mut loaded,
                "MediaHasCharacteristic",
                &[handler, u32::from_be_bytes(*kind), out]
            ),
            0
        );
        assert_eq!(loaded.memory.read_u8(out), Some(expected));
        assert_eq!(loaded.memory.read_u8(out + 1), Some(0xa5));
    }
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MediaSetSoundBalance",
            &[handler, (-100i32) as u32]
        ),
        0
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MediaGetSoundBalance", &[handler, out]),
        0
    );
    assert_eq!(loaded.memory.read_u16_be(out), Some((-100i16) as u16));
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MediaHasCharacteristic",
            &[handler, u32::from_be_bytes(*b"ears"), 0]
        ) as i32,
        -50
    );
}

#[test]
fn quicktime_toolbox_matrices_transform_and_invert_rectangles() {
    let mut loaded = movie_toolbox_fixture();
    let base = PPC_DATA_BASE + 0x4000;
    let (matrix, inverse, src, dst, corners) = (base, base + 40, base + 80, base + 88, base + 100);
    ppc_write_rect(&mut loaded.memory, src, 0, 0, 10, 20).unwrap();
    ppc_write_rect(&mut loaded.memory, dst, 10, 30, 30, 90).unwrap();
    call_movie_toolbox(&mut loaded, "RectMatrix", &[matrix, src, dst]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "TransformRect", &[matrix, src, corners]),
        1
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, src),
        Some((10, 30, 30, 90))
    );
    assert_eq!(loaded.memory.read_u32_be(corners), Some(30 << 16));
    assert_eq!(loaded.memory.read_u32_be(corners + 4), Some(10 << 16));
    assert_eq!(
        call_movie_toolbox(&mut loaded, "InverseMatrix", &[matrix, inverse]),
        1
    );
    call_movie_toolbox(&mut loaded, "TransformRect", &[inverse, src, 0]);
    assert_eq!(ppc_read_rect(&mut loaded.memory, src), Some((0, 0, 10, 20)));
    loaded.memory.write_bytes(matrix, &[0; 36]).unwrap();
    loaded.memory.write_bytes(inverse, &[0xa5; 36]).unwrap();
    assert_eq!(
        call_movie_toolbox(&mut loaded, "InverseMatrix", &[matrix, inverse]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(inverse), Some(0xa5a5a5a5));
}

#[test]
fn quicktime_toolbox_time_records_preserve_signed_values_and_timebase() {
    let mut loaded = movie_toolbox_fixture();
    let record = PPC_DATA_BASE + 0x4000;
    for value in [-9_000_000_001i64, -3, 3, 9_000_000_001] {
        loaded.memory.write_u64_be(record, value as u64).unwrap();
        loaded.memory.write_u32_be(record + 8, 3).unwrap();
        loaded.memory.write_u32_be(record + 12, 0x12345678).unwrap();
        call_movie_toolbox(&mut loaded, "ConvertTimeScale", &[record, 600]);
        assert_eq!(
            loaded.memory.read_u64_be(record),
            Some((value * 200) as u64)
        );
        assert_eq!(loaded.memory.read_u32_be(record + 8), Some(600));
        assert_eq!(loaded.memory.read_u32_be(record + 12), Some(0x12345678));
    }
}

#[test]
fn quicktime_toolbox_controller_visibility_attachment_and_clip_ownership() {
    let mut loaded = movie_toolbox_fixture();
    let base = PPC_DATA_BASE + 0x4000;
    ppc_write_rect(&mut loaded.memory, base, 0, 0, 240, 320).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, base, 0]);
    assert_ne!(controller, 0);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCGetVisible", &[controller]),
        1
    );
    call_movie_toolbox(&mut loaded, "MCSetVisible", &[controller, 0]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCGetVisible", &[controller]),
        0
    );
    call_movie_toolbox(&mut loaded, "MCSetControllerAttached", &[controller, 0]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCIsControllerAttached", &[controller]),
        0
    );
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
    let region = loaded.cpu.gpr[3];
    let data = loaded.memory.read_u32_be(region).unwrap();
    ppc_write_rect(&mut loaded.memory, data + 2, 10, 20, 30, 40).unwrap();
    call_movie_toolbox(&mut loaded, "MCSetClip", &[controller, region, 0]);
    ppc_write_rect(&mut loaded.memory, data + 2, 0, 0, 1, 1).unwrap();
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MCGetClip",
            &[controller, base + 40, base + 44]
        ),
        0
    );
    let copied = loaded.memory.read_u32_be(base + 40).unwrap();
    assert_ne!(copied, region);
    let copied_data = loaded.memory.read_u32_be(copied).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, copied_data + 2),
        Some((10, 20, 30, 40))
    );
    assert_eq!(loaded.memory.read_u32_be(base + 44), Some(0));
}

#[test]
fn quicktime_toolbox_sample_sizes_and_interesting_times_follow_track_tables() {
    let mut loaded = movie_toolbox_fixture();
    let base = PPC_DATA_BASE + 0x4000;
    // Exclude the audio track: the fixture has two video samples, each
    // four bytes and one second long at a movie time scale of 60.
    loaded.quicktime.movie_tracks[1].enabled = false;
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieDataSize", &[PPC_QT_MOVIE, 0, 120]),
        8
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieDataSize", &[PPC_QT_MOVIE, 60, 60]),
        4
    );
    loaded
        .memory
        .write_u32_be(base, u32::from_be_bytes(*b"vide"))
        .unwrap();
    for (flags, time, rate, expected, duration) in [
        (1, 0, 0x10000, 60i32, 60),
        (1 | 0x4000, 0, 0x10000, 0, 60),
        (1, 60, 0xffff0000, 0, 60),
        (1, 60, 0x10000, -1, 0),
    ] {
        call_movie_toolbox(
            &mut loaded,
            "GetMovieNextInterestingTime",
            &[PPC_QT_MOVIE, flags, 1, base, time, rate, base + 4, base + 8],
        );
        assert_eq!(loaded.memory.read_u32_be(base + 4), Some(expected as u32));
        assert_eq!(loaded.memory.read_u32_be(base + 8), Some(duration));
    }
}

#[test]
fn quicktime_toolbox_display_regions_preserve_gaps_between_tracks() {
    let mut loaded = movie_toolbox_fixture();
    let mut second = loaded.quicktime.movie_tracks[0];
    second.handle += 0x100;
    second.matrix[6] = 400 << 16;
    loaded.quicktime.movie_tracks.push(second);
    let region = call_movie_toolbox(&mut loaded, "GetMovieDisplayBoundsRgn", &[PPC_QT_MOVIE]);
    let storage = ppc_region_storage(&mut loaded.memory, region).unwrap();
    assert!(ppc_point_in_region_storage(&storage, 10, 10));
    assert!(!ppc_point_in_region_storage(&storage, 10, 350));
    assert!(ppc_point_in_region_storage(&storage, 10, 410));
}

#[test]
fn quicktime_toolbox_set_movie_box_updates_an_explicit_matrix() {
    let mut loaded = movie_toolbox_fixture();
    let base = PPC_DATA_BASE + 0x4000;
    call_movie_toolbox(&mut loaded, "SetIdentityMatrix", &[base]);
    loaded.memory.write_u32_be(base + 24, 10 << 16).unwrap();
    call_movie_toolbox(&mut loaded, "SetMovieMatrix", &[PPC_QT_MOVIE, base]);
    assert_eq!(loaded.quicktime.movie_box, (0, 10, 240, 330));
    ppc_write_rect(&mut loaded.memory, base + 40, 20, 30, 500, 670).unwrap();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = base + 40;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtSetMovieBox);
    assert_eq!(loaded.quicktime.movie_error, 0);
    call_movie_toolbox(&mut loaded, "GetMovieMatrix", &[PPC_QT_MOVIE, base]);
    assert_eq!(loaded.memory.read_u32_be(base), Some(2 << 16));
    assert_eq!(loaded.memory.read_u32_be(base + 16), Some(2 << 16));
    assert_eq!(loaded.memory.read_u32_be(base + 24), Some(30 << 16));
    assert_eq!(loaded.memory.read_u32_be(base + 28), Some(20 << 16));
}

#[test]
fn quicktime_toolbox_preferred_rate_does_not_change_current_playback_rate() {
    let mut loaded = movie_toolbox_fixture();
    call_movie_toolbox(
        &mut loaded,
        "SetMoviePreferredRate",
        &[PPC_QT_MOVIE, 0x20000],
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtStartMovie);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieRate", &[PPC_QT_MOVIE]),
        0x20000
    );
    call_movie_toolbox(
        &mut loaded,
        "SetMoviePreferredRate",
        &[PPC_QT_MOVIE, 0x10000],
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieRate", &[PPC_QT_MOVIE]),
        0x20000
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtStopMovie);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieRate", &[PPC_QT_MOVIE]),
        0
    );
}

#[test]
fn quicktime_toolbox_movies_task_obeys_fractional_reverse_and_stopped_rates() {
    let mut loaded = movie_toolbox_fixture();
    loaded.quicktime.movie_active = true;
    loaded.quicktime.movie_tasks_until_done = 120;
    loaded.quicktime.movie_time_scale = 600;
    loaded.quicktime.movie_duration = 120;
    let task = |loaded: &mut PpcLoadedApp| {
        advance_quicktime_test_clock(loaded, 1_000_000);
        loaded.cpu.gpr[3] = PPC_QT_MOVIE;
        run_test_import(loaded, PpcImportDispatcherTarget::QtMoviesTask);
    };
    task(&mut loaded);
    assert_eq!(loaded.quicktime.movie_task_count, 0);
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_playback_rate = 0x8000;
    task(&mut loaded);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        5
    );
    task(&mut loaded);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        10
    );
    loaded.quicktime.movie_playback_rate = 0x20000;
    task(&mut loaded);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        30
    );
    loaded.quicktime.movie_playback_rate = 0;
    task(&mut loaded);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        30
    );
    loaded.quicktime.movie_playback_rate = -0x8000;
    task(&mut loaded);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        25
    );
    for _ in 0..5 {
        task(&mut loaded);
    }
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        0
    );
    assert!(!loaded.quicktime.movie_started);
    assert!(loaded.quicktime.movie_at_beginning);
    task(&mut loaded);
    assert_eq!(loaded.quicktime.movie_task_count, 0);
}

#[test]
fn quicktime_toolbox_set_movie_rate_seeks_audio_and_preserves_preferred_rate() {
    let mut loaded = movie_toolbox_fixture();
    loaded.quicktime.movie_active = true;
    loaded.quicktime.movie_creation_time_scale = 600;
    loaded.quicktime.movie_time_scale = 600;
    loaded.quicktime.movie_duration = 600;
    loaded.quicktime.movie_tasks_until_done = 120;
    loaded.quicktime.movie_task_count = 60;
    loaded.quicktime.movie_preferred_rate = 0x8000;
    let mut data = vec![0; 12];
    data.extend_from_slice(&[0, 0, 0x40, 0, 0xC0, 0, 0x10, 0, 0x20, 0, 0x30, 0]);
    loaded.quicktime.movie_data = data;
    loaded.quicktime.movie_audio_track = Some(PpcQuickTimeAudioTrackRecord {
        media_time_scale: 6,
        media_duration: 6,
        sample_count: 6,
        first_sample_duration: 1,
        first_sample_size: 1,
        first_chunk_offset: 12,
        first_sample_data_len: 1,
        first_sample_checksum: 0,
        first_sample_preview_len: 0,
        first_sample_preview: [0; 16],
        first_samples_per_chunk: 6,
        sample_description_id: 1,
        codec: u32::from_be_bytes(*b"twos"),
        channel_count: 1,
        sample_size_bits: 16,
        sample_rate_fixed: 6 << 16,
    });
    call_movie_toolbox(&mut loaded, "SetMovieRate", &[PPC_QT_MOVIE, 0x20000]);
    assert_eq!(loaded.quicktime.movie_error, 0);
    assert_eq!(loaded.quicktime.movie_preferred_rate, 0x8000);
    assert_eq!(loaded.quicktime.movie_task_count, 60);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieRate", &[PPC_QT_MOVIE]),
        0x20000
    );
    let audio = loaded.sound.decoded_file_playbacks.last().unwrap();
    assert_eq!(audio.samples, [0x90, 0xA0, 0xB0]);
    assert_eq!(audio.sample_rate_fixed, 12 << 16);

    call_movie_toolbox(
        &mut loaded,
        "SetMovieRate",
        &[PPC_QT_MOVIE, (-0x10000i32) as u32],
    );
    let audio = loaded.sound.decoded_file_playbacks.last().unwrap();
    assert_eq!(audio.samples, [0x40, 0xC0, 0x80]);
    assert_eq!(audio.sample_rate_fixed, 6 << 16);
    call_movie_toolbox(&mut loaded, "SetMovieRate", &[PPC_QT_MOVIE, 0]);
    assert!(!loaded.quicktime.movie_started);
    assert_eq!(loaded.quicktime.movie_task_count, 60);
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        None
    );
    call_movie_toolbox(&mut loaded, "SetMovieRate", &[0, 0x10000]);
    assert_eq!(loaded.quicktime.movie_error, -2010);
    assert!(!loaded.quicktime.movie_started);
}

#[test]
fn quicktime_toolbox_clock_progress_is_independent_of_poll_frequency() {
    let state = PpcQuickTimeState {
        movie_started: true,
        movie_active: true,
        movie_duration: 6000,
        movie_creation_time_scale: 600,
        movie_time_scale: 600,
        movie_tasks_until_done: 600,
        movie_playback_rate: 0x8000,
        ..PpcQuickTimeState::default()
    };
    let mut sparse = state.clone();
    let mut frequent = state;
    let mut sound = PpcSoundState::default();
    ppc_qt_service_clock(&mut sparse, &mut sound, 0);
    ppc_qt_service_clock(&mut frequent, &mut sound, 0);
    ppc_qt_service_clock(&mut sparse, &mut sound, 60_000_000);
    for tick in 1..=1000 {
        ppc_qt_service_clock(&mut frequent, &mut sound, tick * 60_000);
    }
    assert_eq!(dispatch_quicktime::quicktime_callback_time(&sparse), 300);
    assert_eq!(dispatch_quicktime::quicktime_callback_time(&frequent), 300);
    assert_eq!(frequent.movie_task_fraction, sparse.movie_task_fraction);
    // Re-reading or temporarily regressing the clock cannot advance twice.
    ppc_qt_service_clock(&mut frequent, &mut sound, 59_000_000);
    ppc_qt_service_clock(&mut frequent, &mut sound, 60_000_000);
    assert_eq!(dispatch_quicktime::quicktime_callback_time(&frequent), 300);
    frequent.movie_playback_rate = -0x10000;
    ppc_qt_service_clock(&mut frequent, &mut sound, 90_000_000);
    assert_eq!(dispatch_quicktime::quicktime_callback_time(&frequent), 0);
    assert!(!frequent.movie_started);
    assert!(frequent.movie_at_beginning);
}

#[test]
fn quicktime_toolbox_time_queries_follow_guest_clock_without_movies_task() {
    let mut loaded = movie_toolbox_fixture();
    loaded.quicktime.movie_active = true;
    loaded.quicktime.movie_tasks_until_done = 120;
    loaded.set_tick_count(0);
    call_movie_toolbox(&mut loaded, "SetMovieRate", &[PPC_QT_MOVIE, 0x10000]);
    let baseline = loaded.quicktime.movie_clock_subtick.unwrap();
    loaded
        .callback_scheduling
        .set_current_subtick(baseline + 30_000_000);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        30
    );
    for _ in 0..4 {
        loaded.cpu.gpr[3] = PPC_QT_MOVIE;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QtMoviesTask);
    }
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        30
    );
    call_movie_toolbox(&mut loaded, "SetMovieRate", &[PPC_QT_MOVIE, 0]);
    loaded
        .callback_scheduling
        .set_current_subtick(baseline + 60_000_000);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
        30
    );
}

// Move time explicitly so service/poll frequency does not determine playback.
fn advance_quicktime_test_clock(loaded: &mut PpcLoadedApp, elapsed: u64) {
    let now = loaded
        .callback_scheduling
        .current_subtick()
        .max(u64::from(loaded.current_tick()) * crate::time_manager::SUBTICKS_PER_TICK)
        .max(loaded.quicktime.movie_clock_subtick.unwrap_or(0));
    loaded.quicktime.movie_clock_subtick.get_or_insert(now);
    loaded
        .callback_scheduling
        .set_current_subtick(now + elapsed);
}

#[test]
fn quicktime_controller_draw_handles_only_its_movie_window() {
    let (mut loaded, gworld, pixels) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = gworld;
    let rect = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(rect, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 4, 4).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 0]);
    call_movie_toolbox(&mut loaded, "MCSetControllerPort", &[controller, gworld]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDraw", &[controller, gworld + 0x100]),
        0
    );
    for offset in 0..32 {
        assert_eq!(loaded.memory.read_u8(pixels + offset), Some(0xee));
    }
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDraw", &[controller, gworld]),
        1
    );
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0));
    assert_eq!(loaded.memory.read_u16_be(pixels + 30), Some(0x7fff));

    // An update is still consumed when the movie is completely clipped.
    loaded.quicktime.movie_display_clip = Some(vec![0, 10, 0, 0, 0, 0, 0, 0, 0, 0]);
    loaded.memory.write_bytes(pixels, &[0xee; 32]).unwrap();
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDraw", &[controller, gworld]),
        1
    );
    for offset in 0..32 {
        assert_eq!(loaded.memory.read_u8(pixels + offset), Some(0xee));
    }
}

#[test]
fn quicktime_controller_with_empty_rect_keeps_movie_size_and_plays() {
    // Bad Mojo's trailer: NewMovieController(movie, {0,0,0,0},
    // mcTopLeftMovie|mcScaleMovieToFit|mcNotVisible), then mcActionPlay.
    let (mut loaded, _gworld, _pixels) = cinepak_movie_draw_fixture();
    let box_before = loaded.quicktime.movie_box;
    let rect = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(rect, vec![0; 8]);
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 0x0B]);
    assert_ne!(controller, 0);
    let height = box_before.2 - box_before.0;
    let width = box_before.3 - box_before.1;
    assert_eq!(loaded.quicktime.movie_box, (0, 0, height, width));
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 8, 0x0001_0000]),
        0
    );
    assert!(loaded.quicktime.movie_started);
}

#[test]
fn quicktime_detached_controller_bounds_do_not_resize_the_movie() {
    let (mut loaded, gworld, pixels) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = gworld;
    let rect = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(rect, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 4, 4).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 0]);
    call_movie_toolbox(&mut loaded, "MCSetControllerPort", &[controller, gworld]);
    call_movie_toolbox(&mut loaded, "MCSetControllerAttached", &[controller, 0]);
    // Changing the detached controller's bounds must leave the movie alone.
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 2, 2).unwrap();
    call_movie_toolbox(&mut loaded, "MCSetControllerBoundsRect", &[controller, rect]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDraw", &[controller, gworld]),
        1
    );
    assert_eq!(
        loaded.memory.read_u16_be(pixels + 4),
        Some(ppc_qt_rgb555_from_u8(85, 85, 85))
    );
    assert_eq!(
        loaded.memory.read_u16_be(pixels + 16),
        Some(ppc_qt_rgb555_from_u8(170, 170, 170))
    );
    assert_eq!(loaded.memory.read_u16_be(pixels + 30), Some(0x7fff));
    assert_eq!(loaded.quicktime.movie_box, (0, 0, 4, 4));
    assert_eq!(loaded.quicktime.movie_controllers[0].rect, (0, 0, 2, 2));
}

#[test]
fn quicktime_mc_set_movie_moves_pixels_and_preserves_detached_controller() {
    let (mut loaded, old_port, old_pixels) = cinepak_movie_draw_fixture();
    let port = old_port + 0x2000;
    let pixels = old_pixels + 0x8000;
    let mut world = loaded.gworlds[0].clone();
    world.port = port;
    world.base_addr = pixels;
    world.width = 8;
    world.height = 8;
    world.row_bytes = 16;
    loaded.gworlds.push(world);
    loaded.memory.add_region(pixels, vec![0xee; 128]);
    let rect = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(rect, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 4, 4).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 0]);
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MCSetMovie",
            &[controller, PPC_QT_MOVIE, port, 0x0002_0003]
        ),
        0
    );
    assert_eq!(loaded.quicktime.movie_gworld, port);
    assert_eq!(loaded.quicktime.movie_box, (2, 3, 6, 7));
    assert_eq!(loaded.quicktime.movie_controllers[0].rect, (2, 3, 6, 7));
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDraw", &[controller, port]),
        1
    );
    assert_eq!(loaded.memory.read_u16_be(pixels + 2 * 16 + 3 * 2), Some(0));
    assert_eq!(
        loaded.memory.read_u16_be(pixels + 5 * 16 + 6 * 2),
        Some(0x7fff)
    );
    for offset in 0..32 {
        assert_eq!(loaded.memory.read_u8(old_pixels + offset), Some(0xee));
    }
    // A second placement uses the same natural source coordinates.
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MCSetMovie",
            &[controller, PPC_QT_MOVIE, port, 0]
        ),
        0
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDraw", &[controller, port]),
        1
    );
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0));
    assert_eq!(
        loaded.memory.read_u16_be(pixels + 3 * 16 + 3 * 2),
        Some(0x7fff)
    );
    assert_eq!(loaded.quicktime.movie_natural_bounds, Some((0, 0, 4, 4)));

    call_movie_toolbox(&mut loaded, "MCSetControllerAttached", &[controller, 0]);
    loaded.cpu.gpr[3] = old_port;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetGWorld);
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MCSetMovie",
            &[controller, PPC_QT_MOVIE, 0, 0xfffe_fffd]
        ),
        0
    );
    assert_eq!(loaded.quicktime.movie_gworld, old_port);
    assert_eq!(loaded.quicktime.movie_box, (-2, -3, 2, 1));
    assert_eq!(loaded.quicktime.movie_controllers[0].window, port);
    assert_eq!(loaded.quicktime.movie_controllers[0].rect, (0, 0, 4, 4));
    let matrix = loaded.quicktime.movie_matrix;
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MCSetMovie",
            &[controller, PPC_QT_MOVIE, port, 0x7fff_7fff]
        ) as i32,
        -50
    );
    assert_eq!(loaded.quicktime.movie_matrix, matrix);
    assert_eq!(loaded.quicktime.movie_gworld, old_port);
    assert_eq!(loaded.quicktime.movie_box, (-2, -3, 2, 1));
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCSetMovie", &[controller, 0, 0, 0]),
        0
    );
    assert_eq!(loaded.quicktime.movie_controllers[0].movie, 0);
    assert_eq!(loaded.quicktime.movie_box, (-2, -3, 2, 1));
}

fn controller_filter_fixture(consume: bool) -> (PpcLoadedApp, u32, u32, u32, u32) {
    let (mut loaded, port, _) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = port;
    let data = PPC_DATA_BASE + 0x6000;
    let code = PPC_CODE_BASE + 0x8000;
    loaded.memory.add_region(data, vec![0; 0x1000]);
    ppc_write_rect(&mut loaded.memory, data, 0, 0, 4, 4).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, data, 0]);
    let observed = data + 0x100;
    let vector = data + 0x200;
    // Record mc, action (by value), params and the callback's TOC through refCon.
    loaded.memory.add_region(
        code,
        [
            0x90660000u32,
            0x90860004,
            0x90a60008,
            0x9046000c,
            0x38600000 | u32::from(consume),
            0x4e800020,
        ]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect(),
    );
    loaded.memory.write_u32_be(vector, code).unwrap();
    loaded.memory.write_u32_be(vector + 4, 0x11223344).unwrap();
    call_movie_toolbox(
        &mut loaded,
        "MCSetActionFilterWithRefCon",
        &[controller, vector, observed],
    );
    (loaded, controller, code, vector, observed)
}

fn call_controller_with_filter(loaded: &mut PpcLoadedApp, symbol: &str, args: &[u32]) -> u32 {
    loaded.cpu.gpr[3..3 + args.len()].copy_from_slice(args);
    run_quicktime_callback_test_import(
        loaded,
        dispatcher_target_for_import("QuickTimeLib", symbol),
    );
    loaded.cpu.gpr[3]
}

#[test]
fn quicktime_controller_filter_consumes_or_permits_play_with_guest_abi() {
    for consume in [false, true] {
        let (mut loaded, controller, _, _, observed) = controller_filter_fixture(consume);
        let sp = loaded.cpu.gpr[1];
        let rtoc = loaded.cpu.gpr[2];
        assert_eq!(
            call_controller_with_filter(&mut loaded, "MCDoAction", &[controller, 8, 0x10000]),
            0
        );
        assert_eq!(loaded.quicktime.movie_started, !consume);
        assert_eq!(loaded.memory.read_u32_be(observed), Some(controller));
        assert_eq!(loaded.memory.read_u32_be(observed + 4), Some(8));
        assert_eq!(loaded.memory.read_u32_be(observed + 8), Some(0x10000));
        assert_eq!(loaded.memory.read_u32_be(observed + 12), Some(0x11223344));
        assert_eq!(loaded.cpu.gpr[1], sp);
        assert_eq!(loaded.cpu.gpr[2], rtoc);
    }
    let (mut loaded, controller, code, _, observed) = controller_filter_fixture(true);
    // A raw code pointer uses the installer TOC, not a later caller's TOC.
    loaded.cpu.gpr[2] = 0x55667788;
    call_movie_toolbox(
        &mut loaded,
        "MCSetActionFilterWithRefCon",
        &[controller, code, observed],
    );
    loaded.cpu.gpr[2] = 0x12345678;
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCIdle", &[controller]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(observed + 4), Some(1));
    assert_eq!(loaded.memory.read_u32_be(observed + 8), Some(0));
    assert_eq!(loaded.memory.read_u32_be(observed + 12), Some(0x55667788));
    assert_eq!(loaded.cpu.gpr[2], 0x12345678);
    let port = loaded.quicktime.movie_gworld;
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCDraw", &[controller, port]),
        1
    );
    assert_eq!(loaded.memory.read_u32_be(observed + 4), Some(2));
    assert_eq!(loaded.memory.read_u32_be(observed + 8), Some(port));
    call_movie_toolbox(
        &mut loaded,
        "MCSetActionFilterWithRefCon",
        &[controller, 0, 0],
    );
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCDoAction", &[controller, 8, 0x10000]),
        0
    );
    assert!(loaded.quicktime.movie_started);
    call_movie_toolbox(
        &mut loaded,
        "MCSetActionFilterWithRefCon",
        &[controller, u32::MAX, 0],
    );
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCIdle", &[controller]) as i32,
        -50
    );
}

#[test]
fn quicktime_controller_click_filter_receives_event_and_releases_temporary_storage() {
    let (mut loaded, controller, _, vector, observed) = controller_filter_fixture(true);
    let code = PPC_CODE_BASE + 0x9000;
    // Save the temporary pointer, and copy all 16 EventRecord bytes before return.
    loaded.memory.add_region(
        code,
        [
            0x90a60000u32,
            0x80e50000,
            0x90e60004,
            0x80e50004,
            0x90e60008,
            0x80e50008,
            0x90e6000c,
            0x80e5000c,
            0x90e60010,
            0x38600001,
            0x4e800020,
        ]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect(),
    );
    loaded.memory.write_u32_be(vector, code).unwrap();
    assert_eq!(
        call_controller_with_filter(
            &mut loaded,
            "MCClick",
            &[controller, 0x02345678, 0xfffe0003, 0x12345678, 0x0201]
        ),
        1
    );
    let event = loaded.memory.read_u32_be(observed).unwrap();
    assert_ne!(event, 0);
    assert_eq!(loaded.memory.read_u16_be(observed + 4), Some(1));
    assert_eq!(loaded.memory.read_u32_be(observed + 6), Some(0x02345678));
    assert_eq!(loaded.memory.read_u32_be(observed + 10), Some(0x12345678));
    assert_eq!(loaded.memory.read_u32_be(observed + 14), Some(0xfffe0003));
    assert_eq!(loaded.memory.read_u16_be(observed + 18), Some(0x0201));
    loaded.cpu.gpr[3] = event;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPtrSize);
    assert_eq!(
        loaded.cpu.gpr[3], 0,
        "the callback's temporary event is not retained"
    );
}

#[test]
fn quicktime_controller_filter_nests_with_rate_callbacks_at_the_same_import() {
    let (mut loaded, outer, simple_code, outer_vector, observed) = controller_filter_fixture(false);
    let rect = observed - 0x100;
    let inner = call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 0]);
    let third = call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 0]);
    let inner_output = observed + 0x300;
    let third_output = observed + 0x400;
    let rate_data = observed + 0x500;
    let outer_code = PPC_CODE_BASE + 0xa000;
    let rate_code = PPC_CODE_BASE + 0xb000;
    let third_code = PPC_CODE_BASE + 0xc000;
    let inner_vector = observed + 0x700;
    let third_vector = observed + 0x710;
    let rate_vector = observed + 0x720;
    let d = |op: u32, reg: u32, base: u32, imm: i16| {
        (op << 26) | (reg << 21) | (base << 16) | u32::from(imm as u16)
    };
    let nested_code = |refcon_register, action, rate_high| {
        [
            d(37, 1, 1, -64),
            xfx_form(31, 0, 8, 339),
            d(36, 0, 1, 68),
            d(36, 31, 1, 60),
            x_form(31, refcon_register, 31, refcon_register, 444, false),
            d(32, 3, 31, 16),
            d(14, 4, 0, action),
            d(15, 5, 0, rate_high),
            d(32, 12, 31, 20),
            xfx_form(31, 12, 9, 467),
            xl_form(19, 20, 0, 528, true),
            d(36, 3, 31, 24),
            d(14, 0, 0, 99),
            d(36, 0, 31, 28),
            d(14, 3, 0, 1),
            d(32, 31, 1, 60),
            d(32, 0, 1, 68),
            xfx_form(31, 0, 8, 467),
            d(14, 1, 1, 64),
            0x4e800020,
        ]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect::<Vec<_>>()
    };
    // Outer filter -> inner controller -> rate callback -> third controller's
    // filter. All three MCDoAction calls deliberately use the same import PC.
    loaded.memory.add_region(outer_code, nested_code(6, 8, 1));
    loaded.memory.add_region(rate_code, nested_code(4, 17, 0));
    loaded.memory.add_region(
        third_code,
        [
            0x90660000u32,
            0x90860004,
            0x90a60008,
            0x38600001,
            0x4e800020,
        ]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect(),
    );
    for (vector, code) in [
        (outer_vector, outer_code),
        (inner_vector, simple_code),
        (third_vector, third_code),
        (rate_vector, rate_code),
    ] {
        loaded.memory.write_u32_be(vector, code).unwrap();
        loaded.memory.write_u32_be(vector + 4, 0x11223344).unwrap();
    }
    for (data, controller) in [(observed, inner), (rate_data, third)] {
        loaded.memory.write_u32_be(data + 16, controller).unwrap();
        loaded
            .memory
            .write_u32_be(data + 20, loaded.imports[0].trap_pc)
            .unwrap();
    }
    call_movie_toolbox(
        &mut loaded,
        "MCSetActionFilterWithRefCon",
        &[inner, inner_vector, inner_output],
    );
    call_movie_toolbox(
        &mut loaded,
        "MCSetActionFilterWithRefCon",
        &[third, third_vector, third_output],
    );
    let callback = call_movie_toolbox(&mut loaded, "NewCallBack", &[PPC_QT_MOVIE + 0x10, 2]);
    assert_ne!(callback, 0);
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "CallMeWhen",
            &[callback, rate_vector, rate_data, 0, 0, 0]
        ),
        0
    );
    let sp = loaded.cpu.gpr[1];
    let rtoc = loaded.cpu.gpr[2];
    let r31 = loaded.cpu.gpr[31];
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCDoAction", &[outer, 8, 0]),
        0
    );
    assert!(
        loaded.quicktime.movie_started,
        "outer filter consumes stop after inner play"
    );
    assert_eq!(loaded.memory.read_u32_be(inner_output), Some(inner));
    assert_eq!(loaded.memory.read_u32_be(inner_output + 4), Some(8));
    assert_eq!(loaded.memory.read_u32_be(inner_output + 8), Some(0x10000));
    assert_eq!(loaded.memory.read_u32_be(third_output), Some(third));
    assert_eq!(loaded.memory.read_u32_be(third_output + 4), Some(17));
    for data in [observed, rate_data] {
        assert_eq!(loaded.memory.read_u32_be(data + 24), Some(0));
        assert_eq!(loaded.memory.read_u32_be(data + 28), Some(99));
    }
    assert_eq!(loaded.cpu.gpr[1], sp);
    assert_eq!(loaded.cpu.gpr[2], rtoc);
    assert_eq!(loaded.cpu.gpr[31], r31);
}

#[test]
fn quicktime_controller_seek_converts_signed_wide_times_and_reports_play_rate() {
    let mut loaded = movie_toolbox_fixture();
    let data = PPC_DATA_BASE + 0x4000;
    ppc_write_rect(&mut loaded.memory, data, 0, 0, 240, 320).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, data, 0]);
    loaded.quicktime.movie_tasks_until_done = 120;
    let record = data + 32;
    let time_base = call_movie_toolbox(&mut loaded, "GetMovieTimeBase", &[PPC_QT_MOVIE]);
    for (value, scale, expected) in [(1000i64, 1000u32, 60), (-1, 60, 0), (i64::MAX, 1, 120)] {
        loaded.memory.write_u64_be(record, value as u64).unwrap();
        loaded.memory.write_u32_be(record + 8, scale).unwrap();
        loaded.memory.write_u32_be(record + 12, time_base).unwrap();
        assert_eq!(
            call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 12, record]),
            0
        );
        assert_eq!(
            call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
            expected
        );
    }
    for (scale, base) in [(0, 0), (u32::MAX, 0), (60, 123)] {
        loaded.memory.write_u32_be(record + 8, scale).unwrap();
        loaded.memory.write_u32_be(record + 12, base).unwrap();
        assert_eq!(
            call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 12, record]) as i32,
            -50
        );
        assert_eq!(
            call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]),
            120
        );
    }
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 12, 0xfffffff8]) as i32,
        -50
    );
    loaded.quicktime.movie_playback_rate = -0x8000;
    for playing in [true, false] {
        loaded.quicktime.movie_started = playing;
        assert_eq!(
            call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 42, record]),
            0
        );
        assert_eq!(
            loaded.memory.read_u32_be(record).unwrap() as i32,
            if playing { -0x8000 } else { 0 }
        );
    }
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 42, 0]) as i32,
        -50
    );
    loaded.quicktime.movie_disposed = true;
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 12, record]) as i32,
        -2010
    );
}

#[test]
fn quicktime_controller_seek_delivers_jump_without_spurious_drawing_callback() {
    let mut loaded = movie_toolbox_fixture();
    let data = PPC_DATA_BASE + 0x4000;
    let code = PPC_CODE_BASE + 0x8000;
    loaded.memory.add_region(
        code,
        [0x90640000u32, 0x4e800020]
            .into_iter()
            .flat_map(u32::to_be_bytes)
            .collect(),
    );
    loaded.memory.write_u32_be(data + 200, code).unwrap();
    loaded
        .memory
        .write_u32_be(data + 204, loaded.cpu.gpr[2])
        .unwrap();
    ppc_write_rect(&mut loaded.memory, data, 0, 0, 240, 320).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, data, 0]);
    // Flag 1 requests drawing notifications even when MoviesTask draws nothing;
    // a query or explicit seek is not a MoviesTask/drawing request at all.
    call_movie_toolbox(
        &mut loaded,
        "SetMovieDrawingCompleteProc",
        &[PPC_QT_MOVIE, 1, data + 200, data + 224],
    );
    assert!(loaded.quicktime.movie_drawing_complete.is_some());
    let base = call_movie_toolbox(&mut loaded, "GetMovieTimeBase", &[PPC_QT_MOVIE]);
    let callback = call_movie_toolbox(&mut loaded, "NewCallBack", &[base, 3]);
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "CallMeWhen",
            &[callback, data + 200, data + 220, 0, 0, 0]
        ),
        0
    );
    loaded.memory.write_u64_be(data + 32, 60).unwrap();
    loaded.memory.write_u32_be(data + 40, 60).unwrap();
    loaded.memory.write_u32_be(data + 44, base).unwrap();
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCDoAction", &[controller, 42, data + 64]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(data + 220), Some(0));
    assert_eq!(loaded.memory.read_u32_be(data + 224), Some(0));
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCDoAction", &[controller, 12, data + 32]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(data + 220), Some(callback));
    assert_eq!(loaded.memory.read_u32_be(data + 224), Some(0));
}

#[test]
fn quicktime_align_screen_rect_uses_documented_live_depth_alignment() {
    for (depth, expected_at_nine, expected_at_thirteen) in [
        (1, 16, 16),
        (2, 16, 16),
        (4, 8, 16),
        (8, 8, 12),
        (16, 10, 14),
        (32, 8, 12),
    ] {
        for (left, expected) in [(9, expected_at_nine), (13, expected_at_thirteen)] {
            let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
                b"QuickTimeLib",
                b"AlignScreenRect",
            ))
            .unwrap();
            ppc_seed_main_gworld(&mut loaded.memory);
            loaded
                .memory
                .write_u16_be(PPC_MAIN_PIXMAP + 32, depth)
                .unwrap();
            let rect = PPC_DATA_BASE + 0x3000;
            loaded.memory.add_region(rect, vec![0; 8]);
            ppc_write_rect(&mut loaded.memory, rect, 10, left, 110, left + 100).unwrap();
            loaded.cpu.gpr[3] = rect;
            loaded.cpu.gpr[4] = 0;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.handled_import_count, 1);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.pc, loaded.halt_pc);
            assert_eq!(loaded.cpu.gpr[3], rect); // void import, not an OSErr
            assert_eq!(
                ppc_read_rect(&mut loaded.memory, rect),
                Some((10, expected, 110, expected + 100))
            );
        }
    }
}

#[test]
fn quicktime_align_screen_rect_handles_negative_aligned_and_nonintersecting_rectangles() {
    let outside = ppc_main_screen_width() as i16 + 100;
    for (before, after) in [
        ((10, -7, 110, 93), (10, -8, 110, 92)),
        ((10, 8, 110, 108), (10, 8, 110, 108)),
        (
            (10, outside, 110, outside + 100),
            (10, outside, 110, outside + 100),
        ),
        ((10, 9, 10, 109), (10, 9, 10, 109)),
    ] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            b"QuickTimeLib",
            b"AlignScreenRect",
        ))
        .unwrap();
        ppc_seed_main_gworld(&mut loaded.memory);
        let rect = PPC_DATA_BASE + 0x3000;
        loaded.memory.add_region(rect, vec![0; 8]);
        ppc_write_rect(
            &mut loaded.memory,
            rect,
            before.0,
            before.1,
            before.2,
            before.3,
        )
        .unwrap();
        loaded.cpu.gpr[3] = rect;
        loaded.cpu.gpr[4] = 0;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.pc, loaded.halt_pc);
        assert_eq!(ppc_read_rect(&mut loaded.memory, rect), Some(after));
    }
}

#[test]
fn quicktime_align_screen_rect_calls_native_alignment_after_default_and_restores_linkage() {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"QuickTimeLib",
        b"AlignScreenRect",
    ))
    .unwrap();
    ppc_seed_main_gworld(&mut loaded.memory);
    let rect = PPC_DATA_BASE + 0x3000;
    let record = rect + 0x100;
    let vector = record + 0x20;
    let callback = PPC_CODE_BASE + 0x4000;
    loaded.memory.add_region(rect, vec![0; 0x200]);
    ppc_write_rect(&mut loaded.memory, rect, 10, 13, 110, 113).unwrap();
    loaded.memory.write_u32_be(record, vector).unwrap();
    loaded.memory.write_u32_be(record + 4, 5).unwrap();
    loaded.memory.write_u32_be(vector, callback).unwrap();
    loaded.memory.write_u32_be(vector + 4, 0x2345_6000).unwrap();
    let mut code = Vec::new();
    for word in [
        d_form_u(40, 5, 3, 2),           // lhz r5, 2(r3): aligned left
        x_form(31, 5, 5, 4, 266, false), // add r5, r5, r4: refcon
        d_form_u(44, 5, 3, 0),           // sth r5, 0(r3): custom top
        d_form_u(14, 3, 0, 999),         // callback's volatile return register
        BLR,
    ] {
        code.extend_from_slice(&word.to_be_bytes());
    }
    loaded.memory.add_region(callback, code);
    loaded.cpu.gpr[2] = 0x1234_5678;
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = record;
    for _ in 0..128 {
        let probe = loaded.run_with_hle_imports(5);
        assert_eq!(probe.unsupported_import_index, None);
        match probe.result {
            PpcRunResult::CycleLimit { .. } => continue,
            PpcRunResult::Halted { .. } => break,
            result => panic!("unexpected alignment callback result: {result:?}"),
        }
    }
    assert_eq!(loaded.cpu.pc, loaded.halt_pc);
    assert_eq!(loaded.cpu.gpr[2], 0x1234_5678);
    assert_eq!(loaded.cpu.gpr[3], rect);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, rect),
        Some((17, 12, 110, 112))
    );
}

#[test]
fn quicktime_align_screen_rect_rejects_invalid_callback_without_changing_rectangle() {
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"QuickTimeLib",
        b"AlignScreenRect",
    ))
    .unwrap();
    ppc_seed_main_gworld(&mut loaded.memory);
    let rect = PPC_DATA_BASE + 0x3000;
    let record = rect + 0x100;
    loaded.memory.add_region(rect, vec![0; 0x200]);
    ppc_write_rect(&mut loaded.memory, rect, 10, 13, 110, 113).unwrap();
    loaded.memory.write_u32_be(record, 0).unwrap();
    loaded.cpu.gpr[3] = rect;
    loaded.cpu.gpr[4] = record;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_ne!(loaded.cpu.pc, loaded.halt_pc);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, rect),
        Some((10, 13, 110, 113))
    );
}

#[test]
fn quicktime_mc_do_action_keys_enabled_round_trips_per_controller() {
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let pef = synthetic_pef_with_library_import(library, b"MCDoAction");
        let mut loaded = load_pef_application(&pef).unwrap();
        let first = 0x4001_3010;
        let second = first + 0x10;
        for handle in [first, second] {
            loaded
                .quicktime
                .movie_controllers
                .push(PpcQuickTimeControllerRecord {
                    handle,
                    movie: PPC_QT_MOVIE,
                    rect: (0, 0, 100, 100),
                    flags: 0,
                    window: 0,
                    origin: 0,
                    action_filter: 0,
                    action_ref_con: 0,
                    action_filter_rtoc: 0,
                    keys_enabled: false,
                    control_flags: 0,
                });
        }
        let out = PPC_DATA_BASE + 0x1800;
        loaded.memory.add_region(out, vec![0x5a; 3]);
        // A Boolean result occupies one byte, leaving adjacent memory alone.
        for (controller, action, params, expected) in [
            (first, 33, out + 1, false),
            (first, 32, 1, true),
            (first, 33, out + 1, true),
            (second, 33, out + 1, false),
            (first, 32, 0, false),
            (first, 33, out + 1, false),
        ] {
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.gpr[3] = controller;
            loaded.cpu.gpr[4] = action;
            loaded.cpu.gpr[5] = params;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
            if action == 33 {
                assert_eq!(loaded.memory.read_u8(out), Some(0x5a));
                assert_eq!(loaded.memory.read_u8(out + 1), Some(u8::from(expected)));
                assert_eq!(loaded.memory.read_u8(out + 2), Some(0x5a));
            } else {
                assert_eq!(loaded.quicktime.movie_controllers[0].keys_enabled, expected);
            }
            assert!(!loaded.quicktime.movie_controllers[1].keys_enabled);
        }
    }
}

#[test]
fn quicktime_mc_do_action_keys_enabled_rejects_invalid_controller_and_output() {
    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"MCDoAction");
    let mut loaded = load_pef_application(&pef).unwrap();
    let controller = 0x4001_3010;
    loaded
        .quicktime
        .movie_controllers
        .push(PpcQuickTimeControllerRecord {
            handle: controller,
            movie: PPC_QT_MOVIE,
            rect: (0, 0, 100, 100),
            flags: 0,
            window: 0,
            origin: 0,
            action_filter: 0,
            action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: true,
            control_flags: 0,
        });
    let out = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(out, vec![0x5a]);
    for (handle, action, params, error) in [
        (0, 32, 0, PPC_INVALID_COMPONENT_ID),
        (controller + 1, 33, out, PPC_INVALID_COMPONENT_ID),
        (controller, 33, 0, PPC_PARAM_ERR),
        (controller, 33, u32::MAX, PPC_PARAM_ERR),
    ] {
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.gpr[3] = handle;
        loaded.cpu.gpr[4] = action;
        loaded.cpu.gpr[5] = params;
        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(error));
        assert_eq!(loaded.memory.read_u8(out), Some(0x5a));
        assert!(loaded.quicktime.movie_controllers[0].keys_enabled);
    }
}

#[test]
fn quicktime_mc_do_action_control_flags_round_trip_separately_from_creation_flags() {
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let pef = synthetic_pef_with_library_import(library, b"MCDoAction");
        let mut loaded = load_pef_application(&pef).unwrap();
        let first = 0x4001_3010;
        let second = first + 0x10;
        for handle in [first, second] {
            loaded
                .quicktime
                .movie_controllers
                .push(PpcQuickTimeControllerRecord {
                    handle,
                    movie: PPC_QT_MOVIE,
                    rect: (0, 0, 100, 100),
                    flags: 0x0b,
                    window: 0,
                    origin: 0,
                    action_filter: 0,
                    action_ref_con: 0,
                    action_filter_rtoc: 0,
                    keys_enabled: false,
                    control_flags: 0,
                });
        }
        let out = PPC_DATA_BASE + 0x1800;
        loaded.memory.add_region(out, vec![0x5a; 6]);
        for (controller, action, params, expected) in [
            (first, 39, out + 1, 0),
            (first, 38, 0x0d, 0x0d),
            (first, 39, out + 1, 0x0d),
            (second, 39, out + 1, 0),
            (first, 38, 0, 0),
            (first, 39, out + 1, 0),
        ] {
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.gpr[3] = controller;
            loaded.cpu.gpr[4] = action;
            loaded.cpu.gpr[5] = params;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
            if action == 39 {
                assert_eq!(loaded.memory.read_u32_be(out + 1), Some(expected));
                assert_eq!(loaded.memory.read_u8(out), Some(0x5a));
                assert_eq!(loaded.memory.read_u8(out + 5), Some(0x5a));
            } else {
                assert_eq!(
                    loaded.quicktime.movie_controllers[0].control_flags,
                    expected
                );
            }
            assert_eq!(loaded.quicktime.movie_controllers[1].control_flags, 0);
            for record in &loaded.quicktime.movie_controllers {
                assert_eq!(record.flags, 0x0b);
                assert!(!record.keys_enabled);
            }
        }
        for (controller, action, params, error) in [
            (0, 38, 0x0d, PPC_INVALID_COMPONENT_ID),
            (first + 1, 39, out, PPC_INVALID_COMPONENT_ID),
            (first, 39, 0, PPC_PARAM_ERR),
            (first, 39, u32::MAX, PPC_PARAM_ERR),
            (first, 39, out + 3, PPC_PARAM_ERR),
        ] {
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.gpr[3] = controller;
            loaded.cpu.gpr[4] = action;
            loaded.cpu.gpr[5] = params;
            loaded.run_with_hle_imports(64);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(error));
            assert_eq!(loaded.memory.read_u8(out), Some(0x5a));
            assert_eq!(loaded.memory.read_u32_be(out + 1), Some(0));
            assert_eq!(loaded.memory.read_u8(out + 5), Some(0x5a));
            assert_eq!(loaded.quicktime.movie_controllers[0].control_flags, 0);
        }
    }
}

fn controller_volume_fixture(library: &[u8]) -> PpcLoadedApp {
    let pef = synthetic_pef_with_library_import(library, b"MCDoAction");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded
        .quicktime
        .movie_controllers
        .push(PpcQuickTimeControllerRecord {
            handle: 0x4001_3010,
            movie: PPC_QT_MOVIE,
            rect: (0, 0, 100, 100),
            flags: 0,
            window: 0,
            origin: 0,
            action_filter: 0,
            action_ref_con: 0,
            action_filter_rtoc: 0,
            keys_enabled: false,
            control_flags: 0,
        });
    loaded.sound.manager.play_file_buffer(
        PPC_QT_MOVIE,
        vec![0xa0; 64],
        crate::sound::OUTPUT_RATE << 16,
        None,
    );
    loaded
}

#[test]
fn quicktime_controller_volume_uses_short_value_and_changes_queued_audio() {
    for library in [
        b"QuickTimeLib".as_slice(),
        b"Apple;Carbon;Multimedia".as_slice(),
    ] {
        let mut loaded = controller_volume_fixture(library);
        let out = PPC_DATA_BASE + 0x1800;
        loaded.memory.add_region(out, vec![0x5a; 4]);
        for (volume, sample) in [
            (256i16, 0xa0),
            (128, 0x90),
            (0, 0x80),
            (-128, 0x80),
            (256, 0xa0),
        ] {
            // These are immediate short values, not dereferenced addresses.
            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.gpr[3] = 0x4001_3010;
            loaded.cpu.gpr[4] = 14;
            loaded.cpu.gpr[5] = volume as i32 as u32;
            let probe = loaded.run_with_hle_imports(64);
            assert_eq!(probe.unsupported_import_index, None);
            assert_eq!(loaded.cpu.gpr[3], 0);
            assert_eq!(loaded.quicktime.movie_volume, volume);
            assert_eq!(loaded.sound.manager.mix_frame(4), vec![sample; 4]);

            loaded.cpu.pc = loaded.entry_pc;
            loaded.cpu.gpr[3] = 0x4001_3010;
            loaded.cpu.gpr[4] = 15;
            loaded.cpu.gpr[5] = out + 1;
            loaded.run_with_hle_imports(64);
            assert_eq!(loaded.cpu.gpr[3], 0);
            assert_eq!(loaded.memory.read_u16_be(out + 1), Some(volume as u16));
            assert_eq!(loaded.memory.read_u8(out), Some(0x5a));
            assert_eq!(loaded.memory.read_u8(out + 3), Some(0x5a));
        }
    }
}

#[test]
fn quicktime_controller_volume_shares_movie_setting_and_checks_outputs() {
    let mut loaded = controller_volume_fixture(b"QuickTimeLib");
    let out = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(out, vec![0x5a; 4]);
    call_movie_toolbox(&mut loaded, "SetMovieVolume", &[PPC_QT_MOVIE, 128]);
    assert_eq!(loaded.sound.manager.mix_frame(4), vec![0x90; 4]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[0x4001_3010, 15, out + 1]),
        0
    );
    assert_eq!(loaded.memory.read_u16_be(out + 1), Some(128));
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[0x4001_3010, 14, 0xffff_ff80]),
        0
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetMovieVolume", &[PPC_QT_MOVIE]),
        0xff80
    );
    assert_eq!(loaded.sound.manager.mix_frame(4), vec![0x80; 4]);
    let before = loaded.memory.read_u32_be(out);
    for (handle, action, params, error) in [
        (0, 14, 0, PPC_INVALID_COMPONENT_ID),
        (0x4001_3011, 15, out, PPC_INVALID_COMPONENT_ID),
        (0x4001_3010, 15, 0, PPC_PARAM_ERR),
        (0x4001_3010, 15, u32::MAX, PPC_PARAM_ERR),
        (0x4001_3010, 15, out + 3, PPC_PARAM_ERR),
    ] {
        assert_eq!(
            call_movie_toolbox(&mut loaded, "MCDoAction", &[handle, action, params]),
            ppc_i16_result(error)
        );
        assert_eq!(loaded.memory.read_u32_be(out), before);
        assert_eq!(loaded.quicktime.movie_volume, -128);
    }
    loaded.quicktime.movie_disposed = true;
    for action in [14, 15] {
        assert_eq!(
            call_movie_toolbox(&mut loaded, "MCDoAction", &[0x4001_3010, action, out]),
            ppc_i16_result(-2010)
        );
        assert_eq!(loaded.memory.read_u32_be(out), before);
    }
}

#[test]
fn quicktime_movie_audio_start_applies_preconfigured_volume_without_altering_samples() {
    for (volume, sample) in [(256i16, 0xc0), (128, 0xa0), (0, 0x80), (-128, 0x80)] {
        let quicktime = PpcQuickTimeState {
            movie_data: quicktime_audio_file_fixture(false),
            movie_volume: volume,
            ..PpcQuickTimeState::default()
        };
        let mut sound = PpcSoundState::default();
        assert!(ppc_qt_start_movie_audio(&quicktime, &mut sound));
        assert_eq!(sound.manager.mix_frame(8), vec![sample; 8]);
        assert_eq!(sound.decoded_file_playbacks[0].samples[0], 0xc0);
    }
}

fn movie_controller_draw_fixture() -> (PpcLoadedApp, u32, u32, u32, u32) {
    let (mut loaded, window, base) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = window;
    let rect = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(rect, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 4, 4).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 8]);
    assert_ne!(controller, 0);
    (loaded, window, base, controller, rect)
}

#[test]
fn quicktime_controller_draw_renders_decoded_pixels_without_playback_or_audio() {
    let (mut loaded, window, base, controller, _) = movie_controller_draw_fixture();
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCGetControllerPort", &[controller]),
        window
    );
    let before_time = loaded.quicktime.movie_task_count;
    let before_rate = loaded.quicktime.movie_playback_rate;
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 2, window]),
        0
    );
    assert_eq!(loaded.memory.read_u16_be(base), Some(0));
    assert_eq!(
        loaded.memory.read_u16_be(base + 4),
        Some(ppc_qt_rgb555_from_u8(85, 85, 85))
    );
    assert_eq!(
        loaded.memory.read_u16_be(base + 16),
        Some(ppc_qt_rgb555_from_u8(170, 170, 170))
    );
    assert_eq!(loaded.memory.read_u16_be(base + 30), Some(0x7fff));
    assert_eq!(loaded.quicktime.movie_task_count, before_time);
    assert_eq!(loaded.quicktime.movie_playback_rate, before_rate);
    assert!(!loaded.quicktime.movie_started);
    assert!(loaded.sound.file_playbacks.is_empty());
    loaded.quicktime.movie_active = false;
    loaded.memory.write_bytes(base, &[0xee; 32]).unwrap();
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 2, window]),
        0
    );
    assert_eq!(loaded.memory.read_u16_be(base), Some(0xeeee));
}

#[test]
fn quicktime_controller_draw_uses_update_window_and_controller_bounds() {
    let (mut loaded, window, base, controller, rect) = movie_controller_draw_fixture();
    let other_window = window + 0x100;
    let other_base = base + 0x100;
    loaded.memory.add_region(other_base, vec![0xcc; 32]);
    loaded.gworlds.push(PpcGWorldRecord {
        port: other_window,
        base_addr: other_base,
        ..loaded.gworlds[0].clone()
    });
    // Update events for unrelated windows leave both surfaces unchanged.
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 2, other_window]),
        0
    );
    assert_eq!(loaded.memory.read_u16_be(base), Some(0xeeee));
    assert_eq!(loaded.memory.read_u16_be(other_base + 10), Some(0xcccc));
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MCSetMovie",
            &[controller, PPC_QT_MOVIE, other_window, 0]
        ),
        0
    );
    ppc_write_rect(&mut loaded.memory, rect, 1, 1, 3, 3).unwrap();
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "MCSetControllerBoundsRect",
            &[controller, rect]
        ),
        0
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 2, other_window]),
        0
    );
    assert_eq!(loaded.memory.read_u16_be(base), Some(0xeeee));
    assert_eq!(loaded.memory.read_u16_be(other_base), Some(0xcccc));
    assert_eq!(loaded.memory.read_u16_be(other_base + 10), Some(0));
    assert_eq!(loaded.memory.read_u16_be(other_base + 20), Some(0x7fff));
    assert_eq!(loaded.memory.read_u16_be(other_base + 30), Some(0xcccc));
    assert_eq!(loaded.quicktime.movie_gworld, other_window);
    assert_eq!(loaded.quicktime.movie_controllers[0].window, other_window);
    // A valid update entirely outside the port has no pixels to paint.
    ppc_write_rect(&mut loaded.memory, rect, 10, 10, 14, 14).unwrap();
    call_movie_toolbox(
        &mut loaded,
        "MCSetControllerBoundsRect",
        &[controller, rect],
    );
    let before = loaded.memory.read_u32_be(other_base + 10);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 2, other_window]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(other_base + 10), before);
}

#[test]
fn quicktime_controller_draw_rejects_invalid_targets_and_unsupported_media() {
    let (mut loaded, window, base, controller, _) = movie_controller_draw_fixture();
    for (handle, target, error) in [
        (0, window, PPC_INVALID_COMPONENT_ID),
        (controller + 1, window, PPC_INVALID_COMPONENT_ID),
        (controller, 0, PPC_PARAM_ERR),
        (controller, 0xdead_beef, PPC_PARAM_ERR),
    ] {
        assert_eq!(
            call_movie_toolbox(&mut loaded, "MCDoAction", &[handle, 2, target]),
            ppc_i16_result(error)
        );
        assert_eq!(loaded.memory.read_u16_be(base), Some(0xeeee));
    }
    loaded.quicktime.movie_video_samples.as_mut().unwrap().codec = u32::from_be_bytes(*b"xxxx");
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 2, window]),
        ppc_i16_result(-8961)
    );
    assert_eq!(loaded.memory.read_u16_be(base), Some(0xeeee));
    loaded.quicktime.movie_disposed = true;
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 2, window]),
        ppc_i16_result(-2010)
    );
    assert_eq!(loaded.memory.read_u16_be(base), Some(0xeeee));
}

fn described_movie_fixture(
    codec: &[u8; 4],
    custom_palette: bool,
    samples: &[Vec<u8>],
) -> PpcQuickTimeState {
    let mut file = Vec::new();
    push_quicktime_atom(&mut file, b"mdat", &samples.concat());
    let mut description = vec![0; 86];
    description[4..8].copy_from_slice(codec);
    description[14..16].copy_from_slice(&1u16.to_be_bytes());
    description[32..34].copy_from_slice(&8u16.to_be_bytes());
    description[34..36].copy_from_slice(&4u16.to_be_bytes());
    description[82..84].copy_from_slice(&8u16.to_be_bytes());
    description[84..86].copy_from_slice(&(if custom_palette { 0u16 } else { 8 }).to_be_bytes());
    if custom_palette {
        description.extend_from_slice(&(-1i32).to_be_bytes());
        description.extend_from_slice(&0u16.to_be_bytes());
        description.extend_from_slice(&3u16.to_be_bytes());
        for (index, color) in [[0u16, 0, 0], [65535, 0, 0], [0, 65535, 0], [0, 0, 65535]]
            .into_iter()
            .enumerate()
        {
            description.extend_from_slice(&(index as u16).to_be_bytes());
            for component in color {
                description.extend_from_slice(&component.to_be_bytes());
            }
        }
    }
    let description_size = description.len() as u32;
    description[..4].copy_from_slice(&description_size.to_be_bytes());
    let count = samples.len() as u32;
    let words = |values: &[u32]| {
        values
            .iter()
            .flat_map(|value| value.to_be_bytes())
            .collect::<Vec<_>>()
    };
    let mut stsd = words(&[0, 1]);
    stsd.extend_from_slice(&description);
    let mut stsz = words(&[0, 0, count]);
    for sample in samples {
        stsz.extend_from_slice(&(sample.len() as u32).to_be_bytes());
    }
    let mut stbl = Vec::new();
    push_quicktime_atom(&mut stbl, b"stsd", &stsd);
    push_quicktime_atom(&mut stbl, b"stts", &words(&[0, 1, count, 1]));
    push_quicktime_atom(&mut stbl, b"stsc", &words(&[0, 1, 1, count, 1]));
    push_quicktime_atom(&mut stbl, b"stsz", &stsz);
    push_quicktime_atom(&mut stbl, b"stco", &words(&[0, 1, 8]));
    let mut minf = Vec::new();
    push_quicktime_atom(&mut minf, b"stbl", &stbl);
    let mut mdhd = vec![0; 24];
    mdhd[12..16].copy_from_slice(&1u32.to_be_bytes());
    mdhd[16..20].copy_from_slice(&count.to_be_bytes());
    let mut hdlr = vec![0; 24];
    hdlr[4..8].copy_from_slice(b"mhlr");
    hdlr[8..12].copy_from_slice(b"vide");
    let mut mdia = Vec::new();
    push_quicktime_atom(&mut mdia, b"mdhd", &mdhd);
    push_quicktime_atom(&mut mdia, b"hdlr", &hdlr);
    push_quicktime_atom(&mut mdia, b"minf", &minf);
    let mut tkhd = vec![0; 84];
    tkhd[3] = 1;
    tkhd[12..16].copy_from_slice(&1u32.to_be_bytes());
    tkhd[76..80].copy_from_slice(&(8u32 << 16).to_be_bytes());
    tkhd[80..84].copy_from_slice(&(4u32 << 16).to_be_bytes());
    let mut trak = Vec::new();
    push_quicktime_atom(&mut trak, b"tkhd", &tkhd);
    push_quicktime_atom(&mut trak, b"mdia", &mdia);
    let mut mvhd = vec![0; 100];
    mvhd[12..16].copy_from_slice(&1u32.to_be_bytes());
    mvhd[16..20].copy_from_slice(&count.to_be_bytes());
    mvhd[20..24].copy_from_slice(&65536u32.to_be_bytes());
    mvhd[24..26].copy_from_slice(&256u16.to_be_bytes());
    let mut moov = Vec::new();
    push_quicktime_atom(&mut moov, b"mvhd", &mvhd);
    push_quicktime_atom(&mut moov, b"trak", &trak);
    push_quicktime_atom(&mut file, b"moov", &moov);
    let tracks = ppc_qt_movie_tracks(&file);
    assert_eq!(tracks.len(), 1);
    let video = ppc_qt_movie_first_video_track(&file).unwrap();
    let video_samples = ppc_qt_movie_video_samples(&file).unwrap();
    assert_eq!(video_samples.samples.len(), samples.len());
    PpcQuickTimeState {
        movie_data: file,
        movie_file_tracks: tracks.clone(),
        movie_tracks: tracks,
        movie_video_track: Some(video),
        movie_video_samples: Some(video_samples),
        movie_tasks_until_done: count,
        movie_time_scale: 1,
        movie_duration: u64::from(count),
        movie_box: (0, 0, 4, 8),
        ..PpcQuickTimeState::default()
    }
}

fn described_frame_rgb(frame: &PpcQuickTimeDecodedVideoFrame, x: usize, y: usize) -> [u8; 3] {
    let offset = (y * frame.width + x) * 3;
    frame.rgb[offset..offset + 3].try_into().unwrap()
}

#[test]
fn quicktime_smc_movie_frames_preserve_delta_pixels_and_seek_backwards() {
    let samples = vec![
        vec![0, 0, 0, 8, 0x60, 1, 0x60, 2],
        vec![0, 0, 0, 7, 0x00, 0x60, 3],
        vec![0, 0, 0, 7, 0x60, 2, 0x00],
    ];
    let mut movie = described_movie_fixture(b"smc ", true, &samples);
    for (time, left, right) in [
        (0, [255, 0, 0], [0, 255, 0]),
        (1, [255, 0, 0], [0, 0, 255]),
        (2, [0, 255, 0], [0, 0, 255]),
        (0, [255, 0, 0], [0, 255, 0]),
    ] {
        movie.movie_task_count = time;
        let frame = ppc_qt_decode_current_movie_video_frame(&mut movie).unwrap();
        assert_eq!((frame.width, frame.height), (8, 4));
        assert_eq!(described_frame_rgb(&frame, 0, 0), left);
        assert_eq!(described_frame_rgb(&frame, 7, 3), right);
        assert_eq!(
            movie
                .movie_video_decode_cache
                .as_ref()
                .unwrap()
                .sample_index,
            time as usize
        );
        let cache = movie.movie_video_decode_cache.clone();
        assert_eq!(
            ppc_qt_decode_current_movie_video_frame(&mut movie)
                .unwrap()
                .rgb,
            frame.rgb
        );
        assert_eq!(movie.movie_video_decode_cache, cache);
    }
    let mut cpu = PpcCpu::new();
    cpu.gpr[3] = PPC_QT_MOVIE;
    let mut sound = PpcSoundState::default();
    assert_eq!(
        ppc_qt_go_to_beginning_of_movie(&mut cpu, &mut movie, &mut sound),
        0
    );
    assert!(movie.movie_video_decode_cache.is_none());
}

#[test]
fn quicktime_smc_standard_palette_and_bad_delta_preserve_valid_cache() {
    let mut movie = described_movie_fixture(
        b"smc ",
        false,
        &[
            vec![0, 0, 0, 8, 0x60, 0, 0x60, 255],
            vec![0, 0, 0, 7, 0xf0, 0, 0],
        ],
    );
    let first = ppc_qt_decode_current_movie_video_frame(&mut movie).unwrap();
    assert_eq!(described_frame_rgb(&first, 0, 0), [255; 3]);
    assert_eq!(described_frame_rgb(&first, 7, 3), [0; 3]);
    let cache = movie.movie_video_decode_cache.clone();
    movie.movie_task_count = 1;
    assert!(ppc_qt_decode_current_movie_video_frame(&mut movie).is_none());
    assert_eq!(movie.movie_video_decode_cache, cache);
    movie.movie_task_count = 0;
    assert_eq!(
        ppc_qt_decode_current_movie_video_frame(&mut movie)
            .unwrap()
            .rgb,
        first.rgb
    );
}

fn described_animation_sample(start: u16, lines: u16, body: &[u8]) -> Vec<u8> {
    let mut bytes = ((14 + body.len()) as u32).to_be_bytes().to_vec();
    for word in [8u16, start, 0, lines, 0] {
        bytes.extend_from_slice(&word.to_be_bytes());
    }
    bytes.extend_from_slice(body);
    bytes
}

#[test]
fn quicktime_animation_movie_delta_updates_only_its_scanline_band() {
    let row = [1, 2, 1, 1, 1, 1, 2, 2, 2, 2, 255];
    let first = described_animation_sample(0, 4, &row.repeat(4));
    let delta = described_animation_sample(1, 1, &[2, 1, 3, 3, 3, 3, 255]);
    let mut movie = described_movie_fixture(b"rle ", true, &[first, delta]);
    movie.movie_task_count = 1; // Decode an uncached delta by replaying its predecessor.
    let frame = ppc_qt_decode_current_movie_video_frame(&mut movie).unwrap();
    assert_eq!(described_frame_rgb(&frame, 0, 1), [255, 0, 0]);
    assert_eq!(described_frame_rgb(&frame, 4, 1), [0, 0, 255]);
    assert_eq!(described_frame_rgb(&frame, 4, 0), [0, 255, 0]);
    assert_eq!(described_frame_rgb(&frame, 4, 3), [0, 255, 0]);
    movie.movie_task_count = 0;
    let frame = ppc_qt_decode_current_movie_video_frame(&mut movie).unwrap();
    assert_eq!(described_frame_rgb(&frame, 4, 1), [0, 255, 0]);
}

#[test]
fn quicktime_animation_movie_decodes_24_bit_direct_colour_frames() {
    // Bad Mojo's TRAILER.MOV is 24-bit Animation; an 8-bit-only decoder left
    // the movie undecoded and MoviesTask painted an invented gradient.
    let row = [1, (-8i8) as u8, 0x12, 0x34, 0x56, 255];
    let first = described_animation_sample(0, 4, &row.repeat(4));
    let delta = described_animation_sample(2, 1, &[3, 1, 0xFF, 0, 0x80, 255]);
    let unchanged = vec![0, 0, 0, 7, 0, 0, 0]; // header-only "no change" sample
    let mut movie = described_movie_fixture(b"rle ", false, &[first, delta, unchanged]);
    let codec = movie
        .movie_data
        .windows(4)
        .position(|window| window == b"rle ")
        .unwrap();
    movie.movie_data[codec + 78..codec + 80].copy_from_slice(&24u16.to_be_bytes());
    movie.movie_data[codec + 80..codec + 82].copy_from_slice(&(-1i16).to_be_bytes());
    let frame = ppc_qt_decode_current_movie_video_frame(&mut movie).unwrap();
    assert_eq!((frame.width, frame.height), (8, 4));
    assert_eq!(described_frame_rgb(&frame, 7, 3), [0x12, 0x34, 0x56]);
    movie.movie_task_count = 1;
    let frame = ppc_qt_decode_current_movie_video_frame(&mut movie).unwrap();
    assert_eq!(described_frame_rgb(&frame, 2, 2), [0xFF, 0, 0x80]);
    assert_eq!(described_frame_rgb(&frame, 1, 2), [0x12, 0x34, 0x56]);
    assert_eq!(described_frame_rgb(&frame, 2, 1), [0x12, 0x34, 0x56]);
    movie.movie_task_count = 2;
    let frame = ppc_qt_decode_current_movie_video_frame(&mut movie).unwrap();
    assert_eq!(described_frame_rgb(&frame, 2, 2), [0xFF, 0, 0x80]);
}

#[test]
fn quicktime_described_video_rejects_invalid_description_and_sample_bounds() {
    let samples = [vec![0, 0, 0, 8, 0x60, 1, 0x60, 2]];
    for mutation in [0, 1, 2, 3] {
        let mut movie = described_movie_fixture(b"smc ", true, &samples);
        let entry = movie
            .movie_data
            .windows(4)
            .position(|bytes| bytes == b"stsd")
            .unwrap()
            + 12;
        match mutation {
            0 => movie.movie_data[entry + 32..entry + 34].copy_from_slice(&0u16.to_be_bytes()),
            1 => {
                movie.movie_data[entry + 92..entry + 94].copy_from_slice(&255u16.to_be_bytes())
            }
            2 => {
                movie.movie_data[entry + 82..entry + 84].copy_from_slice(&16u16.to_be_bytes())
            }
            3 => movie.movie_video_samples.as_mut().unwrap().samples[0].offset = u64::MAX,
            _ => unreachable!(),
        }
        assert!(ppc_qt_decode_current_movie_video_frame(&mut movie).is_none());
        assert!(movie.movie_video_decode_cache.is_none());
    }
}

#[test]
fn quicktime_idle_skips_unchanged_frames_but_explicit_update_repaints_damage() {
    let (mut loaded, window, pixels) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = window;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    assert_eq!(
        ppc_qt_movies_task(
            &mut loaded.cpu,
            &mut loaded.memory,
            &loaded.gworlds,
            window,
            &mut loaded.quicktime,
            &mut loaded.sound
        ),
        (0, true)
    );
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0));
    let time = (
        loaded.quicktime.movie_task_count,
        loaded.quicktime.movie_task_fraction,
    );
    loaded.memory.write_bytes(pixels, &[0xee; 32]).unwrap();
    assert_eq!(
        ppc_qt_movies_task(
            &mut loaded.cpu,
            &mut loaded.memory,
            &loaded.gworlds,
            window,
            &mut loaded.quicktime,
            &mut loaded.sound
        ),
        (0, false)
    );
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0xeeee));
    call_movie_toolbox(&mut loaded, "UpdateMovie", &[PPC_QT_MOVIE]);
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0));
    assert_eq!(
        (
            loaded.quicktime.movie_task_count,
            loaded.quicktime.movie_task_fraction
        ),
        time
    );
    assert!(!loaded.quicktime.movie_started);
    assert!(loaded.sound.file_playbacks.is_empty());
}

#[test]
fn quicktime_idle_redraws_new_samples_and_changed_geometry_without_advancing_time() {
    let (mut loaded, window, pixels) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = window;
    let samples = loaded.quicktime.movie_video_samples.as_mut().unwrap();
    samples.media_duration = 2;
    samples.sample_count = 2;
    let mut second = samples.samples[0];
    second.media_start_time = 1;
    samples.samples.push(second);
    loaded.quicktime.movie_tasks_until_done = 2;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    assert_eq!(
        ppc_qt_movies_task(
            &mut loaded.cpu,
            &mut loaded.memory,
            &loaded.gworlds,
            window,
            &mut loaded.quicktime,
            &mut loaded.sound
        ),
        (0, true)
    );
    loaded.memory.write_bytes(pixels, &[0xee; 32]).unwrap();
    loaded.quicktime.movie_task_count = 1;
    assert_eq!(
        ppc_qt_movies_task(
            &mut loaded.cpu,
            &mut loaded.memory,
            &loaded.gworlds,
            window,
            &mut loaded.quicktime,
            &mut loaded.sound
        ),
        (0, true)
    );
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0));
    assert_eq!(loaded.quicktime.movie_task_count, 1);
    assert_eq!(
        loaded
            .quicktime
            .movie_video_decode_cache
            .as_ref()
            .unwrap()
            .sample_index,
        1
    );
    loaded.memory.write_bytes(pixels, &[0xee; 32]).unwrap();
    let rect = PPC_DATA_BASE + 0x6000;
    loaded.memory.add_region(rect, vec![0; 8]);
    ppc_write_rect(&mut loaded.memory, rect, 1, 1, 3, 3).unwrap();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = rect;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtSetMovieBox);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    assert_eq!(
        ppc_qt_movies_task(
            &mut loaded.cpu,
            &mut loaded.memory,
            &loaded.gworlds,
            window,
            &mut loaded.quicktime,
            &mut loaded.sound
        ),
        (0, true)
    );
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0xeeee));
    assert_eq!(loaded.memory.read_u16_be(pixels + 10), Some(0));
    assert_eq!(loaded.memory.read_u16_be(pixels + 20), Some(0x7fff));
    assert_eq!(loaded.quicktime.movie_task_count, 1);
}

#[test]
fn quicktime_idle_palette_seed_changes_and_explicit_updates_use_fresh_colour_matches() {
    let (mut loaded, window, base) = cinepak_movie_draw_fixture();
    let pixmap = base + 0x1000;
    let handle = pixmap + 0x100;
    let pixels = pixmap + 0x200;
    let table_handle = pixmap + 0x300;
    let table = table_handle + 4;
    loaded.memory.add_region(window, vec![0; 64]);
    loaded.memory.add_region(pixmap, vec![0; 0x400]);
    loaded.memory.write_u16_be(window + 6, 0xc000).unwrap();
    loaded.memory.write_u32_be(window + 2, handle).unwrap();
    loaded.memory.write_u32_be(handle, pixmap).unwrap();
    loaded.memory.write_u32_be(pixmap, pixels).unwrap();
    loaded.memory.write_u16_be(pixmap + 4, 0x8004).unwrap();
    loaded.memory.write_u16_be(pixmap + 32, 8).unwrap();
    ppc_write_rect(&mut loaded.memory, pixmap + 6, 0, 0, 4, 4).unwrap();
    loaded
        .memory
        .write_u32_be(pixmap + 42, table_handle)
        .unwrap();
    loaded.memory.write_u32_be(table_handle, table).unwrap();
    loaded.memory.write_u16_be(table + 6, 7).unwrap();
    for index in 0..8u32 {
        loaded
            .memory
            .write_u16_be(table + 8 + index * 8, index as u16)
            .unwrap();
    }
    let set_white = |loaded: &mut PpcLoadedApp, index: u32| {
        for slot in 0..8u32 {
            for component in [2, 4, 6] {
                loaded
                    .memory
                    .write_u16_be(
                        table + 8 + slot * 8 + component,
                        if slot == index { 65535 } else { 0 },
                    )
                    .unwrap();
            }
        }
    };
    loaded.quicktime.movie_gworld = window;
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    set_white(&mut loaded, 7);
    loaded.memory.write_u32_be(table, 1).unwrap();
    assert_eq!(
        ppc_qt_movies_task(
            &mut loaded.cpu,
            &mut loaded.memory,
            &loaded.gworlds,
            window,
            &mut loaded.quicktime,
            &mut loaded.sound
        ),
        (0, true)
    );
    assert_eq!(loaded.memory.read_u8(pixels + 15), Some(7));
    set_white(&mut loaded, 3);
    loaded.memory.write_u32_be(table, 2).unwrap();
    assert_eq!(
        ppc_qt_movies_task(
            &mut loaded.cpu,
            &mut loaded.memory,
            &loaded.gworlds,
            window,
            &mut loaded.quicktime,
            &mut loaded.sound
        ),
        (0, true)
    );
    assert_eq!(loaded.memory.read_u8(pixels + 15), Some(3));
    set_white(&mut loaded, 6); // Explicit updates also handle direct table edits.
    call_movie_toolbox(&mut loaded, "UpdateMovie", &[PPC_QT_MOVIE]);
    assert_eq!(loaded.memory.read_u8(pixels + 15), Some(6));
}

#[test]
fn quicktime_idle_drawing_callbacks_distinguish_changed_and_always_modes() {
    let (mut loaded, window, _) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = window;
    let data = PPC_DATA_BASE + 0x6000;
    let code = PPC_CODE_BASE + 0x8000;
    loaded.memory.add_region(data, vec![0; 64]);
    loaded.memory.add_region(
        code,
        [
            0x80a40000u32,
            0x38a50001,
            0x90a40000,
            0x38600000,
            0x4e800020,
        ]
        .into_iter()
        .flat_map(u32::to_be_bytes)
        .collect(),
    );
    loaded.memory.write_u32_be(data, code).unwrap();
    loaded
        .memory
        .write_u32_be(data + 4, loaded.cpu.gpr[2])
        .unwrap();
    ppc_write_rect(&mut loaded.memory, data + 16, 0, 0, 4, 4).unwrap();
    let controller = call_movie_toolbox(
        &mut loaded,
        "NewMovieController",
        &[PPC_QT_MOVIE, data + 16, 8],
    );
    call_movie_toolbox(
        &mut loaded,
        "SetMovieDrawingCompleteProc",
        &[PPC_QT_MOVIE, 0, data, data + 8],
    );
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCIdle", &[controller]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(data + 8), Some(1));
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCDoAction", &[controller, 1, 0]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(data + 8), Some(1));
    call_movie_toolbox(
        &mut loaded,
        "SetMovieDrawingCompleteProc",
        &[PPC_QT_MOVIE, 1, data, data + 8],
    );
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCIdle", &[controller]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(data + 8), Some(2));
    assert_eq!(
        call_controller_with_filter(&mut loaded, "MCDoAction", &[controller, 1, 0]),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(data + 8), Some(3));
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_quicktime_callback_test_import(&mut loaded, PpcImportDispatcherTarget::QtMoviesTask);
    assert_eq!(loaded.memory.read_u32_be(data + 8), Some(4));
}

#[test]
fn quicktime_open_file_and_failed_creation_preserve_the_playing_movie() {
    fn call(loaded: &mut PpcLoadedApp, symbol: &str, args: &[u32]) -> u32 {
        loaded.cpu.gpr[3..11].fill(0);
        loaded.cpu.gpr[3..3 + args.len()].copy_from_slice(args);
        run_test_import(loaded, dispatcher_target_for_import("QuickTimeLib", symbol));
        loaded.cpu.gpr[3]
    }

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"OpenMovieFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let spec = scratch;
    let ref_out = scratch + 80;
    let movie_out = scratch + 84;
    let res_id = scratch + 88;
    loaded.memory.add_region(scratch, vec![0; 128]);
    let first = described_movie_fixture(
        b"smc ",
        true,
        &[
            vec![0, 0, 0, 8, 0x60, 1, 0x60, 2],
            vec![0, 0, 0, 7, 0x00, 0x60, 3],
        ],
    );
    let mut second = described_movie_fixture(b"smc ", true, &[vec![0, 0, 0, 6, 0x61, 2]]);
    let tkhd = second
        .movie_data
        .windows(4)
        .position(|bytes| bytes == b"tkhd")
        .unwrap()
        + 4;
    second.movie_data[tkhd + 76..tkhd + 80].copy_from_slice(&(16u32 << 16).to_be_bytes());
    second.movie_data[tkhd + 80..tkhd + 84].copy_from_slice(&(8u32 << 16).to_be_bytes());
    for (path, data) in [
        ("First.mov", &first.movie_data),
        ("Second.mov", &second.movie_data),
    ] {
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: path.to_string(),
            data: data.clone().into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"MooV"),
            finder_flags: 0,
            dirty: false,
        });
    }
    write_ppc_fsspec(
        &mut loaded.memory,
        spec,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"First.mov",
    );
    assert_eq!(call(&mut loaded, "OpenMovieFile", &[spec, ref_out]), 0);
    let file_ref = u32::from(loaded.memory.read_u16_be(ref_out).unwrap());
    loaded.memory.write_u16_be(res_id, 0xffff).unwrap();
    assert_eq!(
        call(
            &mut loaded,
            "NewMovieFromFile",
            &[movie_out, file_ref, res_id, 0, 1, 0]
        ),
        0
    );
    assert_eq!(loaded.memory.read_u32_be(movie_out), Some(PPC_QT_MOVIE));
    assert_eq!(loaded.quicktime.movie_data, first.movie_data);
    loaded.quicktime.movie_started = true;
    loaded.quicktime.movie_task_count = 60;
    let frame = ppc_qt_decode_current_movie_video_frame(&mut loaded.quicktime).unwrap();
    assert_eq!(described_frame_rgb(&frame, 0, 0), [255, 0, 0]);
    assert_eq!(described_frame_rgb(&frame, 4, 0), [0, 0, 255]);
    let tracks = loaded.quicktime.movie_tracks.clone();
    let cache = loaded.quicktime.movie_video_decode_cache.clone();
    loaded.sound.manager.play_file_buffer(
        PPC_QT_MOVIE,
        vec![0x20; 8],
        crate::sound::OUTPUT_RATE << 16,
        None,
    );

    write_ppc_fsspec(
        &mut loaded.memory,
        spec,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"Second.mov",
    );
    assert_eq!(call(&mut loaded, "OpenMovieFile", &[spec, ref_out]), 0);
    assert_eq!(loaded.quicktime.movie_file_data, second.movie_data);
    assert_eq!(loaded.quicktime.movie_file_bounds, Some((0, 0, 8, 16)));
    assert_eq!(loaded.quicktime.movie_natural_bounds, Some((0, 0, 4, 8)));
    call(&mut loaded, "GetMovieMatrix", &[PPC_QT_MOVIE, scratch + 92]);
    let matrix = (0..9)
        .map(|index| loaded.memory.read_u32_be(scratch + 92 + index * 4).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(matrix, vec![0x10000, 0, 0, 0, 0x10000, 0, 0, 0, 0x40000000]);
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[PPC_QT_MOVIE]), 2);
    assert_eq!(call(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]), 1);
    assert_eq!(loaded.quicktime.movie_tracks, tracks);
    assert_eq!(loaded.quicktime.movie_video_decode_cache, cache);
    assert_eq!(loaded.quicktime.movie_data, first.movie_data);
    let frame = ppc_qt_decode_current_movie_video_frame(&mut loaded.quicktime).unwrap();
    assert_eq!(described_frame_rgb(&frame, 0, 0), [255, 0, 0]);
    assert_eq!(described_frame_rgb(&frame, 4, 0), [0, 0, 255]);

    // Requesting a missing movie resource must not quiet or reset the old Movie.
    loaded.memory.write_u16_be(res_id, 123).unwrap();
    assert_eq!(
        call(
            &mut loaded,
            "NewMovieFromFile",
            &[movie_out, file_ref, res_id, 0, 1, 0]
        ),
        ppc_i16_result(PPC_RES_NOT_FOUND_ERR)
    );
    assert_eq!(loaded.memory.read_u32_be(movie_out), Some(0));
    assert!(loaded.quicktime.movie_started);
    assert_eq!(loaded.quicktime.movie_task_count, 60);
    assert_eq!(loaded.quicktime.movie_data, first.movie_data);
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        Some(false)
    );
    assert_eq!(loaded.sound.manager.mix_frame_stereo(1), vec![0x20, 0x20]);

    assert_eq!(call(&mut loaded, "CloseMovieFile", &[file_ref]), 0);
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[PPC_QT_MOVIE]), 2);
    assert_eq!(loaded.quicktime.movie_ref_num, file_ref as i16);
    let frame = ppc_qt_decode_current_movie_video_frame(&mut loaded.quicktime).unwrap();
    assert_eq!(described_frame_rgb(&frame, 4, 0), [0, 0, 255]);

    // Successful creation allocates a distinct movie handle for the second file
    // while keeping the first movie intact.
    assert_eq!(call(&mut loaded, "OpenMovieFile", &[spec, ref_out]), 0);
    let second_file_ref = u32::from(loaded.memory.read_u16_be(ref_out).unwrap());
    loaded.memory.write_u16_be(res_id, 0xffff).unwrap();
    assert_eq!(
        call(
            &mut loaded,
            "NewMovieFromFile",
            &[movie_out, second_file_ref, res_id, 0, 1, 0]
        ),
        0
    );
    let second_movie = loaded.memory.read_u32_be(movie_out).unwrap();
    assert_ne!(second_movie, 0);
    assert_ne!(second_movie, PPC_QT_MOVIE);
    assert_eq!(loaded.quicktime.movie_data, second.movie_data);
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[second_movie]), 1);
    assert!(!loaded.quicktime.movie_started);
    assert_eq!(loaded.quicktime.movie_task_count, 0);
    let frame = ppc_qt_decode_current_movie_video_frame(&mut loaded.quicktime).unwrap();
    assert_eq!(described_frame_rgb(&frame, 0, 0), [0, 255, 0]);
    assert_eq!(described_frame_rgb(&frame, 4, 0), [0, 255, 0]);
    // The first movie remains alive, playing, and keeps its own duration and audio.
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[PPC_QT_MOVIE]), 2);
    assert!(loaded.quicktime.movie_started);
    assert_eq!(
        loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
        Some(false)
    );
}

#[test]
fn quicktime_multiple_concurrent_movies_preserve_independent_video_time_bases_and_disposal() {
    fn call(loaded: &mut PpcLoadedApp, symbol: &str, args: &[u32]) -> u32 {
        loaded.cpu.gpr[3..11].fill(0);
        loaded.cpu.gpr[3..3 + args.len()].copy_from_slice(args);
        run_test_import(loaded, dispatcher_target_for_import("QuickTimeLib", symbol));
        loaded.cpu.gpr[3]
    }

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"OpenMovieFile");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let spec1 = scratch;
    let spec2 = scratch + 80;
    let ref_out = scratch + 160;
    let movie_out = scratch + 164;
    let res_id = scratch + 168;
    loaded.memory.add_region(scratch, vec![0; 256]);
    let first = described_movie_fixture(
        b"smc ",
        true,
        &[
            vec![0, 0, 0, 8, 0x60, 1, 0x60, 2],
            vec![0, 0, 0, 7, 0x00, 0x60, 3],
        ],
    );
    let second = described_movie_fixture(b"smc ", true, &[vec![0, 0, 0, 6, 0x61, 2]]);
    for (path, data) in [
        ("World.mov", &first.movie_data),
        ("Spots.mov", &second.movie_data),
    ] {
        loaded.push_test_vfs_file(PpcVfsFileRecord {
            path: path.to_string(),
            data: data.clone().into(),
            creator: 0,
            file_type: u32::from_be_bytes(*b"MooV"),
            finder_flags: 0,
            dirty: false,
        });
    }
    write_ppc_fsspec(
        &mut loaded.memory,
        spec1,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"World.mov",
    );
    write_ppc_fsspec(
        &mut loaded.memory,
        spec2,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"Spots.mov",
    );

    // Open both files concurrently; each gets a distinct refNum.
    assert_eq!(call(&mut loaded, "OpenMovieFile", &[spec1, ref_out]), 0);
    let ref1 = u32::from(loaded.memory.read_u16_be(ref_out).unwrap());
    assert_eq!(call(&mut loaded, "OpenMovieFile", &[spec2, ref_out]), 0);
    let ref2 = u32::from(loaded.memory.read_u16_be(ref_out).unwrap());
    assert_ne!(ref1, ref2);

    // Create both movies concurrently; each gets a distinct handle and time base.
    loaded.memory.write_u16_be(res_id, 0xffff).unwrap();
    assert_eq!(
        call(
            &mut loaded,
            "NewMovieFromFile",
            &[movie_out, ref1, res_id, 0, 1, 0]
        ),
        0
    );
    let movie1 = loaded.memory.read_u32_be(movie_out).unwrap();
    loaded.memory.write_u16_be(res_id, 0xffff).unwrap();
    assert_eq!(
        call(
            &mut loaded,
            "NewMovieFromFile",
            &[movie_out, ref2, res_id, 0, 1, 0]
        ),
        0
    );
    let movie2 = loaded.memory.read_u32_be(movie_out).unwrap();
    assert_ne!(movie1, 0);
    assert_ne!(movie2, 0);
    assert_ne!(movie1, movie2);
    assert_ne!(
        call(&mut loaded, "GetMovieTimeBase", &[movie1]),
        call(&mut loaded, "GetMovieTimeBase", &[movie2])
    );

    // Each movie retains its own duration and video frames even after the other is created.
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[movie1]), 2);
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[movie2]), 1);

    // Seeking and decoding movie1 still produces movie1's frames, not movie2's.
    call(&mut loaded, "SetMovieTimeValue", &[movie1, 1]);
    let frame1 = ppc_qt_decode_current_movie_video_frame(&mut loaded.quicktime).unwrap();
    assert_eq!(described_frame_rgb(&frame1, 0, 0), [255, 0, 0]);
    assert_eq!(described_frame_rgb(&frame1, 4, 0), [0, 0, 255]);

    // Switching back to movie2 produces movie2's green frame.
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[movie2]), 1);
    let frame2 = ppc_qt_decode_current_movie_video_frame(&mut loaded.quicktime).unwrap();
    assert_eq!(described_frame_rgb(&frame2, 0, 0), [0, 255, 0]);
    assert_eq!(described_frame_rgb(&frame2, 4, 0), [0, 255, 0]);

    // MoviesTask(0, 0) services all active movies cleanly.
    assert_eq!(call(&mut loaded, "MoviesTask", &[0, 0]), 0);

    // Disposing movie2 leaves movie1 valid and intact.
    assert_eq!(call(&mut loaded, "DisposeMovie", &[movie2]), 0);
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[movie2]), 0);
    assert_eq!(call(&mut loaded, "GetMovieDuration", &[movie1]), 2);
    assert_eq!(call(&mut loaded, "CloseMovieFile", &[ref1]), 0);
    assert_eq!(call(&mut loaded, "CloseMovieFile", &[ref2]), 0);
}

#[test]
fn quicktime_new_movie_from_data_fork_preserves_independent_movies_and_controller_state() {
    fn call(loaded: &mut PpcLoadedApp, symbol: &str, args: &[u32]) -> u32 {
        loaded.cpu.gpr[3..11].fill(0);
        loaded.cpu.gpr[3..3 + args.len()].copy_from_slice(args);
        run_test_import(loaded, dispatcher_target_for_import("QuickTimeLib", symbol));
        loaded.cpu.gpr[3]
    }

    let first = test_quicktime_tkhd_movie(320, 240);
    let second = test_quicktime_tkhd_movie(640, 480);
    let first_moov = first.windows(4).position(|bytes| bytes == b"moov").unwrap() - 4;
    let second_moov = second.windows(4).position(|bytes| bytes == b"moov").unwrap() - 4;
    let mut fork = vec![0xAA; 16];
    let offset1 = fork.len() as u32;
    fork.extend_from_slice(&first[first_moov..]);
    let offset2 = fork.len() as u32;
    fork.extend_from_slice(&second[second_moov..]);

    let pef = synthetic_pef_with_library_import(b"QuickTimeLib", b"NewMovieFromDataFork");
    let mut loaded = load_pef_application(&pef).unwrap();
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "Data/a_Data.MHK".to_string(),
        data: fork.into(),
        creator: 0,
        file_type: 0,
        finder_flags: 0,
        dirty: false,
    });
    loaded.push_test_open_file(PpcFileRecord {
        ref_num: PPC_FIRST_FILE_REF_NUM,
        path: "Data/a_Data.MHK".to_string(),
        position: 0,
    });

    let scratch = PPC_DATA_BASE + 0x1000;
    let movie_out = scratch;
    let rect_ptr = scratch + 16;
    let clip_out = scratch + 40;
    let rgn_out = scratch + 44;
    loaded.memory.add_region(scratch, vec![0; 128]);
    ppc_write_rect(&mut loaded.memory, rect_ptr, 0, 0, 240, 320).unwrap();

    // Load first movie from offset1 in the shared data fork.
    assert_eq!(
        call(
            &mut loaded,
            "NewMovieFromDataFork",
            &[movie_out, PPC_FIRST_FILE_REF_NUM as u16 as u32, offset1, 1, 0],
        ),
        ppc_i16_result(PPC_NO_ERR)
    );
    let movie1 = loaded.memory.read_u32_be(movie_out).unwrap();
    assert_ne!(movie1, 0);
    call(&mut loaded, "SetMovieVolume", &[movie1, 128]);

    // Attach a controller to movie1, detach it, and assign a clip region.
    let controller1 = call(&mut loaded, "NewMovieController", &[movie1, rect_ptr, 0]);
    assert_ne!(controller1, 0);
    call(&mut loaded, "MCSetControllerAttached", &[controller1, 0]);
    assert_eq!(
        call(&mut loaded, "MCIsControllerAttached", &[controller1]),
        0
    );
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
    let region = loaded.cpu.gpr[3];
    let region_data = loaded.memory.read_u32_be(region).unwrap();
    ppc_write_rect(&mut loaded.memory, region_data + 2, 10, 20, 30, 40).unwrap();
    call(&mut loaded, "MCSetClip", &[controller1, region, 0]);

    // Load second movie from offset2 in the same open data fork.
    assert_eq!(
        call(
            &mut loaded,
            "NewMovieFromDataFork",
            &[movie_out, PPC_FIRST_FILE_REF_NUM as u16 as u32, offset2, 1, 0],
        ),
        ppc_i16_result(PPC_NO_ERR)
    );
    let movie2 = loaded.memory.read_u32_be(movie_out).unwrap();
    assert_ne!(movie2, 0);
    assert_ne!(movie2, movie1);
    assert_ne!(
        call(&mut loaded, "GetMovieTimeBase", &[movie1]),
        call(&mut loaded, "GetMovieTimeBase", &[movie2])
    );

    // Movie1 retains its own dimensions, volume, and controller clip/detached state.
    call(&mut loaded, "GetMovieBox", &[movie1, rect_ptr]);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, rect_ptr),
        Some((0, 0, 240, 320))
    );
    call(&mut loaded, "GetMovieBox", &[movie2, rect_ptr]);
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, rect_ptr),
        Some((0, 0, 480, 640))
    );
    assert_eq!(call(&mut loaded, "GetMovieVolume", &[movie1]), 128);
    assert_eq!(
        call(&mut loaded, "MCIsControllerAttached", &[controller1]),
        0
    );
    assert_eq!(
        call(&mut loaded, "MCGetClip", &[controller1, clip_out, rgn_out]),
        0
    );
    let copied = loaded.memory.read_u32_be(clip_out).unwrap();
    assert_ne!(copied, 0);
    let copied_data = loaded.memory.read_u32_be(copied).unwrap();
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, copied_data + 2),
        Some((10, 20, 30, 40))
    );

    // Disposing controller1 cleans up its clip and detached entries; disposing
    // movie2 leaves movie1 intact.
    call(&mut loaded, "DisposeMovieController", &[controller1]);
    assert!(
        !loaded
            .quicktime
            .movie_controller_clips
            .iter()
            .any(|(handle, _, _)| *handle == controller1)
    );
    assert!(
        !loaded
            .quicktime
            .detached_movie_controllers
            .contains(&controller1)
    );
    assert_eq!(call(&mut loaded, "MoviesTask", &[0, 0]), 0);
    assert_eq!(call(&mut loaded, "DisposeMovie", &[movie2]), 0);
    assert_eq!(call(&mut loaded, "GetMovieVolume", &[movie1]), 128);
}
#[path = "quicktime_controller_placement.rs"]
mod controller_placement_tests;

#[test]
fn quicktime_idle_polling_preserves_pixels_without_copying_native_handles() {
    let (mut loaded, window, pixels) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = window;
    for _ in 0..64 {
        assert_ne!(loaded.process_memory_manager.0.borrow_mut()
            .new_native_handle(&mut loaded.memory, 32, true), 0);
    }
    let snapshots = super::super::dispatch_imports::handle_snapshot_count;
    let before = snapshots();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    let work_before = loaded.quicktime.movies_task_work_epoch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtMoviesTask);
    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0));
    assert_eq!(loaded.quicktime.movies_task_work_epoch, work_before + 1, "the draw counts as work");
    loaded.memory.write_bytes(pixels, &[0xee; 32]).unwrap();
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtMoviesTask);
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0xeeee));
    assert_eq!(loaded.quicktime.movies_task_work_epoch, work_before + 1, "an idle poll does not");
    assert_eq!(snapshots(), before);
    // An explicit repaint keeps its full path and repairs the damaged pixels.
    assert_eq!(call_movie_toolbox(&mut loaded, "UpdateMovie", &[PPC_QT_MOVIE]), PPC_QT_MOVIE);
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0));
    assert_eq!(snapshots(), before + 1);
}

#[test]
fn quicktime_polling_keeps_controller_errors_and_full_path_for_other_actions() {
    let mut loaded = movie_toolbox_fixture();
    let snapshots = super::super::dispatch_imports::handle_snapshot_count;
    let rect = PPC_DATA_BASE + 0x4000;
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 240, 320).unwrap();
    let controller = call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 0]);
    assert_ne!(controller, 0);
    let before = snapshots();
    assert_eq!(call_movie_toolbox(&mut loaded, "MCIdle", &[controller]), 0);
    assert_eq!(call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 1, 0]), 0);
    assert_eq!(call_movie_toolbox(&mut loaded, "GetMovieTimeScale", &[PPC_QT_MOVIE]), 60);
    assert_eq!(call_movie_toolbox(&mut loaded, "GetMovieTime", &[PPC_QT_MOVIE, 0]), 0);
    loaded.cpu.gpr[3] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtIsMovieDone);
    assert_eq!(loaded.cpu.gpr[3], 1);
    assert_eq!(loaded.quicktime.movie_error, PPC_PARAM_ERR);
    assert_eq!(call_movie_toolbox(&mut loaded, "MCIdle", &[0]), ppc_i16_result(PPC_INVALID_COMPONENT_ID));
    assert_eq!(snapshots(), before);
    // A non-idle action remains on the full path, including invalid actions.
    assert_eq!(call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 0, 0]), ppc_i16_result(PPC_INVALID_COMPONENT_ID));
    assert_eq!(snapshots(), before + 1);
}

#[test]
fn open_movie_file_reports_fnf_for_a_movie_the_volume_does_not_ship() {
    // Star Trek: Judgment Rites plays its intro movies in sequence and skips
    // one when OpenMovieFile fails. Its demo omits "Boomer1": reporting
    // noErr for the missing file led to NewMovieFromFile's resNotFound and
    // an "error occurred while playing the movie" alert instead of the menu.
    let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
        b"QuickTimeLib",
        b"OpenMovieFile",
    ))
    .unwrap();
    const SCRATCH: u32 = PPC_HEAP_BASE + 0x1000;
    loaded.memory.add_region(SCRATCH, vec![0; 128]);
    loaded.push_test_vfs_file(PpcVfsFileRecord {
        path: "TrekIntS".into(),
        data: b"movie".to_vec().into(),
        creator: 0,
        file_type: u32::from_be_bytes(*b"MooV"),
        finder_flags: 0,
        dirty: false,
    });
    write_ppc_fsspec(
        &mut loaded.memory,
        SCRATCH,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"Boomer1",
    );
    loaded.memory.write_u16_be(SCRATCH + 80, 0x5a5a).unwrap();
    loaded.cpu.gpr[3] = SCRATCH;
    loaded.cpu.gpr[4] = SCRATCH + 80;
    loaded.cpu.gpr[5] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtOpenMovieFile);

    assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_FNF_ERR));
    assert_eq!(loaded.memory.read_u16_be(SCRATCH + 80), Some(0x5a5a));
    assert_eq!(loaded.quicktime.movie_file_open_count, 0);
    assert_eq!(loaded.quicktime.movie_error, PPC_FNF_ERR);

    write_ppc_fsspec(
        &mut loaded.memory,
        SCRATCH,
        PPC_BOOT_VOLUME_REF_NUM,
        PPC_ROOT_DIR_ID,
        b"TrekIntS",
    );
    loaded.cpu.gpr[3] = SCRATCH;
    loaded.cpu.gpr[4] = SCRATCH + 80;
    loaded.cpu.gpr[5] = 1;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtOpenMovieFile);

    assert_eq!(loaded.cpu.gpr[3], 0);
    assert_eq!(loaded.quicktime.movie_file_open_count, 1);
    assert_eq!(loaded.quicktime.movie_file_path, "TrekIntS");
}

#[test]
fn quicktime_application_time_bases_run_on_the_guest_clock_and_deliver_stop_callbacks() {
    // The Journeyman Project: Pegasus Prime drives its scenes from
    // NewTimeBase clocks and halted at startup when these were unbound.
    let mut loaded = movie_toolbox_fixture();
    let data = PPC_DATA_BASE + 0x4000;
    let code = PPC_CODE_BASE + 0x8000;
    loaded.memory.add_region(
        code,
        [0x90640000u32, 0x4e800020]
            .into_iter()
            .flat_map(u32::to_be_bytes)
            .collect(),
    );
    loaded.memory.write_u32_be(data + 200, code).unwrap();
    loaded
        .memory
        .write_u32_be(data + 204, loaded.cpu.gpr[2])
        .unwrap();
    loaded.memory.write_u32_be(data + 220, 0).unwrap();
    loaded.set_tick_count(0);
    loaded.callback_scheduling.set_current_subtick(0);
    let second = 60 * crate::time_manager::SUBTICKS_PER_TICK;

    let base = call_movie_toolbox(&mut loaded, "NewTimeBase", &[]);
    assert_ne!(base, 0);
    assert_eq!(call_movie_toolbox(&mut loaded, "GetTimeBaseRate", &[base]), 0);
    // Stop time: one second in a 600 scale.
    loaded.memory.write_u64_be(data, 600).unwrap();
    loaded.memory.write_u32_be(data + 8, 600).unwrap();
    loaded.memory.write_u32_be(data + 12, base).unwrap();
    call_movie_toolbox(&mut loaded, "SetTimeBaseStopTime", &[base, data]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTimeBaseStopTime", &[base, 60, 0]),
        60
    );
    call_movie_toolbox(&mut loaded, "SetTimeBaseFlags", &[base, 0]);
    assert_eq!(call_movie_toolbox(&mut loaded, "GetTimeBaseFlags", &[base]), 0);

    let callback = call_movie_toolbox(&mut loaded, "NewCallBack", &[base, 4]);
    assert_ne!(callback, 0, "callbacks attach to application time bases");
    assert_eq!(
        call_movie_toolbox(
            &mut loaded,
            "CallMeWhen",
            &[callback, data + 200, data + 220, 2, 0, 0]
        ),
        0
    );
    call_movie_toolbox(&mut loaded, "SetTimeBaseRate", &[base, 0x1_0000]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTimeBaseEffectiveRate", &[base]),
        0x1_0000
    );

    // Executing the imports themselves advances the guest clock slightly.
    loaded.callback_scheduling.set_current_subtick(second / 2);
    let half = call_movie_toolbox(&mut loaded, "GetTimeBaseTime", &[base, 600, data + 32]);
    assert!((200..=300).contains(&half), "{half}");
    assert_eq!(loaded.memory.read_u64_be(data + 32), Some(u64::from(half)));
    assert_eq!(loaded.memory.read_u32_be(data + 40), Some(600));
    assert_eq!(loaded.memory.read_u32_be(data + 44), Some(base));
    assert_eq!(loaded.memory.read_u32_be(data + 220), Some(0));

    loaded.callback_scheduling.set_current_subtick(2 * second);
    assert_eq!(
        call_controller_with_filter(&mut loaded, "GetTimeBaseTime", &[base, 600, 0]),
        600,
        "the clock holds at its stop time"
    );
    assert_eq!(
        loaded.memory.read_u32_be(data + 220),
        Some(callback),
        "reaching the stop time delivers the at-extremes callback"
    );

    call_movie_toolbox(&mut loaded, "SetTimeBaseRate", &[base, 0]);
    call_movie_toolbox(&mut loaded, "SetTimeBaseValue", &[base, 10, 60]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTimeBaseTime", &[base, 600, 0]),
        100
    );
    call_movie_toolbox(&mut loaded, "DisposeCallBack", &[callback]);
    call_movie_toolbox(&mut loaded, "DisposeTimeBase", &[base]);
    assert_eq!(call_movie_toolbox(&mut loaded, "GetTimeBaseRate", &[base]), 0);
}

#[test]
fn quicktime_pegasus_prime_time_base_and_picture_file_imports_are_bound() {
    for symbol in [
        "NewTimeBase",
        "DisposeTimeBase",
        "GetTimeBaseTime",
        "SetTimeBaseValue",
        "GetTimeBaseRate",
        "SetTimeBaseRate",
        "GetTimeBaseEffectiveRate",
        "GetTimeBaseStartTime",
        "SetTimeBaseStartTime",
        "GetTimeBaseStopTime",
        "SetTimeBaseStopTime",
        "GetTimeBaseFlags",
        "SetTimeBaseMasterTimeBase",
        "ConvertTime",
        "DrawPictureFile",
    ] {
        assert!(
            matches!(
                dispatcher_target_for_import("QuickTimeLib", symbol),
                PpcImportDispatcherTarget::QuickTimeCompatibility(_)
            ),
            "{symbol}"
        );
    }
}

#[test]
fn quicktime_set_time_base_time_and_convert_time_translate_across_clock_origins() {
    let mut loaded = movie_toolbox_fixture();
    let data = PPC_DATA_BASE + 0x4200;
    loaded.set_tick_count(0);
    loaded.callback_scheduling.set_current_subtick(0);

    let source = call_movie_toolbox(&mut loaded, "NewTimeBase", &[]);
    let target = call_movie_toolbox(&mut loaded, "NewTimeBase", &[]);
    assert_ne!(source, 0);
    assert_ne!(target, 0);
    assert_ne!(source, target);

    // Anchor the two stopped clocks at distinct origins: source = 1000, target = 200 (scale 600).
    call_movie_toolbox(&mut loaded, "SetTimeBaseValue", &[source, 1000, 600]);
    call_movie_toolbox(&mut loaded, "SetTimeBaseValue", &[target, 200, 600]);

    // A TimeRecord anchored to `source` at 1150 (+150 ticks ahead of source's current time)
    // must translate to 200 + 150 = 350 when converted to `target`.
    loaded.memory.write_u64_be(data, 1150).unwrap();
    loaded.memory.write_u32_be(data + 8, 600).unwrap();
    loaded.memory.write_u32_be(data + 12, source).unwrap();
    call_movie_toolbox(&mut loaded, "ConvertTime", &[data, target]);
    assert_eq!(loaded.memory.read_u64_be(data), Some(350));
    assert_eq!(loaded.memory.read_u32_be(data + 8), Some(600));
    assert_eq!(loaded.memory.read_u32_be(data + 12), Some(target));

    // Passing a source-anchored TimeRecord directly to SetTimeBaseTime on `target`
    // converts across clock origins rather than copying the raw value 1150.
    loaded.memory.write_u64_be(data + 32, 1150).unwrap();
    loaded.memory.write_u32_be(data + 40, 600).unwrap();
    loaded.memory.write_u32_be(data + 44, source).unwrap();
    call_movie_toolbox(&mut loaded, "SetTimeBaseTime", &[target, data + 32]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTimeBaseTime", &[target, 600, 0]),
        350
    );

    // Passing a nil-base TimeRecord sets the raw value directly without origin shift.
    loaded.memory.write_u64_be(data + 64, 900).unwrap();
    loaded.memory.write_u32_be(data + 72, 600).unwrap();
    loaded.memory.write_u32_be(data + 76, 0).unwrap();
    call_movie_toolbox(&mut loaded, "SetTimeBaseTime", &[target, data + 64]);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "GetTimeBaseTime", &[target, 600, 0]),
        900
    );

    call_movie_toolbox(&mut loaded, "DisposeTimeBase", &[target]);
    call_movie_toolbox(&mut loaded, "DisposeTimeBase", &[source]);
}

#[test]
fn quicktime_scale_matrix_concatenates_about_a_fixed_point() {
    let mut loaded = movie_toolbox_fixture();
    let base = PPC_DATA_BASE + 0x4000;
    call_movie_toolbox(&mut loaded, "SetIdentityMatrix", &[base]);
    // Start with a translation of (10, 4).
    loaded.memory.write_u32_be(base + 24, 10 << 16).unwrap();
    loaded.memory.write_u32_be(base + 28, 4 << 16).unwrap();
    // Scale by (2, -0.5) around (6, 3).
    call_movie_toolbox(
        &mut loaded,
        "ScaleMatrix",
        &[base, 2 << 16, 0xffff8000, 6 << 16, 3 << 16],
    );
    let expected = [
        0x20000, 0, 0, 0, 0xffff8000, 0, 0xe0000, 0x28000, 0x40000000,
    ];
    for (index, word) in expected.into_iter().enumerate() {
        assert_eq!(
            loaded.memory.read_u32_be(base + index as u32 * 4),
            Some(word)
        );
    }
}

#[test]
fn quicktime_translate_matrix_preserves_the_perspective_column() {
    let mut loaded = movie_toolbox_fixture();
    let base = PPC_DATA_BASE + 0x4000;
    call_movie_toolbox(&mut loaded, "SetIdentityMatrix", &[base]);
    loaded.memory.write_u32_be(base + 8, 1 << 28).unwrap();
    call_movie_toolbox(&mut loaded, "TranslateMatrix", &[base, 2 << 16, 4 << 16]);
    assert_eq!(loaded.memory.read_u32_be(base), Some(0x18000));
    assert_eq!(loaded.memory.read_u32_be(base + 4), Some(0x10000));
    assert_eq!(loaded.memory.read_u32_be(base + 8), Some(1 << 28));
    assert_eq!(loaded.memory.read_u32_be(base + 24), Some(2 << 16));
    assert_eq!(loaded.memory.read_u32_be(base + 28), Some(4 << 16));
}

#[test]
fn quicktime_get_movie_display_clip_returns_independently_owned_regions() {
    let mut loaded = movie_toolbox_fixture();
    let get_clip = |loaded: &mut PpcLoadedApp| {
        call_movie_toolbox(loaded, "GetMovieDisplayClipRgn", &[PPC_QT_MOVIE])
    };
    assert_eq!(get_clip(&mut loaded), 0);
    assert_eq!(loaded.quicktime.movie_error, PPC_NO_ERR);
    let clip = vec![0, 10, 0, 2, 0, 3, 0, 9, 0, 11];
    loaded.quicktime.movie_display_clip = Some(clip.clone());
    let first = get_clip(&mut loaded);
    let second = get_clip(&mut loaded);
    assert_ne!(first, 0);
    assert_ne!(second, first);
    assert_eq!(ppc_region_storage(&mut loaded.memory, first), Some(clip.clone()));
    assert_eq!(ppc_region_storage(&mut loaded.memory, second), Some(clip));
}

#[test]
fn quicktime_clock_services_stop_and_due_callbacks_on_non_quicktime_imports() {
    for target in [
        PpcImportDispatcherTarget::SndChannelStatus,
        PpcImportDispatcherTarget::Gestalt,
    ] {
        let mut loaded = movie_toolbox_fixture();
        loaded.quicktime.movie_active = true;
        loaded.quicktime.movie_duration = 600;
        loaded.quicktime.movie_creation_time_scale = 600;
        loaded.quicktime.movie_time_scale = 600;
        loaded.quicktime.movie_tasks_until_done = 60;
        loaded.quicktime.movie_active_segment = Some((0, 600));
        loaded.set_tick_count(0);

        let callback = call_movie_toolbox(&mut loaded, "NewCallBack", &[PPC_QT_MOVIE + 0x10, 2]);
        assert_ne!(callback, 0);
        assert_eq!(
            call_movie_toolbox(&mut loaded, "CallMeWhen", &[callback, 0x0010_0000, 0x42, 0, 0, 0]),
            0
        );

        // Start playback and attach active movie audio on the movie channel.
        call_movie_toolbox(&mut loaded, "SetMovieRate", &[PPC_QT_MOVIE, 0x10000]);
        loaded.sound.manager.play_file_buffer(
            PPC_QT_MOVIE,
            vec![0x80; 256],
            crate::sound::OUTPUT_RATE << 16,
            None,
        );
        assert!(loaded.quicktime.movie_started);
        assert_eq!(
            loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
            Some(false)
        );
        assert!(loaded.quicktime.callbacks.take_ready().is_none());

        // Advance past the 1-second active segment without calling MoviesTask.
        advance_quicktime_test_clock(&mut loaded, 120_000_000);
        let status_ptr = PPC_DATA_BASE + 0x4000;
        loaded.memory.add_region(status_ptr, vec![0; 64]);
        match target {
            PpcImportDispatcherTarget::SndChannelStatus => {
                loaded.cpu.gpr[3] = PPC_QT_MOVIE;
                loaded.cpu.gpr[4] = 24;
                loaded.cpu.gpr[5] = status_ptr;
            }
            PpcImportDispatcherTarget::Gestalt => {
                loaded.cpu.gpr[3] = u32::from_be_bytes(*b"qtim");
                loaded.cpu.gpr[4] = status_ptr;
            }
            _ => unreachable!(),
        }
        run_test_import(&mut loaded, target);

        assert!(
            !loaded.quicktime.movie_started,
            "movie must stop at segment endpoint on {target:?}"
        );
        assert_eq!(
            loaded.sound.manager.file_playback_paused(PPC_QT_MOVIE),
            None,
            "movie audio must stop at segment endpoint on {target:?}"
        );
        assert!(
            loaded.quicktime.callbacks.take_ready().is_some(),
            "rate-stop callback must be marked due on {target:?}"
        );
    }
}

#[test]
fn ppc_qt_edit_list_maps_repeated_and_empty_video_and_audio_segments() {
    fn atom(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + payload.len());
        out.extend_from_slice(&((8 + payload.len()) as u32).to_be_bytes());
        out.extend_from_slice(kind);
        out.extend_from_slice(payload);
        out
    }

    // Build a synthetic moov matching Judgment Rites Logo (#5679):
    // mvhd scale=600 duration=3600; video mdhd scale=600 duration=600;
    // two video samples (delta=300 each); 11 elst entries.
    let mut mvhd_body = vec![0u8; 20];
    mvhd_body[12..16].copy_from_slice(&600u32.to_be_bytes());
    mvhd_body[16..20].copy_from_slice(&3600u32.to_be_bytes());
    let mvhd = atom(b"mvhd", &mvhd_body);

    let mut mdhd_body = vec![0u8; 20];
    mdhd_body[12..16].copy_from_slice(&600u32.to_be_bytes());
    mdhd_body[16..20].copy_from_slice(&600u32.to_be_bytes());
    let mdhd = atom(b"mdhd", &mdhd_body);

    let mut hdlr_body = vec![0u8; 12];
    hdlr_body[8..12].copy_from_slice(b"vide");
    let hdlr = atom(b"hdlr", &hdlr_body);

    let mut stsd_body = vec![0u8; 24];
    stsd_body[4..8].copy_from_slice(&1u32.to_be_bytes());
    stsd_body[8..12].copy_from_slice(&16u32.to_be_bytes());
    stsd_body[12..16].copy_from_slice(b"smc ");
    let stsd = atom(b"stsd", &stsd_body);

    let mut stts_body = vec![0u8; 16];
    stts_body[4..8].copy_from_slice(&1u32.to_be_bytes());
    stts_body[8..12].copy_from_slice(&2u32.to_be_bytes());
    stts_body[12..16].copy_from_slice(&300u32.to_be_bytes());
    let stts = atom(b"stts", &stts_body);

    let mut stsc_body = vec![0u8; 20];
    stsc_body[4..8].copy_from_slice(&1u32.to_be_bytes());
    stsc_body[8..12].copy_from_slice(&1u32.to_be_bytes());
    stsc_body[12..16].copy_from_slice(&2u32.to_be_bytes());
    stsc_body[16..20].copy_from_slice(&1u32.to_be_bytes());
    let stsc = atom(b"stsc", &stsc_body);

    let mut stsz_body = vec![0u8; 20];
    stsz_body[8..12].copy_from_slice(&2u32.to_be_bytes());
    stsz_body[12..16].copy_from_slice(&4u32.to_be_bytes());
    stsz_body[16..20].copy_from_slice(&4u32.to_be_bytes());
    let stsz = atom(b"stsz", &stsz_body);

    let mut stco_body = vec![0u8; 12];
    stco_body[4..8].copy_from_slice(&1u32.to_be_bytes());
    stco_body[8..12].copy_from_slice(&0u32.to_be_bytes());
    let stco = atom(b"stco", &stco_body);

    let stbl = atom(b"stbl", &[stsd, stts, stsc, stsz, stco].concat());
    let minf = atom(b"minf", &stbl);
    let mdia = atom(b"mdia", &[mdhd, hdlr, minf].concat());

    let rows: &[(u32, i32, i32)] = &[
        (300, 0, 65_536),
        (300, 0, 65_536),
        (300, 0, 65_536),
        (300, 0, 65_536),
        (300, 0, 65_536),
        (300, 0, 65_536),
        (300, 0, 65_536),
        (600, 0, 65_536),
        (300, 300, 65_536),
        (300, 300, 65_536),
        (300, 300, 65_536),
    ];
    let mut elst_body = vec![0u8; 4];
    elst_body.extend_from_slice(&(rows.len() as u32).to_be_bytes());
    for &(dur, start, rate) in rows {
        elst_body.extend_from_slice(&dur.to_be_bytes());
        elst_body.extend_from_slice(&start.to_be_bytes());
        elst_body.extend_from_slice(&rate.to_be_bytes());
    }
    let edts = atom(b"edts", &atom(b"elst", &elst_body));
    let trak = atom(b"trak", &[edts, mdia].concat());
    let moov = atom(b"moov", &[mvhd, trak].concat());

    let samples = ppc_qt_movie_video_samples(&moov).expect("parsed video sample table");
    assert_eq!(samples.edits.len(), 11);

    let mut quicktime = PpcQuickTimeState::default();
    quicktime.movie_creation_time_scale = 600;
    quicktime.movie_time_scale = 600;
    quicktime.movie_duration = 3600;
    quicktime.movie_tasks_until_done = 12;

    let selected: Vec<Option<usize>> = (0..12)
        .map(|step| {
            quicktime.movie_task_count = step;
            quicktime.movie_task_fraction = 0;
            ppc_qt_movie_timed_sample_index(&quicktime, &samples)
        })
        .collect();
    assert_eq!(
        selected,
        vec![
            Some(0),
            Some(0),
            Some(0),
            Some(0),
            Some(0),
            Some(0),
            Some(0),
            Some(0),
            Some(1),
            Some(1),
            Some(1),
            Some(1),
        ]
    );

    // Empty edit must return None from timed sample selection.
    let mut empty_edit_samples = samples.clone();
    empty_edit_samples.edits = vec![
        crate::trap::movie_media::EditListEntry {
            track_duration: 1800,
            media_time: -1,
            media_rate: 65_536,
        },
        crate::trap::movie_media::EditListEntry {
            track_duration: 1800,
            media_time: 300,
            media_rate: 65_536,
        },
    ];
    quicktime.movie_task_count = 0;
    assert_eq!(
        ppc_qt_movie_timed_sample_index(&quicktime, &empty_edit_samples),
        None
    );
    quicktime.movie_task_count = 6;
    assert_eq!(
        ppc_qt_movie_timed_sample_index(&quicktime, &empty_edit_samples),
        Some(1)
    );

    // Audio edit list: 4 raw 8-bit PCM samples at 4 Hz with a 2-sample empty
    // edit followed by 2 samples from offset 2 and 2 repeated samples from 0.
    let pcm_offset = 8u32;
    let mut audio_file = atom(b"mdat", &[10u8, 20, 30, 40]);
    let mut a_mvhd = vec![0u8; 20];
    a_mvhd[12..16].copy_from_slice(&4u32.to_be_bytes());
    a_mvhd[16..20].copy_from_slice(&6u32.to_be_bytes());
    let mut a_mdhd = vec![0u8; 20];
    a_mdhd[12..16].copy_from_slice(&4u32.to_be_bytes());
    a_mdhd[16..20].copy_from_slice(&4u32.to_be_bytes());
    let mut a_hdlr = vec![0u8; 12];
    a_hdlr[8..12].copy_from_slice(b"soun");
    let mut a_stsd = vec![0u8; 44];
    a_stsd[4..8].copy_from_slice(&1u32.to_be_bytes());
    a_stsd[8..12].copy_from_slice(&36u32.to_be_bytes());
    a_stsd[12..16].copy_from_slice(b"raw ");
    a_stsd[32..34].copy_from_slice(&1u16.to_be_bytes()); // channels
    a_stsd[34..36].copy_from_slice(&8u16.to_be_bytes()); // sample size bits
    a_stsd[40..44].copy_from_slice(&(4u32 << 16).to_be_bytes()); // 4 Hz Fixed
    let mut a_stts = vec![0u8; 16];
    a_stts[4..8].copy_from_slice(&1u32.to_be_bytes());
    a_stts[8..12].copy_from_slice(&4u32.to_be_bytes());
    a_stts[12..16].copy_from_slice(&1u32.to_be_bytes());
    let mut a_stsc = vec![0u8; 20];
    a_stsc[4..8].copy_from_slice(&1u32.to_be_bytes());
    a_stsc[8..12].copy_from_slice(&1u32.to_be_bytes());
    a_stsc[12..16].copy_from_slice(&4u32.to_be_bytes());
    a_stsc[16..20].copy_from_slice(&1u32.to_be_bytes());
    let mut a_stco = vec![0u8; 12];
    a_stco[4..8].copy_from_slice(&1u32.to_be_bytes());
    a_stco[8..12].copy_from_slice(&pcm_offset.to_be_bytes());
    let a_stbl = atom(
        b"stbl",
        &[
            atom(b"stsd", &a_stsd),
            atom(b"stts", &a_stts),
            atom(b"stsc", &a_stsc),
            atom(b"stco", &a_stco),
        ]
        .concat(),
    );
    let a_mdia = atom(
        b"mdia",
        &[
            atom(b"mdhd", &a_mdhd),
            atom(b"hdlr", &a_hdlr),
            atom(b"minf", &a_stbl),
        ]
        .concat(),
    );
    let mut a_elst = vec![0u8; 4];
    a_elst.extend_from_slice(&3u32.to_be_bytes());
    for &(dur, start, rate) in &[(2u32, -1i32, 65_536i32), (2, 2, 65_536), (2, 0, 65_536)] {
        a_elst.extend_from_slice(&dur.to_be_bytes());
        a_elst.extend_from_slice(&start.to_be_bytes());
        a_elst.extend_from_slice(&rate.to_be_bytes());
    }
    let a_trak = atom(b"trak", &[atom(b"edts", &atom(b"elst", &a_elst)), a_mdia].concat());
    let a_moov = atom(b"moov", &[atom(b"mvhd", &a_mvhd), a_trak].concat());
    audio_file.extend_from_slice(&a_moov);

    let decoded = ppc_qt_movie_audio_samples(&audio_file).expect("decoded edited audio");
    assert_eq!(decoded.samples, vec![0x80, 0x80, 30, 40, 10, 20]);
}
