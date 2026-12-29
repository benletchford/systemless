use super::*;
use crate::loader::ppc::classic_gl_framebuffer::ClassicGlColorBuffer;

const W: u32 = 8;
const H: u32 = 8;

fn context() -> (GlContext, ClassicGlFramebuffer) {
    let mut ctx = GlContext::new(true);
    ctx.attach_drawable(W, H);
    (ctx, ClassicGlFramebuffer::new(W, H, true).unwrap())
}

fn run(ctx: &mut GlContext, fb: &mut ClassicGlFramebuffer, calls: Vec<GlCall>) {
    let mut target = Some(fb);
    for call in calls {
        ctx.submit(call, &mut target);
    }
}

fn pixel(fb: &ClassicGlFramebuffer, x: u32, y: u32) -> [u8; 4] {
    fb.pixel(ClassicGlColorBuffer::Back, x, y).unwrap()
}

fn ortho() -> Vec<GlCall> {
    vec![
        GlCall::MatrixMode(PROJECTION),
        GlCall::LoadMatrix(Mat4::IDENTITY),
        GlCall::MultMatrix(Mat4::ortho(0.0, f64::from(W), 0.0, f64::from(H), -1.0, 1.0)),
        GlCall::MatrixMode(MODELVIEW),
        GlCall::LoadMatrix(Mat4::IDENTITY),
    ]
}

fn quad(x0: f32, y0: f32, x1: f32, y1: f32, z: f32) -> Vec<GlCall> {
    vec![
        GlCall::Begin(QUADS),
        GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
        GlCall::Vertex([x0, y0, z, 1.0]),
        GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
        GlCall::Vertex([x1, y0, z, 1.0]),
        GlCall::TexCoord(0, [1.0, 1.0, 0.0, 1.0]),
        GlCall::Vertex([x1, y1, z, 1.0]),
        GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
        GlCall::Vertex([x0, y1, z, 1.0]),
        GlCall::End,
    ]
}

#[test]
fn clear_writes_the_back_buffer_with_the_clear_color() {
    let (mut ctx, mut fb) = context();
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::ClearColor([1.0, 0.5, 0.0, 1.0]),
            GlCall::Clear(COLOR_BUFFER_BIT),
        ],
    );
    assert_eq!(pixel(&fb, 3, 3), [255, 128, 0, 255]);
    assert_eq!(
        fb.pixel(ClassicGlColorBuffer::Front, 3, 3),
        Some([0, 0, 0, 0])
    );
}

#[test]
fn ortho_rect_covers_exactly_the_specified_pixels() {
    let (mut ctx, mut fb) = context();
    let mut calls = ortho();
    calls.push(GlCall::Color([0.0, 1.0, 0.0, 1.0]));
    calls.push(GlCall::Rect([2.0, 2.0, 5.0, 4.0]));
    run(&mut ctx, &mut fb, calls);
    for y in 0..H {
        for x in 0..W {
            let inside = (2..5).contains(&x) && (2..4).contains(&y);
            assert_eq!(pixel(&fb, x, y)[1] == 255, inside, "pixel {x},{y}");
        }
    }
}

#[test]
fn adjacent_triangles_never_cover_a_shared_pixel_twice() {
    let (mut ctx, mut fb) = context();
    let mut calls = ortho();
    calls.extend([
        GlCall::Enable(BLEND, true),
        GlCall::BlendFunc(ONE, ONE),
        GlCall::Color([0.25, 0.0, 0.0, 1.0]),
        GlCall::Begin(TRIANGLES),
        GlCall::Vertex([0.0, 0.0, 0.0, 1.0]),
        GlCall::Vertex([8.0, 0.0, 0.0, 1.0]),
        GlCall::Vertex([8.0, 8.0, 0.0, 1.0]),
        GlCall::Vertex([0.0, 0.0, 0.0, 1.0]),
        GlCall::Vertex([8.0, 8.0, 0.0, 1.0]),
        GlCall::Vertex([0.0, 8.0, 0.0, 1.0]),
        GlCall::End,
    ]);
    run(&mut ctx, &mut fb, calls);
    for y in 0..H {
        for x in 0..W {
            assert_eq!(pixel(&fb, x, y)[0], 64, "pixel {x},{y}");
        }
    }
}

#[test]
fn depth_test_keeps_the_nearer_surface_regardless_of_order() {
    let (mut ctx, mut fb) = context();
    let mut calls = ortho();
    calls.extend([
        GlCall::Enable(DEPTH_TEST, true),
        GlCall::ClearDepth(1.0),
        GlCall::Clear(DEPTH_BUFFER_BIT | COLOR_BUFFER_BIT),
        GlCall::Color([1.0, 0.0, 0.0, 1.0]),
    ]);
    // Ortho maps eye z to depth with near = -1, so larger z is nearer.
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, 0.5));
    calls.push(GlCall::Color([0.0, 0.0, 1.0, 1.0]));
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, -0.5));
    run(&mut ctx, &mut fb, calls);
    assert_eq!(pixel(&fb, 4, 4), [255, 0, 0, 255]);
}

#[test]
fn textures_modulate_the_fragment_color_with_nearest_sampling() {
    let (mut ctx, mut fb) = context();
    let checker = vec![
        [1.0, 1.0, 1.0, 1.0],
        [0.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 0.0, 1.0],
        [1.0, 1.0, 1.0, 1.0],
    ];
    let mut calls = ortho();
    calls.extend([
        GlCall::BindTexture(TEXTURE_2D, 7),
        GlCall::TexImage2D {
            level: 0,
            internal: RGBA,
            width: 2,
            height: 2,
            pixels: Some(Rc::new(checker)),
        },
        GlCall::TexParameter(
            TEXTURE_2D,
            TEXTURE_MIN_FILTER,
            [NEAREST as f32, 0.0, 0.0, 0.0],
        ),
        GlCall::TexParameter(
            TEXTURE_2D,
            TEXTURE_MAG_FILTER,
            [NEAREST as f32, 0.0, 0.0, 0.0],
        ),
        GlCall::Enable(TEXTURE_2D, true),
        GlCall::Color([1.0, 0.0, 1.0, 1.0]),
    ]);
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, 0.0));
    run(&mut ctx, &mut fb, calls);
    assert_eq!(pixel(&fb, 1, 1), [255, 0, 255, 255]);
    assert_eq!(pixel(&fb, 6, 1), [0, 0, 0, 255]);
    assert_eq!(pixel(&fb, 6, 6), [255, 0, 255, 255]);
}

#[test]
fn mipmap_incomplete_texture_samples_its_base_level() {
    let (mut ctx, mut fb) = context();
    let mut calls = ortho();
    calls.extend([
        GlCall::BindTexture(TEXTURE_2D, 3),
        GlCall::TexImage2D {
            level: 0,
            internal: RGB,
            width: 2,
            height: 2,
            pixels: Some(Rc::new(vec![[1.0, 0.0, 1.0, 1.0]; 4])),
        },
        GlCall::Enable(TEXTURE_2D, true),
        GlCall::Color([1.0, 1.0, 1.0, 1.0]),
    ]);
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, 0.0));
    run(&mut ctx, &mut fb, calls);
    // The default NEAREST_MIPMAP_LINEAR filter with only level 0 specified
    // still textures from the base level.
    assert_eq!(pixel(&fb, 4, 4), [255, 0, 255, 255]);
}

#[test]
fn display_lists_record_in_compile_mode_and_replay_on_call() {
    let (mut ctx, mut fb) = context();
    run(&mut ctx, &mut fb, ortho());
    ctx.compiling = Some((5, false, Vec::new()));
    let mut calls = vec![GlCall::Color([0.0, 0.0, 1.0, 1.0])];
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, 0.0));
    run(&mut ctx, &mut fb, calls);
    let (list, _, recorded) = ctx.compiling.take().unwrap();
    ctx.lists.insert(list, Rc::new(recorded));
    assert_eq!(pixel(&fb, 4, 4), [0, 0, 0, 0], "compile mode must not draw");
    run(&mut ctx, &mut fb, vec![GlCall::CallList(5)]);
    assert_eq!(pixel(&fb, 4, 4), [0, 0, 255, 255]);
}

#[test]
fn entry_points_decode_powerpc_registers() {
    let (mut ctx, mut fb) = context();
    let mut cpu = PpcCpu::new();
    let mut memory = PpcSectionMem::new();
    // glClearColor(0.0, 0.0, 1.0, 1.0): four floats in f1-f4.
    cpu.fpr[3] = 1.0f64.to_bits();
    cpu.fpr[4] = 1.0f64.to_bits();
    let clear_color = GlFunction::from_name("glClearColor").unwrap();
    call(&mut ctx, Some(&mut fb), clear_color, &cpu, &mut memory);
    cpu.gpr[3] = COLOR_BUFFER_BIT;
    call(
        &mut ctx,
        Some(&mut fb),
        GlFunction::from_name("glClear").unwrap(),
        &cpu,
        &mut memory,
    );
    assert_eq!(pixel(&fb, 0, 0), [0, 0, 255, 255]);
    cpu.gpr[3] = 0xFFFF_FFFF;
    call(
        &mut ctx,
        Some(&mut fb),
        GlFunction::from_name("glClear").unwrap(),
        &cpu,
        &mut memory,
    );
    assert!(matches!(
        call(
            &mut ctx,
            Some(&mut fb),
            GlFunction::from_name("glGetError").unwrap(),
            &cpu,
            &mut memory
        ),
        GlResult::Value(INVALID_VALUE)
    ));
}

