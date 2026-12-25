use super::*;

    #[test]
    fn hle_import_runner_qd_done_reports_synchronous_drawing_complete() {
        let pef = synthetic_pef_with_import(b"QDDone");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = 0;
        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 1);
    }

    #[test]
    fn hle_import_runner_handles_new_gworld_allocation() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 64, 128).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 16;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        let gworld_count = loaded.gworlds.len();

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_NO_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        assert_eq!(loaded.gworlds.len(), gworld_count + 1);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let record = loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_eq!(record.width, 128);
        assert_eq!(record.height, 64);
        assert_eq!(record.depth, 16);
        assert_eq!(record.row_bytes, 272);
        assert_eq!(
            loaded.memory.read_u32_be(record.port + 2),
            Some(record.pixmap_handle)
        );
        assert_eq!(
            loaded.memory.read_u32_be(record.pixmap_handle),
            Some(record.pixmap)
        );
        assert_eq!(
            loaded.memory.read_u32_be(record.pixmap),
            Some(record.base_addr)
        );
        assert_eq!(
            loaded.memory.read_u16_be(record.pixmap + 4),
            Some(0x8000 | 272)
        );
        let logical_pixel_end = record.base_addr + record.row_bytes * record.height;
        assert!(record.pixmap >= logical_pixel_end + record.row_bytes);
        for address in logical_pixel_end..logical_pixel_end + record.row_bytes {
            loaded.memory.write_u8(address, 0xff).unwrap();
        }
        assert_eq!(
            loaded.memory.read_u32_be(record.pixmap),
            Some(record.base_addr)
        );
        assert_eq!(
            loaded.memory.read_u16_be(record.pixmap + 4),
            Some(0x8000 | record.row_bytes as u16)
        );
    }

    #[test]
    fn hle_import_runner_new_gworld_depth_zero_copies_main_screen_color_table() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 16, 16).unwrap();
        let main_table = ppc_copy_color_table_bytes(&mut loaded.memory, PPC_MAIN_CTABLE_HANDLE)
            .expect("main device ColorTable");
        // Depth zero rescans physical screen devices, not an arbitrary
        // offscreen/custom device that happens to be current.
        loaded
            .current_gdevice
            .with_mut(|current_gdevice| *current_gdevice = 0x0bad_cafe);
        let handle_count = test_handle_records!(loaded).len();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_NO_ERR);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let record = loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_eq!(record.depth, PPC_MAIN_PIXEL_DEPTH);
        assert_eq!(record.gdevice, PPC_MAIN_GDEVICE);
        let private_handle = loaded.memory.read_u32_be(record.pixmap + 42).unwrap();
        assert_ne!(private_handle, 0);
        assert_ne!(private_handle, PPC_MAIN_CTABLE_HANDLE);
        assert_eq!(test_handle_records!(loaded).len(), handle_count + 3);
        assert_eq!(
            ppc_copy_color_table_bytes(&mut loaded.memory, private_handle),
            Some(main_table)
        );

        // Imaging With QuickDraw (1994), pp. 6-16--6-18: pixelDepth 0
        // copies the selected screen device's ColorTable. Later device
        // palette animation must therefore not mutate the offscreen copy.
        let main_ptr = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
        let private_ptr = loaded.memory.read_u32_be(private_handle).unwrap();
        loaded.memory.write_u16_be(main_ptr + 10, 0x1234).unwrap();
        assert_ne!(
            loaded.memory.read_u16_be(private_ptr + 10),
            loaded.memory.read_u16_be(main_ptr + 10)
        );
    }

    #[test]
    fn hle_import_runner_new_gworld_uses_explicit_device_color_table() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 16, 16).unwrap();
        let main_table = ppc_copy_color_table_bytes(&mut loaded.memory, PPC_MAIN_CTABLE_HANDLE)
            .expect("main device ColorTable");
        loaded.cpu.gpr[3] = scratch + 8;
        // Imaging With QuickDraw (1994), p. 6-18: noNewDevice uses the
        // supplied device's depth and ColorTable after validating the literal
        // pixelDepth argument. The otherwise-valid 16-bit depth and invalid
        // caller ColorTable must therefore both be ignored here.
        loaded.cpu.gpr[4] = 16;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = 0x0bad_cafe;
        loaded.cpu.gpr[7] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[8] = 1 << 1;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_NO_ERR);
        let port = loaded.memory.read_u32_be(scratch + 8).unwrap();
        let record = loaded
            .gworlds
            .iter()
            .find(|record| record.port == port)
            .unwrap();
        assert_eq!(record.depth, PPC_MAIN_PIXEL_DEPTH);
        assert_eq!(record.gdevice, PPC_MAIN_GDEVICE);
        let ctable = loaded.memory.read_u32_be(record.pixmap + 42).unwrap();
        assert_ne!(ctable, PPC_MAIN_CTABLE_HANDLE);
        assert_eq!(
            ppc_copy_color_table_bytes(&mut loaded.memory, ctable),
            Some(main_table)
        );
        let main_ptr = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
        let private_ptr = loaded.memory.read_u32_be(ctable).unwrap();
        loaded.memory.write_u16_be(main_ptr + 10, 0x1234).unwrap();
        assert_ne!(
            loaded.memory.read_u16_be(private_ptr + 10),
            loaded.memory.read_u16_be(main_ptr + 10)
        );
    }

    #[test]
    fn hle_import_runner_new_gworld_rejects_invalid_literal_depth_with_explicit_device() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        loaded
            .memory
            .write_u32_be(gworld_out_ptr, 0xdead_beef)
            .unwrap();
        let heap_cursor_before = loaded.heap_cursor();
        let handles_before = test_handle_records!(loaded).clone();
        let gworlds_before = loaded.gworlds.clone();
        let allocations_before = loaded.toolbox_startup.gworld_allocations.clone();
        let region_count_before = loaded.memory.region_count();

        for requested_depth in [u32::from(u16::MAX), 3] {
            loaded.cpu.gpr[3] = gworld_out_ptr;
            loaded.cpu.gpr[4] = requested_depth;
            loaded.cpu.gpr[5] = bounds_ptr;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = PPC_MAIN_GDEVICE;
            loaded.cpu.gpr[8] = 1 << 1; // noNewDevice
            run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);

            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_C_DEPTH_ERR));
            assert_eq!(loaded.last_mem_error(), PPC_C_DEPTH_ERR);
            assert_eq!(*loaded.toolbox_startup.last_quickdraw_error, PPC_C_DEPTH_ERR);
            run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_C_DEPTH_ERR));
            assert_eq!(loaded.memory.read_u32_be(gworld_out_ptr), Some(0xdead_beef));
            assert_eq!(loaded.heap_cursor(), heap_cursor_before);
            assert_eq!(test_handle_records!(loaded), handles_before);
            assert_eq!(loaded.gworlds, gworlds_before);
            assert_eq!(
                loaded.toolbox_startup.gworld_allocations,
                allocations_before
            );
            assert_eq!(loaded.memory.region_count(), region_count_before);
        }
    }

    #[test]
    fn hle_import_runner_new_pixmap_allocates_an_uninitialized_color_table() {
        let pef = synthetic_pef_with_import(b"NewPixMap");
        let mut loaded = load_pef_application(&pef).unwrap();

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        let pixmap_handle = loaded.cpu.gpr[3];
        assert_ne!(pixmap_handle, 0);
        let pixmap = loaded.memory.read_u32_be(pixmap_handle).unwrap();
        let private_handle = loaded.memory.read_u32_be(pixmap + 42).unwrap();
        assert_ne!(private_handle, 0);
        assert_ne!(private_handle, PPC_MAIN_CTABLE_HANDLE);
        let private_ptr = loaded.memory.read_u32_be(private_handle).unwrap();
        let mut header = [0xff; 8];
        loaded
            .memory
            .read_bytes_into(private_ptr, &mut header)
            .unwrap();
        assert_eq!(header, [0; 8]);
    }

    /// Calls NewGWorld (or UpdateGWorld on `existing`) with `bounds` and returns
    /// the resulting port's portRect and PixMap bounds.
    fn gworld_rects_for_bounds(
        depth: u32,
        bounds: (i16, i16, i16, i16),
        target: PpcImportDispatcherTarget,
    ) -> ((i16, i16, i16, i16), (i16, i16, i16, i16)) {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        let call = |loaded: &mut PpcLoadedApp,
                    depth: u32,
                    (top, left, bottom, right): (i16, i16, i16, i16),
                    target| {
            ppc_write_rect(&mut loaded.memory, bounds_ptr, top, left, bottom, right).unwrap();
            loaded.cpu.gpr[3] = gworld_out_ptr;
            loaded.cpu.gpr[4] = depth;
            loaded.cpu.gpr[5] = bounds_ptr;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 0;
            run_test_import(loaded, target);
        };
        if target == PpcImportDispatcherTarget::UpdateGWorld {
            call(&mut loaded, 16, (0, 0, 8, 8), PpcImportDispatcherTarget::NewGWorld);
        }
        call(&mut loaded, depth, bounds, target.clone());
        assert_eq!(loaded.cpu.gpr[3] & 0x8000_ffff, 0, "{target:?} failed");
        let port = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let pixmap_handle = loaded.memory.read_u32_be(port + 2).unwrap();
        let pixmap = loaded.memory.read_u32_be(pixmap_handle).unwrap();
        (
            ppc_read_rect(&mut loaded.memory, port + 16).unwrap(),
            ppc_read_rect(&mut loaded.memory, pixmap + 6).unwrap(),
        )
    }

    #[test]
    fn hle_import_runner_gworld_depth_zero_roots_port_at_zero_origin() {
        // Apple QuickDraw GWorld.a, NewGWorld: "If the pixelDepth is 0: The
        // boundsRect is interpreted as a global rectangle in screen space ...
        // The port's portRect is set to the same size as boundsRect with the
        // topLeft coordinates set to (0,0)." UpdateGWorld's useMaxDevice path
        // does the same. Avernum 3 passes each item strip's picFrame (e.g.
        // (58,0,88,291)) and draws the picture at (0,0,30,291).
        for target in [
            PpcImportDispatcherTarget::NewGWorld,
            PpcImportDispatcherTarget::UpdateGWorld,
        ] {
            assert_eq!(
                gworld_rects_for_bounds(0, (58, 10, 88, 301), target.clone()),
                ((0, 0, 30, 291), (0, 0, 30, 291)),
                "{target:?}"
            );
            // "If the pixelDepth is 1,2,4,8,16,or 32: The pixmap's bounds,
            // portRect, and device's rect are all set to boundsRect."
            assert_eq!(
                gworld_rects_for_bounds(16, (58, 10, 88, 301), target.clone()),
                ((58, 10, 88, 301), (58, 10, 88, 301)),
                "{target:?}"
            );
        }
    }

    #[test]
    fn hle_import_runner_update_gworld_flags_control_color_table_pixel_mapping() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 16, 16).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        loaded.run_with_hle_imports(64);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let record = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        loaded.memory.write_u8(record.base_addr, 42).unwrap();

        let main_table = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
        let old_color = [
            loaded
                .memory
                .read_u16_be(main_table + 8 + 42 * 8 + 2)
                .unwrap(),
            loaded
                .memory
                .read_u16_be(main_table + 8 + 42 * 8 + 4)
                .unwrap(),
            loaded
                .memory
                .read_u16_be(main_table + 8 + 42 * 8 + 6)
                .unwrap(),
        ];
        // A colour absent from the standard palette, so the RGB remap has a
        // single exact match instead of tying with the reserved black entry.
        let marker = [0x1234, 0x5678, 0x9abc];
        for channel in 0..3u32 {
            loaded
                .memory
                .write_u16_be(
                    main_table + 8 + 42 * 8 + 2 + channel * 2,
                    marker[channel as usize],
                )
                .unwrap();
            loaded
                .memory
                .write_u16_be(
                    main_table + 8 + 77 * 8 + 2 + channel * 2,
                    old_color[channel as usize],
                )
                .unwrap();
        }

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UpdateGWorld;
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] & (1 << 16), 0, "mapPix without clipPix");
        assert_eq!(loaded.cpu.gpr[3] & (1 << 20), 0, "reallocPix");
        let updated = *loaded
            .gworlds
            .iter()
            .find(|updated| updated.port == gworld)
            .unwrap();
        assert_eq!(updated.base_addr, record.base_addr);
        assert_eq!(loaded.memory.read_u8(updated.base_addr), Some(42));
        let private_handle = loaded.memory.read_u32_be(updated.pixmap + 42).unwrap();
        assert_eq!(
            ppc_copy_color_table_bytes(&mut loaded.memory, private_handle),
            ppc_copy_color_table_bytes(&mut loaded.memory, PPC_MAIN_CTABLE_HANDLE)
        );

        // With clipPix, preserve the same pixel bytes through an RGB mapping.
        // The existing allocation has enough capacity, so this updates in
        // place and must not falsely report reallocPix.
        for channel in 0..3u32 {
            loaded
                .memory
                .write_u16_be(
                    main_table + 8 + 42 * 8 + 2 + channel * 2,
                    old_color[channel as usize],
                )
                .unwrap();
            loaded
                .memory
                .write_u16_be(
                    main_table + 8 + 77 * 8 + 2 + channel * 2,
                    marker[channel as usize],
                )
                .unwrap();
        }
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 0;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 1 << 28;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);

        assert_ne!(loaded.cpu.gpr[3] & (1 << 16), 0, "mapPix");
        assert_eq!(loaded.cpu.gpr[3] & (1 << 20), 0, "reallocPix");
        let remapped = *loaded
            .gworlds
            .iter()
            .find(|updated| updated.port == gworld)
            .unwrap();
        assert_eq!(remapped.base_addr, record.base_addr);
        assert_eq!(loaded.memory.read_u8(remapped.base_addr), Some(77));
        assert_eq!(
            loaded.memory.read_u32_be(remapped.pixmap + 42),
            Some(private_handle)
        );
    }

    #[test]
    fn new_gworld_allocations_are_immediately_process_owned_and_cross_isa_visible() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut native = load_pef_application(&pef).unwrap();
        let mut context = ProcessContext::default();
        native.attach_unconverted_process_services(&mut context);
        let detached = context.memory_manager_mut().detached_clone();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        native.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut native.memory, bounds_ptr, 0, 0, 4, 4).unwrap();
        native.cpu.gpr[3] = gworld_out_ptr;
        native.cpu.gpr[4] = 8;
        native.cpu.gpr[5] = bounds_ptr;
        native.cpu.gpr[6] = 0;
        native.cpu.gpr[7] = 0;
        native.cpu.gpr[8] = 0;

        run_test_import(&mut native, PpcImportDispatcherTarget::NewGWorld);

        assert_eq!(native.cpu.gpr[3] as u16 as i16, PPC_NO_ERR);
        let port = native.memory.read_u32_be(gworld_out_ptr).unwrap();
        let world = *native
            .gworlds
            .iter()
            .find(|world| world.port == port)
            .unwrap();
        assert!(native
            .gworld_pixel_states
            .has_quickdraw_pixel_state(world.pixmap_handle));
        let ctable_handle = native.memory.read_u32_be(world.pixmap + 42).unwrap();
        let ctable = context
            .memory_manager_mut()
            .native_allocation(ctable_handle)
            .unwrap();
        let allocator = context
            .memory_manager_mut()
            .native_allocator_snapshot()
            .unwrap();
        assert!(allocator
            .ptrs
            .iter()
            .any(|record| record.ptr == world.base_addr));
        assert_eq!(
            context.memory_manager_mut().recover_handle(ctable.ptr),
            Some(ctable_handle)
        );
        assert!(!detached
            .native_allocator()
            .unwrap()
            .ptrs
            .iter()
            .any(|record| record.ptr == world.base_addr));
        assert_eq!(detached.native_allocation(ctable_handle), None);

        let shared = native.memory.shared_view();
        let mut classic_bus = MacMemoryBus::new(0x2000);
        classic_bus.attach_guest_address_space(shared);
        context.attach_classic_memory_bus(&mut classic_bus);
        classic_bus.write_byte(world.base_addr, 0xa5);
        assert_eq!(native.memory.read_u8(world.base_addr), Some(0xa5));
        native.memory.write_u8(world.base_addr + 1, 0x5a).unwrap();
        assert_eq!(classic_bus.read_byte(world.base_addr + 1), 0x5a);

        native.cpu.gpr[3] = port;
        run_test_import(&mut native, PpcImportDispatcherTarget::DisposeGWorld);
        assert!(
            native
                .gworld_pixel_states
                .has_quickdraw_pixel_state(world.pixmap_handle),
            "local disposal must not delete non-owning process pixel state"
        );
        let allocator = context
            .memory_manager_mut()
            .native_allocator_snapshot()
            .unwrap();
        assert!(!allocator
            .ptrs
            .iter()
            .any(|record| record.ptr == world.base_addr));
        assert_eq!(
            context
                .memory_manager_mut()
                .native_allocation(ctable_handle),
            None
        );
    }

    #[test]
    fn hle_import_runner_update_gworld_writes_coherent_metadata_at_every_depth() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 2, 3, 5, 8).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_NO_ERR);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();

        for depth in [1u32, 2, 4, 8, 16, 32] {
            loaded.cpu.gpr[3] = gworld_out_ptr;
            loaded.cpu.gpr[4] = depth;
            loaded.cpu.gpr[5] = bounds_ptr;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 1 << 28;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
            assert_eq!(loaded.cpu.gpr[3] & (1 << 31), 0, "{depth}bpp failed");
            assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);

            let record = loaded
                .gworlds
                .iter()
                .find(|record| record.port == gworld)
                .unwrap();
            let pixmap = record.pixmap;
            let (pixel_type, component_count, component_size) = match depth {
                1 | 2 | 4 | 8 => (0, 1, depth as u16),
                16 => (16, 3, 5),
                32 => (16, 3, 8),
                _ => unreachable!(),
            };
            assert_eq!(record.depth, depth);
            assert_eq!(record.row_bytes, ppc_row_bytes(5, depth).unwrap());
            assert_eq!(loaded.memory.read_u16_be(pixmap + 30), Some(pixel_type));
            assert_eq!(loaded.memory.read_u16_be(pixmap + 32), Some(depth as u16));
            assert_eq!(
                loaded.memory.read_u16_be(pixmap + 34),
                Some(component_count)
            );
            assert_eq!(loaded.memory.read_u16_be(pixmap + 36), Some(component_size));
            assert_eq!(loaded.memory.read_u32_be(pixmap + 38), Some(0));
            let ctable = loaded.memory.read_u32_be(pixmap + 42).unwrap();
            if depth <= 8 {
                assert_ne!(ctable, 0, "{depth}bpp indexed PixMap has no pmTable");
                assert_eq!(
                    ppc_copy_color_table_bytes(&mut loaded.memory, ctable),
                    ppc_default_color_table_bytes(depth)
                );
            } else {
                assert_eq!(ctable, 0, "{depth}bpp direct PixMap retained a pmTable");
            }
        }
    }

    #[test]
    fn update_gworld_allocations_are_immediately_process_owned_and_cross_isa_visible() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut native = load_pef_application(&pef).unwrap();
        let mut context = ProcessContext::default();
        native.attach_unconverted_process_services(&mut context);
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        native.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut native.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        native.cpu.gpr[3] = gworld_out_ptr;
        native.cpu.gpr[4] = 8;
        native.cpu.gpr[5] = bounds_ptr;
        native.cpu.gpr[6] = 0;
        native.cpu.gpr[7] = 0;
        native.cpu.gpr[8] = 0;
        run_test_import(&mut native, PpcImportDispatcherTarget::NewGWorld);
        let gworld = native.memory.read_u32_be(gworld_out_ptr).unwrap();
        let original = *native
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        let detached = context.memory_manager_mut().detached_clone();

        ppc_write_rect(&mut native.memory, bounds_ptr, 0, 0, 96, 96).unwrap();
        native.cpu.gpr[3] = gworld_out_ptr;
        native.cpu.gpr[4] = 32;
        native.cpu.gpr[5] = bounds_ptr;
        native.cpu.gpr[6] = 0;
        native.cpu.gpr[7] = 0;
        native.cpu.gpr[8] = 1 << 28;
        run_test_import(&mut native, PpcImportDispatcherTarget::UpdateGWorld);

        assert_eq!(native.cpu.gpr[3] & (1 << 31), 0);
        let updated = *native
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_ne!(updated.base_addr, original.base_addr);
        let allocator = context
            .memory_manager_mut()
            .native_allocator_snapshot()
            .unwrap();
        assert!(allocator
            .ptrs
            .iter()
            .any(|record| record.ptr == original.base_addr));
        assert!(allocator
            .ptrs
            .iter()
            .any(|record| record.ptr == updated.base_addr));
        assert!(!detached
            .native_allocator()
            .unwrap()
            .ptrs
            .iter()
            .any(|record| record.ptr == updated.base_addr));

        let shared = native.memory.shared_view();
        let mut classic_bus = MacMemoryBus::new(0x2000);
        classic_bus.attach_guest_address_space(shared);
        context.attach_classic_memory_bus(&mut classic_bus);
        classic_bus.write_byte(updated.base_addr, 0xa5);
        assert_eq!(native.memory.read_u8(updated.base_addr), Some(0xa5));
        native.memory.write_u8(updated.base_addr + 1, 0x5a).unwrap();
        assert_eq!(classic_bus.read_byte(updated.base_addr + 1), 0x5a);
    }

    #[test]
    fn hle_import_runner_update_gworld_does_not_mutate_caller_owned_gdevice() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();

        let gdevice_handle = PPC_DATA_BASE + 0x5000;
        let gdevice = PPC_DATA_BASE + 0x5100;
        let pixmap_handle = PPC_DATA_BASE + 0x5200;
        let pixmap = PPC_DATA_BASE + 0x5300;
        loaded.memory.add_region(gdevice_handle, vec![0; 4]);
        loaded.memory.add_region(gdevice, vec![0; 64]);
        loaded.memory.add_region(pixmap_handle, vec![0; 4]);
        loaded
            .memory
            .add_region(pixmap, vec![0; PPC_PIXMAP_SIZE as usize]);
        loaded.memory.write_u32_be(gdevice_handle, gdevice).unwrap();
        loaded
            .memory
            .write_u32_be(gdevice + 22, pixmap_handle)
            .unwrap();
        loaded.memory.write_u32_be(pixmap_handle, pixmap).unwrap();
        ppc_write_pixmap(
            &mut loaded.memory,
            pixmap,
            0x0600_0000,
            ppc_row_bytes(40, 16).unwrap(),
            -10,
            -20,
            10,
            20,
            16,
        )
        .unwrap();
        ppc_write_rect(&mut loaded.memory, gdevice + 34, -10, -20, 10, 20).unwrap();
        let gdevice_before = ppc_memory_read_bytes(&mut loaded.memory, gdevice, 64).unwrap();
        let device_pixmap_before =
            ppc_memory_read_bytes(&mut loaded.memory, pixmap, PPC_PIXMAP_SIZE).unwrap();

        ppc_write_rect(&mut loaded.memory, bounds_ptr, 5, 6, 8, 10).unwrap();
        loaded
            .current_gworld
            .with_mut(|current_gworld| *current_gworld = gworld);
        loaded
            .current_gdevice
            .with_mut(|current_gdevice| *current_gdevice = PPC_MAIN_GDEVICE);
        loaded
            .toolbox_startup
            .last_quickdraw_error
            .with_mut(|error| *error = PPC_PARAM_ERR);
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = u32::from(u16::MAX); // ignored when aGDevice is non-NIL
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = gdevice_handle;
        loaded.cpu.gpr[8] = 1 << 28;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);

        assert_eq!(loaded.cpu.gpr[3] & (1 << 31), 0);
        assert_eq!(*loaded.toolbox_startup.last_quickdraw_error, PPC_NO_ERR);
        let updated = loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_eq!(updated.gdevice, gdevice_handle);
        assert_eq!(updated.depth, 16);
        assert_eq!(*loaded.current_gworld, gworld);
        assert_eq!(*loaded.current_gdevice, gdevice_handle);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetGDevice);
        assert_eq!(loaded.cpu.gpr[3], gdevice_handle);
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, gdevice, 64),
            Some(gdevice_before.clone())
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, pixmap, PPC_PIXMAP_SIZE),
            Some(device_pixmap_before)
        );

        loaded.memory.write_u16_be(pixmap + 32, 0).unwrap();
        let invalid_device_pixmap =
            ppc_memory_read_bytes(&mut loaded.memory, pixmap, PPC_PIXMAP_SIZE).unwrap();
        let world_before = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        let world_pixmap_before =
            ppc_memory_read_bytes(&mut loaded.memory, world_before.pixmap, PPC_PIXMAP_SIZE)
                .unwrap();
        let world_pixels_before = ppc_memory_read_bytes(
            &mut loaded.memory,
            world_before.base_addr,
            world_before.row_bytes * world_before.height,
        )
        .unwrap();
        let handles_before = test_handle_records!(loaded).clone();
        let allocations_before = loaded.toolbox_startup.gworld_allocations.clone();
        let heap_cursor_before = loaded.heap_cursor();
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 1, 1).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = gdevice_handle;
        loaded.cpu.gpr[8] = 1 << 28;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);

        assert_eq!(loaded.cpu.gpr[3], 1 << 31);
        assert_eq!(loaded.last_mem_error(), PPC_C_DEPTH_ERR);
        assert_eq!(
            loaded.gworlds.iter().find(|record| record.port == gworld),
            Some(&world_before)
        );
        assert_eq!(test_handle_records!(loaded), handles_before);
        assert_eq!(
            loaded.toolbox_startup.gworld_allocations,
            allocations_before
        );
        assert_eq!(loaded.heap_cursor(), heap_cursor_before);
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, world_before.pixmap, PPC_PIXMAP_SIZE),
            Some(world_pixmap_before)
        );
        assert_eq!(
            ppc_memory_read_bytes(
                &mut loaded.memory,
                world_before.base_addr,
                world_before.row_bytes * world_before.height,
            ),
            Some(world_pixels_before)
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, gdevice, 64),
            Some(gdevice_before)
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, pixmap, PPC_PIXMAP_SIZE),
            Some(invalid_device_pixmap)
        );
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_C_DEPTH_ERR));
    }

    #[test]
    fn hle_import_runner_update_gworld_translates_cross_depth_clip_and_stretch_pixels() {
        const CLIP_PIX: u32 = 1 << 28;
        const STRETCH_PIX: u32 = 1 << 29;

        assert_eq!(
            ppc_gworld_rgb_to_pixel(
                PpcRgbColor {
                    red: 0x07ff,
                    green: 0,
                    blue: 0,
                },
                16,
                None,
            ),
            Some(0),
            "16-bit direct conversion truncates to the most significant 5 bits"
        );

        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        let source_colors = [
            [0xffff, 0, 0],
            [0, 0xffff, 0],
            [0, 0, 0xffff],
            [0xffff, 0xffff, 0xffff],
        ];
        let source_ctable = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &ppc_color_table_bytes(0x1234_5678, &source_colors).unwrap(),
        );
        assert_ne!(source_ctable, 0);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = source_ctable;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let source = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        let source_bits = ppc_pixmap_bits_from_record(source).unwrap();
        for (x, y, pixel) in [(0, 0, 0), (1, 0, 1), (0, 1, 2), (1, 1, 3)] {
            ppc_write_pixmap_raw_pixel(&mut loaded.memory, source_bits, x, y, pixel).unwrap();
        }

        // clipPix keeps the top-left portion and performs the indexed-to-555
        // translation before clipping the bottom row.
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 1, 2).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 16;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = CLIP_PIX;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
        assert_ne!(loaded.cpu.gpr[3] & CLIP_PIX, 0);
        assert_eq!(
            loaded.cpu.gpr[3] & (1 << 16),
            0,
            "no destination ColorTable"
        );
        assert_ne!(loaded.cpu.gpr[3] & (1 << 17), 0, "newDepth");
        let direct16 = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        let direct16_bits = ppc_pixmap_bits_from_record(direct16).unwrap();
        assert_eq!(
            ppc_read_pixmap_raw_pixel(&mut loaded.memory, direct16_bits, 0, 0),
            Some(0x7c00)
        );
        assert_eq!(
            ppc_read_pixmap_raw_pixel(&mut loaded.memory, direct16_bits, 1, 0),
            Some(0x03e0)
        );

        // stretchPix scales the translated direct image in both axes. The
        // high byte of every 32-bit direct pixel remains the documented zero.
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 4).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 32;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = STRETCH_PIX;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
        assert_ne!(loaded.cpu.gpr[3] & STRETCH_PIX, 0);
        let direct32 = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        let direct32_bits = ppc_pixmap_bits_from_record(direct32).unwrap();
        for y in 0..2 {
            assert_eq!(
                ppc_read_pixmap_raw_pixel(&mut loaded.memory, direct32_bits, 0, y),
                Some(0x00ff_0000)
            );
            assert_eq!(
                ppc_read_pixmap_raw_pixel(&mut loaded.memory, direct32_bits, 1, y),
                Some(0x00ff_0000)
            );
            assert_eq!(
                ppc_read_pixmap_raw_pixel(&mut loaded.memory, direct32_bits, 2, y),
                Some(0x0000_ff00)
            );
            assert_eq!(
                ppc_read_pixmap_raw_pixel(&mut loaded.memory, direct32_bits, 3, y),
                Some(0x0000_ff00)
            );
        }

        let mut target_colors = vec![[0; 3]; 16];
        target_colors[1] = [0xffff, 0, 0];
        target_colors[2] = [0, 0xffff, 0];
        target_colors[3] = [0, 0, 0xffff];
        target_colors[4] = [0xffff, 0xffff, 0xffff];
        let target_ctable = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &ppc_color_table_bytes(0x8765_4321, &target_colors).unwrap(),
        );
        assert_ne!(target_ctable, 0);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 3).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 4;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = target_ctable;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = CLIP_PIX;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
        assert_ne!(loaded.cpu.gpr[3] & (1 << 16), 0, "mapPix");
        let indexed4 = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        let indexed4_bits = ppc_pixmap_bits_from_record(indexed4).unwrap();
        for y in 0..2 {
            assert_eq!(
                ppc_read_pixmap_raw_pixel(&mut loaded.memory, indexed4_bits, 0, y),
                Some(1)
            );
            assert_eq!(
                ppc_read_pixmap_raw_pixel(&mut loaded.memory, indexed4_bits, 1, y),
                Some(1)
            );
            assert_eq!(
                ppc_read_pixmap_raw_pixel(&mut loaded.memory, indexed4_bits, 2, y),
                Some(2)
            );
        }
    }

    #[test]
    fn hle_import_runner_update_gworld_maps_to_sparse_color_table_values() {
        const CLIP_PIX: u32 = 1 << 28;

        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 1, 1).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 16;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let source = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        loaded.memory.write_u16_be(source.base_addr, 0).unwrap();

        let mut sparse_bytes = ppc_color_table_bytes(0x1234_5678, &[[0, 0, 0]]).unwrap();
        sparse_bytes[8..10].copy_from_slice(&9u16.to_be_bytes());
        let sparse_ctable = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &sparse_bytes,
        );
        assert_ne!(sparse_ctable, 0);

        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = sparse_ctable;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = CLIP_PIX;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);

        assert_ne!(loaded.cpu.gpr[3] & (1 << 16), 0, "mapPix");
        assert_ne!(loaded.cpu.gpr[3] & (1 << 17), 0, "newDepth");
        let indexed = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_eq!(loaded.memory.read_u8(indexed.base_addr), Some(9));
    }

    #[test]
    fn hle_import_runner_update_gworld_preserves_rect_span_beyond_i16_max() {
        const CLIP_PIX: u32 = 1 << 28;

        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, i16::MIN, 1, 0).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let source = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_eq!(source.width, 32_768);
        let last_byte = source.base_addr + 32_767 / 8;
        loaded.memory.write_u8(last_byte, 1).unwrap();

        let reversed_ctable = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &ppc_color_table_bytes(0x1234_5678, &[[0, 0, 0], [0xffff; 3]]).unwrap(),
        );
        assert_ne!(reversed_ctable, 0);
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = reversed_ctable;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = CLIP_PIX;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);

        assert_eq!(loaded.cpu.gpr[3] & (1 << 31), 0);
        let updated = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_eq!(
            ppc_read_gworld_record_raw_pixel(&mut loaded.memory, updated, 32_767, 0),
            Some(0)
        );
    }

    #[test]
    fn hle_import_runner_update_gworld_dithers_direct_gradient_to_indexed_pixels() {
        const CLIP_PIX: u32 = 1 << 28;
        const DITHER_PIX: u32 = 1 << 30;

        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 1, 16).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 16;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let source = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        let source_base = source.base_addr;
        let mut source_pixels = Vec::new();
        for x in 0..16u32 {
            let level = 12 + x / 2;
            let pixel = (level << 10) | (level << 5) | level;
            source_pixels.push(pixel);
            loaded
                .memory
                .write_u16_be(source.base_addr + x * 2, pixel as u16)
                .unwrap();
        }
        let destination_clut =
            ppc_color_table_clut_from_bytes(&ppc_default_color_table_bytes(1).unwrap()).unwrap();
        let nearest = source_pixels
            .iter()
            .copied()
            .map(|pixel| {
                let rgb = ppc_gworld_pixel_to_rgb(pixel, 16, None).unwrap();
                ppc_gworld_rgb_to_pixel(rgb, 1, Some(&destination_clut)).unwrap() as u8
            })
            .collect::<Vec<_>>();

        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = CLIP_PIX | DITHER_PIX;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);

        assert_ne!(loaded.cpu.gpr[3] & DITHER_PIX, 0);
        assert_ne!(loaded.cpu.gpr[3] & (1 << 17), 0, "newDepth");
        assert_eq!(loaded.cpu.gpr[3] & (1 << 20), 0, "reallocPix");
        let indexed = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_eq!(indexed.base_addr, source_base);
        let bits = ppc_pixmap_bits_from_record(indexed).unwrap();
        let dithered = (0..16)
            .map(|x| ppc_read_pixmap_raw_pixel(&mut loaded.memory, bits, x, 0).unwrap() as u8)
            .collect::<Vec<_>>();
        assert_ne!(dithered, nearest);
        assert!(dithered.contains(&0));
        assert!(dithered.contains(&1));
    }

    #[test]
    fn hle_import_runner_update_gworld_allocation_preflight_failure_is_atomic() {
        const GW_FLAG_ERR: u32 = 1 << 31;
        const CLIP_PIX: u32 = 1 << 28;

        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 4, 4).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let old = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        loaded.memory.write_u8(old.base_addr, 0xa5).unwrap();

        let old_pixel_size = old.row_bytes * old.height + old.row_bytes.max(64);
        let pixmap_before =
            ppc_memory_read_bytes(&mut loaded.memory, old.pixmap, PPC_PIXMAP_SIZE).unwrap();
        let pixels_before =
            ppc_memory_read_bytes(&mut loaded.memory, old.base_addr, old_pixel_size).unwrap();
        let ctable_handle = loaded.memory.read_u32_be(old.pixmap + 42).unwrap();
        let ctable_master_before = loaded.memory.read_u32_be(ctable_handle);
        let ctable_before = ppc_copy_color_table_bytes(&mut loaded.memory, ctable_handle).unwrap();
        let port_rect_before = ppc_memory_read_bytes(&mut loaded.memory, old.port + 16, 8).unwrap();
        let handles_before = test_handle_records!(loaded).clone();
        let gworlds_before = loaded.gworlds.clone();
        let allocations_before = loaded.toolbox_startup.gworld_allocations.clone();
        let heap_cursor_before = loaded.heap_cursor();
        let region_count_before = loaded.memory.region_count();

        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 64, 64).unwrap();
        let new_row_bytes = ppc_row_bytes(64, 8).unwrap();
        let pixel_allocation_size = new_row_bytes * 64 + new_row_bytes.max(64);
        let table_size = u32::try_from(ppc_default_color_table_bytes(8).unwrap().len()).unwrap();
        // Set the limit exactly at the end of the requested allocation
        // sequence. The allocator requires the final cursor to remain below
        // the limit, so UpdateGWorld must reject the request before mutating
        // the live world.
        let allocation_limit = heap_cursor_before
            + ppc_allocation_size(table_size).unwrap()
            + ppc_allocation_size(pixel_allocation_size).unwrap();
        loaded.set_heap_limit(allocation_limit);
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = CLIP_PIX;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);

        assert_eq!(loaded.cpu.gpr[3], GW_FLAG_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_MEM_FULL_ERR);
        assert_eq!(loaded.heap_cursor(), heap_cursor_before);
        assert_eq!(test_handle_records!(loaded), handles_before);
        assert_eq!(loaded.gworlds, gworlds_before);
        assert_eq!(
            loaded.toolbox_startup.gworld_allocations,
            allocations_before
        );
        assert_eq!(loaded.memory.region_count(), region_count_before);
        assert_eq!(loaded.memory.read_u32_be(gworld_out_ptr), Some(gworld));
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, old.pixmap, PPC_PIXMAP_SIZE),
            Some(pixmap_before)
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, old.base_addr, old_pixel_size),
            Some(pixels_before)
        );
        assert_eq!(
            loaded.memory.read_u32_be(ctable_handle),
            ctable_master_before
        );
        assert_eq!(
            ppc_copy_color_table_bytes(&mut loaded.memory, ctable_handle),
            Some(ctable_before)
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, old.port + 16, 8),
            Some(port_rect_before)
        );
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_MEM_FULL_ERR));
    }

    #[test]
    fn hle_import_runner_update_gworld_rejects_invalid_inputs_atomically() {
        const GW_FLAG_ERR: u32 = 1 << 31;

        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let old = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        loaded.memory.write_u8(old.base_addr, 0x5a).unwrap();

        let invalid_ctable = ppc_alloc_handle(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            8,
            true,
        );
        assert_ne!(invalid_ctable, 0);
        loaded.memory.write_u32_be(invalid_ctable, 0).unwrap();

        let pixel_size = old.row_bytes * old.height + old.row_bytes.max(64);
        let pixmap_before =
            ppc_memory_read_bytes(&mut loaded.memory, old.pixmap, PPC_PIXMAP_SIZE).unwrap();
        let pixels_before =
            ppc_memory_read_bytes(&mut loaded.memory, old.base_addr, pixel_size).unwrap();
        let old_ctable = loaded.memory.read_u32_be(old.pixmap + 42).unwrap();
        let ctable_before = ppc_copy_color_table_bytes(&mut loaded.memory, old_ctable).unwrap();
        let handles_before = test_handle_records!(loaded).clone();
        let gworlds_before = loaded.gworlds.clone();
        let allocations_before = loaded.toolbox_startup.gworld_allocations.clone();
        let heap_cursor_before = loaded.heap_cursor();
        let region_count_before = loaded.memory.region_count();

        // A non-NIL cTable must be used as supplied. Falling back to the
        // default table for an invalid explicit handle would silently accept
        // a different request than the caller made.
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = invalid_ctable;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 1 << 28;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
        assert_eq!(loaded.cpu.gpr[3], GW_FLAG_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_PARAM_ERR);
        assert_eq!(*loaded.toolbox_startup.last_quickdraw_error, PPC_PARAM_ERR);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

        // PixMap.rowBytes has only a 14-bit byte-count payload. Reject a
        // direct image whose scanline cannot be represented instead of
        // truncating the live record while retaining a larger host rowBytes.
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, i16::MIN, 1, i16::MAX).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 32;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 1 << 28;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
        assert_eq!(loaded.cpu.gpr[3], GW_FLAG_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_PARAM_ERR);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));

        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        for flags in [(1 << 28) | (1 << 29), 1 << 30, 1 << 1, 1 << 16] {
            loaded.cpu.gpr[3] = gworld_out_ptr;
            loaded.cpu.gpr[4] = 8;
            loaded.cpu.gpr[5] = bounds_ptr;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = flags;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
            assert_eq!(loaded.cpu.gpr[3], GW_FLAG_ERR, "flags={flags:#010x}");
            assert_eq!(loaded.last_mem_error(), PPC_PARAM_ERR);
            run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
            assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
        }

        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = u32::from(u16::MAX);
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
        assert_eq!(loaded.cpu.gpr[3], GW_FLAG_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_C_DEPTH_ERR);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_C_DEPTH_ERR));

        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = (1 << 3) | (1 << 28); // keepLocal + clipPix
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
        assert_eq!(loaded.cpu.gpr[3] & GW_FLAG_ERR, 0);
        assert_eq!(*loaded.toolbox_startup.last_quickdraw_error, PPC_NO_ERR);

        assert_eq!(loaded.heap_cursor(), heap_cursor_before);
        assert_eq!(test_handle_records!(loaded), handles_before);
        assert_eq!(loaded.gworlds, gworlds_before);
        assert_eq!(
            loaded.toolbox_startup.gworld_allocations,
            allocations_before
        );
        assert_eq!(loaded.memory.region_count(), region_count_before);
        assert_eq!(loaded.memory.read_u32_be(gworld_out_ptr), Some(gworld));
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, old.pixmap, PPC_PIXMAP_SIZE),
            Some(pixmap_before)
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, old.base_addr, pixel_size),
            Some(pixels_before)
        );
        assert_eq!(
            ppc_copy_color_table_bytes(&mut loaded.memory, old_ctable),
            Some(ctable_before)
        );
        assert_eq!(loaded.memory.read_u32_be(invalid_ctable), Some(0));
    }

    #[test]
    fn hle_import_runner_update_gworld_reuse_preflight_is_atomic() {
        const GW_FLAG_ERR: u32 = 1 << 31;

        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let old = *loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        loaded.memory.write_u8(old.base_addr, 0x5a).unwrap();
        let private_ctable = loaded.memory.read_u32_be(old.pixmap + 42).unwrap();
        loaded.memory.write_u32_be(private_ctable, 0).unwrap();

        let replacement_colors = vec![[0x1111, 0x2222, 0x3333]; 256];
        let replacement = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            &ppc_color_table_bytes(0x9876_5432, &replacement_colors).unwrap(),
        );
        assert_ne!(replacement, 0);
        let pixmap_before =
            ppc_memory_read_bytes(&mut loaded.memory, old.pixmap, PPC_PIXMAP_SIZE).unwrap();
        let pixels_before = ppc_memory_read_bytes(
            &mut loaded.memory,
            old.base_addr,
            old.row_bytes * old.height + old.row_bytes.max(64),
        )
        .unwrap();
        let handles_before = test_handle_records!(loaded).clone();
        let gworlds_before = loaded.gworlds.clone();
        let allocations_before = loaded.toolbox_startup.gworld_allocations.clone();
        let heap_cursor_before = loaded.heap_cursor();

        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = replacement;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);

        assert_eq!(loaded.cpu.gpr[3], GW_FLAG_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_PARAM_ERR);
        assert_eq!(loaded.memory.read_u32_be(private_ctable), Some(0));
        assert_eq!(loaded.heap_cursor(), heap_cursor_before);
        assert_eq!(test_handle_records!(loaded), handles_before);
        assert_eq!(loaded.gworlds, gworlds_before);
        assert_eq!(
            loaded.toolbox_startup.gworld_allocations,
            allocations_before
        );
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, old.pixmap, PPC_PIXMAP_SIZE),
            Some(pixmap_before)
        );
        assert_eq!(
            ppc_memory_read_bytes(
                &mut loaded.memory,
                old.base_addr,
                old.row_bytes * old.height + old.row_bytes.max(64),
            ),
            Some(pixels_before)
        );
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_PARAM_ERR));
    }

    #[test]
    fn hle_import_runner_dispose_gworld_reclaims_top_allocation() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 16, 16).unwrap();
        let heap_cursor = loaded.heap_cursor();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;

        let probe = loaded.run_with_hle_imports(64);
        assert_eq!(probe.unsupported_import_index, None);
        assert_ne!(loaded.heap_cursor(), heap_cursor);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DisposeGWorld;
        loaded.cpu.gpr[3] = gworld;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.heap_cursor(), heap_cursor);
        assert!(!loaded.gworlds.iter().any(|record| record.port == gworld));
    }

    #[test]
    fn hle_import_runner_dispose_gworld_reuses_non_tail_allocation() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 70, 24).unwrap();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[8] = 1 << 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let first_port = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let first_base = loaded
            .gworlds
            .iter()
            .find(|record| record.port == first_port)
            .unwrap()
            .base_addr;

        let retained = loaded.with_ptr_allocator_records(|loaded, ptrs, free_ptr_blocks| {
            ppc_alloc_ptr(
                &mut loaded.memory,
                test_heap_cursor!(loaded),
                test_heap_limit!(loaded),
                ptrs,
                free_ptr_blocks,
                4096,
                true,
            )
        });
        assert_ne!(retained, 0);
        let heap_cursor_with_retained_data = loaded.heap_cursor();

        loaded.cpu.gpr[3] = first_port;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeGWorld);

        assert_eq!(loaded.heap_cursor(), heap_cursor_with_retained_data);
        // The color table's released data merges with the storage above it.
        assert!(loaded
            .free_ptr_blocks()
            .iter()
            .any(|record| record.ptr <= first_base && first_base < record.ptr + record.size));

        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = PPC_MAIN_GDEVICE;
        loaded.cpu.gpr[8] = 1 << 1;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let second_port = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let second_base = loaded
            .gworlds
            .iter()
            .find(|record| record.port == second_port)
            .unwrap()
            .base_addr;

        assert_eq!(second_base, first_base);
        assert_eq!(loaded.heap_cursor(), heap_cursor_with_retained_data);
    }

    #[test]
    fn hle_import_runner_update_then_dispose_preserves_unrelated_heap_tail() {
        const CLIP_PIX: u32 = 1 << 28;

        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        let initial_handle_count = test_handle_records!(loaded).len();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 1;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let private_ctable = loaded
            .toolbox_startup
            .gworld_allocations
            .get(&gworld)
            .unwrap()
            .ctable_handle;
        assert_ne!(private_ctable, 0);
        assert_eq!(test_handle_records!(loaded).len(), initial_handle_count + 3);

        let sentinel_bytes = b"unrelated allocation";
        let sentinel = ppc_alloc_handle_with_bytes(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            test_handles!(loaded),
            sentinel_bytes,
        );
        assert_ne!(sentinel, 0);
        let sentinel_ptr = loaded.memory.read_u32_be(sentinel).unwrap();
        let cursor_before_update = loaded.heap_cursor();
        let handle_count_with_sentinel = test_handle_records!(loaded).len();

        for (depth, width, height) in [
            (8u32, 64i16, 64i16),
            (16, 80, 80),
            (4, 32, 32),
            (32, 96, 96),
            (8, 8, 8),
        ] {
            let before = *loaded
                .gworlds
                .iter()
                .find(|record| record.port == gworld)
                .unwrap();
            let allocation_before = *loaded
                .toolbox_startup
                .gworld_allocations
                .get(&gworld)
                .unwrap();
            let heap_cursor_before = loaded.heap_cursor();
            ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, height, width).unwrap();
            loaded.cpu.gpr[3] = gworld_out_ptr;
            loaded.cpu.gpr[4] = depth;
            loaded.cpu.gpr[5] = bounds_ptr;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = CLIP_PIX;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
            assert_eq!(loaded.cpu.gpr[3] & (1 << 31), 0, "depth={depth}");
            assert_eq!(
                test_handle_records!(loaded).len(),
                handle_count_with_sentinel
            );
            let result = loaded.cpu.gpr[3];
            let updated = *loaded
                .gworlds
                .iter()
                .find(|record| record.port == gworld)
                .unwrap();
            let new_row_bytes = ppc_row_bytes(width as u32, depth).unwrap();
            let required_capacity =
                ppc_allocation_size(new_row_bytes * height as u32 + new_row_bytes.max(64)).unwrap();
            if depth > 8
                && before
                    .base_addr
                    .checked_add(allocation_before.pixel_capacity)
                    == Some(heap_cursor_before)
                && required_capacity > allocation_before.pixel_capacity
            {
                assert_eq!(updated.base_addr, before.base_addr);
                assert_eq!(result & (1 << 20), 0, "reallocPix");
                assert_eq!(
                    loaded.heap_cursor() - heap_cursor_before,
                    required_capacity - allocation_before.pixel_capacity
                );
            }
            let allocation = loaded
                .toolbox_startup
                .gworld_allocations
                .get(&gworld)
                .unwrap();
            assert_eq!(allocation.ctable_handle, private_ctable);
            assert_eq!(allocation.origin_base, cursor_before_update);
            let pixmap = loaded
                .gworlds
                .iter()
                .find(|record| record.port == gworld)
                .unwrap()
                .pixmap;
            if depth <= 8 {
                assert_eq!(loaded.memory.read_u32_be(pixmap + 42), Some(private_ctable));
            } else {
                assert_eq!(loaded.memory.read_u32_be(pixmap + 42), Some(0));
            }
        }

        loaded.cpu.gpr[3] = gworld;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeGWorld);

        assert_eq!(loaded.heap_cursor(), cursor_before_update);
        assert_eq!(loaded.memory.read_u32_be(sentinel), Some(sentinel_ptr));
        assert_eq!(
            ppc_memory_read_bytes(
                &mut loaded.memory,
                sentinel_ptr,
                u32::try_from(sentinel_bytes.len()).unwrap(),
            ),
            Some(sentinel_bytes.to_vec())
        );
        assert!(loaded
            .handles()
            .iter()
            .any(|record| record.handle == sentinel));
        assert!(!loaded
            .handles()
            .iter()
            .any(|record| record.handle == private_ctable));
        assert_eq!(test_handle_records!(loaded).len(), initial_handle_count + 1);
        assert!(!loaded.gworlds.iter().any(|record| record.port == gworld));
        assert!(!loaded
            .toolbox_startup
            .gworld_allocations
            .contains_key(&gworld));
    }

    #[test]
    fn explicit_foreground_indices_follow_port_switch_and_valid_disposal() {
        let pef = synthetic_pef_with_import(b"SetGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let port = PPC_DATA_BASE + 0x1000;
        loaded
            .memory
            .add_region(port, vec![0; PPC_CGRAF_PORT_SIZE as usize]);
        loaded.memory.write_u16_be(port + 6, 0xc000).unwrap();
        let main_color = PpcRgbColor {
            red: 0x1111,
            green: 0x2222,
            blue: 0x3333,
        };
        let port_color = PpcRgbColor {
            red: 0xaaaa,
            green: 0xbbbb,
            blue: 0xcccc,
        };
        ppc_write_port_rgb_color(
            &mut loaded.memory,
            PPC_MAIN_GWORLD,
            PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET,
            main_color,
        )
        .unwrap();
        ppc_write_port_rgb_color(
            &mut loaded.memory,
            port,
            PPC_CGRAF_PORT_RGB_FG_COLOR_OFFSET,
            port_color,
        )
        .unwrap();
        let record = PpcGWorldRecord {
            ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
            port,
            pixmap_handle: 0,
            pixmap: 0,
            base_addr: port + PPC_CGRAF_PORT_SIZE,
            gdevice: PPC_MAIN_GDEVICE,
            width: 1,
            height: 1,
            depth: 8,
            row_bytes: 1,
            pixels_locked: false,
            pixels_no_purge: false,
            private_gdevice: false,
        };
        loaded.gworlds.push(record);
        loaded.quickdraw_fore_indices.insert(PPC_MAIN_GWORLD, 11);
        loaded.quickdraw_fore_indices.insert(port, 22);
        loaded.cpu.gpr[3] = port;
        loaded.cpu.gpr[4] = 0;

        loaded.run_with_hle_imports(64);

        assert_eq!(*loaded.current_gworld, port);
        assert_eq!(loaded.quickdraw_fore_color, port_color);
        assert_eq!(loaded.quickdraw_fore_indices.get(&port), Some(&22));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::CloseCPort;
        loaded.cpu.gpr[3] = port;
        loaded.run_with_hle_imports(64);

        assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);
        assert_eq!(loaded.quickdraw_fore_color, main_color);
        assert_eq!(
            loaded.quickdraw_fore_indices.get(&PPC_MAIN_GWORLD),
            Some(&11)
        );
        assert!(!loaded.quickdraw_fore_indices.contains_key(&port));

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
        loaded.run_with_hle_imports(64);
        assert_eq!(
            loaded.quickdraw_fore_indices.get(&PPC_MAIN_GWORLD),
            Some(&11)
        );

        loaded.gworlds.push(record);
        loaded
            .current_gworld
            .with_mut(|current_gworld| *current_gworld = port);
        loaded.quickdraw_fore_color = port_color;
        loaded.quickdraw_fore_indices.insert(port, 22);
        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::DisposeGWorld;
        loaded.cpu.gpr[3] = port;
        loaded.run_with_hle_imports(64);

        assert_eq!(*loaded.current_gworld, PPC_MAIN_GWORLD);
        assert_eq!(loaded.quickdraw_fore_color, main_color);
        assert!(!loaded.quickdraw_fore_indices.contains_key(&port));
        assert_eq!(
            loaded.quickdraw_fore_indices.get(&PPC_MAIN_GWORLD),
            Some(&11)
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;
        loaded.run_with_hle_imports(64);
        assert_eq!(
            loaded.quickdraw_fore_indices.get(&PPC_MAIN_GWORLD),
            Some(&11)
        );
    }

    #[test]
    fn hle_import_runner_new_gworld_heap_full_does_not_partially_allocate() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 64, 128).unwrap();
        loaded
            .memory
            .write_u32_be(gworld_out_ptr, 0xdead_beef)
            .unwrap();
        let heap_cursor = loaded.heap_cursor();
        let region_count = loaded.memory.region_count();
        let gworld_count = loaded.gworlds.len();
        let buffer_size = ppc_row_bytes(128, 16).unwrap() * 64;
        let pixel_allocation_size = buffer_size + ppc_row_bytes(128, 16).unwrap();
        let required = ppc_heap_allocation_sequence_size(&[
            pixel_allocation_size,
            PPC_PIXMAP_SIZE,
            4,
            PPC_CGRAF_PORT_SIZE,
        ])
        .unwrap();
        loaded.set_heap_limit(heap_cursor + required - 4);
        assert_eq!(loaded.memory.read_u8(heap_cursor), Some(0));
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 16;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_MEM_FULL_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_MEM_FULL_ERR);
        assert_eq!(loaded.memory.read_u32_be(gworld_out_ptr), Some(0xdead_beef));
        assert_eq!(loaded.heap_cursor(), heap_cursor);
        assert_eq!(loaded.memory.region_count(), region_count);
        assert_eq!(loaded.memory.read_u8(heap_cursor), Some(0));
        assert_eq!(loaded.gworlds.len(), gworld_count);
    }

    #[test]
    fn hle_import_runner_new_gworld_param_err_does_not_partially_allocate() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        loaded.memory.add_region(scratch, vec![0; 8]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 64, 128).unwrap();
        let heap_cursor = loaded.heap_cursor();
        let region_count = loaded.memory.region_count();
        let gworld_count = loaded.gworlds.len();
        assert_eq!(loaded.memory.read_u8(heap_cursor), Some(0));
        loaded.cpu.gpr[3] = 0x06ff_0000;
        loaded.cpu.gpr[4] = 16;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_PARAM_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_PARAM_ERR);
        assert_eq!(loaded.heap_cursor(), heap_cursor);
        assert_eq!(loaded.memory.region_count(), region_count);
        assert_eq!(loaded.memory.read_u8(heap_cursor), Some(0));
        assert_eq!(loaded.gworlds.len(), gworld_count);
    }

    #[test]
    fn hle_import_runner_new_gworld_rejects_explicit_device_without_depth_atomically() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        let gdevice_handle = PPC_DATA_BASE + 0x5000;
        let gdevice = PPC_DATA_BASE + 0x5100;
        let pixmap_handle = PPC_DATA_BASE + 0x5200;
        let pixmap = PPC_DATA_BASE + 0x5300;
        loaded.memory.add_region(scratch, vec![0; 16]);
        loaded.memory.add_region(gdevice_handle, vec![0; 4]);
        loaded.memory.add_region(gdevice, vec![0; 64]);
        loaded.memory.add_region(pixmap_handle, vec![0; 4]);
        loaded
            .memory
            .add_region(pixmap, vec![0; PPC_PIXMAP_SIZE as usize]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 2, 2).unwrap();
        loaded
            .memory
            .write_u32_be(gworld_out_ptr, 0xdead_beef)
            .unwrap();
        loaded.memory.write_u32_be(gdevice_handle, gdevice).unwrap();
        loaded
            .memory
            .write_u32_be(gdevice + 22, pixmap_handle)
            .unwrap();
        loaded.memory.write_u32_be(pixmap_handle, pixmap).unwrap();
        assert_eq!(loaded.memory.read_u16_be(pixmap + 32), Some(0));
        let heap_cursor_before = loaded.heap_cursor();
        let handles_before = test_handle_records!(loaded).clone();
        let gworlds_before = loaded.gworlds.clone();
        let region_count_before = loaded.memory.region_count();

        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = gdevice_handle;
        loaded.cpu.gpr[8] = 1 << 1; // noNewDevice
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);

        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_C_DEPTH_ERR));
        assert_eq!(loaded.last_mem_error(), PPC_C_DEPTH_ERR);
        run_test_import(&mut loaded, PpcImportDispatcherTarget::QDError);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_C_DEPTH_ERR));
        assert_eq!(loaded.memory.read_u32_be(gworld_out_ptr), Some(0xdead_beef));
        assert_eq!(loaded.heap_cursor(), heap_cursor_before);
        assert_eq!(test_handle_records!(loaded), handles_before);
        assert_eq!(loaded.gworlds, gworlds_before);
        assert_eq!(loaded.memory.region_count(), region_count_before);
        assert_eq!(loaded.memory.read_u16_be(pixmap + 32), Some(0));

        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = u32::from(u16::MAX); // -1 is not depth zero
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        assert_eq!(loaded.cpu.gpr[3], ppc_i16_result(PPC_C_DEPTH_ERR));
        assert_eq!(*loaded.toolbox_startup.last_quickdraw_error, PPC_C_DEPTH_ERR);
        assert_eq!(loaded.memory.read_u32_be(gworld_out_ptr), Some(0xdead_beef));
        assert_eq!(loaded.heap_cursor(), heap_cursor_before);
        assert_eq!(test_handle_records!(loaded), handles_before);
        assert_eq!(loaded.gworlds, gworlds_before);
    }

    #[test]
    fn hle_import_runner_new_gworld_sanitizes_inverted_pixmap_bounds() {
        let pef = synthetic_pef_with_import(b"NewGWorld");
        let mut loaded = load_pef_application(&pef).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        let bounds_ptr = scratch;
        let gworld_out_ptr = scratch + 8;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, -21116, -31837).unwrap();
        let gworld_count = loaded.gworlds.len();
        loaded.cpu.gpr[3] = gworld_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_NO_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_NO_ERR);
        assert_eq!(loaded.gworlds.len(), gworld_count + 1);
        let gworld = loaded.memory.read_u32_be(gworld_out_ptr).unwrap();
        let record = loaded
            .gworlds
            .iter()
            .find(|record| record.port == gworld)
            .unwrap();
        assert_eq!(record.width, 1);
        assert_eq!(record.height, 1);
        assert_eq!(loaded.memory.read_u16_be(record.pixmap + 6), Some(0));
        assert_eq!(loaded.memory.read_u16_be(record.pixmap + 8), Some(0));
        assert_eq!(loaded.memory.read_u16_be(record.pixmap + 10), Some(1));
        assert_eq!(loaded.memory.read_u16_be(record.pixmap + 12), Some(1));
    }

    #[test]
    fn hle_import_runner_handles_get_gworld_pixmap() {
        let pef = synthetic_pef_with_import(b"GetGWorldPixMap");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_PIXMAP_HANDLE);
    }

    #[test]
    fn hle_import_runner_handles_get_gworld_device() {
        let pef = synthetic_pef_with_import(b"GetGWorldDevice");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_GWORLD;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_GDEVICE);
    }

    #[test]
    fn hle_import_runner_handles_get_pix_base_addr() {
        let pef = synthetic_pef_with_import(b"GetPixBaseAddr");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_PIXMAP_HANDLE;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], PPC_MAIN_SCREEN_BASE);
    }

    #[test]
    fn hle_import_runner_get_pix_row_bytes_masks_pixmap_flags() {
        let pef = synthetic_pef_with_import(b"GetPixRowBytes");
        let mut loaded = load_pef_application(&pef).unwrap();
        let handle = ppc_heap_alloc(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            4,
            true,
        );
        let pixmap = ppc_heap_alloc(
            &mut loaded.memory,
            test_heap_cursor!(loaded),
            test_heap_limit!(loaded),
            50,
            true,
        );
        loaded.memory.write_u32_be(handle, pixmap).unwrap();
        // rowBytes carries the PixMap flag in its high bit.
        loaded.memory.write_u16_be(pixmap + 4, 0x8000 | 640).unwrap();
        loaded.cpu.gpr[3] = handle;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 640);
    }

    #[test]
    fn hle_import_runner_handles_lock_pixels_true() {
        let pef = synthetic_pef_with_import(b"LockPixels");
        let mut loaded = load_pef_application(&pef).unwrap();
        loaded.cpu.gpr[3] = PPC_MAIN_PIXMAP_HANDLE;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 1);
        assert!(
            loaded
                .gworlds
                .iter()
                .find(|record| record.pixmap_handle == PPC_MAIN_PIXMAP_HANDLE)
                .unwrap()
                .pixels_locked
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::NoPurgePixels;
        loaded.cpu.gpr[3] = PPC_MAIN_PIXMAP_HANDLE;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert!(
            loaded
                .gworlds
                .iter()
                .find(|record| record.pixmap_handle == PPC_MAIN_PIXMAP_HANDLE)
                .unwrap()
                .pixels_no_purge
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::UnlockPixels;
        loaded.cpu.gpr[3] = PPC_MAIN_PIXMAP_HANDLE;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert!(
            !loaded
                .gworlds
                .iter()
                .find(|record| record.pixmap_handle == PPC_MAIN_PIXMAP_HANDLE)
                .unwrap()
                .pixels_locked
        );

        loaded.cpu.pc = loaded.entry_pc;
        loaded.cpu.lr = PPC_HALT_PC;
        loaded.imports[0].dispatcher_target = PpcImportDispatcherTarget::LockPixels;
        loaded.cpu.gpr[3] = 0x0bad_cafe;

        let probe = loaded.run_with_hle_imports(64);

        assert_eq!(probe.handled_import_count, 1);
        assert_eq!(probe.unsupported_import_index, None);
        assert_eq!(loaded.cpu.gpr[3], 0);
        assert!(!loaded
            .gworlds
            .iter()
            .any(|record| record.pixmap_handle == 0x0bad_cafe
                || (record.pixmap_handle == PPC_MAIN_PIXMAP_HANDLE && record.pixels_locked)));
    }

    #[test]
    fn native_gworld_pixel_state_flags_update_and_preserve_local_records() {
        // Imaging With QuickDraw (1994), pp. 6-16--6-21 and 6-34--6-38:
        // pixPurge seeds purgeability, keepLocal is retained in the state
        // word, and UpdateGWorld does not discard state for a retained PMH.
        let mut loaded =
            load_pef_application(&synthetic_pef_with_import(b"NewGWorld")).unwrap();
        let scratch = PPC_DATA_BASE + 0x1800;
        let bounds_ptr = scratch;
        let first_out_ptr = scratch + 8;
        let second_out_ptr = scratch + 12;
        loaded.memory.add_region(scratch, vec![0; 32]);
        ppc_write_rect(&mut loaded.memory, bounds_ptr, 0, 0, 4, 4).unwrap();
        let initial_gworlds = loaded.gworlds.len();

        loaded.cpu.gpr[3] = first_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let first_port = loaded.memory.read_u32_be(first_out_ptr).unwrap();
        let first_pmh = ppc_gworld_pixmap(&mut loaded.memory, &loaded.gworlds, first_port);
        assert_ne!(first_pmh, 0);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(first_pmh), 0);
        assert!(loaded
            .gworlds
            .iter()
            .find(|record| record.port == first_port)
            .unwrap()
            .pixels_no_purge);

        loaded.cpu.gpr[3] = second_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = (1 << 0) | (1 << 3); // pixPurge + keepLocal
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        let second_port = loaded.memory.read_u32_be(second_out_ptr).unwrap();
        let second_pmh = ppc_gworld_pixmap(&mut loaded.memory, &loaded.gworlds, second_port);
        assert_ne!(second_pmh, first_pmh);
        assert_eq!(
            loaded.gworld_pixel_states.quickdraw_pixel_state(second_pmh),
            (1 << 6) | (1 << 3)
        );
        let second_record = loaded
            .gworlds
            .iter()
            .find(|record| record.port == second_port)
            .unwrap();
        assert_eq!((second_record.width, second_record.height), (4, 4));
        assert!(!second_record.pixels_no_purge);
        assert_eq!(loaded.gworlds.len(), initial_gworlds + 2);
        assert!(loaded
            .gworlds
            .iter()
            .any(|record| record.port == PPC_MAIN_GWORLD));

        loaded.cpu.gpr[3] = second_pmh;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPixelsState);
        assert_eq!(loaded.cpu.gpr[3], 0x48);
        loaded.cpu.gpr[3] = second_pmh;
        loaded.cpu.gpr[4] = 1 << 7;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPixelsState);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(second_pmh), 0x88);

        loaded.cpu.gpr[3] = second_pmh;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::AllowPurgePixels);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(second_pmh), 0xc8);
        loaded.cpu.gpr[3] = second_pmh;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::LockPixels);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(second_pmh), 0xc8);
        assert!(loaded
            .gworlds
            .iter()
            .find(|record| record.pixmap_handle == second_pmh)
            .unwrap()
            .pixels_locked);
        loaded.cpu.gpr[3] = second_pmh;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NoPurgePixels);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(second_pmh), 0x88);
        assert!(loaded
            .gworlds
            .iter()
            .find(|record| record.pixmap_handle == second_pmh)
            .unwrap()
            .pixels_no_purge);
        loaded.cpu.gpr[3] = second_pmh;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::AllowPurgePixels);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(second_pmh), 0xc8);
        loaded.cpu.gpr[3] = second_pmh;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NoPurgePixels);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(second_pmh), 0x88);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(first_pmh), 0);

        // A same-sized UpdateGWorld keeps the PMH and therefore its process
        // state, while the geometry/allocation record remains native-local.
        loaded.cpu.gpr[3] = second_out_ptr;
        loaded.cpu.gpr[4] = 8;
        loaded.cpu.gpr[5] = bounds_ptr;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(second_pmh), 0x88);
        assert_eq!(loaded.gworld_pixel_states.quickdraw_pixel_state(first_pmh), 0);
        assert!(loaded
            .gworlds
            .iter()
            .any(|record| record.port == second_port && record.pixmap_handle == second_pmh));
    }

