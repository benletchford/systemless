
//! Window Manager regressions that run actual 68K window definitions.
use crate::cpu::{M68kCpu, Register, StepResult};
use crate::memory::{MacMemoryBus, MemoryBus};
use crate::trap::TrapDispatcher;

const SP: u32 = 0x100000;
const RETURN_PC: u32 = 0x1F0000;
const CALLER_PORT: u32 = 0x183000;
const SCREEN: u32 = 0x300000;
const RECT: u32 = 0x190000;
const TITLE: u32 = 0x190020;
/// The window whose wHit enters FindWindow again.
const OUTER_WINDOW: u32 = 0x190040;
/// The nested FindWindow's part code and window.
const NESTED_PART: u32 = 0x190044;
const NESTED_WINDOW: u32 = 0x190048;
const FOUND_WINDOW: u32 = 0x19004C;

struct Fixture {
    dispatcher: TrapDispatcher,
    cpu: M68kCpu,
    bus: MacMemoryBus,
}

impl Fixture {
    fn new() -> Self {
        let mut f = Self {
            dispatcher: TrapDispatcher::new(),
            cpu: M68kCpu::new(),
            bus: MacMemoryBus::new(4 * 1024 * 1024),
        };
        f.dispatcher
            .set_screen_mode_for_test(SCREEN, 64, 512, 342, 1);
        f.bus.write_byte(crate::memory::globals::addr::RES_LOAD, 1);
        f.bus.write_long(0x824, SCREEN);
        f.bus.write_word(0x828, 64);
        f.cpu.write_reg(Register::A5, 0x180000);
        f.bus.write_long(0x180000, 0x180100);
        f.bus.write_long(SP, 0x180100);
        f.call(0xA86E); // InitGraf
        f.bus.write_long(SP, CALLER_PORT);
        f.call(0xA86F); // OpenPort
                        // A definition that has returned comes back to the trap that called
                        // it, which then runs again.
        f.bus.write_word(RETURN_PC - 2, 0xA92C);
        f
    }

    #[track_caller]
    fn call(&mut self, trap: u16) {
        self.bus.write_word(RETURN_PC - 2, trap);
        self.cpu.write_reg(Register::A7, SP);
        self.cpu.write_reg(Register::PC, RETURN_PC);
        self.dispatcher
            .dispatch(trap, &mut self.cpu, &mut self.bus)
            .unwrap();
        for _ in 0..10_000 {
            if self.cpu.read_reg(Register::PC) == RETURN_PC {
                return;
            }
            match self.cpu.step(&mut self.bus) {
                StepResult::Ok => (),
                StepResult::Aline(trap) => self
                    .dispatcher
                    .dispatch(trap, &mut self.cpu, &mut self.bus)
                    .unwrap(),
                _ => panic!(
                    "synthetic WDEF stopped before returning at {:08X} (trap {trap:04X})",
                    self.cpu.read_reg(Register::PC)
                ),
            }
        }
        panic!("synthetic WDEF exceeded its instruction budget");
    }

    /// Installs WDEF 128, an independently written Pascal definition. For
    /// wHit on the window in OUTER_WINDOW it calls FindWindow for
    /// `nested_point`, records that result and answers wInGoAway; for wHit
    /// on any other window it answers wInContent; other messages return 0.
    fn install_wdef(&mut self, nested_point: (i16, i16)) {
        let point = (u32::from(nested_point.0 as u16) << 16) | u32::from(nested_point.1 as u16);
        let long = |value: u32| [(value >> 16) as u16, value as u16];
        let mut words: Vec<u16> = vec![
            0x4E56, 0x0000, // LINK A6,#0
            0x0C6E, 0x0001, 0x000C, // CMPI.W #wHit,12(A6)
            0x6600, 0x003E, // BNE.W other
            0x202E, 0x000E, // MOVE.L 14(A6),D0 (theWindow)
            0xB0B9, // CMP.L OUTER_WINDOW,D0
        ];
        words.extend(long(OUTER_WINDOW));
        words.extend([0x6600, 0x0024]); // BNE.W inner
        words.extend([0x558F, 0x2F3C]); // SUBQ.L #2,SP; MOVE.L #point,-(SP)
        words.extend(long(point));
        words.push(0x4879); // PEA NESTED_WINDOW
        words.extend(long(NESTED_WINDOW));
        words.extend([0xA92C, 0x33DF]); // _FindWindow; MOVE.W (SP)+,NESTED_PART
        words.extend(long(NESTED_PART));
        words.extend([0x2D7C, 0x0000, 0x0004, 0x0014]); // MOVE.L #wInGoAway,20(A6)
        words.extend([0x6000, 0x0012]); // BRA.W done
        words.extend([0x2D7C, 0x0000, 0x0001, 0x0014]); // inner: MOVE.L #wInContent,20(A6)
        words.extend([0x6000, 0x0006]); // BRA.W done
        words.extend([0x42AE, 0x0014]); // other: CLR.L 20(A6)
        words.extend([0x4E5E, 0x205F, 0x4FEF, 0x000C, 0x4ED0]); // done: UNLK A6; return
        assert_eq!(words.len(), 44, "branch displacements assume this layout");
        let code: Vec<u8> = words.into_iter().flat_map(u16::to_be_bytes).collect();
        self.dispatcher
            .install_test_resource(&mut self.bus, *b"WDEF", 128, &code);
    }

