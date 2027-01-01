use super::super::dispatch::TrapDispatcher;
use super::super::test_helpers::{setup, MockCpu, TEST_SP};
use crate::cpu::{CpuOps, Register};
use crate::memory::{MacMemoryBus, MemoryBus};
fn classic_controller_fixture() -> (TrapDispatcher, MockCpu, MacMemoryBus, u32, u32, u32) {
    use super::super::movie_media::{MediaSample, VideoTrack};
    let (mut disp, cpu, mut bus) = setup();
    let (movie, port, handle, pixmap, pixels) = (0x300000, 0x300100, 0x300200, 0x300300, 0x310000);
    bus.write_word(port + 6, 0xC000);
    bus.write_long(port + 2, handle);
    bus.write_long(handle, pixmap);
    bus.write_long(pixmap, pixels);
    bus.write_word(pixmap + 4, 0x8000 | 64);
    bus.write_word(pixmap + 10, 10);
    bus.write_word(pixmap + 12, 16);
    bus.write_word(pixmap + 32, 32);
    let frame = |colors: [u8; 2]| {
        let mut bytes = vec![0, 0, 0, 20, 0, 0];
        for color in colors {
            bytes.extend([1, 1, color, color, color, color, 0xFF]);
        }
        bytes
    };
    let mut state = super::MovieState::new(0, -1, 1, (0, 0, 2, 4), 60, 60);
    state.gworld_port = port;
    state.data_fork = [frame([1, 2]), frame([2, 1])].concat();
    state.media = Some(VideoTrack {
        codec: *b"rle ",
        width: 4,
        height: 2,
        depth: 8,
        time_scale: 60,
        edits: Vec::new(),
        samples: vec![
            MediaSample {
                offset: 0,
                size: 20,
                start_time: 0,
                duration: 3,
                sync: true,
            },
            MediaSample {
                offset: 20,
                size: 20,
                start_time: 3,
                duration: 57,
                sync: true,
            },
        ],
        clut: Some(vec![[0, 0, 0], [240, 16, 8], [8, 32, 224]]),
    });
    disp.movie_states.insert(movie, state);
    (disp, cpu, bus, movie, port, pixels)
}

fn classic_controller_create(
    disp: &mut TrapDispatcher,
    cpu: &mut MockCpu,
    bus: &mut MacMemoryBus,
    movie: u32,
    bounds: (i16, i16, i16, i16),
    flags: u32,
) -> u32 {
    let rect = 0x300700;
    super::write_movie_box(bus, rect, bounds);
    cpu.write_reg(Register::A7, TEST_SP);
    cpu.write_reg(Register::D0, 0x018A);
    bus.write_long(TEST_SP, flags);
    bus.write_long(TEST_SP + 4, rect);
    bus.write_long(TEST_SP + 8, movie);
    bus.write_long(TEST_SP + 12, 0xBAD);
    bus.write_long(TEST_SP + 16, 0xCAFE_BABE);
    disp.dispatch_toolbox(true, 0x2AA, cpu, bus)
        .unwrap()
        .unwrap();
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 12);
    assert_eq!(bus.read_long(TEST_SP + 16), 0xCAFE_BABE);
    assert_eq!(super::read_movie_box(bus, rect), Some(bounds));
    let instance = bus.read_long(TEST_SP + 12);
    assert_eq!(cpu.read_reg(Register::D0), instance);
    instance
}

fn classic_controller_component(
    disp: &mut TrapDispatcher,
    cpu: &mut MockCpu,
    bus: &mut MacMemoryBus,
    instance: u32,
    selector: u16,
    arguments: &[u8],
) -> i32 {
    let size = arguments.len() as u32;
    cpu.write_reg(Register::A7, TEST_SP);
    cpu.write_reg(Register::D0, 0);
    bus.write_word(TEST_SP, size as u16);
    bus.write_word(TEST_SP + 2, selector);
    bus.write_bytes(TEST_SP + 4, arguments);
    bus.write_long(TEST_SP + 4 + size, instance);
    bus.write_long(TEST_SP + 8 + size, 0xBAD);
    bus.write_long(TEST_SP + 12 + size, 0xCAFE_BABE);
    disp.dispatch_toolbox(true, 0x02A, cpu, bus)
        .unwrap()
        .unwrap();
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 8 + size);
    assert_eq!(bus.read_long(TEST_SP + 12 + size), 0xCAFE_BABE);
    let result = bus.read_long(TEST_SP + 8 + size) as i32;
    assert_eq!(cpu.read_reg(Register::D0), result as u32);
    result
}

fn classic_controller_action(
    disp: &mut TrapDispatcher,
    cpu: &mut MockCpu,
    bus: &mut MacMemoryBus,
    instance: u32,
    action: u16,
    param: u32,
) -> i32 {
    let arguments = [
        param.to_be_bytes().as_slice(),
        action.to_be_bytes().as_slice(),
    ]
    .concat();
    classic_controller_component(disp, cpu, bus, instance, 9, &arguments)
}

fn classic_controller_bounds(
    disp: &mut TrapDispatcher,
    cpu: &mut MockCpu,
    bus: &mut MacMemoryBus,
    controller: u32,
) -> (i16, i16, i16, i16) {
    let out = 0x300900u32;
    super::write_movie_box(bus, out, (0, 0, 0, 0));
    assert_eq!(
        classic_controller_component(disp, cpu, bus, controller, 0x10, &out.to_be_bytes()),
        0
    );
    super::read_movie_box(bus, out).unwrap()
}

fn position_arguments(movie_rect: u32, controller_rect: u32, flags: u32) -> Vec<u8> {
    [
        flags.to_be_bytes(),
        controller_rect.to_be_bytes(),
        movie_rect.to_be_bytes(),
    ]
    .concat()
}

#[test]
fn classic_controller_creation_owns_state_and_fits_the_movie() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (2, 3, 6, 11), 11);
    assert_ne!(controller, 0);
    assert!(disp.synthetic_component_instances.contains(&controller));
    let state = disp.movie_controllers[&controller];
    assert_eq!(
        (state.movie, state.port, state.bounds, state.creation_flags),
        (movie, port, (2, 3, 6, 11), 11)
    );
    assert!(!state.keys_enabled);
    assert_eq!(state.control_flags, 0);
    assert_eq!(disp.movie_states[&movie].box_rect, (2, 3, 6, 11));
    assert_eq!(disp.movie_states[&movie].rate, 0);
    // Default creation centers the unscaled movie when enlargement is disabled.
    disp.movie_states.get_mut(&movie).unwrap().box_rect = (0, 0, 2, 4);
    let second = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (2, 3, 6, 11), 0);
    assert_ne!(second, controller);
    assert_eq!(disp.movie_states[&movie].box_rect, (3, 5, 5, 9));
}

#[test]
fn classic_controller_visibility_ignores_boolean_padding() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    let mut call = |selector, args: &[u8]| {
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, selector, args)
    };
    assert_eq!(call(0x0E, &[0, 0xFF]), 0);
    assert_eq!(call(0x0F, &[]), 0);
    assert_eq!(call(0x0E, &[1, 0]), 0);
    assert_eq!(call(0x0F, &[]), 1);
}