#[test]
fn import_bindings_classify_gworld_state_imports() {
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPort"),
        PpcImportDispatcherTarget::GetPort
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetWMgrPort"),
        PpcImportDispatcherTarget::GetWMgrPort
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetCWMgrPort"),
        PpcImportDispatcherTarget::GetCWMgrPort
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetPort"),
        PpcImportDispatcherTarget::SetPort
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetGDevice"),
        PpcImportDispatcherTarget::GetGDevice
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetGDevice"),
        PpcImportDispatcherTarget::SetGDevice
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetDeviceList"),
        PpcImportDispatcherTarget::GetDeviceList
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetNextDevice"),
        PpcImportDispatcherTarget::GetNextDevice
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetMainDevice"),
        PpcImportDispatcherTarget::GetMainDevice
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetMBarHeight"),
        PpcImportDispatcherTarget::GetMBarHeight
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "TestDeviceAttribute"),
        PpcImportDispatcherTarget::TestDeviceAttribute
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HasDepth"),
        PpcImportDispatcherTarget::HasDepth
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetDepth"),
        PpcImportDispatcherTarget::SetDepth
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DMGetGDeviceByDisplayID"),
        PpcImportDispatcherTarget::DMGetGDeviceByDisplayID
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "NewCWindow"),
        PpcImportDispatcherTarget::NewCWindow
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetNewCWindow"),
        PpcImportDispatcherTarget::GetNewCWindow
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetWRefCon"),
        PpcImportDispatcherTarget::GetWRefCon
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetWRefCon"),
        PpcImportDispatcherTarget::SetWRefCon
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SizeWindow"),
        PpcImportDispatcherTarget::SizeWindow
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "MoveWindow"),
        PpcImportDispatcherTarget::MoveWindow
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ShowWindow"),
        PpcImportDispatcherTarget::ShowWindow
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "HideWindow"),
        PpcImportDispatcherTarget::HideWindow
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ShowHide"),
        PpcImportDispatcherTarget::ShowHide
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "CloseWindow"),
        PpcImportDispatcherTarget::CloseWindow
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SelectWindow"),
        PpcImportDispatcherTarget::SelectWindow
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetWinColor"),
        PpcImportDispatcherTarget::SetWinColor
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "CalcVisBehind"),
        PpcImportDispatcherTarget::CalcVisBehind
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PaintBehind"),
        PpcImportDispatcherTarget::PaintBehind
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "PaintOne"),
        PpcImportDispatcherTarget::PaintOne
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "ActivatePalette"),
        PpcImportDispatcherTarget::ActivatePalette
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetPalette"),
        PpcImportDispatcherTarget::NSetPalette
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "NSetPalette"),
        PpcImportDispatcherTarget::NSetPalette
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPalette"),
        PpcImportDispatcherTarget::GetPalette
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "NewGWorld"),
        PpcImportDispatcherTarget::NewGWorld
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DisposeGWorld"),
        PpcImportDispatcherTarget::DisposeGWorld
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetGWorld"),
        PpcImportDispatcherTarget::GetGWorld
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetGWorld"),
        PpcImportDispatcherTarget::SetGWorld
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetGWorldDevice"),
        PpcImportDispatcherTarget::GetGWorldDevice
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetGWorldPixMap"),
        PpcImportDispatcherTarget::GetGWorldPixMap
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPixBaseAddr"),
        PpcImportDispatcherTarget::GetPixBaseAddr
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPixRowBytes"),
        PpcImportDispatcherTarget::GetPixRowBytes
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "LockPixels"),
        PpcImportDispatcherTarget::LockPixels
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "UnlockPixels"),
        PpcImportDispatcherTarget::UnlockPixels
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPixelsState"),
        PpcImportDispatcherTarget::GetPixelsState
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetPixelsState"),
        PpcImportDispatcherTarget::SetPixelsState
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "AllowPurgePixels"),
        PpcImportDispatcherTarget::AllowPurgePixels
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "NoPurgePixels"),
        PpcImportDispatcherTarget::NoPurgePixels
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "CopyBits"),
        PpcImportDispatcherTarget::CopyBits
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "StdBits"),
        PpcImportDispatcherTarget::StdBits
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "BitMapToRegion"),
        PpcImportDispatcherTarget::BitMapToRegion
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "GetPenState"),
        PpcImportDispatcherTarget::GetPenState
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetPenState"),
        PpcImportDispatcherTarget::SetPenState
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "NewRgn"),
        PpcImportDispatcherTarget::NewRgn
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "DisposeRgn"),
        PpcImportDispatcherTarget::DisposeRgn
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "OpenRgn"),
        PpcImportDispatcherTarget::OpenRgn
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "CloseRgn"),
        PpcImportDispatcherTarget::CloseRgn
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetEmptyRgn"),
        PpcImportDispatcherTarget::SetEmptyRgn
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "SetRectRgn"),
        PpcImportDispatcherTarget::SetRectRgn
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "RectRgn"),
        PpcImportDispatcherTarget::RectRgn
    );
    assert_eq!(
        dispatcher_target_for_import("InterfaceLib", "EmptyRgn"),
        PpcImportDispatcherTarget::EmptyRgn
    );
}