    /// NewWindow with WDEF 128 in front, then the structure region the
    /// definition's wCalcRgns would have calculated.
    fn new_window(&mut self, structure: (i16, i16, i16, i16)) -> u32 {
        let content = (
            structure.0 + 10,
            structure.1 + 1,
            structure.2 - 1,
            structure.3 - 1,
        );
        for (i, value) in [content.0, content.1, content.2, content.3]
            .into_iter()
            .enumerate()
        {
            self.bus.write_word(RECT + i as u32 * 2, value as u16);
        }
        self.bus.write_byte(TITLE, 0);
        self.bus.write_long(SP, 0); // refCon
        self.bus.write_word(SP + 4, 0x0100); // goAwayFlag
        self.bus.write_long(SP + 6, u32::MAX); // behind: in front
        self.bus.write_word(SP + 10, 128 << 4); // procID
        self.bus.write_word(SP + 12, 0x0100); // visible
        self.bus.write_long(SP + 14, TITLE);
        self.bus.write_long(SP + 18, RECT);
        self.bus.write_long(SP + 22, 0); // wStorage
        self.call(0xA913); // NewWindow
        let window = self.bus.read_long(SP + 26);
        assert_ne!(window, 0);
        let region = self.bus.read_long(window + 114);
        let region = self.bus.read_long(region);
        self.bus.write_word(region, 10);
        for (i, value) in [structure.0, structure.1, structure.2, structure.3]
            .into_iter()
            .enumerate()
        {
            self.bus.write_word(region + 2 + i as u32 * 2, value as u16);
        }
        window
    }
}

#[test]
fn draw_grow_icon_has_an_application_definition_draw_the_size_box() {
    // DrawGrowIcon asks the window's definition to draw the size box with
    // wDrawGIcon (Macintosh Toolbox Essentials (1992), pp. 4-86 and 4-123;
    // System 7 WindowMgr.a DrawGrowIcon), in the Window Manager port, and
    // returns to the caller's port.
    use crate::systems::macintosh::window_definition::WDRAW_GICON;
    let mut f = Fixture::new();
    f.install_message_logging_wdef();
    let window = f.new_window((40, 40, 140, 240));
    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort
    // Called directly, and through its saved trap address, whose auto-pop
    // form returns straight to the JSR's caller.
    for through_trap_address in [false, true] {
        f.clear_message_log();
        f.bus.write_long(SP, window);
        if through_trap_address {
            f.call_through_trap_address(0xA904);
        } else {
            f.call(0xA904); // DrawGrowIcon
        }
        let case = format!("through trap address: {through_trap_address}");
        assert_eq!(f.message_log(), vec![(WDRAW_GICON, window)], "{case}");
        assert_eq!(f.cpu.read_reg(Register::A7), SP + 4, "{case}");
        assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT, "{case}");
    }
}