#[test]
fn classic_controller_detached_bounds_are_independent_of_visibility() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (2, 3, 6, 11), 0);
    let movie_box = (3, 5, 5, 9);
    assert_eq!(disp.movie_states[&movie].box_rect, movie_box);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0B, &[]),
        1
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0A, &[0, 0xFF]),
        0
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0B, &[]),
        0
    );
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (5, 5, 21, 9)
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0E, &[0, 0]),
        0
    );
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (5, 5, 21, 9)
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0A, &[1, 0]),
        0
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0B, &[]),
        1
    );
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        movie_box
    );
    assert_eq!(disp.movie_states[&movie].box_rect, movie_box);
}

#[test]
fn classic_controller_new_attached_controller_reattaches_a_detached_instance() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    let mut call = |selector, args: &[u8]| {
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, selector, args)
    };
    assert_eq!(call(0x0A, &[0, 0]), 0);
    let point = 0x0002_0003u32;
    let args = [point.to_be_bytes(), port.to_be_bytes(), movie.to_be_bytes()].concat();
    assert_eq!(call(0x17, &args), 0);
    assert_eq!(call(0x0B, &[]), 1);
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (2, 3, 4, 7)
    );
}

#[test]
fn classic_controller_position_fits_the_movie_and_places_the_detached_bar() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    let (movie_rect, bar_rect) = (0x300700, 0x300800);
    super::write_movie_box(&mut bus, movie_rect, (10, 20, 20, 32));
    super::write_movie_box(&mut bus, bar_rect, (40, -2, 56, 80));
    disp.movie_states.get_mut(&movie).unwrap().rendered_sample = Some(0);
    let args = position_arguments(movie_rect, 0, 0);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x24, &args),
        0
    );
    assert_eq!(disp.movie_states[&movie].box_rect, (14, 24, 16, 28));
    assert_eq!(disp.movie_states[&movie].rendered_sample, None);
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (14, 24, 16, 28)
    );

    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0A, &[0, 0]),
        0
    );
    disp.movie_states.get_mut(&movie).unwrap().rendered_sample = Some(0);
    let args = position_arguments(movie_rect, bar_rect, 3);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x24, &args),
        0
    );
    assert_eq!(disp.movie_states[&movie].box_rect, (10, 20, 16, 32));
    assert_eq!(disp.movie_states[&movie].rendered_sample, None);
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (40, -2, 56, 80)
    );
}

#[test]
fn classic_controller_position_rejects_bad_pointers_before_moving_the_movie() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    let rect = 0x300700;
    super::write_movie_box(&mut bus, rect, (10, 20, 12, 24));
    let args = position_arguments(rect, rect, 0);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, 0, 0x24, &args),
        -3000
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0A, &[0, 0]),
        0
    );
    disp.movie_states.get_mut(&movie).unwrap().rendered_sample = Some(0);
    for bad in [0, bus.ram_size() - 6, u32::MAX] {
        for (movie_rect, bar_rect) in [(bad, rect), (rect, bad)] {
            let args = position_arguments(movie_rect, bar_rect, 0);
            assert_eq!(
                classic_controller_component(
                    &mut disp, &mut cpu, &mut bus, controller, 0x24, &args,
                ),
                -50
            );
        }
    }
    assert_eq!(disp.movie_states[&movie].box_rect, (0, 0, 2, 4));
    assert_eq!(disp.movie_states[&movie].rendered_sample, Some(0));
    assert_eq!(disp.movie_controllers[&controller].bounds, (2, 0, 18, 4));
}

#[test]
fn classic_controller_rejects_wrong_selector_sizes() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    for (selector, size) in [
        (0x0A, 0),
        (0x0B, 2),
        (0x0E, 0),
        (0x0F, 2),
        (0x10, 2),
        (0x24, 8),
    ] {
        let args = &[0; 8][..size];
        assert_eq!(
            classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, selector, args),
            -50,
            "selector {selector:#x} with {size} bytes"
        );
    }
}

#[test]
fn classic_controller_draw_repairs_pixels_without_changing_time_or_rate() {
    let (mut disp, mut cpu, mut bus, movie, port, pixels) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (2, 3, 6, 11), 11);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 8, 65536),
        0
    );
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 2, port),
        0
    );
    assert_eq!(bus.read_long(pixels + 2 * 64 + 3 * 4), 0x00F01008);
    assert_eq!(bus.read_long(pixels + 5 * 64 + 10 * 4), 0x000820E0);
    assert_eq!(bus.read_long(pixels + 2 * 64 + 2 * 4), 0);
    assert_eq!(bus.read_long(pixels + 6 * 64 + 3 * 4), 0);
    assert_eq!(
        (
            disp.movie_states[&movie].current_time,
            disp.movie_states[&movie].rate
        ),
        (0, 65536)
    );
    bus.write_long(pixels + 2 * 64 + 3 * 4, 0xBAD);
    assert_eq!(
        classic_controller_component(
            &mut disp,
            &mut cpu,
            &mut bus,
            controller,
            0x18,
            &port.to_be_bytes()
        ),
        1
    );
    assert_eq!(bus.read_long(pixels + 2 * 64 + 3 * 4), 0x00F01008);
    bus.write_long(pixels + 2 * 64 + 3 * 4, 0xBAD);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 2, port + 0x1000),
        0
    );
    assert_eq!(bus.read_long(pixels + 2 * 64 + 3 * 4), 0xBAD);
    assert_eq!(disp.movie_states[&movie].rate, 65536);
    super::write_movie_box(&mut bus, 0x300700, (0, 0, 2, 4));
    cpu.write_reg(Register::D0, 0x00FA);
    cpu.write_reg(Register::A7, TEST_SP);
    bus.write_long(TEST_SP, 0x300700);
    bus.write_long(TEST_SP + 4, movie);
    disp.dispatch_toolbox(true, 0x2AA, &mut cpu, &mut bus)
        .unwrap()
        .unwrap();
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 1, 0),
        0
    );
    assert_eq!(bus.read_long(pixels), 0x00F01008);
    disp.movie_states.get_mut(&movie).unwrap().active = false;
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 2, port),
        0
    );
    assert_eq!(bus.read_long(pixels + 2 * 64 + 3 * 4), 0xBAD);
}

#[test]
fn classic_controller_idle_services_only_its_movie_and_zero_rate_stops() {
    let (mut disp, mut cpu, mut bus, movie, _, pixels) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let mut other = disp.movie_states[&movie].clone();
    other.rate = 65536;
    other.last_service_tick = Some(0);
    disp.movie_states.insert(0x300800, other);
    disp.set_tick_count_for_test(&mut bus, 0);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 8, 65536),
        0
    );
    disp.set_tick_count_for_test(&mut bus, 6);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x1A, &[]),
        1
    );
    assert_eq!(disp.movie_states[&movie].current_time, 6);
    assert_eq!(disp.movie_states[&0x300800].current_time, 0);
    assert_eq!(bus.read_long(pixels), 0x000820E0);
    disp.set_tick_count_for_test(&mut bus, 8);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 1, 0),
        0
    );
    assert_eq!(disp.movie_states[&movie].current_time, 8);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 8, 0),
        0
    );
    disp.set_tick_count_for_test(&mut bus, 10);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 1, 0),
        0
    );
    assert_eq!(disp.movie_states[&movie].current_time, 8);
}