#[test]
fn get_string_returns_terminated_guest_strings() {
    let (mut ctx, _) = context();
    let mut cpu = PpcCpu::new();
    let mut memory = PpcSectionMem::new();
    memory.add_region(super::super::PPC_IMPORT_DATA_BASE, vec![0; 0x1000]);
    cpu.gpr[3] = VERSION;
    let GlResult::Value(pointer) = call(
        &mut ctx,
        None,
        GlFunction::from_name("glGetString").unwrap(),
        &cpu,
        &mut memory,
    ) else {
        panic!("glGetString returns a pointer");
    };
    let bytes = super::super::memory::ppc_memory_read_bytes(&mut memory, pointer, 4).unwrap();
    assert_eq!(&bytes, b"1.2 ");
}

#[test]
fn read_pixels_packs_bottom_up_rgba_bytes() {
    let (mut ctx, mut fb) = context();
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::ClearColor([0.0, 1.0, 0.0, 1.0]),
            GlCall::Clear(COLOR_BUFFER_BIT),
        ],
    );
    let mut cpu = PpcCpu::new();
    let mut memory = PpcSectionMem::new();
    memory.add_region(0x1000, vec![0; 64]);
    cpu.gpr[3] = 0;
    cpu.gpr[4] = 0;
    cpu.gpr[5] = 2;
    cpu.gpr[6] = 1;
    cpu.gpr[7] = RGBA;
    cpu.gpr[8] = UNSIGNED_BYTE;
    cpu.gpr[9] = 0x1000;
    call(
        &mut ctx,
        Some(&mut fb),
        GlFunction::from_name("glReadPixels").unwrap(),
        &cpu,
        &mut memory,
    );
    let bytes = super::super::memory::ppc_memory_read_bytes(&mut memory, 0x1000, 8).unwrap();
    assert_eq!(bytes, vec![0, 255, 0, 255, 0, 255, 0, 255]);
}

#[test]
fn alpha_test_and_stencil_reject_fragments() {
    let (mut ctx, mut fb) = context();
    let mut calls = ortho();
    calls.extend([
        GlCall::Enable(STENCIL_TEST, true),
        GlCall::StencilFunc(ALWAYS, 1, 0xFF),
        GlCall::StencilOp(KEEP, KEEP, REPLACE),
        GlCall::Color([1.0, 0.0, 0.0, 1.0]),
    ]);
    calls.extend(quad(0.0, 0.0, 4.0, 8.0, 0.0));
    calls.extend([
        GlCall::StencilFunc(EQUAL, 1, 0xFF),
        GlCall::StencilOp(KEEP, KEEP, KEEP),
        GlCall::Color([0.0, 1.0, 0.0, 1.0]),
    ]);
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, 0.0));
    calls.extend([
        GlCall::Enable(STENCIL_TEST, false),
        GlCall::Enable(ALPHA_TEST, true),
        GlCall::AlphaFunc(GREATER, 0.5),
        GlCall::Color([0.0, 0.0, 1.0, 0.25]),
    ]);
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, 0.0));
    run(&mut ctx, &mut fb, calls);
    assert_eq!(pixel(&fb, 1, 1), [0, 255, 0, 255]);
    assert_eq!(pixel(&fb, 6, 1), [0, 0, 0, 0]);
}

#[test]
fn diffuse_lighting_follows_the_normal() {
    let (mut ctx, mut fb) = context();
    let mut calls = ortho();
    calls.extend([
        GlCall::Enable(LIGHTING, true),
        GlCall::Enable(LIGHT0, true),
        GlCall::LightModel(LIGHT_MODEL_AMBIENT, [0.0, 0.0, 0.0, 1.0]),
        GlCall::Material(FRONT_AND_BACK, DIFFUSE, [1.0, 1.0, 1.0, 1.0]),
        GlCall::Material(FRONT_AND_BACK, AMBIENT, [0.0, 0.0, 0.0, 1.0]),
        // LIGHT0 is directional along +z by default.
        GlCall::Normal([0.0, 0.0, 1.0]),
    ]);
    calls.extend(quad(0.0, 0.0, 4.0, 8.0, 0.0));
    calls.push(GlCall::Normal([1.0, 0.0, 0.0]));
    calls.extend(quad(4.0, 0.0, 8.0, 8.0, 0.0));
    run(&mut ctx, &mut fb, calls);
    assert_eq!(pixel(&fb, 1, 1), [255, 255, 255, 255]);
    assert_eq!(pixel(&fb, 6, 1), [0, 0, 0, 255]);
}

#[test]
fn linear_fog_blends_toward_the_fog_color() {
    let (mut ctx, mut fb) = context();
    let mut calls = ortho();
    calls.extend([
        GlCall::Enable(FOG, true),
        GlCall::Fog(FOG_MODE, [LINEAR as f32, 0.0, 0.0, 0.0]),
        GlCall::Fog(FOG_START, [0.0, 0.0, 0.0, 0.0]),
        GlCall::Fog(FOG_END, [1.0, 0.0, 0.0, 0.0]),
        GlCall::Fog(FOG_COLOR, [1.0, 1.0, 1.0, 1.0]),
        GlCall::Color([0.0, 0.0, 0.0, 1.0]),
    ]);
    // Eye distance 0.5 gives a fog factor of 0.5.
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, -0.5));
    run(&mut ctx, &mut fb, calls);
    let p = pixel(&fb, 4, 4);
    assert!((126..=129).contains(&p[0]), "{p:?}");
}

#[test]
fn bitmap_latches_raster_color_obeys_scissor_and_advances_even_when_clipped() {
    let (mut ctx, mut fb) = context();
    let bitmap = bitmap::Bitmap {
        width: 2,
        height: 2,
        origin: [0.0; 2],
        advance: [3.0, 1.0],
        pixels: Rc::new(vec![1, 0, 1, 1]),
    };
    let mut calls = ortho();
    calls.extend([
        GlCall::Color([1.0, 0.0, 0.0, 1.0]),
        GlCall::RasterPos([2.0, 2.0, 0.0, 1.0]),
        GlCall::Color([0.0, 1.0, 0.0, 1.0]),
        GlCall::Scissor([2, 2, 1, 2]),
        GlCall::Enable(SCISSOR_TEST, true),
        GlCall::Bitmap(bitmap.clone()),
    ]);
    run(&mut ctx, &mut fb, calls);
    assert_eq!(pixel(&fb, 2, 2), [255, 0, 0, 255]);
    assert_eq!(pixel(&fb, 2, 3), [255, 0, 0, 255]);
    assert_eq!(pixel(&fb, 3, 3), [0; 4]);
    assert_eq!(ctx.state.raster.position.window, [5.0, 3.0, 0.5, 1.0]);
    run(&mut ctx, &mut fb, vec![GlCall::Bitmap(bitmap.clone())]);
    assert_eq!(ctx.state.raster.position.window[0], 8.0);
    run(
        &mut ctx,
        &mut fb,
        vec![GlCall::RasterPos([-1.0, 0.0, 0.0, 1.0])],
    );
    assert!(!ctx.state.raster.position.valid);
    let before = ctx.state.raster.position.window;
    run(&mut ctx, &mut fb, vec![GlCall::Bitmap(bitmap)]);
    assert_eq!(ctx.state.raster.position.window, before);
}

#[test]
fn bitmap_unpacking_captures_guest_bits_in_display_lists() {
    let (mut ctx, mut fb) = context();
    let mut cpu = PpcCpu::new();
    let mut memory = PpcSectionMem::new();
    let pointer = 0x10000;
    // Skip one row and three bits. LSB-first, rows padded to four bytes.
    memory.add_region(
        pointer,
        vec![0, 0, 0, 0, 0b0010_1000, 0, 0, 0, 0b0011_0000, 0, 0, 0],
    );
    ctx.state.client.unpack.skip_rows = 1;
    ctx.state.client.unpack.skip_pixels = 3;
    ctx.state.client.unpack.lsb_first = true;
    ctx.compiling = Some((77, false, Vec::new()));
    cpu.gpr[3] = 3;
    cpu.gpr[4] = 2;
    cpu.gpr[9] = pointer;
    cpu.fpr[3] = 4.0f64.to_bits();
    call(
        &mut ctx,
        Some(&mut fb),
        GlFunction::from_name("glBitmap").unwrap(),
        &cpu,
        &mut memory,
    );
    let (_, _, commands) = ctx.compiling.take().unwrap();
    ctx.lists.insert(77, Rc::new(commands));
    for i in 0..12 {
        memory.write_u8(pointer + i, 0).unwrap();
    }
    let mut calls = ortho();
    calls.extend([
        GlCall::RasterPos([1.0, 1.0, 0.0, 1.0]),
        GlCall::CallList(77),
    ]);
    run(&mut ctx, &mut fb, calls);
    for (x, y) in [(1, 1), (3, 1), (2, 2), (3, 2)] {
        assert_eq!(pixel(&fb, x, y), [255; 4]);
    }
    assert_eq!(pixel(&fb, 2, 1), [0; 4]);
    assert_eq!(pixel(&fb, 1, 2), [0; 4]);
    assert_eq!(ctx.state.raster.position.window[0], 5.0);
    // Invalid dimensions must not replace the raster state or read memory.
    cpu.gpr[3] = u32::MAX;
    call(
        &mut ctx,
        Some(&mut fb),
        GlFunction::from_name("glBitmap").unwrap(),
        &cpu,
        &mut memory,
    );
    assert_eq!(ctx.state.take_error(), INVALID_VALUE);
}