#[test]
fn findwindow_inside_a_definitions_whit_keeps_the_outer_search() {
    // A window definition may call the Window Manager while answering wHit
    // (Macintosh Toolbox Essentials (1992), p. 4-122). A nested FindWindow
    // for a second application window must not disturb the outer call's
    // return path, its pending search or the caller's port.
    let mut f = Fixture::new();
    f.install_wdef((200, 100));
    let inner = f.new_window((150, 40, 250, 200));
    let outer = f.new_window((40, 40, 100, 200));
    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort

    // Without nesting, the definition's wInContent is inContent.
    f.bus.write_long(SP, FOUND_WINDOW);
    f.bus.write_word(SP + 4, 44);
    f.bus.write_word(SP + 6, 48);
    f.call(0xA92C); // FindWindow
    assert_eq!(f.bus.read_word(SP + 8), 3);
    assert_eq!(f.bus.read_long(FOUND_WINDOW), outer);

    f.bus.write_long(OUTER_WINDOW, outer);

    f.bus.write_long(SP, FOUND_WINDOW);
    f.bus.write_word(SP + 4, 44);
    f.bus.write_word(SP + 6, 48);
    f.call(0xA92C); // FindWindow

    assert_eq!(f.cpu.read_reg(Register::A7), SP + 8);
    assert_eq!(f.bus.read_word(SP + 8), 6, "outer wInGoAway is inGoAway");
    assert_eq!(f.bus.read_long(FOUND_WINDOW), outer);
    assert_eq!(
        f.bus.read_word(NESTED_PART),
        3,
        "nested wInContent is inContent"
    );
    assert_eq!(f.bus.read_long(NESTED_WINDOW), inner);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
}

/// Where the message-logging WDEF appends each call's message and window.
const MESSAGE_LOG_END: u32 = 0x191000;
const MESSAGE_LOG: u32 = 0x191004;

impl Fixture {
    /// Installs WDEF 128 as a definition that appends each call's message
    /// (word) and window (long) to `MESSAGE_LOG` and returns 0.
    fn install_message_logging_wdef(&mut self) {
        let long = |value: u32| [(value >> 16) as u16, value as u16];
        let mut words: Vec<u16> = vec![0x4E56, 0x0000, 0x2079]; // LINK A6,#0; MOVEA.L END,A0
        words.extend(long(MESSAGE_LOG_END));
        words.extend([0x30EE, 0x000C]); // MOVE.W 12(A6),(A0)+: message
        words.extend([0x20EE, 0x000E]); // MOVE.L 14(A6),(A0)+: theWindow
        words.push(0x23C8); // MOVE.L A0,MESSAGE_LOG_END
        words.extend(long(MESSAGE_LOG_END));
        words.extend([0x42AE, 0x0014]); // CLR.L 20(A6): result
        words.extend([0x4E5E, 0x205F, 0x4FEF, 0x000C, 0x4ED0]); // UNLK A6; return, popping 12
        let code: Vec<u8> = words.into_iter().flat_map(u16::to_be_bytes).collect();
        self.dispatcher
            .install_test_resource(&mut self.bus, *b"WDEF", 128, &code);
        self.clear_message_log();
    }

    fn clear_message_log(&mut self) {
        self.bus.write_long(MESSAGE_LOG_END, MESSAGE_LOG);
    }

    fn message_log(&self) -> Vec<(i16, u32)> {
        let end = self.bus.read_long(MESSAGE_LOG_END);
        (MESSAGE_LOG..end)
            .step_by(6)
            .map(|entry| (self.bus.read_word(entry) as i16, self.bus.read_long(entry + 2)))
            .collect()
    }
}

/// Where the logging WDEF records each call: the next free entry's address,
/// then (message word, window long, clip handle long) entries.
const DRAW_LOG: u32 = 0x191000;

impl Fixture {
    /// Installs WDEF 128 that records every message, its window and the
    /// clipRgn of the port it is called in, then returns 0.
    fn install_logging_wdef(&mut self) {
        // MOVEA.L (A5),A1; MOVEA.L (A1),A1: thePort
        self.install_clip_logging_wdef([0x2255, 0x2251]);
    }

    /// Installs WDEF 128 that records every message, its window and the
    /// clipRgn of the port `find_port` loads into A1, then returns 0.
    fn install_clip_logging_wdef(&mut self, find_port: [u16; 2]) {
        let long = |value: u32| [(value >> 16) as u16, value as u16];
        let mut words: Vec<u16> = vec![0x4E56, 0x0000]; // LINK A6,#0
        words.push(0x2079); // MOVEA.L DRAW_LOG,A0
        words.extend(long(DRAW_LOG));
        words.extend([0x30EE, 0x000C]); // MOVE.W 12(A6),(A0)+: message
        words.extend([0x20EE, 0x000E]); // MOVE.L 14(A6),(A0)+: theWindow
        words.extend(find_port);
        words.extend([0x20E9, 0x001C]); // MOVE.L 28(A1),(A0)+: clipRgn
        words.push(0x23C8); // MOVE.L A0,DRAW_LOG
        words.extend(long(DRAW_LOG));
        words.extend([0x42AE, 0x0014]); // CLR.L 20(A6)
        words.extend([0x4E5E, 0x205F, 0x4FEF, 0x000C, 0x4ED0]); // UNLK; return
        let code: Vec<u8> = words.into_iter().flat_map(u16::to_be_bytes).collect();
        self.dispatcher
            .install_test_resource(&mut self.bus, *b"WDEF", 128, &code);
    }