#[test]
fn classic_controller_parameter_widths_flags_and_time_record_are_checked() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let out = 0x300900;
    for (set, get, value, width) in [(32, 33, 1, 1), (38, 39, 0xA5A55A5A, 4), (14, 15, 0xFF80, 2)] {
        bus.write_long(out, 0xCCCCCCCC);
        assert_eq!(
            classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, set, value),
            0
        );
        assert_eq!(
            classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, get, out),
            0
        );
        let expected = match width {
            1 => 0x01CCCCCC,
            2 => 0xFF80CCCC,
            _ => value,
        };
        assert_eq!(bus.read_long(out), expected);
        let bad = bus.ram_size() - width + 1;
        assert_eq!(
            classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, get, bad),
            -50
        );
    }
    assert_eq!(disp.movie_controllers[&controller].creation_flags, 11);
    assert_eq!(disp.movie_states[&movie].volume, -128);
    bus.write_long(out, 0);
    bus.write_long(out + 4, 12);
    bus.write_long(out + 8, 120);
    bus.write_long(out + 12, movie);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 12, out),
        0
    );
    assert_eq!(disp.movie_states[&movie].current_time, 6);
    bus.write_long(out + 8, 0);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 12, out),
        -50
    );
    assert_eq!(disp.movie_states[&movie].current_time, 6);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 123, 0),
        -3000
    );
}

#[test]
fn classic_controller_invalid_inputs_and_disposal_preserve_movie_ownership() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    assert_eq!(
        classic_controller_create(&mut disp, &mut cpu, &mut bus, 0xBAD, (0, 0, 2, 4), 11),
        0
    );
    assert_eq!(disp.movie_error, -2010);
    assert_eq!(
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (2, 0, 1, 4), 11),
        0
    );
    assert!(disp.movie_controllers.is_empty());
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 9, &[0; 4]),
        -50
    );
    cpu.write_reg(Register::A7, TEST_SP);
    cpu.write_reg(Register::D0, 0x018B);
    bus.write_long(TEST_SP, controller);
    disp.dispatch_toolbox(true, 0x2AA, &mut cpu, &mut bus)
        .unwrap()
        .unwrap();
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 4);
    assert!(!disp.movie_controllers.contains_key(&controller));
    assert!(!disp.synthetic_component_instances.contains(&controller));
    assert!(disp.movie_states.contains_key(&movie));
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 8, 65536),
        -3000
    );
}

#[test]
fn classic_controller_rgb_blit_scales_and_clips_without_writing_adjacent_rows() {
    let (disp, _, mut bus, _, port, pixels) = classic_controller_fixture();
    let rgb = [255, 0, 0, 0, 0, 255];
    disp.blit_rgb_into_port(&mut bus, port, (-1, -2, 1, 2), 2, 1, &rgb);
    assert_eq!(bus.read_long(pixels), 0x000000FF);
    assert_eq!(bus.read_long(pixels + 4), 0x000000FF);
    assert_eq!(bus.read_long(pixels + 8), 0);
    assert_eq!(bus.read_long(pixels + 64), 0);
    // Truncated rowBytes must not spill a declared wide surface into the next row.
    bus.write_long(pixels + 4, 0x00ABCDEF);
    bus.write_word(0x300300 + 4, 0x8000 | 4);
    disp.blit_rgb_into_port(&mut bus, port, (0, 0, 1, 4), 2, 1, &rgb);
    assert_eq!(bus.read_long(pixels), 0x00FF0000);
    assert_eq!(bus.read_long(pixels + 4), 0x00ABCDEF);
}

#[test]
fn classic_controller_attach_uses_the_window_and_point_and_close_releases_state() {
    let (mut disp, mut cpu, mut bus, movie, port, pixels) = classic_controller_fixture();
    cpu.write_reg(Register::D0, 0x21);
    cpu.write_reg(Register::A7, TEST_SP);
    bus.write_long(TEST_SP, 0);
    bus.write_long(TEST_SP + 4, u32::from_be_bytes(*b"play"));
    disp.dispatch_toolbox(true, 0x02A, &mut cpu, &mut bus)
        .unwrap()
        .unwrap();
    let controller = bus.read_long(TEST_SP + 8);
    assert_ne!(controller, 0);
    let arguments = [
        (-1i16).to_be_bytes().as_slice(),
        2i16.to_be_bytes().as_slice(),
        port.to_be_bytes().as_slice(),
        movie.to_be_bytes().as_slice(),
    ]
    .concat();
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x17, &arguments),
        0
    );
    assert_eq!(disp.movie_controllers[&controller].bounds, (-1, 2, 1, 6));
    assert_eq!(disp.movie_states[&movie].gworld_port, port);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 2, port),
        0
    );
    assert_eq!(bus.read_long(pixels + 2 * 4), 0x000820E0);
    cpu.write_reg(Register::D0, 8);
    cpu.write_reg(Register::A7, TEST_SP);
    bus.write_long(TEST_SP, controller);
    disp.dispatch_toolbox(true, 0x02A, &mut cpu, &mut bus)
        .unwrap()
        .unwrap();
    assert!(!disp.movie_controllers.contains_key(&controller));
    assert!(!disp.synthetic_component_instances.contains(&controller));
    assert!(disp.movie_states.contains_key(&movie));
}

#[test]
fn classic_controller_drawing_matches_indexed_and_rgb555_surfaces() {
    let (mut disp, mut cpu, mut bus, movie, port, pixels) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let (pixmap, table_handle, table) = (0x300300, 0x300A00, 0x300B00);
    bus.write_word(pixmap + 32, 8);
    bus.write_word(pixmap + 4, 0x8000 | 16);
    bus.write_long(pixmap + 42, table_handle);
    bus.write_long(table_handle, table);
    bus.write_word(table + 4, 0x8000);
    bus.write_word(table + 6, 2);
    for (i, color) in [[0u8, 0, 0], [240, 16, 8], [8, 32, 224]].iter().enumerate() {
        let entry = table + 8 + i as u32 * 8;
        bus.write_word(entry, i as u16);
        for (j, &value) in color.iter().enumerate() {
            bus.write_word(entry + 2 + j as u32 * 2, u16::from(value) * 257);
        }
    }
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 2, port),
        0
    );
    assert_eq!(bus.read_byte(pixels), 1);
    assert_eq!(bus.read_byte(pixels + 16), 2);
    assert_eq!(bus.read_byte(pixels + 4), 0);
    bus.fill_zeros(pixels, 640);
    bus.write_word(pixmap + 32, 16);
    bus.write_word(pixmap + 4, 0x8000 | 32);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 2, port),
        0
    );
    assert_eq!(bus.read_word(pixels), 0x7841);
    assert_eq!(bus.read_word(pixels + 32), 0x049C);
    assert_eq!(bus.read_word(pixels + 8), 0);
}