#[test]
fn agl_font_lists_draw_glyphs_and_keep_spacing_when_shared() {
    let mut ctx = GlContext::new(true);
    ctx.attach_drawable(64, 32);
    let mut fb = ClassicGlFramebuffer::new(64, 32, true).unwrap();
    ctx.use_font(4, 0, 12, i32::from(b'A'), 2, 200).unwrap();
    assert_eq!(ctx.lists.len(), 2);
    // Lists are shared objects, so they can render after ownership moves.
    let objects = ctx.take_shared_objects();
    let mut other = GlContext::new(true);
    other.attach_drawable(64, 32);
    other.put_shared_objects(objects);
    let calls = vec![
        GlCall::MatrixMode(PROJECTION),
        GlCall::LoadMatrix(Mat4::ortho(0.0, 64.0, 0.0, 32.0, -1.0, 1.0)),
        GlCall::RasterPos([2.0, 10.0, 0.0, 1.0]),
        GlCall::CallList(200),
        GlCall::CallList(201),
    ];
    run(&mut other, &mut fb, calls);
    let advance = crate::quickdraw::text::get_glyph(4, 12, 'A')
        .unwrap()
        .0
        .advance as f32;
    assert_eq!(other.state.raster.position.window[0], 2.0 + 2.0 * advance);
    assert!((10..24).any(|y| (2..9).any(|x| pixel(&fb, x, y)[0] != 0)));
    assert!((10..24).any(|y| (9..18).any(|x| pixel(&fb, x, y)[0] != 0)));
    assert!(other.use_font(4, 0, 12, 0, -1, 300).is_err());
    assert!(!other.lists.contains_key(&300));
}

#[test]
fn raster_position_vector_queries_and_bitmap_depth_test_use_latched_state() {
    let (mut ctx, mut fb) = context();
    let mut cpu = PpcCpu::new();
    let mut memory = PpcSectionMem::new();
    let pointer = 0x20000;
    memory.add_region(pointer, vec![0; 64]);
    for (index, value) in [0.0f64, 0.0, -0.5, 1.0].into_iter().enumerate() {
        memory
            .write_u64_be(pointer + index as u32 * 8, value.to_bits())
            .unwrap();
    }
    cpu.gpr[3] = pointer;
    call(
        &mut ctx,
        Some(&mut fb),
        GlFunction::from_name("glRasterPos4dv").unwrap(),
        &cpu,
        &mut memory,
    );
    cpu.gpr[3] = CURRENT_RASTER_POSITION;
    cpu.gpr[4] = pointer + 32;
    call(
        &mut ctx,
        Some(&mut fb),
        GlFunction::from_name("glGetFloatv").unwrap(),
        &cpu,
        &mut memory,
    );
    assert_eq!(
        (0..4)
            .map(|i| f32::from_bits(memory.read_u32_be(pointer + 32 + 4 * i).unwrap()))
            .collect::<Vec<_>>(),
        vec![4.0, 4.0, 0.25, 1.0]
    );
    let bitmap = bitmap::Bitmap {
        width: 1,
        height: 1,
        origin: [0.0; 2],
        advance: [0.0; 2],
        pixels: Rc::new(vec![1]),
    };
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::Bitmap(bitmap.clone()),
            GlCall::Color([1.0, 0.0, 0.0, 1.0]),
            GlCall::RasterPos([0.0, 0.0, 0.5, 1.0]),
            GlCall::Bitmap(bitmap),
        ],
    );
    assert_eq!(pixel(&fb, 4, 4), [255; 4]);
    assert_eq!(fb.depth_at(4, 4), Some(0.25));
    assert_eq!(ctx.state.take_error(), NO_ERROR);
}

#[test]
fn apple_transform_hint_round_trips_lists_and_saved_state() {
    let (mut ctx, mut fb) = context();
    assert!(GL_EXTENSIONS
        .split_whitespace()
        .any(|name| name == "GL_APPLE_transform_hint"));
    assert_eq!(
        get_values(&ctx, TRANSFORM_HINT_APPLE),
        Some((vec![f64::from(DONT_CARE)], false))
    );
    ctx.compiling = Some((9, false, Vec::new()));
    run(
        &mut ctx,
        &mut fb,
        vec![GlCall::Hint(TRANSFORM_HINT_APPLE, FASTEST)],
    );
    let (list, _, recorded) = ctx.compiling.take().unwrap();
    ctx.lists.insert(list, Rc::new(recorded));
    assert_eq!(ctx.state.raster.hints[5], DONT_CARE);
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::CallList(9),
            GlCall::PushAttrib(HINT_BIT),
            GlCall::Hint(TRANSFORM_HINT_APPLE, NICEST),
        ],
    );
    assert_eq!(
        get_values(&ctx, TRANSFORM_HINT_APPLE),
        Some((vec![f64::from(NICEST)], false))
    );
    run(&mut ctx, &mut fb, vec![GlCall::PopAttrib]);
    assert_eq!(
        get_values(&ctx, TRANSFORM_HINT_APPLE),
        Some((vec![f64::from(FASTEST)], false))
    );
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn hint_rejects_invalid_modes_without_changing_state() {
    for target in [
        PERSPECTIVE_CORRECTION_HINT,
        POINT_SMOOTH_HINT,
        LINE_SMOOTH_HINT,
        POLYGON_SMOOTH_HINT,
        FOG_HINT,
        TRANSFORM_HINT_APPLE,
    ] {
        let (mut ctx, mut fb) = context();
        run(
            &mut ctx,
            &mut fb,
            vec![GlCall::Hint(target, NICEST), GlCall::Hint(target, 0)],
        );
        assert_eq!(ctx.state.error, INVALID_ENUM);
        assert_eq!(
            get_values(&ctx, target),
            Some((vec![f64::from(NICEST)], false))
        );
    }
}

#[test]
fn hint_attribute_mask_isolated_through_public_entry_points() {
    for mask in [0, HINT_BIT, COLOR_BUFFER_BIT, ALL_ATTRIB_BITS] {
        let (mut ctx, mut fb) = context();
        let mut cpu = PpcCpu::new();
        let mut memory = PpcSectionMem::new();
        cpu.gpr[3] = mask;
        call(
            &mut ctx,
            Some(&mut fb),
            GlFunction::from_name("glPushAttrib").unwrap(),
            &cpu,
            &mut memory,
        );
        run(
            &mut ctx,
            &mut fb,
            vec![
                GlCall::Hint(TRANSFORM_HINT_APPLE, FASTEST),
                GlCall::ClearColor([1.0, 0.0, 0.0, 1.0]),
            ],
        );
        call(
            &mut ctx,
            Some(&mut fb),
            GlFunction::from_name("glPopAttrib").unwrap(),
            &cpu,
            &mut memory,
        );
        assert_eq!(
            ctx.state.raster.hints[5],
            if mask & HINT_BIT != 0 {
                DONT_CARE
            } else {
                FASTEST
            }
        );
        assert_eq!(
            ctx.state.raster.clear_color,
            if mask & COLOR_BUFFER_BIT != 0 {
                [0.0; 4]
            } else {
                [1.0, 0.0, 0.0, 1.0]
            }
        );
        assert_eq!(ctx.state.error, NO_ERROR);
    }
}

#[test]
fn attribute_groups_preserve_unselected_viewport_and_depth_changes() {
    let (mut ctx, mut fb) = context();
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::PushAttrib(COLOR_BUFFER_BIT),
            GlCall::ClearColor([1.0, 0.0, 0.0, 1.0]),
            GlCall::Viewport([1, 2, 3, 4]),
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::PopAttrib,
        ],
    );
    assert_eq!(ctx.state.raster.clear_color, [0.0; 4]);
    assert_eq!(ctx.state.raster.viewport, [1, 2, 3, 4]);
    assert!(ctx.state.raster.enables.depth_test);
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn current_and_transform_groups_restore_values_without_restoring_matrices() {
    let (mut ctx, mut fb) = context();
    let initial_color = ctx.state.current.color;
    let initial_raster = ctx.state.raster.position.window;
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::PushAttrib(CURRENT_BIT | TRANSFORM_BIT),
            GlCall::Color([0.25, 0.5, 0.75, 1.0]),
            GlCall::RasterPos([0.5, 0.5, 0.0, 1.0]),
            GlCall::MatrixMode(PROJECTION),
            GlCall::LoadMatrix(Mat4::ortho(0.0, 10.0, 0.0, 10.0, -1.0, 1.0)),
            GlCall::Enable(NORMALIZE, true),
            GlCall::PopAttrib,
        ],
    );
    assert_eq!(ctx.state.current.color, initial_color);
    assert_eq!(ctx.state.raster.position.window, initial_raster);
    assert_eq!(ctx.state.raster.matrix_mode, MODELVIEW);
    assert!(!ctx.state.raster.enables.normalize);
    assert_ne!(ctx.state.projection[0].0, Mat4::IDENTITY.0);
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn enable_snapshot_does_not_restore_light_or_texture_parameters() {
    let (mut ctx, _) = context();
    ctx.state.push_attributes(ENABLE_BIT);
    ctx.state.raster.lights[2].enabled = true;
    ctx.state.raster.lights[2].ambient = [0.5; 4];
    ctx.state.raster.units[1].enabled_2d = true;
    ctx.state.raster.units[1].gen[2].enabled = true;
    ctx.state.raster.units[1].gen[2].object_plane = [0.25; 4];
    ctx.state.pop_attributes();
    assert!(!ctx.state.raster.lights[2].enabled);
    assert_eq!(ctx.state.raster.lights[2].ambient, [0.5; 4]);
    assert!(!ctx.state.raster.units[1].enabled_2d);
    assert!(!ctx.state.raster.units[1].gen[2].enabled);
    assert_eq!(ctx.state.raster.units[1].gen[2].object_plane, [0.25; 4]);
}