    fn clear_draw_log(&mut self) {
        self.bus.write_long(DRAW_LOG, DRAW_LOG + 4);
    }

    /// The (message, window, clip handle) entries recorded since the log was
    /// cleared.
    fn draw_log(&self) -> Vec<(u16, u32, u32)> {
        let end = self.bus.read_long(DRAW_LOG);
        (DRAW_LOG + 4..end)
            .step_by(10)
            .map(|entry| {
                (
                    self.bus.read_word(entry),
                    self.bus.read_long(entry + 2),
                    self.bus.read_long(entry + 6),
                )
            })
            .collect()
    }
}

#[test]
fn size_window_has_an_application_definition_recalculate_and_redraw_its_frame() {
    // SizeWindow redraws the window in its new size (Macintosh Toolbox
    // Essentials (1992), p. 4-101): the definition recalculates its regions
    // from the new port rectangle with wCalcRgns, which the Window Manager
    // sends only to a visible window (p. 4-123), then draws with wDraw.
    use crate::systems::macintosh::window_definition::{WCALC_RGNS, WDRAW};
    let mut f = Fixture::new();
    f.install_message_logging_wdef();
    let window = f.new_window((40, 40, 140, 240));
    // SizeWindow called directly, or through its saved trap address, whose
    // auto-pop form returns straight to the JSR's caller.
    let size = |f: &mut Fixture, through_trap_address: bool, width: i16| {
        f.clear_message_log();
        f.bus.write_word(SP, 0x0100); // fUpdate
        f.bus.write_word(SP + 2, 70); // h
        f.bus.write_word(SP + 4, width as u16); // w
        f.bus.write_long(SP + 6, window);
        if through_trap_address {
            f.call_through_trap_address(0xA91D);
        } else {
            f.call(0xA91D); // SizeWindow
        }
        assert_eq!(f.cpu.read_reg(Register::A7), SP + 10, "parameters popped");
    };

    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort
    for (through_trap_address, width) in [(false, 150), (true, 160)] {
        size(&mut f, through_trap_address, width);
        assert_eq!(
            f.message_log(),
            vec![(WCALC_RGNS, window), (WDRAW, window)],
            "through trap address: {through_trap_address}"
        );
        assert_eq!(
            f.dispatcher.current_port.get(),
            CALLER_PORT,
            "the definition runs in the Window Manager port, then the caller's port returns"
        );
        assert_eq!(
            [16, 18, 20, 22].map(|offset| f.bus.read_word(window + offset)),
            [0, 0, 70, width as u16]
        );
    }

    // A hidden window is resized without its definition.
    f.bus.write_long(SP, window);
    f.call(0xA916); // HideWindow
    size(&mut f, false, 150);
    assert_eq!(f.message_log(), vec![]);
}

#[test]
fn select_window_has_application_definitions_redraw_both_frames_through_clip_above() {
    // SelectWindow removes the previous window's highlighting and highlights
    // the window it brings forward (Macintosh Toolbox Essentials (1992),
    // p. 4-87). Each definition draws its frame with wDraw (p. 4-121) in the
    // Window Manager port, clipped to the desktop less the windows in front
    // (ClipAbove, Inside Macintosh Volume I, p. I-296).
    let mut f = Fixture::new();
    f.install_logging_wdef();
    f.clear_draw_log();
    let back = f.new_window((40, 40, 140, 240));
    let front = f.new_window((100, 100, 200, 300));
    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort
    let wmgr_port = f.dispatcher.ensure_color_window_manager_port(&mut f.bus);
    let own_clip = f.bus.read_long(wmgr_port + 28);
    f.bus.write_word(RETURN_PC - 2, 0xA91F);

    f.clear_draw_log();
    f.bus.write_long(SP, back);
    f.call(0xA91F); // SelectWindow

    let draws = f.draw_log();
    assert_eq!(
        draws
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, front), (0, back)],
        "the deactivated frame, then the frame brought forward"
    );
    let contains =
        |clip: u32, v: i16, h: i16| TrapDispatcher::region_contains_point(&f.bus, clip, v, h);
    // The deactivated window draws only where the selected window doesn't
    // cover it; the selected window draws everywhere on the desktop.
    assert!(!contains(draws[0].2, 120, 120));
    assert!(contains(draws[0].2, 180, 280));
    assert!(contains(draws[1].2, 120, 120));
    assert_eq!(f.bus.read_long(wmgr_port + 28), own_clip);
    assert_eq!(f.cpu.read_reg(Register::A7), SP + 4);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
    assert!(f.dispatcher.frame_redraws.is_empty());

    // Selecting the active window again has no effect.
    f.clear_draw_log();
    f.bus.write_long(SP, back);
    f.call(0xA91F);
    assert!(f.draw_log().is_empty());
}