#[test]
fn classic_controller_movie_completion_stays_drawable_and_exit_clears_controllers() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    disp.set_tick_count_for_test(&mut bus, 0);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 8, 65536),
        0
    );
    disp.set_tick_count_for_test(&mut bus, 80);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 1, 0),
        0
    );
    assert_eq!(
        (
            disp.movie_states[&movie].current_time,
            disp.movie_states[&movie].rate
        ),
        (60, 0)
    );
    assert!(disp.movie_states[&movie].active);
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 2, port),
        0
    );
    cpu.write_reg(Register::D0, 2);
    cpu.write_reg(Register::A7, TEST_SP);
    disp.dispatch_toolbox(true, 0x2AA, &mut cpu, &mut bus)
        .unwrap()
        .unwrap();
    assert!(disp.movie_states.is_empty());
    assert!(disp.movie_controllers.is_empty());
    assert!(!disp.synthetic_component_instances.contains(&controller));
}

fn classic_controller_indexed_window(disp: &mut TrapDispatcher, bus: &mut MacMemoryBus, port: u32) {
    let device = disp.ensure_main_gdevice(bus);
    let device_ptr = bus.read_long(device);
    let device_pixmap = bus.read_long(bus.read_long(device_ptr + 22));
    let table = bus.read_long(device_pixmap + 42);
    let pixmap = bus.read_long(bus.read_long(port + 2));
    bus.write_word(pixmap + 32, 8);
    bus.write_word(pixmap + 4, 0x8000 | 16);
    bus.write_long(pixmap + 42, table);
    disp.window_list.push(port);
    disp.front_window = port;
}

#[test]
fn classic_controller_requests_movie_colors_and_draws_through_the_live_device_table() {
    let (mut disp, mut cpu, mut bus, movie, port, pixels) = classic_controller_fixture();
    classic_controller_indexed_window(&mut disp, &mut bus, port);
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let palette = disp.movie_controllers[&controller].palette.unwrap();
    assert_eq!(disp.window_palettes[&port].0, palette.handle);
    assert!(disp.device_clut.contains(&[0xf0f0, 0x1010, 0x0808]));
    assert!(disp.device_clut.contains(&[0x0808, 0x2020, 0xe0e0]));
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 2, port),
        0
    );
    assert_eq!(
        disp.device_clut[bus.read_byte(pixels) as usize],
        [0xf0f0, 0x1010, 0x0808]
    );
    assert_eq!(
        disp.device_clut[bus.read_byte(pixels + 16) as usize],
        [0x0808, 0x2020, 0xe0e0]
    );
    // Idle ownership checks must not recreate palettes or change the seed.
    let pixmap = bus.read_long(bus.read_long(port + 2));
    let table = bus.read_long(bus.read_long(pixmap + 42));
    let seed = bus.read_long(table);
    disp.prepare_classic_controller_palette(&mut bus, controller);
    assert_eq!(
        disp.movie_controllers[&controller].palette.unwrap().handle,
        palette.handle
    );
    assert_eq!(bus.read_long(table), seed);
}

#[test]
fn classic_controller_palette_opt_out_preserves_manual_window_requests() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    classic_controller_indexed_window(&mut disp, &mut bus, port);
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let owned = disp.movie_controllers[&controller].palette.unwrap().handle;
    assert_eq!(
        classic_controller_action(&mut disp, &mut cpu, &mut bus, controller, 38, 8),
        0
    );
    let manual = disp.create_palette_from_ctab(&mut bus, 4, 0, 2, 0);
    disp.set_window_palette_association(port, manual, -0x2000);
    disp.prepare_classic_controller_palette(&mut bus, controller);
    assert_eq!(disp.window_palettes[&port].0, manual);
    disp.dispose_classic_movie_controller(&mut bus, controller);
    assert_eq!(disp.window_palettes[&port].0, manual);
    assert!(bus.get_alloc_size(manual).is_some());
    assert!(bus.get_alloc_size(owned).is_none());
}

#[test]
fn classic_controller_palette_owners_restore_prior_associations_in_either_disposal_order() {
    for first_before_second in [false, true] {
        let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
        classic_controller_indexed_window(&mut disp, &mut bus, port);
        let prior = disp.create_palette_from_ctab(&mut bus, 4, 0, 2, 0);
        disp.set_window_palette_association(port, prior, -0x4000);
        let first =
            classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
        let p1 = disp.movie_controllers[&first].palette.unwrap().handle;
        let second =
            classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
        let p2 = disp.movie_controllers[&second].palette.unwrap().handle;
        if first_before_second {
            disp.dispose_classic_movie_controller(&mut bus, first);
            assert_eq!(disp.window_palettes[&port].0, p2);
            assert_eq!(
                disp.movie_controllers[&second].palette.unwrap().previous,
                Some((prior, -0x4000))
            );
            disp.dispose_classic_movie_controller(&mut bus, second);
        } else {
            disp.dispose_classic_movie_controller(&mut bus, second);
            assert_eq!(disp.window_palettes[&port].0, p1);
            disp.dispose_classic_movie_controller(&mut bus, first);
        }
        assert_eq!(disp.window_palettes[&port], (prior, -0x4000));
        assert!(bus.get_alloc_size(p1).is_none());
        assert!(bus.get_alloc_size(p2).is_none());
        assert!(bus.get_alloc_size(prior).is_some());
    }
}

#[test]
fn classic_controller_background_palette_waits_for_window_activation() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    classic_controller_indexed_window(&mut disp, &mut bus, port);
    disp.front_window = port + 0x1000;
    let before = *disp.device_clut;
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    assert!(disp.movie_controllers[&controller].palette.is_some());
    assert_eq!(*disp.device_clut, before);
    disp.front_window = port;
    disp.activate_palette_for_window(&mut bus, port);
    assert!(disp.device_clut.contains(&[0xf0f0, 0x1010, 0x0808]));
}

#[test]
fn classic_controller_offscreen_and_direct_color_targets_do_not_claim_window_palettes() {
    for window in [false, true] {
        let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
        if window {
            disp.window_list.push(port);
            disp.front_window = port;
        }
        let controller =
            classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
        assert!(disp.movie_controllers[&controller].palette.is_none());
        assert!(!disp.window_palettes.contains_key(&port));
    }
}

/// Issues a controller call whose action filter takes over, then checks the
/// stack frame the filter receives.
fn classic_controller_call_into_filter(
    disp: &mut TrapDispatcher,
    cpu: &mut MockCpu,
    bus: &mut MacMemoryBus,
    instance: u32,
    selector: u16,
    arguments: &[u8],
    filter: u32,
) {
    let size = arguments.len() as u32;
    cpu.write_reg(Register::A7, TEST_SP);
    cpu.write_reg(Register::D0, 0);
    cpu.write_reg(Register::PC, 0x0004_0000);
    bus.write_word(TEST_SP, size as u16);
    bus.write_word(TEST_SP + 2, selector);
    bus.write_bytes(TEST_SP + 4, arguments);
    bus.write_long(TEST_SP + 4 + size, instance);
    disp.dispatch_toolbox(true, 0x02A, cpu, bus)
        .unwrap()
        .unwrap();
    assert_eq!(cpu.read_reg(Register::PC), filter);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP - 20);
    assert_eq!(
        bus.read_long(TEST_SP - 20),
        disp.movie_controller_filter_trampoline
    );
}