#[test]
fn texture_attribute_snapshot_restores_bound_parameters_but_keeps_image_changes() {
    let (mut ctx, _) = context();
    ctx.state.raster.units[0].binding_2d = 7;
    ctx.state.raster.units[1].binding_2d = 8;
    for name in [7, 8, 9] {
        ctx.state.textures.insert(name, texture::Texture::default());
    }
    ctx.state.push_attributes(TEXTURE_BIT);
    ctx.state.raster.units[0].binding_2d = 9;
    ctx.state.raster.active_unit = 1;
    for name in [7, 8, 9] {
        let texture = ctx.state.textures.get_mut(&name).unwrap();
        texture.wrap_s = CLAMP;
        texture.levels.push(Some(std::sync::Arc::new(texture::TexImage {
            width: 1,
            height: 1,
            texels: vec![[255, 0, 0, 255]],
        })));
    }
    ctx.state.pop_attributes();
    assert_eq!(ctx.state.raster.units[0].binding_2d, 7);
    assert_eq!(ctx.state.raster.units[1].binding_2d, 8);
    assert_eq!(ctx.state.raster.active_unit, 0);
    for name in [7, 8, 9] {
        let texture = &ctx.state.textures[&name];
        assert_eq!(texture.wrap_s, if name == 9 { CLAMP } else { REPEAT });
        assert_eq!(
            texture.levels[0].as_ref().unwrap().texels,
            [[255, 0, 0, 255]]
        );
    }
}

#[test]
fn client_attribute_groups_execute_immediately_during_list_compilation() {
    for mask in [
        CLIENT_PIXEL_STORE_BIT,
        CLIENT_VERTEX_ARRAY_BIT,
        CLIENT_ALL_ATTRIB_BITS,
        0,
    ] {
        let (mut ctx, mut fb) = context();
        let mut cpu = PpcCpu::new();
        let mut memory = PpcSectionMem::new();
        ctx.compiling = Some((17, false, Vec::new()));
        cpu.gpr[3] = mask;
        call(
            &mut ctx,
            Some(&mut fb),
            GlFunction::from_name("glPushClientAttrib").unwrap(),
            &cpu,
            &mut memory,
        );
        assert_eq!(ctx.state.client_attrib_stack.len(), 1);
        ctx.state.client.unpack.alignment = 1;
        ctx.state.client.vertex.pointer = 0x1234;
        ctx.state.client.active_unit = 1;
        call(
            &mut ctx,
            Some(&mut fb),
            GlFunction::from_name("glPopClientAttrib").unwrap(),
            &cpu,
            &mut memory,
        );
        assert_eq!(
            ctx.state.client.unpack.alignment,
            if mask & CLIENT_PIXEL_STORE_BIT != 0 {
                4
            } else {
                1
            }
        );
        assert_eq!(
            ctx.state.client.vertex.pointer,
            if mask & CLIENT_VERTEX_ARRAY_BIT != 0 {
                0
            } else {
                0x1234
            }
        );
        assert_eq!(
            ctx.state.client.active_unit,
            if mask & CLIENT_VERTEX_ARRAY_BIT != 0 {
                0
            } else {
                1
            }
        );
        assert!(ctx.compiling.as_ref().unwrap().2.is_empty());
        assert_eq!(ctx.state.error, NO_ERROR);
    }
}

#[test]
fn attribute_stacks_report_limits_without_corrupting_saved_entries() {
    let (mut ctx, _) = context();
    ctx.state.push_attributes(0x8000_0000);
    ctx.state.push_client_attributes(0x100);
    assert_eq!(ctx.state.take_error(), INVALID_VALUE);
    assert!(ctx.state.attrib_stack.is_empty());
    assert!(ctx.state.client_attrib_stack.is_empty());
    for _ in 0..16 {
        ctx.state.push_attributes(0);
        ctx.state.push_client_attributes(0);
    }
    ctx.state.push_attributes(0);
    assert_eq!(ctx.state.take_error(), STACK_OVERFLOW);
    ctx.state.push_client_attributes(0);
    assert_eq!(ctx.state.take_error(), STACK_OVERFLOW);
    for _ in 0..16 {
        ctx.state.pop_attributes();
        ctx.state.pop_client_attributes();
    }
    assert_eq!(ctx.state.take_error(), NO_ERROR);
    ctx.state.pop_attributes();
    assert_eq!(ctx.state.take_error(), STACK_UNDERFLOW);
    ctx.state.pop_client_attributes();
    assert_eq!(ctx.state.take_error(), STACK_UNDERFLOW);
}