#[test]
fn carbon_get_port_bounds_copies_offscreen_gworld_rect() {
    let pef = synthetic_pef_with_library_import(b"CarbonLib", b"GetPortBounds");
    let mut loaded = load_pef_application(&pef).unwrap();
    let scratch = PPC_DATA_BASE + 0x1800;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let bounds_ptr = scratch;
    let out_gworld = scratch + 16;
    let out_rect = scratch + 32;
    ppc_write_rect(&mut loaded.memory, bounds_ptr, 5, 7, 69, 135).unwrap();
    loaded.cpu.gpr[3] = out_gworld;
    loaded.cpu.gpr[4] = 16;
    loaded.cpu.gpr[5] = bounds_ptr;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
    let port = loaded.memory.read_u32_be(out_gworld).unwrap();
    assert_ne!(port, 0);
    loaded.cpu.gpr[3] = port;
    loaded.cpu.gpr[4] = out_rect;

    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPortBounds);

    assert_eq!(loaded.cpu.gpr[3], out_rect);
    assert_eq!(ppc_read_rect(&mut loaded.memory, out_rect), Some((5, 7, 69, 135)));
}

#[test]
fn carbon_window_port_accessors_use_the_window_grafport() {
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "GetWindowPort"),
        PpcImportDispatcherTarget::GetWindowPort
    );
    assert_eq!(
        dispatcher_target_for_import("CarbonLib", "SetPortWindowPort"),
        PpcImportDispatcherTarget::SetPortWindowPort
    );
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"GetWindowPort")).unwrap();
    let bounds_ptr = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(bounds_ptr, vec![0; 32]);
    let window = super::window_manager::create_test_cwindow(
        &mut loaded,
        bounds_ptr,
        (40, 50, 200, 300),
        0,
        true,
        u32::MAX,
    );
    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetWindowPort);
    assert_eq!(loaded.cpu.gpr[3], window);

    loaded.cpu.gpr[3] = window;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPortWindowPort);
    assert_eq!(*loaded.current_gworld, window);
    loaded.cpu.gpr[3] = bounds_ptr + 16;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPort);
    assert_eq!(loaded.memory.read_u32_be(bounds_ptr + 16), Some(window));
}