/// Returns from a guest filter as Pascal code does, popping its arguments and
/// leaving `handled` in the Boolean result slot, then runs the return glue.
fn classic_controller_return_from_filter(
    disp: &mut TrapDispatcher,
    cpu: &mut MockCpu,
    bus: &mut MacMemoryBus,
    result_slot: u32,
    handled: bool,
) {
    bus.write_word(result_slot, if handled { 0x0100 } else { 0 });
    cpu.write_reg(Register::A7, result_slot);
    cpu.write_reg(Register::D0, 0x7F2A);
    disp.dispatch_toolbox(true, 0x02A, cpu, bus)
        .unwrap()
        .unwrap();
    assert_eq!(cpu.read_reg(Register::PC), 0x0004_0000);
}

#[test]
fn classic_controller_action_filter_sees_actions_before_the_controller() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let filter = 0x0005_0000u32;
    assert_eq!(
        classic_controller_component(
            &mut disp,
            &mut cpu,
            &mut bus,
            controller,
            8,
            &filter.to_be_bytes(),
        ),
        0
    );
    let play = [
        65536u32.to_be_bytes().as_slice(),
        8u16.to_be_bytes().as_slice(),
    ]
    .concat();
    classic_controller_call_into_filter(
        &mut disp, &mut cpu, &mut bus, controller, 9, &play, filter,
    );
    // pascal Boolean (*MCActionFilter)(MovieController, short *action, void *params)
    assert_eq!(bus.read_long(TEST_SP - 16), 65536);
    assert_eq!(bus.read_long(TEST_SP - 12), TEST_SP - 2);
    assert_eq!(bus.read_word(TEST_SP - 2), 8);
    assert_eq!(bus.read_long(TEST_SP - 8), controller);
    assert_eq!(disp.movie_states[&movie].rate, 0);
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, false);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 14);
    assert_eq!(bus.read_long(TEST_SP + 14), 0);
    assert_eq!(disp.movie_states[&movie].rate, 65536);
    assert!(disp.movie_controller_filter_frames.is_empty());

    // A filter that consumes the action leaves the movie alone.
    let stop = [0u32.to_be_bytes().as_slice(), 8u16.to_be_bytes().as_slice()].concat();
    classic_controller_call_into_filter(
        &mut disp, &mut cpu, &mut bus, controller, 9, &stop, filter,
    );
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, true);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 14);
    assert_eq!(cpu.read_reg(Register::D0), 0);
    assert_eq!(disp.movie_states[&movie].rate, 65536);

    // MCIdle reaches the filter as mcActionIdle with no parameters.
    classic_controller_call_into_filter(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        0x1A,
        &[],
        filter,
    );
    assert_eq!(bus.read_word(TEST_SP - 2), 1);
    assert_eq!(bus.read_long(TEST_SP - 16), 0);
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, false);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 8);
    assert_eq!(cpu.read_reg(Register::D0), 1);
}

#[test]
fn classic_controller_action_filter_rewrites_and_ref_con_forms() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let filter = 0x0005_0000u32;
    classic_controller_component(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        8,
        &filter.to_be_bytes(),
    );
    // The original form may rewrite the action it receives by address.
    let step = [
        65536u32.to_be_bytes().as_slice(),
        0x1234u16.to_be_bytes().as_slice(),
    ]
    .concat();
    classic_controller_call_into_filter(
        &mut disp, &mut cpu, &mut bus, controller, 9, &step, filter,
    );
    bus.write_word(TEST_SP - 2, 8);
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, false);
    assert_eq!(disp.movie_states[&movie].rate, 65536);

    // pascal Boolean (*MCActionFilterWithRefCon)(MovieController, short action,
    //     void *params, long refCon)
    let arguments = [0x1357_9BDFu32.to_be_bytes(), filter.to_be_bytes()].concat();
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x2D, &arguments),
        0
    );
    let stop = [0u32.to_be_bytes().as_slice(), 8u16.to_be_bytes().as_slice()].concat();
    classic_controller_call_into_filter(
        &mut disp, &mut cpu, &mut bus, controller, 9, &stop, filter,
    );
    assert_eq!(bus.read_long(TEST_SP - 16), 0x1357_9BDF);
    assert_eq!(bus.read_long(TEST_SP - 12), 0);
    assert_eq!(bus.read_word(TEST_SP - 8), 8);
    assert_eq!(bus.read_long(TEST_SP - 6), controller);
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 2, false);
    assert_eq!(disp.movie_states[&movie].rate, 0);

    // Removing the filter returns the controller to acting directly.
    classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 8, &[0; 4]);
    let play = [
        65536u32.to_be_bytes().as_slice(),
        8u16.to_be_bytes().as_slice(),
    ]
    .concat();
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 9, &play),
        0
    );
    assert_eq!(disp.movie_states[&movie].rate, 65536);
}

#[test]
fn classic_controller_get_ind_movie_returns_its_only_movie() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 5, &[0, 0]),
        movie as i32
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 5, &[0, 1]),
        0
    );
}

#[test]
fn classic_controller_action_filter_hears_when_idle_ends_playback() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    disp.set_tick_count_for_test(&mut bus, 0);
    let play = [
        65536u32.to_be_bytes().as_slice(),
        8u16.to_be_bytes().as_slice(),
    ]
    .concat();
    classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 9, &play);
    let filter = 0x0005_0000u32;
    classic_controller_component(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        8,
        &filter.to_be_bytes(),
    );

    // Idle time short of the end leaves the movie playing: one filter call.
    disp.set_tick_count_for_test(&mut bus, 30);
    classic_controller_call_into_filter(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        0x1A,
        &[],
        filter,
    );
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, false);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 8);
    assert_eq!(disp.movie_states[&movie].rate, 65536);

    // Idle time past the end stops the movie, and the filter then sees
    // mcActionPlay with a zero rate before MCIdle returns.
    disp.set_tick_count_for_test(&mut bus, 90);
    classic_controller_call_into_filter(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        0x1A,
        &[],
        filter,
    );
    bus.write_word(TEST_SP - 4, 0);
    cpu.write_reg(Register::A7, TEST_SP - 4);
    cpu.write_reg(Register::D0, 0x7F2A);
    disp.dispatch_toolbox(true, 0x02A, &mut cpu, &mut bus)
        .unwrap()
        .unwrap();
    assert_eq!(disp.movie_states[&movie].rate, 0);
    assert_eq!(cpu.read_reg(Register::PC), filter);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP - 20);
    assert_eq!(bus.read_word(TEST_SP - 2), 8);
    assert_eq!(bus.read_long(TEST_SP - 16), 0);
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, false);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 8);
    assert_eq!(cpu.read_reg(Register::D0), 1);
    assert!(disp.movie_controller_filter_frames.is_empty());
}