#[test]
fn select_window_redraws_lend_clip_above_to_a_basic_port_sharing_the_clip() {
    // A PowerPC process's color Window Manager port exists before the basic
    // port, which then shares its clipRgn: a definition drawing through
    // WMgrPort is clipped like one drawing through the color port.
    let mut f = Fixture::new();
    f.install_clip_logging_wdef([0x2278, 0x09DE]); // MOVEA.L WMgrPort,A1
    f.clear_draw_log();
    let back = f.new_window((40, 40, 140, 240));
    let front = f.new_window((100, 100, 200, 300));
    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort
    let color_port = f.dispatcher.ensure_color_window_manager_port(&mut f.bus);
    let own_clip = f.bus.read_long(color_port + 28);
    f.dispatcher.window_manager_port = 0;
    f.bus.write_long(0x09DE, 0);
    f.bus.write_word(RETURN_PC - 2, 0xA91F);

    f.clear_draw_log();
    f.bus.write_long(SP, back);
    f.call(0xA91F); // SelectWindow

    let draws = f.draw_log();
    assert_eq!(
        draws
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, front), (0, back)]
    );
    let contains =
        |clip: u32, v: i16, h: i16| TrapDispatcher::region_contains_point(&f.bus, clip, v, h);
    assert!(!contains(draws[0].2, 120, 120));
    assert!(contains(draws[0].2, 180, 280));
    assert!(contains(draws[1].2, 120, 120));
    let basic_port = f.bus.read_long(0x09DE);
    assert_ne!(basic_port, color_port);
    assert_eq!(f.bus.read_long(basic_port + 28), own_clip);
    assert_eq!(f.bus.read_long(color_port + 28), own_clip);
    assert!(f.dispatcher.frame_redraws.is_empty());
}

/// A routine's address as GetTrapAddress returns it: the auto-pop form of its
/// trap word, which returns straight to whoever called the address.
const SAVED_TRAP_ADDRESS: u32 = 0x1E0000;

impl Fixture {
    // Capture the message and the record fields as the guest definition sees them.
    fn install_disposal_probe(&mut self) {
        let mut words = vec![
            0x4e56, 0,                 // LINK A6,#0
            0x226e, 14,                // MOVEA.L 14(A6),A1: theWindow
            0x207c, 0x0019, 0x1004,    // MOVEA.L #MESSAGE_LOG,A0
            0x30ee, 12,                // MOVE.W 12(A6),(A0)+: message
            0x20c9,                    // MOVE.L A1,(A0)+: window
            0x23c8, 0x0019, 0x1000,    // MOVE.L A0,MESSAGE_LOG_END
            0x13e9, 110, 0x0019, 0x0ffc, // MOVE.B visible(A1),MESSAGE_LOG-8
            0x23e9, 140, 0x0019, 0x0ff8, // MOVE.L controlList(A1),MESSAGE_LOG-12
            0x42ae, 20,                // CLR.L 20(A6): result
        ];
        words.extend([0x4e5e, 0x205f, 0x4fef, 12, 0x4ed0]); // Pascal return
        let code: Vec<u8> = words.into_iter().flat_map(u16::to_be_bytes).collect();
        self.dispatcher.install_test_resource(&mut self.bus, *b"WDEF", 128, &code);
    }