#[test]
fn port_bitmap_accessor_import_returns_live_basic_and_color_copybits_aliases() {
    for library in ["InterfaceLib", "CarbonLib"] {
        for symbol in ["GetPortBitMapForCopyBits", "getportbitmapforcopybits"] {
            let loader = synthetic_loader_with_symbol_class(
                library.as_bytes(), symbol.as_bytes(), 0x82, &[run_reloc(0x23, 1)],
            );
            let mut loaded = load_pef_application(&synthetic_pef_with_loader(loader)).unwrap();
            let accessor = PpcImportDispatcherTarget::GetPortBitMapForCopyBits;
            assert_eq!(loaded.imports[0].dispatcher_target, accessor);
            assert!(loaded.imports[0].weak);
            assert_ne!(loaded.imports[0].address, 0);
            let basic = PPC_DATA_BASE + 0x2800;
            loaded.memory.add_region(basic, vec![0; 128]);
            loaded.memory.write_u32_be(basic + 2, basic + 112).unwrap();
            loaded.memory.write_u16_be(basic + 6, 2).unwrap();
            ppc_write_rect(&mut loaded.memory, basic + 8, 0, 0, 4, 16).unwrap();
            let scratch = PPC_DATA_BASE + 0x3000;
            loaded.memory.add_region(scratch, vec![0; 64]);
            ppc_write_rect(&mut loaded.memory, scratch, 5, 7, 9, 23).unwrap();
            loaded.cpu.gpr[3] = scratch + 16;
            loaded.cpu.gpr[4] = 16;
            loaded.cpu.gpr[5] = scratch;
            loaded.cpu.gpr[6] = 0;
            loaded.cpu.gpr[7] = 0;
            loaded.cpu.gpr[8] = 0;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
            let color = loaded.memory.read_u32_be(scratch + 16).unwrap();
            assert_ne!(color, 0);
            for (port, depth) in [(basic, 1), (color, 16)] {
                let before = ppc_memory_read_bytes(&mut loaded.memory, port, 16).unwrap();
                loaded.cpu.gpr[3] = port;
                run_test_import(&mut loaded, accessor.clone());
                assert_eq!(loaded.cpu.gpr[3], port + 2);
                assert_eq!(ppc_memory_read_bytes(&mut loaded.memory, port, 16).unwrap(), before);
                let worlds = loaded.gworlds.clone();
                let bits = ppc_resolve_pixmap_bits(&mut loaded.memory, &worlds, port + 2).unwrap();
                assert_eq!(bits.depth, depth);
                assert_eq!((bits.width, bits.height), (16, 4));
                if port == color {
                    let handle = loaded.memory.read_u32_be(port + 2).unwrap();
                    let pixmap = loaded.memory.read_u32_be(handle).unwrap();
                    assert_ne!(loaded.cpu.gpr[3], handle);
                    assert_ne!(loaded.cpu.gpr[3], pixmap);
                }
            }
            for invalid in [0, 0xffff_fffc, 0xffff_ffff] {
                loaded.cpu.gpr[3] = invalid;
                run_test_import(&mut loaded, accessor.clone());
                assert_eq!(loaded.cpu.gpr[3], 0);
            }
        }
    }
}