#[test]
fn classic_controller_action_filter_result_follows_the_form_it_was_called_in() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let filter = 0x0005_0000u32;
    let arguments = [0x2468u32.to_be_bytes(), filter.to_be_bytes()].concat();
    classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x2D, &arguments);
    let play = [
        65536u32.to_be_bytes().as_slice(),
        8u16.to_be_bytes().as_slice(),
    ]
    .concat();
    classic_controller_call_into_filter(
        &mut disp, &mut cpu, &mut bus, controller, 9, &play, filter,
    );
    // The filter removes itself while running, then consumes the action.
    disp.movie_controllers
        .get_mut(&controller)
        .unwrap()
        .action_filter = 0;
    disp.movie_controllers
        .get_mut(&controller)
        .unwrap()
        .action_filter_ref_con = None;
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 2, true);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 14);
    assert_eq!(disp.movie_states[&movie].rate, 0);
}

#[test]
fn classic_controller_idle_performs_an_action_its_filter_rewrites() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    disp.set_tick_count_for_test(&mut bus, 0);
    let play = [
        65536u32.to_be_bytes().as_slice(),
        8u16.to_be_bytes().as_slice(),
    ]
    .concat();
    classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 9, &play);
    let filter = 0x0005_0000u32;
    classic_controller_component(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        8,
        &filter.to_be_bytes(),
    );
    disp.set_tick_count_for_test(&mut bus, 30);
    classic_controller_call_into_filter(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        0x1A,
        &[],
        filter,
    );
    // mcActionIdle becomes mcActionPlay with MCIdle's zero parameter.
    bus.write_word(TEST_SP - 2, 8);
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, false);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 8);
    assert_eq!(cpu.read_reg(Register::D0), 1);
    assert_eq!(disp.movie_states[&movie].rate, 0);
    assert_eq!(disp.movie_states[&movie].current_time, 0);
    assert!(disp.movie_controller_filter_frames.is_empty());
}

#[test]
fn classic_controller_action_filter_runs_through_an_auto_pop_component_call() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let filter = 0x0005_0000u32;
    classic_controller_component(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        8,
        &filter.to_be_bytes(),
    );
    // Called through the trap's saved address: the caller's return address
    // sits on top of the stack, above the component selector.
    let caller_pc = 0x0031_2200;
    let sp = TEST_SP - 4;
    bus.write_long(sp, caller_pc);
    bus.write_long(TEST_SP, 0x0006_0009);
    bus.write_long(TEST_SP + 4, 65536);
    bus.write_word(TEST_SP + 8, 8);
    bus.write_long(TEST_SP + 10, controller);
    cpu.write_reg(Register::A7, sp);
    cpu.write_reg(Register::D0, 0);
    cpu.write_reg(Register::PC, 0x0031_2302);
    disp.dispatch(0xAC2A, &mut cpu, &mut bus).unwrap();
    assert_eq!(cpu.read_reg(Register::PC), filter);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP - 20);
    assert!(!disp.preserve_auto_pop_pc_once);

    bus.write_word(TEST_SP - 4, 0);
    cpu.write_reg(Register::A7, TEST_SP - 4);
    cpu.write_reg(Register::D0, 0x7F2A);
    cpu.write_reg(Register::PC, disp.movie_controller_filter_trampoline + 8);
    disp.dispatch(0xA82A, &mut cpu, &mut bus).unwrap();
    assert_eq!(cpu.read_reg(Register::PC), caller_pc);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 14);
    assert_eq!(bus.read_long(TEST_SP + 14), 0);
    assert_eq!(disp.movie_states[&movie].rate, 65536);
}

#[test]
fn classic_controller_filter_return_survives_a_chained_component_dispatch_patch() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let filter = 0x0005_0000u32;
    classic_controller_component(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        8,
        &filter.to_be_bytes(),
    );
    let play = [
        65536u32.to_be_bytes().as_slice(),
        8u16.to_be_bytes().as_slice(),
    ]
    .concat();
    classic_controller_call_into_filter(
        &mut disp, &mut cpu, &mut bus, controller, 9, &play, filter,
    );
    // The return glue's request reaches the saved address through a patch,
    // so the auto-pop gateway takes the long on top of the stack as a
    // return address.
    bus.write_word(TEST_SP - 4, 0);
    cpu.write_reg(Register::A7, TEST_SP - 4);
    cpu.write_reg(Register::D0, 0x7F2A);
    cpu.write_reg(Register::PC, 0x0031_2302);
    disp.dispatch(0xAC2A, &mut cpu, &mut bus).unwrap();
    assert_eq!(cpu.read_reg(Register::PC), 0x0004_0000);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 14);
    assert_eq!(bus.read_long(TEST_SP + 14), 0);
    assert_eq!(disp.movie_states[&movie].rate, 65536);
    assert!(!disp.preserve_auto_pop_pc_once);
}

#[test]
fn classic_controller_draw_reaches_the_action_filter() {
    let (mut disp, mut cpu, mut bus, movie, port, pixels) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let filter = 0x0005_0000u32;
    classic_controller_component(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        8,
        &filter.to_be_bytes(),
    );
    bus.write_long(pixels, 0x1234_5678);
    classic_controller_call_into_filter(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        0x18,
        &port.to_be_bytes(),
        filter,
    );
    assert_eq!(bus.read_word(TEST_SP - 2), 2); // mcActionDraw
    assert_eq!(bus.read_long(TEST_SP - 16), port);
    // A filter that draws for itself leaves the controller's pixels alone.
    classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, true);
    assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 12);
    assert_eq!(cpu.read_reg(Register::D0), 1);
    assert_eq!(bus.read_long(pixels), 0x1234_5678);
}

#[test]
fn classic_controller_position_keeps_the_natural_aspect_after_shrinking() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    let rect = 0x300700;
    super::write_movie_box(&mut bus, rect, (0, 0, 2, 3));
    let args = position_arguments(rect, 0, 0);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x24, &args),
        0
    );
    assert_eq!(disp.movie_states[&movie].box_rect, (0, 0, 1, 3));
    super::write_movie_box(&mut bus, rect, (0, 0, 12, 12));
    let args = position_arguments(rect, 0, 3);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x24, &args),
        0
    );
    assert_eq!(disp.movie_states[&movie].box_rect, (0, 0, 6, 12));
}

#[test]
fn classic_controller_position_uses_the_display_size_not_the_frame_size() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    // The track displays its 4x2 frames at 4x6.
    disp.movie_states.get_mut(&movie).unwrap().natural_box = (0, 0, 6, 4);
    let rect = 0x300700;
    super::write_movie_box(&mut bus, rect, (0, 0, 12, 12));
    let args = position_arguments(rect, 0, 3);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x24, &args),
        0
    );
    assert_eq!(disp.movie_states[&movie].box_rect, (0, 0, 12, 8));
}