    /// Call a Window Manager routine through its saved trap address: the
    /// caller's JSR leaves its return address above the parameters, and the
    /// auto-pop trap returns there.
    #[track_caller]
    fn call_through_trap_address(&mut self, trap: u16) {
        let auto_pop = trap | 0x0400;
        self.bus.write_word(SAVED_TRAP_ADDRESS, auto_pop);
        self.bus.write_long(SP - 4, RETURN_PC);
        self.cpu.write_reg(Register::A7, SP - 4);
        self.cpu.write_reg(Register::PC, SAVED_TRAP_ADDRESS + 2);
        self.dispatcher
            .dispatch(auto_pop, &mut self.cpu, &mut self.bus)
            .unwrap();
        for _ in 0..10_000 {
            if self.cpu.read_reg(Register::PC) == RETURN_PC {
                return;
            }
            match self.cpu.step(&mut self.bus) {
                StepResult::Ok => (),
                StepResult::Aline(trap) => self
                    .dispatcher
                    .dispatch(trap, &mut self.cpu, &mut self.bus)
                    .unwrap(),
                _ => panic!(
                    "stopped before returning at {:08X}",
                    self.cpu.read_reg(Register::PC)
                ),
            }
        }
        panic!("the call exceeded its instruction budget");
    }
}

#[test]
fn closing_a_window_sends_its_application_definition_wdispose_first() {
    // CloseWindow and DisposeWindow send the definition wDispose before the
    // window is removed (Macintosh Toolbox Essentials (1992), p. 4-123;
    // System 7 WindowMgr.a CloseWindow), then close it and return to the
    // caller's port, whether called directly or through the trap address.
    use crate::systems::macintosh::window_definition::WDISPOSE;
    for (trap, through_trap_address) in [(0xA92D, false), (0xA914, true)] {
        let mut f = Fixture::new();
        f.install_disposal_probe();
        let window = f.new_window((40, 40, 140, 240));
        f.bus.write_long(SP, CALLER_PORT);
        f.call(0xA873); // SetPort
        f.clear_message_log();
        // A definition that has returned comes back to the trap, which runs
        // again.
        f.bus.write_word(RETURN_PC - 2, trap);

        let control = f.bus.alloc(4);
        let record = f.bus.alloc(32);
        f.bus.write_long(control, record);
        f.bus.write_long(record, 0);
        f.bus.write_long(window + 140, control);
        assert_ne!(f.bus.read_byte(window + TrapDispatcher::WINDOW_VISIBLE_OFFSET), 0);
        f.bus.write_byte(MESSAGE_LOG - 8, 0xff);
        f.bus.write_long(MESSAGE_LOG - 12, control);
        f.bus.write_long(SP, window);
        if through_trap_address {
            f.call_through_trap_address(trap);
        } else {
            f.call(trap);
        }

        assert_eq!(f.bus.read_byte(MESSAGE_LOG - 8), 0, "WDEF saw a visible window");
        assert_eq!(f.bus.read_long(MESSAGE_LOG - 12), 0, "WDEF saw a control");
        assert_eq!(f.message_log(), vec![(WDISPOSE, window)], "{trap:04X}");
        assert!(
            !f.dispatcher.window_list.windows().contains(&window),
            "{trap:04X} still closes the window"
        );
        assert_eq!(f.cpu.read_reg(Register::PC), RETURN_PC);
        assert_eq!(f.cpu.read_reg(Register::A7), SP + 4, "{trap:04X}");
        assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT, "{trap:04X}");
        assert!(f.dispatcher.pending_window_disposals.is_empty());
    }
}

#[test]
fn select_window_through_its_trap_address_redraws_definition_frames() {
    // A program may call SelectWindow through the address GetTrapAddress
    // returns. The definitions still draw both frames, and the call returns
    // to its caller with the caller's stack, port and Window Manager clip.
    let mut f = Fixture::new();
    f.install_logging_wdef();
    let back = f.new_window((40, 40, 140, 240));
    let front = f.new_window((100, 100, 200, 300));
    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort
    let wmgr_port = f.dispatcher.ensure_color_window_manager_port(&mut f.bus);
    let own_clip = f.bus.read_long(wmgr_port + 28);

    f.clear_draw_log();
    f.bus.write_long(SP, back);
    f.call_through_trap_address(0xA91F); // SelectWindow

    let draws = f.draw_log();
    assert_eq!(
        draws
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, front), (0, back)],
        "the deactivated frame, then the frame brought forward"
    );
    let contains =
        |clip: u32, v: i16, h: i16| TrapDispatcher::region_contains_point(&f.bus, clip, v, h);
    assert!(!contains(draws[0].2, 120, 120));
    assert!(contains(draws[0].2, 180, 280));
    assert!(contains(draws[1].2, 120, 120));
    assert_eq!(f.cpu.read_reg(Register::PC), RETURN_PC);
    assert_eq!(f.cpu.read_reg(Register::A7), SP + 4, "return address and window popped");
    assert_eq!(f.bus.read_long(wmgr_port + 28), own_clip);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
    assert!(f.dispatcher.frame_redraws.is_empty());
}