#[test]
fn qd_globals_port_accessor_returns_selected_port_without_out_parameter() {
    for library in [b"InterfaceLib".as_slice(), b"CarbonLib".as_slice()] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            library,
            b"GetQDGlobalsThePort",
        ))
        .unwrap();
        let accessor = loaded.imports[0].dispatcher_target.clone();
        assert_eq!(accessor, PpcImportDispatcherTarget::GetQDGlobalsThePort);
        let initial_port = *loaded.current_gworld;
        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0x5a; 32]);
        loaded.cpu.gpr[3] = scratch + 16;
        run_test_import(&mut loaded, accessor.clone());
        assert_eq!(loaded.cpu.gpr[3], initial_port);
        assert_eq!(loaded.memory.read_u32_be(scratch + 16), Some(0x5a5a5a5a));
        let window = super::window_manager::create_test_cwindow(
            &mut loaded,
            scratch,
            (40, 50, 200, 300),
            0,
            true,
            u32::MAX,
        );
        loaded.cpu.gpr[3] = window;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPortWindowPort);
        loaded.cpu.gpr[3] = scratch + 16;
        run_test_import(&mut loaded, accessor.clone());
        assert_eq!(loaded.cpu.gpr[3], window);
        assert_eq!(loaded.memory.read_u32_be(scratch + 16), Some(0x5a5a5a5a));
        loaded.cpu.gpr[3] = scratch + 16;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::GetPort);
        assert_eq!(loaded.memory.read_u32_be(scratch + 16), Some(window));
    }
}

