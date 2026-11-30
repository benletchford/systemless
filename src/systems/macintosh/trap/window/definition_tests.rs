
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