#[test]
fn show_window_deactivates_custom_wdef_front_through_clip_above() {
    // Revealing a hidden frontmost standard window (as SimCity does when
    // showing City Map : Comprehensive in front of its WDEF 200 editor
    // window) unhighlights the previous frontmost window and must invoke its
    // custom WDEF with wDraw clipped by ClipAbove.
    let mut f = Fixture::new();
    f.install_logging_wdef();
    let custom = f.new_window((40, 40, 200, 300));
    assert_ne!(f.bus.read_byte(custom + 111), 0);

    // Create a hidden standard document window in front of `custom`.
    for (i, value) in [80i16, 100, 180, 260].into_iter().enumerate() {
        f.bus.write_word(RECT + i as u32 * 2, value as u16);
    }
    f.bus.write_byte(TITLE, 0);
    f.bus.write_long(SP, 0);
    f.bus.write_word(SP + 4, 0x0100);
    f.bus.write_long(SP + 6, u32::MAX); // behind: in front
    f.bus.write_word(SP + 10, 0); // standard documentProc
    f.bus.write_word(SP + 12, 0x0000); // hidden
    f.bus.write_long(SP + 14, TITLE);
    f.bus.write_long(SP + 18, RECT);
    f.bus.write_long(SP + 22, 0);
    f.call(0xA913); // NewWindow
    let standard_front = f.bus.read_long(SP + 26);
    assert_ne!(standard_front, 0);

    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort
    let wmgr_port = f.dispatcher.ensure_color_window_manager_port(&mut f.bus);
    let own_clip = f.bus.read_long(wmgr_port + 28);

    f.clear_draw_log();
    f.bus.write_long(SP, standard_front);
    f.call(0xA915); // ShowWindow

    assert_eq!(f.bus.read_byte(custom + 111), 0, "old front is unhighlighted");
    let draws = f.draw_log();
    assert_eq!(
        draws
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, custom)],
        "ShowWindow must redraw the deactivated custom WDEF frame"
    );
    let contains =
        |clip: u32, v: i16, h: i16| TrapDispatcher::region_contains_point(&f.bus, clip, v, h);
    assert!(!contains(draws[0].2, 120, 150), "covered by newly shown front window");
    assert!(contains(draws[0].2, 50, 50), "exposed part of custom window");
    assert_eq!(f.bus.read_long(wmgr_port + 28), own_clip);
    assert_eq!(f.cpu.read_reg(Register::A7), SP + 4);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
    assert!(f.dispatcher.frame_redraws.is_empty());

    // Hiding the frontmost standard window promotes `custom` back to front
    // and must redraw its custom WDEF frame as highlighted.
    f.clear_draw_log();
    f.bus.write_long(SP, standard_front);
    f.call(0xA916); // HideWindow

    assert_ne!(f.bus.read_byte(custom + 111), 0, "promoted window is highlighted");
    let draws = f.draw_log();
    assert_eq!(
        draws
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, custom)],
        "HideWindow must redraw the newly promoted custom WDEF frame"
    );
    assert_eq!(f.bus.read_long(wmgr_port + 28), own_clip);
    assert_eq!(f.cpu.read_reg(Register::A7), SP + 4);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
    assert!(f.dispatcher.frame_redraws.is_empty());
}