#[test]
fn server_attribute_stacks_are_nested_and_evaluated_when_lists_execute() {
    let (mut ctx, mut fb) = context();
    ctx.compiling = Some((21, false, Vec::new()));
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::PushAttrib(COLOR_BUFFER_BIT),
            GlCall::ClearColor([1.0, 0.0, 0.0, 1.0]),
            GlCall::PushAttrib(VIEWPORT_BIT),
            GlCall::Viewport([2, 3, 4, 5]),
            GlCall::PopAttrib,
            GlCall::PopAttrib,
        ],
    );
    let (name, _, commands) = ctx.compiling.take().unwrap();
    assert!(ctx.state.attrib_stack.is_empty());
    ctx.lists.insert(name, Rc::new(commands));
    ctx.state.raster.clear_color = [0.0, 0.0, 1.0, 1.0];
    ctx.state.raster.viewport = [0, 0, 6, 7];
    run(&mut ctx, &mut fb, vec![GlCall::CallList(21)]);
    assert_eq!(ctx.state.raster.clear_color, [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(ctx.state.raster.viewport, [0, 0, 6, 7]);
    assert!(ctx.state.attrib_stack.is_empty());
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn client_attribute_operations_inside_begin_do_not_change_the_stack() {
    let (mut ctx, mut fb) = context();
    let mut cpu = PpcCpu::new();
    let mut memory = PpcSectionMem::new();
    ctx.state.push_client_attributes(CLIENT_ALL_ATTRIB_BITS);
    run(&mut ctx, &mut fb, vec![GlCall::Begin(POINTS)]);
    cpu.gpr[3] = CLIENT_ALL_ATTRIB_BITS;
    for function in ["glPushClientAttrib", "glPopClientAttrib"] {
        call(
            &mut ctx,
            Some(&mut fb),
            GlFunction::from_name(function).unwrap(),
            &cpu,
            &mut memory,
        );
        assert_eq!(ctx.state.take_error(), INVALID_OPERATION);
        assert_eq!(ctx.state.client_attrib_stack.len(), 1);
    }
    run(&mut ctx, &mut fb, vec![GlCall::End]);
    ctx.state.pop_client_attributes();
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn polygon_group_restores_stipple_enable_without_restoring_line_state() {
    let (mut ctx, mut fb) = context();
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::PushAttrib(POLYGON_BIT),
            GlCall::Enable(POLYGON_STIPPLE, true),
            GlCall::Enable(LINE_STIPPLE, true),
            GlCall::PopAttrib,
        ],
    );
    assert!(!ctx.state.raster.enables.polygon_stipple);
    assert!(ctx.state.raster.enables.line_stipple);
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn agl_reset_library_preserves_gpu_slot_and_swap_flushes_gpu_batch() {
    use super::super::classic_gl_agl::{PpcAglPixelFormatRequest, PpcAglState};
    use super::super::PpcFrontBuffer;
    use super::gpu::{ClassicGlGpuBatch, ClassicGlGpuFlushStats, ClassicGlGpuRenderer, ClassicGlGpuSlot};
    use std::cell::Cell;

    struct RecordingMockGpu {
        flushes: Rc<Cell<usize>>,
        fail_next: Rc<Cell<bool>>,
    }

    impl ClassicGlGpuRenderer for RecordingMockGpu {
        fn execute_batch(
            &mut self,
            batch: &ClassicGlGpuBatch,
            color: &mut [[u8; 4]],
            _depth: &mut [f32],
        ) -> Result<ClassicGlGpuFlushStats, String> {
            self.flushes.set(self.flushes.get() + 1);
            if self.fail_next.get() {
                return Err("mock gpu failure".to_owned());
            }
            // Paint solid magenta when mock GPU succeeds so we can tell GPU ran.
            if batch.writes_color {
                color.fill([255, 0, 255, 255]);
            }
            Ok(ClassicGlGpuFlushStats::default())
        }
    }

    let flushes = Rc::new(Cell::new(0));
    let fail_next = Rc::new(Cell::new(false));
    let mut agl = PpcAglState::default();
    agl.set_gpu_slot(ClassicGlGpuSlot::new(Box::new(RecordingMockGpu {
        flushes: Rc::clone(&flushes),
        fail_next: Rc::clone(&fail_next),
    })));
    // aglResetLibrary must preserve the host GPU slot!
    agl.reset_library();

    let fmt = agl.choose_pixel_format(PpcAglPixelFormatRequest {
        rgba: true,
        double_buffered: true,
        ..Default::default()
    });
    assert_ne!(fmt, 0);
    let ctx_handle = agl.create_context(fmt, 0);
    assert_ne!(ctx_handle, 0);
    let surface = PpcFrontBuffer {
        base_addr: 0x2000,
        row_bytes: 8 * 4,
        width: 8,
        height: 8,
        depth: 32,
    };
    assert!(agl.set_drawable(ctx_handle, 1, Some(surface)));
    assert!(agl.set_current_context(ctx_handle));

    // Queue a clear on GPU; should not flush until swap_buffers!
    {
        let ctx = agl.context_mut(ctx_handle).unwrap();
        let mut opt = ctx.framebuffer.as_mut();
        ctx.gl.submit(GlCall::ClearColor([0.0, 1.0, 0.0, 1.0]), &mut opt);
        ctx.gl.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
    }
    assert_eq!(flushes.get(), 0);

    let mut mem = PpcSectionMem::new();
    mem.add_region(0x2000, vec![0u8; 8 * 8 * 4]);
    assert!(agl.swap_buffers(ctx_handle, &mut mem, surface));
    assert_eq!(flushes.get(), 1);
    // Guest memory received the mock GPU's magenta output (xRGB8888: [0, 255, 0, 255]).
    assert_eq!(mem.read_u8(0x2000), Some(0));
    assert_eq!(mem.read_u8(0x2001), Some(255));
    assert_eq!(mem.read_u8(0x2002), Some(0));
    assert_eq!(mem.read_u8(0x2003), Some(255));

    // Now force mock GPU to fail: swap_buffers must transparently replay green clear on CPU!
    fail_next.set(true);
    {
        let ctx = agl.context_mut(ctx_handle).unwrap();
        let mut opt = ctx.framebuffer.as_mut();
        ctx.gl.submit(GlCall::ClearColor([0.0, 1.0, 0.0, 1.0]), &mut opt);
        ctx.gl.submit(GlCall::Clear(COLOR_BUFFER_BIT), &mut opt);
    }
    assert!(agl.swap_buffers(ctx_handle, &mut mem, surface));
    assert_eq!(flushes.get(), 2);
    // Transparent CPU replay wrote green [0, 0, 255, 0] into guest RAM!
    assert_eq!(mem.read_u8(0x2000), Some(0));
    assert_eq!(mem.read_u8(0x2001), Some(0));
    assert_eq!(mem.read_u8(0x2002), Some(255));
    assert_eq!(mem.read_u8(0x2003), Some(0));
}

#[test]
fn u8_texture_upload_and_affine_mipmapped_blended_triangles_render_accurately() {
    let (mut ctx, mut fb) = context();
    // Upload a 2x2 base RGBA texture (initially all-black) + 1x1 mip level via
    // TexImage2DU8, then overwrite all 4 texels with (200, 100, 40, 128) via
    // TexSubImage2DU8 so the test fails if TexSubImage2DU8 is a no-op.
    // Draws affine blended quads covering SRC_ALPHA/ONE_MINUS_SRC_ALPHA,
    // ONE/ONE, and DST_COLOR/ZERO, plus an alpha-rejected depth-tested quad
    // verifying EARLY_DEPTH_PASSED does not write depth on alpha rejection.
    let initial_base = vec![[0, 0, 0, 255]; 4];
    let mip1 = vec![[80, 160, 240, 255]];
    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::ClearColor([40.0 / 255.0, 80.0 / 255.0, 120.0 / 255.0, 1.0]),
            GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT),
            GlCall::Enable(TEXTURE_2D, true),
            GlCall::BindTexture(TEXTURE_2D, 1),
            GlCall::TexParameter(
                TEXTURE_2D,
                TEXTURE_MIN_FILTER,
                [LINEAR_MIPMAP_LINEAR as f32, 0.0, 0.0, 0.0],
            ),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGBA,
                width: 2,
                height: 2,
                pixels: Some(Rc::new(initial_base)),
            },
            GlCall::TexImage2DU8 {
                level: 1,
                internal: RGBA,
                width: 1,
                height: 1,
                pixels: Some(Rc::new(mip1)),
            },
            GlCall::TexSubImage2DU8 {
                level: 0,
                x: 0,
                y: 0,
                width: 2,
                height: 2,
                pixels: Rc::new(vec![[200, 100, 40, 128]; 4]),
            },
            // 1. Alpha blend (SRC_ALPHA, ONE_MINUS_SRC_ALPHA) over clear color on bottom-left.
            GlCall::Enable(BLEND, true),
            GlCall::BlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA),
            GlCall::Color([1.0, 1.0, 1.0, 1.0]),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([-1.0, -1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([0.0, -1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
            GlCall::Vertex([-1.0, 1.0, 0.0, 1.0]),
            GlCall::End,
            // 2. Additive blend (ONE, ONE) on bottom-right.
            GlCall::BlendFunc(ONE, ONE),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([0.0, -1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([1.0, -1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 1.0, 0.0, 1.0]),
            GlCall::Vertex([1.0, 1.0, 0.0, 1.0]),
            GlCall::End,
            // 3. Multiplicative blend (DST_COLOR, ZERO) on top-center over clear color (40, 80, 120).
            GlCall::BlendFunc(DST_COLOR, ZERO),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([-0.5, 0.25, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([0.5, 0.25, 0.0, 1.0]),
            GlCall::TexCoord(0, [0.5, 1.0, 0.0, 1.0]),
            GlCall::Vertex([0.0, 1.0, 0.0, 1.0]),
            GlCall::End,
            // 4. Depth test + alpha test: alpha = 128/255 (~0.502) fails GREATER 0.75,
            //    so depth at (4, 6) must stay at the cleared value 1.0.
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::Enable(ALPHA_TEST, true),
            GlCall::AlphaFunc(GREATER, 0.75),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([-0.5, 0.25, -0.5, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([0.5, 0.25, -0.5, 1.0]),
            GlCall::TexCoord(0, [0.5, 1.0, 0.0, 1.0]),
            GlCall::Vertex([0.0, 1.0, -0.5, 1.0]),
            GlCall::End,
        ],
    );
    // Bottom-left: ~50% blend of (200, 100, 40) over (40, 80, 120) -> (120, 90, 80).
    let left = pixel(&fb, 2, 2);
    assert!((i16::from(left[0]) - 120).abs() <= 1, "left={left:?}");
    assert!((i16::from(left[1]) - 90).abs() <= 1, "left={left:?}");
    assert!((i16::from(left[2]) - 80).abs() <= 1, "left={left:?}");
    // Bottom-right: additive (200+40, 100+80, 40+120) = (240, 180, 160).
    let right = pixel(&fb, 6, 2);
    assert!((i16::from(right[0]) - 240).abs() <= 1, "right={right:?}");
    assert!((i16::from(right[1]) - 180).abs() <= 1, "right={right:?}");
    assert!((i16::from(right[2]) - 160).abs() <= 1, "right={right:?}");
    // Top-center (4, 6): DST_COLOR*ZERO of (200,100,40)*(40,80,120)/255 -> (31, 31, 19).
    let top = pixel(&fb, 4, 6);
    assert!((i16::from(top[0]) - 31).abs() <= 1, "top={top:?}");
    assert!((i16::from(top[1]) - 31).abs() <= 1, "top={top:?}");
    assert!((i16::from(top[2]) - 19).abs() <= 1, "top={top:?}");
    // Alpha-rejected pass must not overwrite cleared depth 1.0.
    assert_eq!(fb.depth_at(4, 6), Some(1.0));
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn affine_clamp_and_repeat_fast_paths_match_opengl_blending_and_clamping() {
    let (mut ctx, mut fb) = context();
    // 4x2 gradient RGB texture: left column red=(20,0,0), middle=(100,140,180)/(180,100,60),
    // right column=(240,220,200).
    let rgb_tex = vec![
        [20, 0, 0, 255],
        [100, 140, 180, 255],
        [180, 100, 60, 255],
        [240, 220, 200, 255],
        [20, 0, 0, 255],
        [100, 140, 180, 255],
        [180, 100, 60, 255],
        [240, 220, 200, 255],
    ];
    // 2x2 RGBA texture: left texels fully transparent, right texels fully opaque (200, 80, 40, 255)
    // to exercise both alpha=0 skip and alpha=255 saturation (sa_q15 == 32768).
    let rgba_tex = vec![
        [255, 255, 255, 0],
        [200, 80, 40, 255],
        [255, 255, 255, 0],
        [200, 80, 40, 255],
    ];

    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::ClearColor([40.0 / 255.0, 60.0 / 255.0, 80.0 / 255.0, 0.5]),
            GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT),
            GlCall::Enable(TEXTURE_2D, true),
            // 1A: Opaque flat-white RGB REPEAT quad with LEQUAL depth write at z = 0.0 (depth 0.5).
            GlCall::BindTexture(TEXTURE_2D, 1),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_S, [REPEAT as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_T, [REPEAT as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGB,
                width: 4,
                height: 2,
                pixels: Some(Rc::new(rgb_tex.clone())),
            },
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::DepthFunc(LEQUAL),
            GlCall::DepthMask(true),
            GlCall::Color([1.0, 1.0, 1.0, 1.0]),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.125, 0.25, 0.0, 1.0]),
            GlCall::Vertex([-1.0, -1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [0.125, 0.25, 0.0, 1.0]),
            GlCall::Vertex([0.0, -1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [0.125, 0.25, 0.0, 1.0]),
            GlCall::Vertex([-1.0, 0.0, 0.0, 1.0]),
            GlCall::End,
            // Farther quad at z = 0.5 (depth 0.75) must be rejected by LEQUAL.
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.875, 0.25, 0.0, 1.0]),
            GlCall::Vertex([-1.0, -1.0, 0.5, 1.0]),
            GlCall::TexCoord(0, [0.875, 0.25, 0.0, 1.0]),
            GlCall::Vertex([0.0, -1.0, 0.5, 1.0]),
            GlCall::TexCoord(0, [0.875, 0.25, 0.0, 1.0]),
            GlCall::Vertex([-1.0, 0.0, 0.5, 1.0]),
            GlCall::End,
            // 1B RGB sa=1.0 with CLAMP and out-of-range s in [-0.5, 1.5], modulated by (0.5, 1.0, 0.5, 1.0).
            GlCall::Enable(DEPTH_TEST, false),
            GlCall::Enable(BLEND, true),
            GlCall::BlendFunc(SRC_ALPHA, ONE_MINUS_SRC_ALPHA),
            GlCall::BindTexture(TEXTURE_2D, 2),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_S, [CLAMP as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_T, [CLAMP as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGB,
                width: 4,
                height: 2,
                pixels: Some(Rc::new(rgb_tex)),
            },
            GlCall::Color([0.5, 1.0, 0.5, 1.0]),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [-0.5, 0.5, 0.0, 1.0]),
            GlCall::Vertex([-1.0, 0.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.5, 0.5, 0.0, 1.0]),
            GlCall::Vertex([1.0, 0.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.5, 0.5, 0.0, 1.0]),
            GlCall::Vertex([1.0, 1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [-0.5, 0.5, 0.0, 1.0]),
            GlCall::Vertex([-1.0, 0.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.5, 0.5, 0.0, 1.0]),
            GlCall::Vertex([1.0, 1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [-0.5, 0.5, 0.0, 1.0]),
            GlCall::Vertex([-1.0, 1.0, 0.0, 1.0]),
            GlCall::End,
            // 1B RGB 0 < sa < 1 (sa = 0.5) over clear color (40, 60, 80, 128) on bottom-right.
            GlCall::Color([1.0, 1.0, 1.0, 0.5]),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.875, 0.5, 0.0, 1.0]),
            GlCall::Vertex([0.0, -1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [0.875, 0.5, 0.0, 1.0]),
            GlCall::Vertex([1.0, -1.0, 0.0, 1.0]),
            GlCall::TexCoord(0, [0.875, 0.5, 0.0, 1.0]),
            GlCall::Vertex([1.0, 0.0, 0.0, 1.0]),
            GlCall::End,
            // 1B RGBA CLAMP on bottom-right left-half: alpha=0 pixel must leave clear color untouched;
            // right-half alpha=128 blends (200, 80, 40) over existing pixels.
            GlCall::BindTexture(TEXTURE_2D, 3),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_S, [CLAMP as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_WRAP_T, [CLAMP as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGBA,
                width: 2,
                height: 2,
                pixels: Some(Rc::new(rgba_tex)),
            },
            GlCall::Color([1.0, 1.0, 1.0, 1.0]),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.5, 0.0, 1.0]),
            GlCall::Vertex([0.0, -0.5, 0.0, 1.0]),
            GlCall::TexCoord(0, [0.0, 0.5, 0.0, 1.0]),
            GlCall::Vertex([0.5, -0.5, 0.0, 1.0]),
            GlCall::TexCoord(0, [0.0, 0.5, 0.0, 1.0]),
            GlCall::Vertex([0.0, 0.0, 0.0, 1.0]),
            GlCall::End,
            // Opaque RGBA texel (alpha=255) with color.a=1.0 on (x=6, y=3): must not underflow da_q15.
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [1.0, 0.5, 0.0, 1.0]),
            GlCall::Vertex([0.5, -0.5, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.5, 0.0, 1.0]),
            GlCall::Vertex([1.0, -0.5, 0.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.5, 0.0, 1.0]),
            GlCall::Vertex([1.0, 0.0, 0.0, 1.0]),
            GlCall::End,
        ],
    );

    // 1A pixel at (1, 1): texel 0 = (20, 0, 0, 255), depth 0.5, unaffected by farther quad.
    assert_eq!(pixel(&fb, 1, 1), [20, 0, 0, 255]);
    assert_eq!(fb.depth_at(1, 1), Some(0.5));

    // 1B RGB sa=1.0 CLAMP:
    // Left border (x=0, y=5): s < 0 clamps to texel 0 (20, 0, 0) * (0.5, 1.0, 0.5) = (10, 0, 0, 255).
    assert_eq!(pixel(&fb, 0, 5), [10, 0, 0, 255]);
    // Right border (x=7, y=5): s > 1 clamps to texel 3 (240, 220, 200) * (0.5, 1.0, 0.5) = (120, 220, 100, 255).
    assert_eq!(pixel(&fb, 7, 5), [120, 220, 100, 255]);
    // Interior (x=3, y=5): s = 0.375 -> u = 1.0 -> exact texel 1 (100, 140, 180) * (0.5, 1.0, 0.5) = (50, 140, 90, 255).
    let mid = pixel(&fb, 3, 5);
    assert!((i16::from(mid[0]) - 50).abs() <= 1, "mid={mid:?}");
    assert!((i16::from(mid[1]) - 140).abs() <= 1, "mid={mid:?}");
    assert!((i16::from(mid[2]) - 90).abs() <= 1, "mid={mid:?}");
    assert_eq!(mid[3], 255);

    // 1B RGB sa=0.5 at (6, 1): 0.5 * (240, 220, 200, 128) + 0.5 * (40, 60, 80, 128) = (140, 140, 140, 128).
    let blended = pixel(&fb, 6, 1);
    assert!((i16::from(blended[0]) - 140).abs() <= 1, "blended={blended:?}");
    assert!((i16::from(blended[1]) - 140).abs() <= 1, "blended={blended:?}");
    assert!((i16::from(blended[2]) - 140).abs() <= 1, "blended={blended:?}");
    assert!((i16::from(blended[3]) - 128).abs() <= 1, "blended={blended:?}");

    // 1B RGBA alpha=0 at (4, 3): untouched clear color (40, 60, 80, 128).
    assert_eq!(pixel(&fb, 4, 3), [40, 60, 80, 128]);
    // 1B RGBA alpha=255 at (7, 2): exact opaque texel (200, 80, 40, 255).
    assert_eq!(pixel(&fb, 7, 2), [200, 80, 40, 255]);
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn perspective_1tex_and_2tex_fast_paths_match_depth_and_additive_blending() {
    let (mut ctx, mut fb) = context();
    let tex0 = vec![[120, 80, 40, 200]; 4];
    let tex1 = vec![[30, 50, 70, 128]; 4];

    run(
        &mut ctx,
        &mut fb,
        vec![
            GlCall::MatrixMode(PROJECTION),
            GlCall::LoadMatrix(Mat4::frustum(-1.0, 1.0, -1.0, 1.0, 1.0, 10.0)),
            GlCall::MatrixMode(MODELVIEW),
            GlCall::LoadMatrix(Mat4::IDENTITY),
            GlCall::ClearColor([0.0, 0.0, 0.0, 0.0]),
            GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT),
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::DepthFunc(LEQUAL),
            GlCall::DepthMask(true),
            GlCall::Enable(TEXTURE_2D, true),
            GlCall::BindTexture(TEXTURE_2D, 1),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGBA,
                width: 2,
                height: 2,
                pixels: Some(Rc::new(tex0)),
            },
            // Pass 1 (persp 1-tex opaque, depth write): slanted triangle with distinct w at vertices.
            GlCall::Color([0.5, 0.5, 0.5, 1.0]),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([-3.0, -3.0, -2.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([5.0, -3.0, -4.0, 1.0]),
            GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
            GlCall::Vertex([-3.0, 5.0, -3.0, 1.0]),
            GlCall::End,
            // Pass 2 (persp 1-tex additive ONE/ONE, depth_mask=false): same geometry passes LEQUAL.
            // Adds (60, 40, 20, 200) onto (60, 40, 20, 200) -> (120, 80, 40, 255).
            GlCall::DepthMask(false),
            GlCall::Enable(BLEND, true),
            GlCall::BlendFunc(ONE, ONE),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([-3.0, -3.0, -2.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([5.0, -3.0, -4.0, 1.0]),
            GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
            GlCall::Vertex([-3.0, 5.0, -3.0, 1.0]),
            GlCall::End,
            // Pass 3 (persp 2-tex MODULATE + ADD with ONE/ONE, depth_mask=false):
            // Unit 0 gives (60, 40, 20, 200), Unit 1 ADD adds (30, 50, 70) -> (90, 90, 90)
            // and multiplies alpha 200 * 128 / 255 ~ 100.
            // Added to (120, 80, 40, 255) -> (210, 170, 130, 255).
            GlCall::ActiveTexture(1),
            GlCall::Enable(TEXTURE_2D, true),
            GlCall::BindTexture(TEXTURE_2D, 2),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexEnv(TEXTURE_ENV, TEXTURE_ENV_MODE, [ADD as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGBA,
                width: 2,
                height: 2,
                pixels: Some(Rc::new(tex1)),
            },
            GlCall::ActiveTexture(0),
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
            GlCall::TexCoord(1, [0.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([-3.0, -3.0, -2.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
            GlCall::TexCoord(1, [1.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([5.0, -3.0, -4.0, 1.0]),
            GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
            GlCall::TexCoord(1, [0.0, 1.0, 0.0, 1.0]),
            GlCall::Vertex([-3.0, 5.0, -3.0, 1.0]),
            GlCall::End,
            // Pass 4: farther 2-tex triangle must be rejected by LEQUAL depth test.
            GlCall::Begin(TRIANGLES),
            GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
            GlCall::TexCoord(1, [0.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([-3.0, -3.0, -6.0, 1.0]),
            GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
            GlCall::TexCoord(1, [1.0, 0.0, 0.0, 1.0]),
            GlCall::Vertex([5.0, -3.0, -8.0, 1.0]),
            GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
            GlCall::TexCoord(1, [0.0, 1.0, 0.0, 1.0]),
            GlCall::Vertex([-3.0, 5.0, -7.0, 1.0]),
            GlCall::End,
        ],
    );

    let center = pixel(&fb, 3, 3);
    assert!((i16::from(center[0]) - 210).abs() <= 1, "center={center:?}");
    assert!((i16::from(center[1]) - 170).abs() <= 1, "center={center:?}");
    assert!((i16::from(center[2]) - 130).abs() <= 1, "center={center:?}");
    assert_eq!(center[3], 255);
    assert_eq!(ctx.state.error, NO_ERROR);
}

#[test]
fn multipass_equal_depth_matches_between_specialized_and_generic_paths() {
    let white_rgba = Rc::new(vec![[255, 255, 255, 255]; 4]);
    let white_rgb = Rc::new(vec![[255, 255, 255, 255]; 4]);
    let w = 64u32;
    let h = 64u32;

    // 1. Sloped affine triangle (z from 0.2 to 0.8 across 64 pixels):
    //    test both specialized->generic and generic->specialized with GL_EQUAL.
    for specialized_first in [true, false] {
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(w, h);
        let mut fb = ClassicGlFramebuffer::new(w, h, true).unwrap();
        let draw_tri = |color: [f32; 4]| {
            vec![
                GlCall::Color(color),
                GlCall::Begin(TRIANGLES),
                GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
                GlCall::Vertex([0.0, 0.0, 0.6, 1.0]), // ortho z -> 0.2
                GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
                GlCall::Vertex([64.0, 0.0, -0.6, 1.0]), // ortho z -> 0.8
                GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
                GlCall::Vertex([0.0, 64.0, 0.6, 1.0]), // ortho z -> 0.2
                GlCall::End,
            ]
        };
        let mut calls = vec![
            GlCall::MatrixMode(PROJECTION),
            GlCall::LoadMatrix(Mat4::ortho(0.0, f64::from(w), 0.0, f64::from(h), -1.0, 1.0)),
            GlCall::MatrixMode(MODELVIEW),
            GlCall::LoadMatrix(Mat4::IDENTITY),
            GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]),
            GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT),
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::DepthMask(true),
            GlCall::Enable(TEXTURE_2D, true),
            GlCall::BindTexture(TEXTURE_2D, 1),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGBA,
                width: 2,
                height: 2,
                pixels: Some(Rc::clone(&white_rgba)),
            },
            GlCall::AlphaFunc(ALWAYS, 0.0),
            GlCall::DepthFunc(LEQUAL),
            GlCall::Enable(ALPHA_TEST, !specialized_first),
        ];
        calls.extend(draw_tri([1.0, 0.0, 0.0, 1.0]));
        calls.push(GlCall::DepthMask(false));
        calls.push(GlCall::DepthFunc(EQUAL));
        calls.push(GlCall::Enable(ALPHA_TEST, specialized_first));
        calls.extend(draw_tri([0.0, 1.0, 0.0, 1.0]));
        run(&mut ctx, &mut fb, calls);

        let mut covered = 0usize;
        let mut rejected = 0usize;
        for y in 0..h {
            for x in 0..w {
                let p = pixel(&fb, x, y);
                if p != [0, 0, 0, 255] {
                    covered += 1;
                    if p != [0, 255, 0, 255] {
                        rejected += 1;
                    }
                }
            }
        }
        assert!(covered > 1500, "expected sloped triangle coverage, got {covered}");
        assert_eq!(
            rejected, 0,
            "all {covered} covered pixels must pass GL_EQUAL (specialized_first={specialized_first})"
        );
        assert_eq!(ctx.state.error, NO_ERROR);
    }

    // 2. Specialized 1A (flat-white RGB, const_v, LEQUAL depth write) -> generic GL_EQUAL.
    {
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(w, h);
        let mut fb = ClassicGlFramebuffer::new(w, h, true).unwrap();
        let draw_tri = |color: [f32; 4]| {
            vec![
                GlCall::Color(color),
                GlCall::Begin(TRIANGLES),
                GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
                GlCall::Vertex([0.0, 0.0, 0.6, 1.0]),
                GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
                GlCall::Vertex([64.0, 0.0, -0.6, 1.0]),
                GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
                GlCall::Vertex([0.0, 64.0, 0.6, 1.0]),
                GlCall::End,
            ]
        };
        let mut calls = vec![
            GlCall::MatrixMode(PROJECTION),
            GlCall::LoadMatrix(Mat4::ortho(0.0, f64::from(w), 0.0, f64::from(h), -1.0, 1.0)),
            GlCall::MatrixMode(MODELVIEW),
            GlCall::LoadMatrix(Mat4::IDENTITY),
            GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]),
            GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT),
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::DepthFunc(LEQUAL),
            GlCall::DepthMask(true),
            GlCall::Enable(TEXTURE_2D, true),
            GlCall::BindTexture(TEXTURE_2D, 1),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGB,
                width: 2,
                height: 2,
                pixels: Some(Rc::clone(&white_rgb)),
            },
        ];
        calls.extend(draw_tri([1.0, 1.0, 1.0, 1.0]));
        calls.extend([
            GlCall::DepthMask(false),
            GlCall::DepthFunc(EQUAL),
            GlCall::AlphaFunc(ALWAYS, 0.0),
            GlCall::Enable(ALPHA_TEST, true),
        ]);
        calls.extend(draw_tri([0.0, 1.0, 0.0, 1.0]));
        run(&mut ctx, &mut fb, calls);

        let mut covered = 0usize;
        for y in 0..h {
            for x in 0..w {
                let p = pixel(&fb, x, y);
                if p != [0, 0, 0, 255] {
                    covered += 1;
                    assert_eq!(p, [0, 255, 0, 255], "1A -> generic GL_EQUAL mismatch at ({x}, {y})");
                }
            }
        }
        assert!(covered > 1500);
        assert_eq!(ctx.state.error, NO_ERROR);
    }

    // 3. Perspective 1-tex LEQUAL depth write -> generic GL_EQUAL, plus generic -> persp 1-tex/2-tex LEQUAL.
    {
        let mut ctx = GlContext::new(true);
        ctx.attach_drawable(w, h);
        let mut fb = ClassicGlFramebuffer::new(w, h, true).unwrap();
        let draw_persp = |color: [f32; 4]| {
            vec![
                GlCall::Color(color),
                GlCall::Begin(TRIANGLES),
                GlCall::TexCoord(0, [0.0, 0.0, 0.0, 1.0]),
                GlCall::TexCoord(1, [0.0, 0.0, 0.0, 1.0]),
                GlCall::Vertex([-3.0, -3.0, -2.0, 1.0]),
                GlCall::TexCoord(0, [1.0, 0.0, 0.0, 1.0]),
                GlCall::TexCoord(1, [1.0, 0.0, 0.0, 1.0]),
                GlCall::Vertex([5.0, -3.0, -5.0, 1.0]),
                GlCall::TexCoord(0, [0.0, 1.0, 0.0, 1.0]),
                GlCall::TexCoord(1, [0.0, 1.0, 0.0, 1.0]),
                GlCall::Vertex([-3.0, 5.0, -3.0, 1.0]),
                GlCall::End,
            ]
        };
        let mut calls = vec![
            GlCall::MatrixMode(PROJECTION),
            GlCall::LoadMatrix(Mat4::frustum(-1.0, 1.0, -1.0, 1.0, 1.0, 10.0)),
            GlCall::MatrixMode(MODELVIEW),
            GlCall::LoadMatrix(Mat4::IDENTITY),
            GlCall::ClearColor([0.0, 0.0, 0.0, 1.0]),
            GlCall::Clear(COLOR_BUFFER_BIT | DEPTH_BUFFER_BIT),
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::DepthFunc(LEQUAL),
            GlCall::DepthMask(true),
            GlCall::Enable(TEXTURE_2D, true),
            GlCall::BindTexture(TEXTURE_2D, 1),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MIN_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexParameter(TEXTURE_2D, TEXTURE_MAG_FILTER, [LINEAR as f32, 0.0, 0.0, 0.0]),
            GlCall::TexImage2DU8 {
                level: 0,
                internal: RGBA,
                width: 2,
                height: 2,
                pixels: Some(Rc::clone(&white_rgba)),
            },
        ];
        // Pass 1: persp 1-tex specialized LEQUAL writes depth.
        calls.extend(draw_persp([1.0, 0.0, 0.0, 1.0]));
        // Pass 2: generic EQUAL overwrites to green.
        calls.extend([
            GlCall::DepthMask(false),
            GlCall::DepthFunc(EQUAL),
            GlCall::AlphaFunc(ALWAYS, 0.0),
            GlCall::Enable(ALPHA_TEST, true),
        ]);
        calls.extend(draw_persp([0.0, 1.0, 0.0, 1.0]));
        run(&mut ctx, &mut fb, calls);

        let mut covered = 0usize;
        for y in 0..h {
            for x in 0..w {
                let p = pixel(&fb, x, y);
                if p != [0, 0, 0, 255] {
                    covered += 1;
                    assert_eq!(p, [0, 255, 0, 255], "persp -> generic GL_EQUAL mismatch at ({x}, {y})");
                }
            }
        }
        assert!(covered > 1000);
        assert_eq!(ctx.state.error, NO_ERROR);
    }
}

#[test]
fn deferred_depth_survives_missing_or_failed_readback() {
    use gpu::{ClassicGlGpuBatch, ClassicGlGpuFlushStats, ClassicGlGpuRenderer};
    struct LostDepth(bool);
    impl ClassicGlGpuRenderer for LostDepth {
        fn supports_deferred_depth_readback(&self) -> bool {
            true
        }

        fn execute_batch(
            &mut self,
            batch: &ClassicGlGpuBatch,
            color: &mut [[u8; 4]],
            _: &mut [f32],
        ) -> Result<ClassicGlGpuFlushStats, String> {
            if !batch.starts_with_full_depth_clear() {
                return Err("device lost".into());
            }
            assert!(batch.skip_depth_readback);
            color.fill([123, 45, 67, 255]);
            Ok(ClassicGlGpuFlushStats::default())
        }

        fn readback_depth(
            &mut self,
            _: u64,
            _: u64,
            _: u32,
            _: u32,
            _: &mut [f32],
        ) -> Result<bool, String> {
            if self.0 {
                Err("device lost".into())
            } else {
                Ok(false)
            }
        }
    }

    for fail in [false, true] {
        let (mut ctx, mut fb) = context();
        ctx.set_gpu_renderer(Box::new(LostDepth(fail)));
        let mut calls = ortho();
        calls.extend([
            GlCall::Enable(DEPTH_TEST, true),
            GlCall::ClearDepth(1.0),
            GlCall::Clear(DEPTH_BUFFER_BIT | COLOR_BUFFER_BIT),
        ]);
        calls.extend(quad(0.0, 0.0, 8.0, 8.0, 0.5));
        run(&mut ctx, &mut fb, calls);
        ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
        assert!(fb.depth_cpu_stale());
        assert_eq!(fb.clone().depth_at(4, 4), Some(0.25));
        let mut far = vec![GlCall::Color([0.0, 0.0, 1.0, 1.0])];
        far.extend(quad(0.0, 0.0, 8.0, 8.0, -0.5));
        run(&mut ctx, &mut fb, far);
        ctx.flush_gpu_into(&mut fb);
        assert_eq!(pixel(&fb, 4, 4), [123, 45, 67, 255]);
        assert_eq!(fb.depth_at(4, 4), Some(0.25));
        assert!(!fb.depth_cpu_stale());
    }
}

#[test]
fn deferred_depth_spans_non_clear_swaps_and_recovers_on_device_loss() {
    use gpu::{ClassicGlGpuBatch, ClassicGlGpuFlushStats, ClassicGlGpuRenderer};
    struct ResidentDepthMock {
        resident: Option<(u64, u64)>,
        fail_next: bool,
        skip_flags: Vec<bool>,
    }

    impl ClassicGlGpuRenderer for ResidentDepthMock {
        fn supports_deferred_depth_readback(&self) -> bool {
            true
        }

        fn has_resident_depth(
            &self,
            fb_id: u64,
            depth_revision: u64,
            _width: u32,
            _height: u32,
        ) -> bool {
            self.resident == Some((fb_id, depth_revision))
        }

        fn execute_batch(
            &mut self,
            batch: &ClassicGlGpuBatch,
            color: &mut [[u8; 4]],
            _depth: &mut [f32],
        ) -> Result<ClassicGlGpuFlushStats, String> {
            if self.fail_next {
                self.resident = None;
                return Err("device lost".into());
            }
            self.skip_flags.push(batch.skip_depth_readback);
            color.fill([10, 20, 30, 255]);
            if batch.writes_depth {
                self.resident = Some((batch.fb_id, batch.next_depth_revision));
            }
            Ok(ClassicGlGpuFlushStats {
                readback_depth: batch.writes_depth && !batch.skip_depth_readback,
                ..Default::default()
            })
        }

        fn readback_depth(
            &mut self,
            _: u64,
            _: u64,
            _: u32,
            _: u32,
            _: &mut [f32],
        ) -> Result<bool, String> {
            Ok(false)
        }
    }

    let mock = std::rc::Rc::new(std::cell::RefCell::new(ResidentDepthMock {
        resident: None,
        fail_next: false,
        skip_flags: Vec::new(),
    }));
    struct SharedMock(std::rc::Rc<std::cell::RefCell<ResidentDepthMock>>);
    impl ClassicGlGpuRenderer for SharedMock {
        fn supports_deferred_depth_readback(&self) -> bool {
            self.0.borrow().supports_deferred_depth_readback()
        }
        fn has_resident_depth(&self, f: u64, r: u64, w: u32, h: u32) -> bool {
            self.0.borrow().has_resident_depth(f, r, w, h)
        }
        fn execute_batch(
            &mut self,
            batch: &ClassicGlGpuBatch,
            color: &mut [[u8; 4]],
            depth: &mut [f32],
        ) -> Result<ClassicGlGpuFlushStats, String> {
            self.0.borrow_mut().execute_batch(batch, color, depth)
        }
        fn readback_depth(
            &mut self,
            f: u64,
            r: u64,
            w: u32,
            h: u32,
            d: &mut [f32],
        ) -> Result<bool, String> {
            self.0.borrow_mut().readback_depth(f, r, w, h, d)
        }
    }

    let (mut ctx, mut fb) = context();
    ctx.set_gpu_renderer(Box::new(SharedMock(std::rc::Rc::clone(&mock))));

    // Frame 0: full depth clear + draw at NDC z = 0.5 -> depth 0.25.
    let mut calls = ortho();
    calls.extend([
        GlCall::Enable(DEPTH_TEST, true),
        GlCall::ClearDepth(1.0),
        GlCall::Clear(DEPTH_BUFFER_BIT | COLOR_BUFFER_BIT),
    ]);
    calls.extend(quad(0.0, 0.0, 8.0, 8.0, 0.5));
    run(&mut ctx, &mut fb, calls);
    ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
    assert!(fb.depth_cpu_stale());

    // Frame 1: NO full depth clear (just draws a closer quad at NDC z = 0.7 -> depth 0.15).
    // With resident GPU depth, depth readback stays deferred!
    let closer = quad(0.0, 0.0, 8.0, 8.0, 0.7);
    run(&mut ctx, &mut fb, closer);
    ctx.flush_gpu_into_for_swap(&mut fb).unwrap();
    assert!(fb.depth_cpu_stale());
    assert_eq!(mock.borrow().skip_flags, vec![true, true]);

    // Frame 2: GPU fails mid-batch while drawing a farther quad (NDC z = 0.0 -> depth 0.5).
    // Recovery must replay BOTH deferred batches in order so depth stays 0.15 and rejects z=0.5!
    mock.borrow_mut().fail_next = true;
    let mut farther = vec![GlCall::Color([0.0, 1.0, 0.0, 1.0])];
    farther.extend(quad(0.0, 0.0, 8.0, 8.0, 0.0));
    run(&mut ctx, &mut fb, farther);
    assert!(ctx.flush_gpu_into_for_swap(&mut fb).is_none());
    assert!(!fb.depth_cpu_stale());
    assert!(
        (fb.depth_at(4, 4).unwrap() - 0.15).abs() < 1e-4,
        "expected recovered depth ~0.15, got {:?}",
        fb.depth_at(4, 4)
    );
    assert_eq!(pixel(&fb, 4, 4), [10, 20, 30, 255]);
}

#[test]
fn finish_defers_double_buffered_back_flush_but_flushes_front_buffer() {
    use gpu::{ClassicGlGpuBatch, ClassicGlGpuFlushStats, ClassicGlGpuRenderer};
    let flushes = std::rc::Rc::new(std::cell::Cell::new(0usize));
    struct CountRenderer(std::rc::Rc<std::cell::Cell<usize>>);
    impl ClassicGlGpuRenderer for CountRenderer {
        fn execute_batch(
            &mut self,
            _batch: &ClassicGlGpuBatch,
            color: &mut [[u8; 4]],
            _depth: &mut [f32],
        ) -> Result<ClassicGlGpuFlushStats, String> {
            self.0.set(self.0.get() + 1);
            color.fill([9, 8, 7, 255]);
            Ok(ClassicGlGpuFlushStats::default())
        }
    }

    let cpu = ppc::PpcCpu::new();
    let mut mem = PpcSectionMem::new();

    // Double-buffered Back draw + glFinish does NOT flush eagerly.
    let mut db_ctx = GlContext::new(true);
    let mut db_fb = ClassicGlFramebuffer::new(8, 8, true).unwrap();
    db_ctx.attach_drawable(8, 8);
    db_ctx.set_gpu_renderer(Box::new(CountRenderer(std::rc::Rc::clone(&flushes))));
    run(&mut db_ctx, &mut db_fb, vec![GlCall::Clear(COLOR_BUFFER_BIT)]);
    call(
        &mut db_ctx,
        Some(&mut db_fb),
        GlFunction::Named(GlNamed::Finish),
        &cpu,
        &mut mem,
    );
    assert_eq!(flushes.get(), 0);
    db_ctx.flush_gpu_into_for_swap(&mut db_fb);
    assert_eq!(flushes.get(), 1);

    // Single-buffered Front draw + glFinish flushes eagerly.
    let mut sb_ctx = GlContext::new(false);
    let mut sb_fb = ClassicGlFramebuffer::new(8, 8, false).unwrap();
    sb_ctx.attach_drawable(8, 8);
    sb_ctx.set_gpu_renderer(Box::new(CountRenderer(std::rc::Rc::clone(&flushes))));
    run(&mut sb_ctx, &mut sb_fb, vec![GlCall::Clear(COLOR_BUFFER_BIT)]);
    call(
        &mut sb_ctx,
        Some(&mut sb_fb),
        GlFunction::Named(GlNamed::Finish),
        &cpu,
        &mut mem,
    );
    assert_eq!(flushes.get(), 2);
}