#[test]
fn classic_controller_treats_a_movie_without_a_picture_as_its_default_box() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    // A sound track's header gives no display dimensions.
    let atom = |kind: &[u8; 4], payload: &[u8]| {
        let mut bytes = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        bytes.extend_from_slice(kind);
        bytes.extend_from_slice(payload);
        bytes
    };
    let moov = atom(b"moov", &atom(b"trak", &atom(b"tkhd", &[0; 84])));
    let (bounds, duration, time_scale) = super::quicktime_movie_metadata(&moov);
    assert_eq!(bounds, (0, 0, 120, 160));
    let mut sound_only = super::MovieState::new(0, -1, 1, bounds, duration, time_scale);
    sound_only.gworld_port = port;
    disp.movie_states.insert(movie, sound_only);
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 120, 160), 0);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0A, &[0, 0]),
        0
    );
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (120, 0, 136, 160)
    );
    let (movie_rect, bar_rect) = (0x300700, 0x300800);
    super::write_movie_box(&mut bus, movie_rect, (10, 20, 70, 100));
    super::write_movie_box(&mut bus, bar_rect, (70, 20, 86, 100));
    let args = position_arguments(movie_rect, bar_rect, 1);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x24, &args),
        0
    );
    assert_eq!(disp.movie_states[&movie].box_rect, (10, 20, 70, 100));
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (70, 20, 86, 100)
    );
}

#[test]
fn classic_controller_position_moves_every_attached_controller_of_the_movie() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let create = |disp: &mut TrapDispatcher, cpu: &mut MockCpu, bus: &mut MacMemoryBus| {
        classic_controller_create(disp, cpu, bus, movie, (0, 0, 2, 4), 0)
    };
    let first = create(&mut disp, &mut cpu, &mut bus);
    let second = create(&mut disp, &mut cpu, &mut bus);
    let detached = create(&mut disp, &mut cpu, &mut bus);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, detached, 0x0A, &[0, 0]),
        0
    );
    let rect = 0x300700;
    super::write_movie_box(&mut bus, rect, (10, 20, 20, 32));
    let args = position_arguments(rect, 0, 0);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, first, 0x24, &args),
        0
    );
    assert_eq!(disp.movie_states[&movie].box_rect, (14, 24, 16, 28));
    for controller in [first, second] {
        assert_eq!(
            classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
            (14, 24, 16, 28)
        );
    }
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, detached),
        (2, 0, 18, 4)
    );
}

#[test]
fn classic_controller_new_attached_controller_moves_attached_siblings() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    let create = |disp: &mut TrapDispatcher, cpu: &mut MockCpu, bus: &mut MacMemoryBus| {
        classic_controller_create(disp, cpu, bus, movie, (0, 0, 2, 4), 0)
    };
    let first = create(&mut disp, &mut cpu, &mut bus);
    let second = create(&mut disp, &mut cpu, &mut bus);
    let detached = create(&mut disp, &mut cpu, &mut bus);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, detached, 0x0A, &[0, 0]),
        0
    );
    let point = 0x0007_0005u32;
    let args = [point.to_be_bytes(), port.to_be_bytes(), movie.to_be_bytes()].concat();
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, second, 0x17, &args),
        0
    );
    for controller in [first, second] {
        assert_eq!(
            classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
            (7, 5, 9, 9)
        );
    }
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, detached),
        (2, 0, 18, 4)
    );
}

#[test]
fn classic_controller_movie_changed_follows_a_new_movie_box() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let attached = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    let detached = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, detached, 0x0A, &[0, 0]),
        0
    );
    // SetMovieBox moves the movie behind the controllers' backs.
    disp.movie_states.get_mut(&movie).unwrap().box_rect = (20, 30, 22, 34);
    assert_eq!(
        classic_controller_component(
            &mut disp,
            &mut cpu,
            &mut bus,
            attached,
            0x14,
            &movie.to_be_bytes()
        ),
        0
    );
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, attached),
        (20, 30, 22, 34)
    );
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, detached),
        (2, 0, 18, 4)
    );
}

#[test]
fn classic_controller_position_rejects_an_empty_detached_bar_before_moving_anything() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 0);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0A, &[0, 0]),
        0
    );
    disp.movie_states.get_mut(&movie).unwrap().rendered_sample = Some(0);
    let (movie_rect, bar_rect) = (0x300700, 0x300800);
    super::write_movie_box(&mut bus, movie_rect, (10, 20, 20, 32));
    for bar in [(40, 20, 40, 80), (56, 20, 40, 80), (40, 80, 56, 20)] {
        super::write_movie_box(&mut bus, bar_rect, bar);
        let args = position_arguments(movie_rect, bar_rect, 0);
        assert_eq!(
            classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x24, &args),
            -50
        );
    }
    assert_eq!(disp.movie_states[&movie].box_rect, (0, 0, 2, 4));
    assert_eq!(disp.movie_states[&movie].rendered_sample, Some(0));
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (2, 0, 18, 4)
    );
}

#[test]
fn classic_controller_attached_bounds_are_the_fitted_movie_from_creation() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (2, 3, 6, 11), 0);
    assert_eq!(disp.movie_states[&movie].box_rect, (3, 5, 5, 9));
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        (3, 5, 5, 9)
    );
    let sibling = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (2, 3, 6, 11), 0);
    for attach in [0u8, 1] {
        assert_eq!(
            classic_controller_component(
                &mut disp,
                &mut cpu,
                &mut bus,
                controller,
                0x0A,
                &[attach, 0]
            ),
            0
        );
    }
    for instance in [controller, sibling] {
        assert_eq!(
            classic_controller_bounds(&mut disp, &mut cpu, &mut bus, instance),
            (3, 5, 5, 9)
        );
    }
}

#[test]
fn classic_controller_attached_siblings_follow_the_movie_to_another_window() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    let other_port = 0x301000;
    bus.write_word(other_port + 6, 0xC000);
    bus.write_long(other_port + 2, bus.read_long(port + 2));
    let create = |disp: &mut TrapDispatcher, cpu: &mut MockCpu, bus: &mut MacMemoryBus| {
        classic_controller_create(disp, cpu, bus, movie, (0, 0, 2, 4), 0)
    };
    let first = create(&mut disp, &mut cpu, &mut bus);
    let second = create(&mut disp, &mut cpu, &mut bus);
    let detached = create(&mut disp, &mut cpu, &mut bus);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, detached, 0x0A, &[0, 0]),
        0
    );
    let args = [
        0u32.to_be_bytes(),
        other_port.to_be_bytes(),
        movie.to_be_bytes(),
    ]
    .concat();
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, second, 0x17, &args),
        0
    );
    let mut controller_port = |disp: &mut TrapDispatcher, instance| {
        classic_controller_component(disp, &mut cpu, &mut bus, instance, 0x0D, &[]) as u32
    };
    assert_eq!(controller_port(&mut disp, first), other_port);
    assert_eq!(controller_port(&mut disp, second), other_port);
    assert_eq!(controller_port(&mut disp, detached), port);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, detached, 0x0A, &[1, 0]),
        0
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, detached, 0x0D, &[]) as u32,
        other_port
    );
}

#[test]
fn classic_controller_attached_sibling_palettes_follow_the_movie_to_another_window() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    classic_controller_indexed_window(&mut disp, &mut bus, port);
    let prior = disp.create_palette_from_ctab(&mut bus, 4, 0, 2, 0);
    disp.set_window_palette_association(port, prior, -0x4000);
    let first = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let second = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let other_window = 0x301000;
    bus.write_word(other_window + 6, 0xC000);
    bus.write_long(other_window + 2, bus.read_long(port + 2));
    classic_controller_indexed_window(&mut disp, &mut bus, other_window);
    let args = [
        0u32.to_be_bytes(),
        other_window.to_be_bytes(),
        movie.to_be_bytes(),
    ]
    .concat();
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, second, 0x17, &args),
        0
    );
    assert_eq!(disp.window_palettes[&port], (prior, -0x4000));
    for controller in [first, second] {
        assert_eq!(
            disp.movie_controllers[&controller]
                .palette
                .map(|p| p.window),
            Some(other_window)
        );
    }
}