#[test]
fn new_window_and_close_window_redraw_custom_wdef_highlight_transitions() {
    let mut f = Fixture::new();
    f.install_logging_wdef();
    let custom = f.new_window((40, 40, 200, 300));
    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort
    let wmgr_port = f.dispatcher.ensure_color_window_manager_port(&mut f.bus);
    let own_clip = f.bus.read_long(wmgr_port + 28);

    // Create a visible standard document window in front of `custom`.
    for (i, value) in [80i16, 100, 180, 260].into_iter().enumerate() {
        f.bus.write_word(RECT + i as u32 * 2, value as u16);
    }
    f.bus.write_byte(TITLE, 0);
    f.bus.write_long(SP, 0);
    f.bus.write_word(SP + 4, 0x0100);
    f.bus.write_long(SP + 6, u32::MAX); // behind: in front
    f.bus.write_word(SP + 10, 0); // standard documentProc
    f.bus.write_word(SP + 12, 0x0100); // visible
    f.bus.write_long(SP + 14, TITLE);
    f.bus.write_long(SP + 18, RECT);
    f.bus.write_long(SP + 22, 0);
    f.clear_draw_log();
    f.call(0xA913); // NewWindow
    let standard_front = f.bus.read_long(SP + 26);
    assert_ne!(standard_front, 0);
    assert_eq!(f.cpu.read_reg(Register::A7), SP + 26);
    assert_eq!(f.bus.read_byte(custom + 111), 0);
    assert_eq!(
        f.draw_log()
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, custom)],
        "NewWindow creating a visible front window must redraw the deactivated custom WDEF"
    );
    assert_eq!(f.bus.read_long(wmgr_port + 28), own_clip);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
    assert!(f.dispatcher.frame_redraws.is_empty());

    // Closing the frontmost standard window promotes `custom` and must redraw
    // its custom WDEF frame as highlighted.
    f.clear_draw_log();
    f.bus.write_long(SP, standard_front);
    f.call(0xA92D); // CloseWindow
    assert_ne!(f.bus.read_byte(custom + 111), 0);
    assert_eq!(
        f.draw_log()
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, custom)],
        "CloseWindow must redraw the promoted custom WDEF"
    );
    assert_eq!(f.bus.read_long(wmgr_port + 28), own_clip);
    assert_eq!(f.cpu.read_reg(Register::A7), SP + 4);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
    assert!(f.dispatcher.frame_redraws.is_empty());
}

#[test]
fn hilite_window_and_send_behind_redraw_custom_wdef_frames() {
    let mut f = Fixture::new();
    f.install_logging_wdef();
    let back = f.new_window((40, 40, 140, 240));
    let front = f.new_window((100, 100, 200, 300));
    f.bus.write_long(SP, CALLER_PORT);
    f.call(0xA873); // SetPort
    let wmgr_port = f.dispatcher.ensure_color_window_manager_port(&mut f.bus);
    let own_clip = f.bus.read_long(wmgr_port + 28);

    // HiliteWindow(front, false) changes state and invokes wDraw.
    f.clear_draw_log();
    f.bus.write_word(SP, 0x0000); // fHilite = false
    f.bus.write_long(SP + 2, front);
    f.call(0xA91C); // HiliteWindow
    assert_eq!(f.bus.read_byte(front + 111), 0);
    assert_eq!(
        f.draw_log()
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, front)]
    );
    assert_eq!(f.cpu.read_reg(Register::A7), SP + 6);
    assert_eq!(f.bus.read_long(wmgr_port + 28), own_clip);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
    assert!(f.dispatcher.frame_redraws.is_empty());

    // Calling HiliteWindow with the same state is a no-op (IM:I I-286).
    f.clear_draw_log();
    f.bus.write_word(SP, 0x0000);
    f.bus.write_long(SP + 2, front);
    f.call(0xA91C);
    assert!(f.draw_log().is_empty());

    // Restore highlight, then SendBehind(front, back) transfers activation
    // and redraws both custom WDEF frames.
    f.bus.write_word(SP, 0x0100);
    f.bus.write_long(SP + 2, front);
    f.call(0xA91C);

    f.clear_draw_log();
    f.bus.write_long(SP, back);
    f.bus.write_long(SP + 4, front);
    f.call(0xA921); // SendBehind
    assert_eq!(f.bus.read_byte(front + 111), 0);
    assert_ne!(f.bus.read_byte(back + 111), 0);
    assert_eq!(
        f.draw_log()
            .iter()
            .map(|&(message, window, _)| (message, window))
            .collect::<Vec<_>>(),
        vec![(0, front), (0, back)],
        "SendBehind must redraw both deactivated and promoted custom WDEFs"
    );
    assert_eq!(f.cpu.read_reg(Register::A7), SP + 8);
    assert_eq!(f.bus.read_long(wmgr_port + 28), own_clip);
    assert_eq!(f.dispatcher.current_port.get(), CALLER_PORT);
    assert!(f.dispatcher.frame_redraws.is_empty());
}