#[test]
fn port_pixmap_accessor_returns_argument_ports_live_handle_and_rejects_invalid_ports() {
    for library in [b"InterfaceLib".as_slice(), b"CarbonLib".as_slice()] {
        let mut loaded = load_pef_application(&synthetic_pef_with_library_import(
            library,
            b"GetPortPixMap",
        ))
        .unwrap();
        let accessor = loaded.imports[0].dispatcher_target.clone();
        assert_eq!(accessor, PpcImportDispatcherTarget::GetPortPixMap);
        let main_port = *loaded.current_gworld;
        let main_handle = loaded
            .gworlds
            .iter()
            .find(|record| record.port == main_port)
            .unwrap()
            .pixmap_handle;
        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 64]);
        let window = super::window_manager::create_test_cwindow(
            &mut loaded,
            scratch,
            (40, 50, 200, 300),
            0,
            true,
            u32::MAX,
        );
        let window_handle = loaded
            .gworlds
            .iter()
            .find(|record| record.port == window)
            .unwrap()
            .pixmap_handle;
        assert_ne!(window_handle, main_handle);
        let data = loaded.memory.read_u32_be(window_handle).unwrap();
        assert_ne!(window_handle, data);
        loaded.cpu.gpr[3] = main_port;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::SetPort);
        loaded.cpu.gpr[3] = window;
        run_test_import(&mut loaded, accessor.clone());
        assert_eq!(loaded.cpu.gpr[3], window_handle);
        assert_eq!(*loaded.current_gworld, main_port);
        // A live port field can change independently of the cached GWorld record.
        loaded.memory.write_u32_be(window + 2, main_handle).unwrap();
        loaded.cpu.gpr[3] = window;
        run_test_import(&mut loaded, accessor.clone());
        assert_eq!(loaded.cpu.gpr[3], main_handle);
        for invalid in [0, 0xfffffff0, scratch + 32] {
            loaded.cpu.gpr[3] = invalid;
            run_test_import(&mut loaded, accessor.clone());
            assert_eq!(loaded.cpu.gpr[3], 0);
        }
    }
}

