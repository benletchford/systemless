use super::*;

#[test]
fn quicktime_controller_creation_places_movie_and_survives_movie_changed() {
    let mut loaded = movie_toolbox_fixture();
    let rect = PPC_DATA_BASE + 0x4000;
    ppc_write_rect(&mut loaded.memory, rect, 110, 80, 350, 400).unwrap();
    let before_time = loaded.quicktime.movie_task_count;
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 11]);
    assert_ne!(controller, 0);
    assert_eq!(loaded.quicktime.movie_box, (110, 80, 350, 400));
    assert_eq!(
        loaded.quicktime.movie_controllers[0].rect,
        (110, 80, 350, 400)
    );
    assert!(!loaded.quicktime.movie_started);
    assert_eq!(loaded.quicktime.movie_task_count, before_time);
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCMovieChanged", &[controller, PPC_QT_MOVIE]),
        0
    );
    assert_eq!(
        loaded.quicktime.movie_controllers[0].rect,
        (110, 80, 350, 400)
    );
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    loaded.cpu.gpr[4] = rect + 8;
    assert_eq!(
        ppc_qt_get_movie_box(&mut loaded.cpu, &mut loaded.memory, &mut loaded.quicktime),
        0
    );
    assert_eq!(
        ppc_read_rect(&mut loaded.memory, rect + 8),
        Some((110, 80, 350, 400))
    );
}

#[test]
fn quicktime_controller_fit_preserves_aspect_and_centres_or_uses_top_left() {
    for (flags, expected) in [(8, (10, 40, 100, 160)), (11, (10, 10, 100, 130))] {
        let mut loaded = movie_toolbox_fixture();
        let rect = PPC_DATA_BASE + 0x4000;
        // 320x240 movie in a 180x90 display rectangle becomes 120x90.
        ppc_write_rect(&mut loaded.memory, rect, 10, 10, 100, 190).unwrap();
        let controller = call_movie_toolbox(
            &mut loaded,
            "NewMovieController",
            &[PPC_QT_MOVIE, rect, flags],
        );
        assert_ne!(controller, 0);
        assert_eq!(loaded.quicktime.movie_box, expected);
        assert_eq!(loaded.quicktime.movie_controllers[0].rect, expected);
    }
}

#[test]
fn quicktime_controller_creation_composes_translation_without_moving_source_bounds() {
    let (mut loaded, gworld, pixels) = cinepak_movie_draw_fixture();
    loaded.quicktime.movie_gworld = gworld;
    let rect = PPC_DATA_BASE + 0x4000;
    loaded.memory.add_region(rect, vec![0; 8]);
    // A 4x4 source, drawn at 2,2 into the existing 4x4 surface. The visible
    // upper-left source block is black; everything outside the box is intact.
    ppc_write_rect(&mut loaded.memory, rect, 2, 2, 6, 6).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 11]);
    assert_eq!(loaded.quicktime.movie_natural_bounds, Some((0, 0, 4, 4)));
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCMovieChanged", &[controller, PPC_QT_MOVIE]),
        0
    );
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[controller, 2, gworld]),
        0
    );
    assert_eq!(loaded.memory.read_u16_be(pixels), Some(0xeeee));
    assert_eq!(loaded.memory.read_u16_be(pixels + 2 * 8 + 2 * 2), Some(0));
    assert_eq!(loaded.memory.read_u16_be(pixels + 3 * 8 + 3 * 2), Some(0));
}

#[test]
fn quicktime_controller_empty_rect_keeps_movie_size_at_its_origin() {
    // Bad Mojo creates its invisible trailer controller with an empty rect
    // and mcTopLeftMovie|mcScaleMovieToFit|mcNotVisible, then plays through it.
    let mut loaded = movie_toolbox_fixture();
    let rect = PPC_DATA_BASE + 0x4000;
    let before = loaded.quicktime.clone();
    let (top, left, bottom, right) = before.movie_box;
    ppc_write_rect(&mut loaded.memory, rect, 20, 30, 20, 90).unwrap();
    let controller =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 11]);
    assert_eq!(controller, before.next_movie_controller_handle);
    assert_eq!(
        loaded.quicktime.movie_box,
        (20, 30, 20 + bottom - top, 30 + right - left)
    );
    assert_eq!(loaded.quicktime.movie_controllers.len(), 1);
}

#[test]
fn quicktime_controller_outlives_the_movie_it_was_attached_to() {
    // Star Trek: Judgment Rites plays its intro movies nested inside the
    // "Logo" movie's MCDoAction loop. When the inner movie replaces and
    // then disposes the modelled movie, Logo's controller must stay valid
    // until DisposeMovieController (QuickTime Components (1993), p. 2-32),
    // so its next mcActionIdle succeeds rather than reporting
    // invalidComponentID.
    let mut loaded = movie_toolbox_fixture();
    let rect = PPC_DATA_BASE + 0x4000;
    let movie_out = PPC_DATA_BASE + 0x4100;
    ppc_write_rect(&mut loaded.memory, rect, 110, 80, 350, 400).unwrap();
    let outer =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 11]);
    assert_ne!(outer, 0);

    loaded.cpu.gpr[3] = movie_out;
    loaded.cpu.gpr[4] = 0;
    loaded.cpu.gpr[5] = 0;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 1;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtNewMovieFromFile);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let inner =
        call_movie_toolbox(&mut loaded, "NewMovieController", &[PPC_QT_MOVIE, rect, 11]);
    assert_ne!(inner, 0);
    assert_ne!(inner, outer);
    call_movie_toolbox(&mut loaded, "DisposeMovieController", &[inner]);
    loaded.cpu.gpr[3] = PPC_QT_MOVIE;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::QtDisposeMovie);

    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[outer, 1, 0]),
        0,
        "mcActionIdle on the outer controller"
    );
    assert!(loaded
        .quicktime
        .movie_controllers
        .iter()
        .any(|controller| controller.handle == outer && controller.movie == 0));
    call_movie_toolbox(&mut loaded, "DisposeMovieController", &[outer]);
    assert!(loaded.quicktime.movie_controllers.is_empty());
    assert_eq!(
        call_movie_toolbox(&mut loaded, "MCDoAction", &[outer, 1, 0]) as i16,
        PPC_INVALID_COMPONENT_ID
    );
}
