use super::*;
use ppc::PpcCpu;

#[test]
fn classic_window_overlay_spans_clip_native_frame_rows() {
    let overlays = [(10, 20, 30, 50), (15, 45, 25, 70)];
    assert!(FixtureRunner::ppc_overlay_spans_for_row(&overlays, 9, 10, 60).is_empty());
    assert_eq!(
        FixtureRunner::ppc_overlay_spans_for_row(&overlays, 20, 10, 60),
        vec![(10, 40), (35, 60)]
    );
    assert_eq!(
        FixtureRunner::ppc_overlay_spans_for_row(&overlays, 29, 10, 60),
        vec![(10, 40)]
    );
}

#[test]
fn ppc_gui_cpu_slice_defers_front_buffer_sync_until_composite() {
    let front_base = PPC_HEAP_BASE;
    let presented_base = PPC_HEAP_BASE + 4;
    let mut memory = PpcSectionMem::new();
    memory.add_region(PPC_CODE_BASE, 0x4800_0002u32.to_be_bytes().to_vec());
    memory.add_region(front_base, vec![0x00, 0x1f, 0x00, 0x1f]);
    memory.add_region(presented_base, vec![0x7c, 0x00, 0x03, 0xe0]);
    let mut cpu = PpcCpu::new();
    cpu.pc = PPC_CODE_BASE;
    cpu.lr = PPC_HALT_PC;
    cpu.gpr[1] = PPC_STACK_TOP - 64;

    let app = LoadedApp::from_ppc(PpcLoadedApp {
        cpu,
        memory,
        entry_pc: PPC_CODE_BASE,
        rtoc: 0,
        stack_base: PPC_STACK_BASE,
        stack_size: PPC_STACK_SIZE,
        stack_pointer: PPC_STACK_TOP - 64,
        launch_partition_storage: Default::default(),
        tick_state: SharedProcessTickState::default(),
        clock_cycles_per_tick: 1,
        clock_cycle_phase: 0,
        trap_default_gateways: Default::default(),
        native_exception_handler: 0,
        power_mq: 0,
        native_exception_stack: Vec::new(),
        stdc_qsort_stack: Vec::new(),
        stdc_bsearch_stack: Vec::new(),
        dialog_callback_stack: Vec::new(),
        collection_callback_stack: Vec::new(),
        picture_callback_stack: Vec::new(),
        drag_tracking_stack: Vec::new(),
        pending_file_completions: VecDeque::new(),
        file_completion_context: None,
        parked_interrupt_callback: None,
        interrupt_callback_parks: 0,
        apple_events: Default::default(),
        cfm: Some(crate::cfm::CfmState::default()),
        controls: Default::default(),
        screen_clut: SharedProcessDisplayClut::from_value(TrapDispatcher::standard_mac_8bpp_clut()),
        display_gamma: SharedProcessDisplayGamma::default(),
        process_quickdraw_port_state_attached: false,
        color_manager_clut: SharedProcessDisplayClut::from_value(
            TrapDispatcher::standard_mac_8bpp_clut(),
        ),
        aliases: Vec::new(),
        agl: Default::default(),
        gworlds: vec![
            PpcGWorldRecord {
                ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
                port: PPC_MAIN_GWORLD,
                pixmap_handle: 0,
                pixmap: 0,
                base_addr: front_base,
                gdevice: PPC_MAIN_GDEVICE,
                width: 2,
                height: 1,
                depth: 16,
                row_bytes: 4,
                pixels_locked: false,
                pixels_no_purge: false,
                private_gdevice: false,
            },
            PpcGWorldRecord {
                ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
                port: PPC_DSP_BACK_GWORLD,
                pixmap_handle: 0,
                pixmap: 0,
                base_addr: presented_base,
                gdevice: PPC_MAIN_GDEVICE,
                width: 2,
                height: 1,
                depth: 16,
                row_bytes: 4,
                pixels_locked: false,
                pixels_no_purge: false,
                private_gdevice: false,
            },
        ],
        gworld_pixel_states: Default::default(),
        q3_objects: Vec::new(),
        q3_object_refs: Vec::new(),
        next_q3_object: 0,
        q3_error_state: Default::default(),
        q3_lifecycle: Default::default(),
        q3_memory_storages: Vec::new(),
        q3_gpu_texture_cache: Default::default(),
        q3_files: Vec::new(),
        q3_group_memberships: Vec::new(),
        q3_file_groups: Vec::new(),
        q3_views: Vec::new(),
        q3_submissions: Vec::new(),
        q3_view_transforms: Vec::new(),
        q3_submission_transforms: Vec::new(),
        q3_view_materials: Vec::new(),
        q3_submission_materials: Vec::new(),
        q3_submission_lights: Vec::new(),
        q3_view_state_stack: Vec::new(),
        q3_completed_frames: Vec::new(),
        q3_retained_frames: Vec::new(),
        q3_state_only_completed_frame_batches: Vec::new(),
        q3_fog_styles: Vec::new(),
        q3_immediate_trimeshes: Default::default(),
        q3_attributes: Vec::new(),
        q3_shader_uv_transforms: Vec::new(),
        q3_shader_boundaries: Vec::new(),
        q3_mipmap_textures: Vec::new(),
        q3_texture_shaders: Vec::new(),
        q3_renderer_preferences: Vec::new(),
        q3_draw_contexts: Vec::new(),
        q3_trimeshes: Vec::new(),
        q3_styles: Vec::new(),
        q3_cameras: Vec::new(),
        q3_lights: Vec::new(),
        q3_present_pacing: Default::default(),
        input_sprocket: Default::default(),
        input_sprocket_virtual_elements: Vec::new(),
        toolbox_startup: Default::default(),
        quicktime: Default::default(),
        sound: Default::default(),
        timer_tasks: Default::default(),
        vbl_tasks: Default::default(),
        callback_scheduling: Default::default(),
        process_file_system: ppc_initial_process_file_system(),
        current_gworld: SharedProcessGraphicsPort::from_value(PPC_MAIN_GWORLD),
        current_gdevice: SharedProcessGraphicsDevice::from_value(PPC_MAIN_GDEVICE),
        quickdraw_op_colors: Default::default(),
        quickdraw_hilite_colors: Default::default(),
        quickdraw_fore_color: PpcRgbColor {
            red: 0,
            green: 0,
            blue: 0,
        },
        quickdraw_fore_indices: Default::default(),
        quickdraw_back_color: PpcRgbColor {
            red: 0xffff,
            green: 0xffff,
            blue: 0xffff,
        },
        quickdraw_pen_h: 0,
        quickdraw_pen_v: 0,
        quickdraw_text_mode: PPC_QD_TEXT_MODE_SRC_OR,
        quickdraw_text_size: PPC_QD_TEXT_SIZE_SYSTEM,
        cursor_state: crate::process_context::SharedProcessCursorState::default(),
        param_text: Default::default(),
        scrap: Default::default(),
        list_manager: Default::default(),
        collections: Default::default(),
        drag_manager: Default::default(),
        halt_pc: PPC_HALT_PC,
        import_trap_base: PPC_IMPORT_TRAP_BASE,
        import_count: 0,
        imports: Vec::new(),
        import_indices_cache: Default::default(),
        section_bases: Vec::new(),
        input: PpcInputSnapshot::default(),
        process_input: Default::default(),
        event_queue: Default::default(),
        window_list: Default::default(),
        process_memory_manager: PpcProcessMemoryManager::with_heap(
            PPC_HEAP_BASE + 8,
            PPC_STACK_BASE,
        ),
        glm_mode: None,
        glm_callbacks: [None; 8],
        glm_callback_stack: Vec::new(),
        glm_allocations: HashMap::new(),
        rave: Default::default(),
        glm_page_free_all_queue: VecDeque::new(),
        glm_error: 0,
        #[cfg(feature = "ppc-jit-wasm")]
        wasm_jit: Default::default(),
        draw_sprocket: PpcDrawSprocketState {
            front_buffer_gworld: PPC_DSP_BACK_GWORLD,
            back_buffer_gworld: PPC_MAIN_GWORLD,
            swap_count: 1,
            ..PpcDrawSprocketState::default()
        },
    });
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.init_app(&app);
    let initial_screen_mode = runner.dispatcher.screen_mode;

    let (steps, running) = runner.run_gui_cpu_slice(8, u32::MAX);

    assert_eq!(steps, 1);
    assert!(!running);
    assert_eq!(
        runner.dispatcher.screen_mode, initial_screen_mode,
        "CPU-only slices must not copy or resize the host framebuffer"
    );

    runner.composite_frame();

    let (host_base, row_bytes, width, height, depth) = runner.dispatcher.screen_mode;
    assert_eq!((row_bytes, width, height, depth), (4, 2, 1, 16));
    assert_eq!(runner.bus.read_word(host_base), 0x7c00);
    assert_eq!(runner.bus.read_word(host_base + 2), 0x03e0);
    assert_eq!(
        runner
            .bus
            .read_long(crate::memory::globals::addr::SCRN_BASE),
        host_base
    );
    assert_eq!(
        runner
            .bus
            .read_long(crate::memory::globals::addr::SCREEN_BITS),
        host_base
    );
    assert_eq!(
        runner
            .bus
            .read_word(crate::memory::globals::addr::SCREEN_BITS + 4),
        row_bytes as u16
    );

    let main_gdevice_handle = runner.dispatcher.main_gdevice_handle;
    assert_ne!(main_gdevice_handle, 0);
    let main_gdevice = runner.bus.read_long(main_gdevice_handle);
    let main_pixmap_handle = runner.bus.read_long(main_gdevice + 22);
    let main_pixmap = runner.bus.read_long(main_pixmap_handle);
    assert_eq!(runner.bus.read_long(main_pixmap), host_base);
    assert_eq!(
        runner.bus.read_word(main_pixmap + 4),
        0x8000 | row_bytes as u16
    );
    assert_eq!(runner.bus.read_word(main_pixmap + 10), height);
    assert_eq!(runner.bus.read_word(main_pixmap + 12), width);
    assert_eq!(runner.bus.read_word(main_pixmap + 30), 16);
    assert_eq!(runner.bus.read_word(main_pixmap + 32), depth);
    assert_eq!(runner.bus.read_word(main_pixmap + 34), 3);
    assert_eq!(runner.bus.read_word(main_pixmap + 36), 5);
    assert_eq!(runner.bus.read_long(main_pixmap + 42), 0);
    assert_eq!(runner.bus.read_word(main_gdevice + 4), 2);
    assert_eq!(runner.bus.read_word(main_gdevice + 38), height);
    assert_eq!(runner.bus.read_word(main_gdevice + 40), width);
    assert_eq!(
        runner.bus.read_long(main_gdevice + 42),
        u32::from(crate::display::classic_depth_mode(depth).unwrap())
    );

    let mut native_context = runner
        .native
        .take(NativeEngineRole::Application)
        .expect("PPC app should stay loaded");
    let mut ppc_app = native_context.adapter_mut();
    ppc_app.draw_sprocket.last_fade_percent = Some(0);
    ppc_app.draw_sprocket.last_fade_zero_color = None;
    assert_eq!(ppc_app.memory.read_u16_be(presented_base), Some(0x7c00));
    assert_eq!(ppc_app.memory.read_u16_be(presented_base + 2), Some(0x03e0));

    runner.sync_ppc_front_buffer_to_host(&mut ppc_app);

    assert_eq!(runner.bus.read_word(host_base), 0x0000);
    assert_eq!(runner.bus.read_word(host_base + 2), 0x0000);
    assert_eq!(ppc_app.memory.read_u16_be(presented_base), Some(0x7c00));
    assert_eq!(ppc_app.memory.read_u16_be(presented_base + 2), Some(0x03e0));
    runner
        .native
        .restore(native_context)
        .unwrap_or_else(|_| panic!("native context lost its owner"));
}