#[test]
fn pixmap32bit_reports_live_addressing_version_independent_of_depth() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"PixMap32Bit")).unwrap();
    let scratch = PPC_DATA_BASE + 0x5000;
    loaded.memory.add_region(scratch, vec![0; 0x100]);
    let pointer = scratch + 16;
    loaded.memory.write_u32_be(scratch, pointer).unwrap();
    for depth in [1u16, 8, 16, 32] {
        loaded.memory.write_u16_be(pointer + 32, depth).unwrap();
        for version in [0u16, 1, 4, 5] {
            loaded.memory.write_u16_be(pointer + 14, version).unwrap();
            loaded.cpu.gpr[3] = scratch;
            run_test_import(&mut loaded, PpcImportDispatcherTarget::PixMap32Bit);
            assert_eq!(loaded.cpu.gpr[3], u32::from(version == 4));
        }
    }
    for handle in [0, scratch + 4, 0xffff_fff0] {
        loaded.cpu.gpr[3] = handle;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::PixMap32Bit);
        assert_eq!(loaded.cpu.gpr[3], 0);
    }
}

#[test]
fn new_gworld_saved_initial_clip_restores_full_drawing_and_remains_caller_owned() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewGWorld")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(scratch, vec![0; 32]);
    ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 4, 4).unwrap();
    ppc_write_rect(&mut loaded.memory, scratch + 16, 1, 1, 3, 3).unwrap();
    loaded.memory.write_u16_be(scratch + 24, 0xffff).unwrap();
    loaded.cpu.gpr[3] = scratch + 8;
    loaded.cpu.gpr[4] = 16;
    loaded.cpu.gpr[5] = scratch;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let port = loaded.memory.read_u32_be(scratch + 8).unwrap();
    let world = *loaded
        .gworlds
        .iter()
        .find(|world| world.port == port)
        .unwrap();
    loaded.cpu.gpr[3] = port;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetGWorld);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewRgn);
    let saved_clip = loaded.cpu.gpr[3];
    assert_ne!(saved_clip, 0);
    loaded.cpu.gpr[3] = saved_clip;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::GetClip);
    loaded.cpu.gpr[3] = scratch + 16;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClipRect);
    loaded.cpu.gpr[3] = saved_clip;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetClip);
    loaded.cpu.gpr[3] = scratch + 24;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RGBForeColor);
    loaded.cpu.gpr[3] = scratch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
    assert_eq!(loaded.memory.read_u16_be(world.base_addr), Some(0x7c00));

    let visible = loaded
        .memory
        .read_u32_be(port + PPC_CGRAF_PORT_VIS_RGN_OFFSET)
        .unwrap();
    let clip = loaded
        .memory
        .read_u32_be(port + PPC_CGRAF_PORT_CLIP_RGN_OFFSET)
        .unwrap();
    assert_ne!(visible, 0);
    assert_ne!(clip, 0);
    assert_ne!(visible, clip);
    assert_ne!(clip, saved_clip);
    let allocation = loaded.toolbox_startup.gworld_allocations[&port];
    assert_eq!(allocation.vis_rgn, visible);
    assert_eq!(allocation.clip_rgn, clip);
    assert!(loaded.handles().iter().any(|h| h.handle == visible));
    assert!(loaded.handles().iter().any(|h| h.handle == clip));
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, visible),
        Some((0, 0, 4, 4))
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, clip),
        Some((i16::MIN, i16::MIN, i16::MAX, i16::MAX))
    );
    ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 8, 8).unwrap();
    loaded.cpu.gpr[3] = scratch + 8;
    loaded.cpu.gpr[4] = 16;
    loaded.cpu.gpr[5] = scratch;
    loaded.cpu.gpr[6] = 0;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::UpdateGWorld);
    assert_eq!(loaded.cpu.gpr[3] & (1 << 31), 0);
    assert_eq!(
        loaded
            .memory
            .read_u32_be(port + PPC_CGRAF_PORT_VIS_RGN_OFFSET),
        Some(visible)
    );
    assert_eq!(
        loaded
            .memory
            .read_u32_be(port + PPC_CGRAF_PORT_CLIP_RGN_OFFSET),
        Some(clip)
    );
    assert_eq!(
        ppc_read_rgn_bbox(&mut loaded.memory, visible),
        Some((0, 0, 8, 8))
    );
    let allocation = loaded.toolbox_startup.gworld_allocations[&port];
    assert_eq!(allocation.vis_rgn, visible);
    assert_eq!(allocation.clip_rgn, clip);
    let saved_bytes = ppc_region_storage(&mut loaded.memory, saved_clip).unwrap();
    loaded.cpu.gpr[3] = port;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeGWorld);
    assert!(!loaded
        .handles()
        .iter()
        .any(|h| h.handle == visible || h.handle == clip));
    assert!(loaded.handles().iter().any(|h| h.handle == saved_clip));
    assert_eq!(
        ppc_region_storage(&mut loaded.memory, saved_clip),
        Some(saved_bytes)
    );
}
#[test]
fn new_gworld_region_allocation_failure_rolls_back_native_ownership() {
    // Fail before either region, between the regions, and after both regions
    // but before the nonrelocatable world storage can fit.
    for available in [0, 16, 32, 48, 64] {
        let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewGWorld")).unwrap();
        let scratch = PPC_DATA_BASE + 0x1000;
        loaded.memory.add_region(scratch, vec![0; 16]);
        ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 4, 4).unwrap();
        loaded
            .memory
            .write_u32_be(scratch + 8, 0xdead_beef)
            .unwrap();
        let cursor = loaded.heap_cursor();
        let handles = loaded.handles().to_vec();
        let ptrs = loaded.ptrs();
        let worlds = loaded.gworlds.len();
        let allocations = loaded.toolbox_startup.gworld_allocations.clone();
        loaded.set_heap_limit(cursor + available);
        loaded.cpu.gpr[3] = scratch + 8;
        loaded.cpu.gpr[4] = 16;
        loaded.cpu.gpr[5] = scratch;
        loaded.cpu.gpr[6] = 0;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
        assert_eq!(loaded.cpu.gpr[3] as u16 as i16, PPC_MEM_FULL_ERR);
        assert_eq!(loaded.last_mem_error(), PPC_MEM_FULL_ERR);
        assert_eq!(loaded.heap_cursor(), cursor);
        assert_eq!(loaded.handles(), handles);
        assert_eq!(loaded.gworlds.len(), worlds);
        assert_eq!(loaded.toolbox_startup.gworld_allocations, allocations);
        assert_eq!(loaded.memory.read_u32_be(scratch + 8), Some(0xdead_beef));
        assert_eq!(loaded.ptrs(), ptrs);
    }
}

#[test]
fn hle_import_runner_copy_pixmap_preserves_pixels_and_owns_a_color_table() {
    let pef = synthetic_pef_with_import(b"CopyPixMap");
    let mut loaded = load_pef_application(&pef).unwrap();
    let copy_target = loaded.imports[0].dispatcher_target.clone();
    assert_eq!(copy_target, PpcImportDispatcherTarget::CopyPixMap);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewPixMap);
    let source = loaded.cpu.gpr[3];
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewPixMap);
    let destination = loaded.cpu.gpr[3];
    let src = loaded.memory.read_u32_be(source).unwrap();
    let dst = loaded.memory.read_u32_be(destination).unwrap();
    let src_table = loaded.memory.read_u32_be(src + 42).unwrap();
    let old_table = loaded.memory.read_u32_be(dst + 42).unwrap();
    let table = loaded.memory.read_u32_be(src_table).unwrap();
    loaded.memory.write_u32_be(table, 0x12345678).unwrap();
    let pixels = PPC_DATA_BASE + 0x3000;
    loaded.memory.add_region(pixels, vec![0x5a; 32]);
    loaded.memory.write_u32_be(src, pixels).unwrap();
    loaded.memory.write_u16_be(src + 4, 0x8010).unwrap();
    loaded.cpu.gpr[3] = source;
    loaded.cpu.gpr[4] = destination;
    // Exercise the actual imported symbol, not only the helper/enum.
    loaded.cpu.pc = loaded.entry_pc;
    loaded.cpu.lr = PPC_HALT_PC;
    loaded.imports[0].dispatcher_target = copy_target;
    let probe = loaded.run_with_hle_imports(64);
    assert_eq!(probe.unsupported_import_index, None);
    assert_eq!(probe.handled_import_count, 1);
    assert_eq!(loaded.cpu.gpr[3], source);
    let copied_table = loaded.memory.read_u32_be(dst + 42).unwrap();
    assert_ne!(copied_table, src_table);
    assert_ne!(copied_table, old_table);
    assert!(loaded
        .process_memory_manager
        .0
        .borrow()
        .native_allocation(old_table)
        .is_none());
    let copied_ptr = loaded.memory.read_u32_be(copied_table).unwrap();
    assert_eq!(loaded.memory.read_u32_be(copied_ptr), Some(0x12345678));
    assert_eq!(loaded.memory.read_u32_be(dst), Some(pixels));
    assert_eq!(loaded.memory.read_u16_be(dst + 4), Some(0x8010));
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, pixels, 32),
        Some(vec![0x5a; 32])
    );
    loaded.memory.write_u32_be(table, 0xabcdef01).unwrap();
    assert_eq!(loaded.memory.read_u32_be(copied_ptr), Some(0x12345678));
    loaded.cpu.gpr[3] = source;
    loaded.cpu.gpr[4] = source;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyPixMap);
    assert_eq!(loaded.memory.read_u32_be(src + 42), Some(src_table));
    loaded.cpu.gpr[3] = source;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposePixMap);
    assert_eq!(loaded.memory.read_u32_be(copied_ptr), Some(0x12345678));
    loaded.cpu.gpr[3] = destination;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposePixMap);
    assert_eq!(loaded.memory.read_u8(pixels), Some(0x5a));
}