#[test]
fn classic_controller_reattached_palette_follows_a_movie_moved_while_detached() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    classic_controller_indexed_window(&mut disp, &mut bus, port);
    let prior = disp.create_palette_from_ctab(&mut bus, 4, 0, 2, 0);
    disp.set_window_palette_association(port, prior, -0x4000);
    let first = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let second = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, first, 0x0A, &[0, 0]),
        0
    );
    let other_window = 0x301000;
    bus.write_word(other_window + 6, 0xC000);
    bus.write_long(other_window + 2, bus.read_long(port + 2));
    classic_controller_indexed_window(&mut disp, &mut bus, other_window);
    let args = [
        0u32.to_be_bytes(),
        other_window.to_be_bytes(),
        movie.to_be_bytes(),
    ]
    .concat();
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, second, 0x17, &args),
        0
    );
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, first, 0x0A, &[1, 0]),
        0
    );
    assert_eq!(disp.window_palettes[&port], (prior, -0x4000));
    for controller in [first, second] {
        assert_eq!(
            disp.movie_controllers[&controller]
                .palette
                .map(|p| p.window),
            Some(other_window)
        );
    }
}

#[test]
fn classic_controller_movie_changed_moves_palettes_to_the_movies_new_window() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    classic_controller_indexed_window(&mut disp, &mut bus, port);
    let prior = disp.create_palette_from_ctab(&mut bus, 4, 0, 2, 0);
    disp.set_window_palette_association(port, prior, -0x4000);
    let first = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let second = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let other_window = 0x301000;
    bus.write_word(other_window + 6, 0xC000);
    bus.write_long(other_window + 2, bus.read_long(port + 2));
    classic_controller_indexed_window(&mut disp, &mut bus, other_window);
    disp.movie_states.get_mut(&movie).unwrap().gworld_port = other_window;
    assert_eq!(
        classic_controller_component(
            &mut disp,
            &mut cpu,
            &mut bus,
            first,
            0x14,
            &movie.to_be_bytes()
        ),
        0
    );
    assert_eq!(disp.window_palettes[&port], (prior, -0x4000));
    for controller in [first, second] {
        assert_eq!(disp.movie_controllers[&controller].port, other_window);
        assert_eq!(
            disp.movie_controllers[&controller]
                .palette
                .map(|p| p.window),
            Some(other_window)
        );
    }
}

#[test]
fn classic_controller_detached_palette_follows_the_movie_but_its_bar_stays() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    classic_controller_indexed_window(&mut disp, &mut bus, port);
    let prior = disp.create_palette_from_ctab(&mut bus, 4, 0, 2, 0);
    disp.set_window_palette_association(port, prior, -0x4000);
    let first = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let second = classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, first, 0x0A, &[0, 0]),
        0
    );
    let bar = classic_controller_bounds(&mut disp, &mut cpu, &mut bus, first);
    let other_window = 0x301000;
    bus.write_word(other_window + 6, 0xC000);
    bus.write_long(other_window + 2, bus.read_long(port + 2));
    classic_controller_indexed_window(&mut disp, &mut bus, other_window);
    let args = [
        0u32.to_be_bytes(),
        other_window.to_be_bytes(),
        movie.to_be_bytes(),
    ]
    .concat();
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, second, 0x17, &args),
        0
    );
    assert_eq!(disp.window_palettes[&port], (prior, -0x4000));
    assert_eq!(disp.movie_controllers[&first].port, port);
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, first),
        bar
    );
    for controller in [first, second] {
        assert_eq!(
            disp.movie_controllers[&controller]
                .palette
                .map(|p| p.window),
            Some(other_window)
        );
    }
}

#[test]
fn classic_controller_detached_gains_a_palette_when_its_movie_enters_an_indexed_window() {
    let (mut disp, mut cpu, mut bus, movie, port, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    assert!(disp.movie_controllers[&controller].palette.is_none());
    assert_eq!(
        classic_controller_component(&mut disp, &mut cpu, &mut bus, controller, 0x0A, &[0, 0]),
        0
    );
    let bar = classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller);
    let other_window = 0x301000;
    bus.write_word(other_window + 6, 0xC000);
    bus.write_long(other_window + 2, bus.read_long(port + 2));
    classic_controller_indexed_window(&mut disp, &mut bus, other_window);
    disp.movie_states.get_mut(&movie).unwrap().gworld_port = other_window;
    assert_eq!(
        classic_controller_component(
            &mut disp,
            &mut cpu,
            &mut bus,
            controller,
            0x14,
            &movie.to_be_bytes()
        ),
        0
    );
    let palette = disp.movie_controllers[&controller].palette.unwrap();
    assert_eq!(palette.window, other_window);
    assert_eq!(disp.window_palettes[&other_window].0, palette.handle);
    assert_eq!(disp.movie_controllers[&controller].port, port);
    assert_eq!(
        classic_controller_bounds(&mut disp, &mut cpu, &mut bus, controller),
        bar
    );
}

#[test]
fn classic_controller_tells_its_filter_when_showing_or_hiding_changes_its_size() {
    let (mut disp, mut cpu, mut bus, movie, _, _) = classic_controller_fixture();
    let controller =
        classic_controller_create(&mut disp, &mut cpu, &mut bus, movie, (0, 0, 2, 4), 11);
    let filter = 0x0005_0000u32;
    classic_controller_component(
        &mut disp,
        &mut cpu,
        &mut bus,
        controller,
        8,
        &filter.to_be_bytes(),
    );
    // Created hidden (mcNotVisible in its flags): show it, then hide it again.
    for (visible, handled) in [(1u8, false), (0, true)] {
        classic_controller_call_into_filter(
            &mut disp,
            &mut cpu,
            &mut bus,
            controller,
            0x0E,
            &[visible, 0],
            filter,
        );
        // mcActionControllerSizeChanged, with no parameters, after the
        // visibility has changed so the filter can size its window to match.
        assert_eq!(bus.read_word(TEST_SP - 2), 26);
        assert_eq!(bus.read_long(TEST_SP - 16), 0);
        assert_eq!(
            disp.movie_controllers[&controller].creation_flags & 8 == 0,
            visible != 0
        );
        classic_controller_return_from_filter(&mut disp, &mut cpu, &mut bus, TEST_SP - 4, handled);
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 10);
        assert_eq!(bus.read_long(TEST_SP + 10), 0);
        assert_eq!(cpu.read_reg(Register::D0), 0);
        assert!(disp.movie_controller_filter_frames.is_empty());
        // Asking for the visibility it already has is not a size change.
        assert_eq!(
            classic_controller_component(
                &mut disp,
                &mut cpu,
                &mut bus,
                controller,
                0x0E,
                &[visible, 0],
            ),
            0
        );
        assert!(disp.movie_controller_filter_frames.is_empty());
    }
}