#[test]
fn ppc_completed_q3_frame_renders_before_host_front_buffer_sync() {
    const TRIMESH_NUM_TRIANGLES_OFFSET: u32 = 4;
    const TRIMESH_TRIANGLES_OFFSET: u32 = 8;
    const TRIMESH_NUM_POINTS_OFFSET: u32 = 36;
    const TRIMESH_POINTS_OFFSET: u32 = 40;

    let front_base = PPC_HEAP_BASE;
    let trimesh_data = PPC_DATA_BASE;
    let triangles_ptr = PPC_DATA_BASE + 0x80;
    let points_ptr = PPC_DATA_BASE + 0xc0;
    let view = 0x0100_0000;
    let identity = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let mut memory = PpcSectionMem::new();
    memory.add_region(PPC_CODE_BASE, 0x4e80_0020u32.to_be_bytes().to_vec());
    memory.add_region(front_base, vec![0; 8 * 16]);
    memory.add_region(PPC_DATA_BASE, vec![0; 0x200]);
    memory
        .write_u32_be(trimesh_data + TRIMESH_NUM_TRIANGLES_OFFSET, 1)
        .unwrap();
    memory
        .write_u32_be(trimesh_data + TRIMESH_TRIANGLES_OFFSET, triangles_ptr)
        .unwrap();
    memory
        .write_u32_be(trimesh_data + TRIMESH_NUM_POINTS_OFFSET, 3)
        .unwrap();
    memory
        .write_u32_be(trimesh_data + TRIMESH_POINTS_OFFSET, points_ptr)
        .unwrap();
    for (offset, value) in [
        (0, 0.0f32),
        (4, 0.0),
        (8, 0.0),
        (12, 0.0),
        (16, 0.9),
        (20, 0.0),
        (24, 0.9),
        (28, 0.0),
        (32, 0.0),
    ] {
        memory
            .write_u32_be(points_ptr + offset, value.to_bits())
            .unwrap();
    }
    memory.write_u32_be(triangles_ptr, 0).unwrap();
    memory.write_u32_be(triangles_ptr + 4, 1).unwrap();
    memory.write_u32_be(triangles_ptr + 8, 2).unwrap();
    let mut cpu = PpcCpu::new();
    cpu.pc = PPC_CODE_BASE;
    cpu.lr = PPC_HALT_PC;
    cpu.gpr[1] = PPC_STACK_TOP - 64;

    let app = LoadedApp::from_ppc(PpcLoadedApp {
        cpu,
        memory,
        entry_pc: PPC_CODE_BASE,
        rtoc: 0,
        stack_base: PPC_STACK_BASE,
        stack_size: PPC_STACK_SIZE,
        stack_pointer: PPC_STACK_TOP - 64,
        launch_partition_storage: Default::default(),
        tick_state: SharedProcessTickState::default(),
        clock_cycles_per_tick: 1,
        clock_cycle_phase: 0,
        trap_default_gateways: Default::default(),
        native_exception_handler: 0,
        power_mq: 0,
        native_exception_stack: Vec::new(),
        stdc_qsort_stack: Vec::new(),
        stdc_bsearch_stack: Vec::new(),
        dialog_callback_stack: Vec::new(),
        collection_callback_stack: Vec::new(),
        picture_callback_stack: Vec::new(),
        drag_tracking_stack: Vec::new(),
        pending_file_completions: VecDeque::new(),
        file_completion_context: None,
        parked_interrupt_callback: None,
        interrupt_callback_parks: 0,
        apple_events: Default::default(),
        cfm: Some(crate::cfm::CfmState::default()),
        controls: Default::default(),
        screen_clut: SharedProcessDisplayClut::from_value(TrapDispatcher::standard_mac_8bpp_clut()),
        display_gamma: SharedProcessDisplayGamma::default(),
        process_quickdraw_port_state_attached: false,
        color_manager_clut: SharedProcessDisplayClut::from_value(
            TrapDispatcher::standard_mac_8bpp_clut(),
        ),
        aliases: Vec::new(),
        agl: Default::default(),
        gworlds: vec![PpcGWorldRecord {
            ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
            port: PPC_MAIN_GWORLD,
            pixmap_handle: 0,
            pixmap: 0,
            base_addr: front_base,
            gdevice: PPC_MAIN_GDEVICE,
            width: 8,
            height: 8,
            depth: 16,
            row_bytes: 16,
            pixels_locked: false,
            pixels_no_purge: false,
            private_gdevice: false,
        }],
        gworld_pixel_states: Default::default(),
        q3_objects: Vec::new(),
        q3_object_refs: Vec::new(),
        next_q3_object: 0,
        q3_error_state: Default::default(),
        q3_lifecycle: Default::default(),
        q3_memory_storages: Vec::new(),
        q3_gpu_texture_cache: Default::default(),
        q3_files: Vec::new(),
        q3_group_memberships: Vec::new(),
        q3_file_groups: Vec::new(),
        q3_views: vec![PpcQ3ViewStateRecord {
            view,
            renderer: 0,
            light_group: 0,
            draw_context: 0,
            camera: 0,
            rendering_depth: 0,
            bounding_box_depth: 0,
            cancelled: false,
        }],
        q3_submissions: Vec::new(),
        q3_view_transforms: Vec::new(),
        q3_submission_transforms: Vec::new(),
        q3_view_materials: Vec::new(),
        q3_submission_materials: Vec::new(),
        q3_submission_lights: Vec::new(),
        q3_view_state_stack: Vec::new(),
        q3_completed_frames: vec![PpcQ3CompletedFrameRecord {
            view_snapshot: None,
            view,
            submissions: vec![PpcQ3SubmissionRecord {
                view,
                kind: PpcQ3SubmissionKind::TriMesh,
                primary: trimesh_data,
                secondary: 0,
            }],
            submission_transforms: vec![PpcQ3SubmissionTransformRecord {
                view,
                kind: PpcQ3SubmissionKind::TriMesh,
                primary: trimesh_data,
                secondary: 0,
                local_to_world: identity,
            }],
            submission_materials: vec![PpcQ3SubmissionMaterialRecord {
                view,
                kind: PpcQ3SubmissionKind::TriMesh,
                primary: trimesh_data,
                secondary: 0,
                shader: 0,
                illumination_type: u32::from_be_bytes(*b"phil"),
                styles: Vec::new(),
                fog_style: None,
                attributes: Vec::new(),
                shader_uv_transform: None,
                shader_boundary: None,
                texture_shader: None,
                mipmap_texture: None,
            }],
            submission_lights: vec![PpcQ3SubmissionLightRecord {
                view,
                kind: PpcQ3SubmissionKind::TriMesh,
                primary: trimesh_data,
                secondary: 0,
                light_group: 0,
                lights: Vec::new(),
            }],
            retained_trimeshes: Vec::new(),
        }],
        q3_retained_frames: Vec::new(),
        q3_state_only_completed_frame_batches: Vec::new(),
        q3_fog_styles: Vec::new(),
        q3_immediate_trimeshes: Default::default(),
        q3_attributes: Vec::new(),
        q3_shader_uv_transforms: Vec::new(),
        q3_shader_boundaries: Vec::new(),
        q3_mipmap_textures: Vec::new(),
        q3_texture_shaders: Vec::new(),
        q3_renderer_preferences: Vec::new(),
        q3_draw_contexts: Vec::new(),
        q3_trimeshes: Vec::new(),
        q3_styles: Vec::new(),
        q3_cameras: Vec::new(),
        q3_lights: Vec::new(),
        q3_present_pacing: Default::default(),
        input_sprocket: Default::default(),
        input_sprocket_virtual_elements: Vec::new(),
        toolbox_startup: Default::default(),
        quicktime: Default::default(),
        sound: Default::default(),
        timer_tasks: Default::default(),
        vbl_tasks: Default::default(),
        callback_scheduling: Default::default(),
        process_file_system: ppc_initial_process_file_system(),
        current_gworld: SharedProcessGraphicsPort::from_value(PPC_MAIN_GWORLD),
        current_gdevice: SharedProcessGraphicsDevice::from_value(PPC_MAIN_GDEVICE),
        quickdraw_op_colors: Default::default(),
        quickdraw_hilite_colors: Default::default(),
        quickdraw_fore_color: PpcRgbColor {
            red: 0,
            green: 0,
            blue: 0,
        },
        quickdraw_fore_indices: Default::default(),
        quickdraw_back_color: PpcRgbColor {
            red: 0xffff,
            green: 0xffff,
            blue: 0xffff,
        },
        quickdraw_pen_h: 0,
        quickdraw_pen_v: 0,
        quickdraw_text_mode: PPC_QD_TEXT_MODE_SRC_OR,
        quickdraw_text_size: PPC_QD_TEXT_SIZE_SYSTEM,
        cursor_state: crate::process_context::SharedProcessCursorState::default(),
        param_text: Default::default(),
        scrap: Default::default(),
        list_manager: Default::default(),
        collections: Default::default(),
        drag_manager: Default::default(),
        halt_pc: PPC_HALT_PC,
        import_trap_base: PPC_IMPORT_TRAP_BASE,
        import_count: 0,
        imports: Vec::new(),
        import_indices_cache: Default::default(),
        section_bases: Vec::new(),
        input: PpcInputSnapshot::default(),
        process_input: Default::default(),
        event_queue: Default::default(),
        window_list: Default::default(),
        process_memory_manager: PpcProcessMemoryManager::with_heap(
            PPC_HEAP_BASE + 8 * 16,
            PPC_STACK_BASE,
        ),
        glm_mode: None,
        glm_callbacks: [None; 8],
        glm_callback_stack: Vec::new(),
        glm_allocations: HashMap::new(),
        rave: Default::default(),
        glm_page_free_all_queue: VecDeque::new(),
        glm_error: 0,
        #[cfg(feature = "ppc-jit-wasm")]
        wasm_jit: Default::default(),
        draw_sprocket: PpcDrawSprocketState::default(),
    });
    let mut runner = FixtureRunner::new(8 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.init_app(&app);
    let (steps, running) = runner.run_gui_cpu_slice(8, u32::MAX);
    let native = runner.native.application_mut().expect("PPC app stays loaded");
    assert_eq!(
        native.memory.read_u16_be(front_base + 3 * 16 + 4 * 2),
        Some(0x4210)
    );
    assert!(native.q3_completed_frames.is_empty());
    runner.sync_ppc_deferred_host_state();

    assert_eq!(steps, 1);
    assert!(!running);
    let (host_base, row_bytes, width, height, depth) = runner.dispatcher.screen_mode;
    assert_eq!((row_bytes, width, height, depth), (16, 8, 8, 16));
    assert_eq!(
        runner.bus.read_word(host_base + 3 * row_bytes + 4 * 2),
        0x4210 // Default diffuse grey, quantized to the 16-bit front buffer.
    );
    let ppc_app = runner
        .native
        .application()
        .expect("PPC app should stay loaded");
    assert!(ppc_app.q3_completed_frames.is_empty());
    assert_eq!(runner.q3_completed_frame_index, 1);
}

#[test]
fn ppc_front_buffer_sync_preserves_top_row_detail_and_copies_plain_rows_below() {
    let mut ppc_app = crate::loader::ppc::load_pef_application(
        &crate::loader::ppc::tests::synthetic_pef_with_import(b"DrawText"),
    )
    .unwrap();
    let front = ppc_app.presented_front_buffer().unwrap();

    let mut bus = MacMemoryBus::new(16 * 1024 * 1024);
    let host_base = 0x20_0000;
    let palette: [[u8; 3]; 256] = std::array::from_fn(|i| [i as u8, i as u8, i as u8]);
    bus.prepare_outline_presentation(
        (
            host_base,
            front.row_bytes,
            front.width as u16,
            front.height as u16,
            front.depth as u16,
        ),
        palette,
    );
    ppc_app
        .memory
        .shared_view()
        .set_presentation(bus.presentation.clone());

    // Draw retained outline text near the top of the front buffer, then write
    // distinct plain pixels on a bottom row below the text.
    let text_ptr = PPC_DATA_BASE + 0x400;
    ppc_app.memory.add_region(text_ptr, b"A".to_vec());
    ppc_app.quickdraw_pen_h = 4;
    ppc_app.quickdraw_pen_v = 14;
    ppc_app.cpu.gpr[3] = text_ptr;
    ppc_app.cpu.gpr[4] = 0;
    ppc_app.cpu.gpr[5] = 1;
    ppc_app.run_with_hle_imports(64);

    let bottom_y = front.height - 2;
    let bpp = front.depth / 8;
    for x in 0..16u32 {
        let byte_val = (x * 7 + 3) as u8;
        for lane in 0..bpp {
            ppc_app
                .memory
                .write_u8(
                    front.base_addr + bottom_y * front.row_bytes + x * bpp + lane,
                    byte_val,
                )
                .unwrap();
        }
    }

    assert!(FixtureRunner::copy_ppc_front_buffer_rows_to_host(
        &mut bus,
        &mut ppc_app,
        front,
        host_base,
        front.row_bytes,
        0,
        0,
        &[],
    ));
    assert!(bus.has_visible_outline_detail());
    for x in 0..16u32 {
        let byte_val = (x * 7 + 3) as u8;
        for lane in 0..bpp {
            assert_eq!(
                bus.read_byte(host_base + bottom_y * front.row_bytes + x * bpp + lane),
                byte_val
            );
        }
    }
}

#[test]
fn ppc_screen_queries_keep_native_device_across_host_mode_refresh() {
    let app = crate::loader::ppc::load_pef_application(
        &crate::loader::ppc::tests::synthetic_pef_with_import(b"GetMainDevice"),
    )
    .unwrap();
    let mut runner = FixtureRunner::new(64 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.init_app(&LoadedApp::from_ppc(app));

    let native = runner.native.application_mut().unwrap();
    assert_eq!(
        native.memory.read_u32_be(PPC_MAIN_DEVICE_ADDR),
        Some(PPC_MAIN_GDEVICE)
    );
    assert_eq!(
        native.memory.read_u32_be(PPC_DEVICE_LIST_ADDR),
        Some(PPC_MAIN_GDEVICE)
    );

    // A list may start with another device. Refresh only the host mirror.
    let first = runner.bus.alloc(4);
    assert_ne!(first, PPC_MAIN_GDEVICE);
    runner.bus.write_long(PPC_DEVICE_LIST_ADDR, first);
    let (base, stride, width, height, depth) = runner.dispatcher.screen_mode;
    runner.write_ppc_host_screen_lowmem(base, stride, width, height, depth);
    let native = runner.native.application_mut().unwrap();
    assert_eq!(
        native.memory.read_u32_be(PPC_MAIN_DEVICE_ADDR),
        Some(PPC_MAIN_GDEVICE)
    );
    assert_eq!(native.memory.read_u32_be(PPC_DEVICE_LIST_ADDR), Some(first));
}

#[test]
fn ppc_main_screen_is_the_host_screen_after_the_first_sync() {
    // A full-canvas PowerPC main screen and the host screen are one buffer,
    // as on a Macintosh: a store from either CPU is the other's pixel, and
    // the host sync has nothing to copy.
    let ppc_app = crate::loader::ppc::load_pef_application(
        &crate::loader::ppc::tests::synthetic_pef_with_import(b"DrawText"),
    )
    .unwrap();
    let mut runner = FixtureRunner::new(64 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.init_app(&LoadedApp::from_ppc(ppc_app));
    // A pixel drawn before the first sync is still there afterwards.
    let early_pixel = PPC_MAIN_SCREEN_BASE + 3;
    let app = runner.native.application_mut().unwrap();
    app.memory.write_u8(early_pixel, 0xa5).unwrap();
    runner.sync_ppc_deferred_host_state();

    let (base, row_bytes, _, height, _) = runner.dispatcher.screen_mode;
    assert_eq!(base, PPC_MAIN_SCREEN_BASE);
    assert_eq!(runner.bus.ram_slice(early_pixel, 1), [0xa5]);
    let ppc_pixel = PPC_MAIN_SCREEN_BASE + row_bytes * (u32::from(height) - 1) + 5;
    let host_pixel = PPC_MAIN_SCREEN_BASE + 7;
    let app = runner.native.application_mut().unwrap();
    app.memory.write_u8(ppc_pixel, 0x5a).unwrap();
    // The frontend reads the host screen from RAM directly, not through the
    // bus's routing into PowerPC memory.
    assert_eq!(runner.bus.ram_slice(ppc_pixel, 1), [0x5a]);
    runner.bus.write_byte(host_pixel, 0x33);
    let app = runner.native.application_mut().unwrap();
    assert_eq!(app.memory.read_u8(host_pixel), Some(0x33));
}

#[test]
fn classic_overlay_pixels_survive_the_switch_away_from_the_shared_screen_and_back() {
    check_overlay_return(false);
}

#[test]
fn changing_depth_drops_indexed_overlay_pixels_on_return_to_the_shared_screen() {
    check_overlay_return(true);
}

fn check_overlay_return(change_depth: bool) {
    // A classic window in front of the PowerPC windows needs the separate
    // host mirror, whose sync leaves the window's structure region alone.
    // Its pixels, drawn while the screen was shared, must be on screen
    // after the first sync to the mirror, and the PowerPC screen must be
    // presented again once the window has gone.
    let ppc_app = crate::loader::ppc::load_pef_application(
        &crate::loader::ppc::tests::synthetic_pef_with_import(b"DrawText"),
    )
    .unwrap();
    let mut runner = FixtureRunner::new(64 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.init_app(&LoadedApp::from_ppc(ppc_app));
    runner.sync_ppc_deferred_host_state();
    let (base, row_bytes, ..) = runner.dispatcher.screen_mode;
    assert_eq!(base, PPC_MAIN_SCREEN_BASE);

    // The overlay's structure region covers rows 10..20, columns 10..30.
    let window = runner.bus.alloc(256);
    let region = runner.bus.alloc(10);
    let region_handle = runner.bus.alloc(4);
    runner.bus.write_long(region_handle, region);
    for (offset, word) in [(0u32, 10u16), (2, 10), (4, 10), (6, 20), (8, 30)] {
        runner.bus.write_word(region + offset, word);
    }
    runner
        .bus
        .write_byte(window + crate::window_manager::WINDOW_VISIBLE_FLAG_OFFSET, 1);
    runner.bus.write_long(
        window + crate::window_manager::WINDOW_STRUCTURE_RGN_OFFSET,
        region_handle,
    );
    let app = runner.native.application_mut().unwrap();
    app.window_list.with_mut(|windows| windows.insert(0, window));
    // The Window Manager draws the overlay into the host screen, which is
    // still the shared one; the application draws beside it.
    let overlay_pixel = (12u32, 15u32);
    let ppc_pixel = (40u32, 40u32);
    runner
        .bus
        .write_byte(PPC_MAIN_SCREEN_BASE + overlay_pixel.0 * row_bytes + overlay_pixel.1, 0x77);
    let app = runner.native.application_mut().unwrap();
    app.memory
        .write_u8(PPC_MAIN_SCREEN_BASE + ppc_pixel.0 * row_bytes + ppc_pixel.1, 0x33)
        .unwrap();

    runner.sync_ppc_deferred_host_state();
    let (mirror, mirror_row_bytes, ..) = runner.dispatcher.screen_mode;
    assert_ne!(mirror, PPC_MAIN_SCREEN_BASE);
    let host = |runner: &FixtureRunner, base: u32, row_bytes: u32, (v, h): (u32, u32)| {
        runner.bus.ram_slice(base + v * row_bytes + h, 1)[0]
    };
    assert_eq!(host(&runner, mirror, mirror_row_bytes, overlay_pixel), 0x77);
    assert_eq!(host(&runner, mirror, mirror_row_bytes, ppc_pixel), 0x33);
    // A second sync keeps both.
    runner.sync_ppc_deferred_host_state();
    assert_eq!(host(&runner, mirror, mirror_row_bytes, overlay_pixel), 0x77);
    assert_eq!(host(&runner, mirror, mirror_row_bytes, ppc_pixel), 0x33);

    // Closing the window: the Window Manager erases what it exposes, on the
    // host screen in use (the mirror). The shared screen then picks up
    // exactly what was on screen, not the overlay drawn there before.
    // In the same frame the application draws a new value at its own pixel,
    // which the mirror has not seen yet.
    runner
        .bus
        .write_byte(mirror + overlay_pixel.0 * mirror_row_bytes + overlay_pixel.1, 0x00);
    let app = runner.native.application_mut().unwrap();
    app.memory
        .write_u8(PPC_MAIN_SCREEN_BASE + ppc_pixel.0 * row_bytes + ppc_pixel.1, 0x44)
        .unwrap();
    if change_depth {
        let main = app.gworlds.iter_mut().find(|record| record.port == PPC_MAIN_GWORLD).unwrap();
        main.depth = 32;
        main.row_bytes = main.width * 4;
        let pixel = PPC_MAIN_SCREEN_BASE + overlay_pixel.0 * main.row_bytes + overlay_pixel.1 * 4;
        app.memory.write_bytes(pixel, &[0, 0x12, 0x34, 0x56]).unwrap();
        app.window_list.with_mut(|windows| windows.retain(|&w| w != window));
        runner.sync_ppc_deferred_host_state();
        let (base, _, _, _, depth) = runner.dispatcher.screen_mode;
        assert_eq!((base, depth), (PPC_MAIN_SCREEN_BASE, 32));
        assert_eq!(runner.bus.ram_slice(pixel, 4), [0, 0x12, 0x34, 0x56]);
        return;
    }
    app.window_list.with_mut(|windows| windows.retain(|&w| w != window));
    runner.sync_ppc_deferred_host_state();
    let (base, row_bytes, ..) = runner.dispatcher.screen_mode;
    assert_eq!(base, PPC_MAIN_SCREEN_BASE);
    assert_eq!(host(&runner, base, row_bytes, overlay_pixel), 0x00);
    assert_eq!(host(&runner, base, row_bytes, ppc_pixel), 0x44);
}

#[test]
fn ending_a_direct_color_fade_keeps_the_application_pixels_on_the_shared_screen() {
    // A DrawSprocket gamma fade presents through the mirror, whose RGB values
    // are transformed. When the fade ends the shared screen is presented
    // again, with the application's own pixels, not the faded copy.
    let mut ppc_app = crate::loader::ppc::load_pef_application(
        &crate::loader::ppc::tests::synthetic_pef_with_import(b"DrawText"),
    )
    .unwrap();
    let main = ppc_app
        .gworlds
        .iter_mut()
        .find(|record| record.port == PPC_MAIN_GWORLD)
        .unwrap();
    main.depth = 32;
    main.row_bytes = main.width * 4;
    let mut runner = FixtureRunner::new(64 * 1024 * 1024, FixtureRunnerConfig::default());
    runner.init_app(&LoadedApp::from_ppc(ppc_app));
    runner.sync_ppc_deferred_host_state();
    let (base, row_bytes, _, _, depth) = runner.dispatcher.screen_mode;
    assert_eq!((base, depth), (PPC_MAIN_SCREEN_BASE, 32));
    let pixel = PPC_MAIN_SCREEN_BASE + 5 * row_bytes + 5 * 4;
    let original = [0x00, 0x12, 0x34, 0x56];
    let app = runner.native.application_mut().unwrap();
    app.memory.write_bytes(pixel, &original).unwrap();

    let app = runner.native.application_mut().unwrap();
    app.draw_sprocket.last_fade_percent = Some(50);
    app.draw_sprocket.last_fade_zero_color = Some(PpcRgbColor { red: 0, green: 0, blue: 0 });
    runner.sync_ppc_deferred_host_state();
    let (mirror, mirror_row_bytes, ..) = runner.dispatcher.screen_mode;
    assert_ne!(mirror, PPC_MAIN_SCREEN_BASE);
    assert_ne!(
        runner.bus.ram_slice(mirror + 5 * mirror_row_bytes + 5 * 4, 4),
        original,
        "the mirror holds the faded colour"
    );

    let app = runner.native.application_mut().unwrap();
    app.draw_sprocket.last_fade_percent = None;
    app.draw_sprocket.last_fade_zero_color = None;
    runner.sync_ppc_deferred_host_state();
    assert_eq!(runner.dispatcher.screen_mode.0, PPC_MAIN_SCREEN_BASE);
    assert_eq!(runner.bus.ram_slice(pixel, 4), original);
}