#[test]
fn hle_import_runner_copy_pixmap_clones_device_table_without_leaking_or_freeing_it() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CopyPixMap")).unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewPixMap);
    let source = loaded.cpu.gpr[3];
    let src = loaded.memory.read_u32_be(source).unwrap();
    let original_table = loaded.memory.read_u32_be(src + 42).unwrap();
    loaded.cpu.gpr[3] = original_table;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposeCTable);
    loaded
        .memory
        .write_u32_be(src + 42, PPC_MAIN_CTABLE_HANDLE)
        .unwrap();
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewPixMap);
    let destination = loaded.cpu.gpr[3];
    let dst = loaded.memory.read_u32_be(destination).unwrap();
    let main_table = loaded.memory.read_u32_be(PPC_MAIN_CTABLE_HANDLE).unwrap();
    let size = 8 + (u32::from(loaded.memory.read_u16_be(main_table + 6).unwrap()) + 1) * 8;
    let expected = ppc_memory_read_bytes(&mut loaded.memory, main_table, size).unwrap();
    assert!(size > 8);
    let handle_count = test_handle_records!(loaded).len();
    for _ in 0..3 {
        loaded.cpu.gpr[3] = source;
        loaded.cpu.gpr[4] = destination;
        run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyPixMap);
        let handle = loaded.memory.read_u32_be(dst + 42).unwrap();
        assert_ne!(handle, PPC_MAIN_CTABLE_HANDLE);
        let ptr = loaded.memory.read_u32_be(handle).unwrap();
        assert_eq!(
            ppc_memory_read_bytes(&mut loaded.memory, ptr, size),
            Some(expected.clone())
        );
        assert_eq!(test_handle_records!(loaded).len(), handle_count);
    }
    let destination_before =
        ppc_memory_read_bytes(&mut loaded.memory, dst, PPC_PIXMAP_SIZE).unwrap();
    loaded.cpu.gpr[3] = 0;
    loaded.cpu.gpr[4] = destination;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::CopyPixMap);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, dst, PPC_PIXMAP_SIZE),
        Some(destination_before)
    );
    assert_eq!(test_handle_records!(loaded).len(), handle_count);
    loaded.cpu.gpr[3] = destination;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::DisposePixMap);
    assert_eq!(
        ppc_memory_read_bytes(&mut loaded.memory, main_table, size),
        Some(expected)
    );
}

#[test]
fn mirror_sync_follows_the_registry_and_adopts_unregistered_records_once() {
    let record = |pixmap_handle, pixels_locked, pixels_no_purge| PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: 0x1000 + pixmap_handle,
        pixmap_handle,
        pixmap: 0x2000 + pixmap_handle,
        base_addr: 0x3000 + pixmap_handle,
        gdevice: PPC_MAIN_GDEVICE,
        width: 8,
        height: 1,
        depth: 8,
        row_bytes: 8,
        pixels_locked,
        pixels_no_purge,
        private_gdevice: false,
    };
    // Registered locked and purgeable, mirrored as neither; unregistered with
    // a locked, non-purgeable mirror; and a record with no PixMapHandle.
    let mut gworlds = [
        record(0x10, false, true),
        record(0x20, true, true),
        record(0, true, false),
    ];
    let states =
        SharedProcessQuickDrawPixelStates::from_value(std::collections::HashMap::from([(
            0x10,
            PPC_PIXELS_LOCKED | PPC_PIXELS_PURGEABLE,
        )]));

    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);

    assert!(gworlds[0].pixels_locked && !gworlds[0].pixels_no_purge);
    assert!(gworlds[1].pixels_locked && gworlds[1].pixels_no_purge);
    assert_eq!(states.quickdraw_pixel_state(0x20), PPC_PIXELS_LOCKED);
    assert_eq!(gworlds[2], record(0, true, false));
    assert_eq!(states.len(), 2);

    // Once adopted, the registry wins over a mirror changed behind its back.
    gworlds[1].pixels_locked = false;
    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);
    assert!(gworlds[1].pixels_locked);
}

#[test]
fn mirror_sync_skips_redundant_registry_scans_across_lock_unlock_and_detects_process_mutations() {
    let record = |pixmap_handle, pixels_locked, pixels_no_purge| PpcGWorldRecord {
        ui_theme: crate::ui_theme::UiThemeId::ClassicSystem7,
        port: 0x1000 + pixmap_handle,
        pixmap_handle,
        pixmap: 0x2000 + pixmap_handle,
        base_addr: 0x3000 + pixmap_handle,
        gdevice: PPC_MAIN_GDEVICE,
        width: 8,
        height: 1,
        depth: 8,
        row_bytes: 8,
        pixels_locked,
        pixels_no_purge,
        private_gdevice: false,
    };
    let mut gworlds = vec![record(0x10, false, true), record(0x20, false, true)];
    let states = SharedProcessQuickDrawPixelStates::default();
    let scans = super::super::quickdraw::pixel_state_mirror_scan_count;

    let before = scans();
    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);
    assert_eq!(scans(), before + 1);

    // Repeated boundaries and LockPixels/UnlockPixels transitions preserve the
    // synced signature without re-scanning every GWorld entry in the registry.
    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);
    assert_eq!(scans(), before + 1);
    assert_eq!(ppc_lock_pixels(&mut gworlds, &states, 0x10), 1);
    assert!(gworlds[0].pixels_locked);
    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);
    assert_eq!(scans(), before + 1);
    ppc_unlock_pixels(&mut gworlds, &states, 0x10);
    assert!(!gworlds[0].pixels_locked);
    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);
    assert_eq!(scans(), before + 1);

    // Cross-adapter process mutation bumps the revision and triggers one sync.
    states.set_quickdraw_pixel_state(0x20, PPC_PIXELS_LOCKED | PPC_PIXELS_PURGEABLE);
    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);
    assert_eq!(scans(), before + 2);
    assert!(gworlds[1].pixels_locked && !gworlds[1].pixels_no_purge);

    // Two ports can share one PixMapHandle. A transition through either must
    // reach both mirrors before the synced signature lets the next boundary
    // skip its scan.
    let mut shared = gworlds[0];
    shared.port += 0x100;
    gworlds.push(shared);
    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);
    assert!(!gworlds[0].pixels_locked && !gworlds[2].pixels_locked);
    assert_eq!(ppc_lock_pixels(&mut gworlds, &states, 0x10), 1);
    ppc_sync_gworld_pixel_state_mirrors(&mut gworlds, &states);
    assert!(gworlds[0].pixels_locked);
    assert!(gworlds[2].pixels_locked);
}

#[test]
fn hot_quickdraw_and_gworld_imports_skip_handle_snapshots_except_when_recording_polygons() {
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"CopyBits")).unwrap();
    for _ in 0..4 {
        assert_ne!(
            loaded
                .process_memory_manager
                .0
                .borrow_mut()
                .new_native_handle(&mut loaded.memory, 32, true),
            0
        );
    }
    let snapshots = super::super::dispatch_imports::handle_snapshot_count;
    let rect = PPC_DATA_BASE + 0x1000;
    loaded.memory.add_region(rect, vec![0; 64]);
    ppc_write_rect(&mut loaded.memory, rect, 0, 0, 2, 2).unwrap();

    let before = snapshots();
    for target in [
        PpcImportDispatcherTarget::GetGWorld,
        PpcImportDispatcherTarget::SetGWorld,
        PpcImportDispatcherTarget::GetGWorldPixMap,
        PpcImportDispatcherTarget::LockPixels,
        PpcImportDispatcherTarget::GetPixBaseAddr,
        PpcImportDispatcherTarget::RGBForeColor,
        PpcImportDispatcherTarget::PaintRect,
        PpcImportDispatcherTarget::EraseRect,
        PpcImportDispatcherTarget::MoveTo,
        PpcImportDispatcherTarget::LineTo,
        PpcImportDispatcherTarget::CopyBits,
        PpcImportDispatcherTarget::QuickDrawCompatibility(
            PpcQuickDrawCompatibilityOperation::CopyMask,
        ),
        PpcImportDispatcherTarget::UnlockPixels,
    ] {
        loaded.cpu.gpr[3] = match target {
            PpcImportDispatcherTarget::SetGWorld | PpcImportDispatcherTarget::GetGWorldPixMap => {
                PPC_MAIN_GWORLD
            }
            PpcImportDispatcherTarget::LockPixels
            | PpcImportDispatcherTarget::UnlockPixels
            | PpcImportDispatcherTarget::GetPixBaseAddr => PPC_MAIN_PIXMAP_HANDLE,
            _ => rect,
        };
        loaded.cpu.gpr[4] = rect;
        loaded.cpu.gpr[5] = rect;
        loaded.cpu.gpr[6] = rect;
        loaded.cpu.gpr[7] = 0;
        loaded.cpu.gpr[8] = 0;
        run_test_import(&mut loaded, target);
    }
    assert_eq!(snapshots(), before);

    // MoveTo/LineTo while recording an open polygon DO need the handle snapshot.
    run_test_import(&mut loaded, PpcImportDispatcherTarget::OpenPoly);
    let after_open = snapshots();
    assert!(after_open > before);
    loaded.cpu.gpr[3] = 4;
    loaded.cpu.gpr[4] = 5;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::LineTo);
    assert_eq!(snapshots(), after_open + 1);
    run_test_import(&mut loaded, PpcImportDispatcherTarget::ClosePoly);
}

#[test]
fn rgb_colours_resolve_through_an_offscreen_worlds_own_colour_table() {
    // RGBForeColor and RGBBackColor store "the pixel value most closely
    // matching that color" (Imaging With QuickDraw (1994), p. 4-70), matched
    // against the offscreen world's own colour table while it's current
    // (pp. 6-19--6-20, 6-29), not the screen's.
    let mut loaded = load_pef_application(&synthetic_pef_with_import(b"NewGWorld")).unwrap();
    let scratch = PPC_DATA_BASE + 0x1000;
    let table = scratch + 0x100;
    loaded
        .memory
        .add_region(scratch, vec![0; 0x100 + 8 + 256 * 8]);
    ppc_write_rect(&mut loaded.memory, scratch, 0, 0, 4, 4).unwrap();
    let dark_blue = [0u16, 0, 0x7fff];
    // ctSeed, ctFlags (an image table), ctSize, then value/red/green/blue.
    loaded.memory.write_u32_be(table, 9999).unwrap();
    loaded.memory.write_u16_be(table + 6, 255).unwrap();
    for index in 0..256u32 {
        let rgb = match index {
            37 => dark_blue,
            240 => [0, 0, 0],
            _ => [0x8000; 3],
        };
        let entry = table + 8 + index * 8;
        loaded.memory.write_u16_be(entry, index as u16).unwrap();
        for (channel, value) in rgb.into_iter().enumerate() {
            loaded
                .memory
                .write_u16_be(entry + 2 + channel as u32 * 2, value)
                .unwrap();
        }
    }
    loaded.memory.write_u32_be(scratch + 0x40, table).unwrap();
    let screen_match = TrapDispatcher::screen_itable_index(&loaded.color_manager_clut, dark_blue);
    assert_ne!(screen_match, 37);

    loaded.cpu.gpr[3] = scratch + 8;
    loaded.cpu.gpr[4] = 8;
    loaded.cpu.gpr[5] = scratch;
    loaded.cpu.gpr[6] = scratch + 0x40;
    loaded.cpu.gpr[7] = 0;
    loaded.cpu.gpr[8] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::NewGWorld);
    assert_eq!(loaded.cpu.gpr[3], 0);
    let port = loaded.memory.read_u32_be(scratch + 8).unwrap();
    let world = *loaded
        .gworlds
        .iter()
        .find(|world| world.port == port)
        .unwrap();
    assert_eq!(world.depth, 8);
    loaded.cpu.gpr[3] = port;
    loaded.cpu.gpr[4] = 0;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::SetGWorld);

    let colour = scratch + 0x48;
    ppc_write_rgb_color(
        &mut loaded.memory,
        colour,
        PpcRgbColor {
            red: dark_blue[0],
            green: dark_blue[1],
            blue: dark_blue[2],
        },
    )
    .unwrap();
    loaded.cpu.gpr[3] = colour;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RGBForeColor);
    assert_eq!(loaded.quickdraw_fore_indices.get(&port), Some(&37));
    loaded.cpu.gpr[3] = scratch;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::PaintRect);
    assert_eq!(loaded.memory.read_u8(world.base_addr), Some(37));

    loaded.cpu.gpr[3] = colour;
    run_test_import(&mut loaded, PpcImportDispatcherTarget::RGBBackColor);
    assert_eq!(
        loaded.toolbox_startup.quickdraw_back_indices.get(&port),
        Some(&37)
    );
}
