//! SANE (Standard Apple Numeric Environment) floating-point trap handlers.
//!
//! Implements Pack4 (FP68K, $A9EB) and Pack5 (Elems68K, $A9EC) for basic
//! floating-point arithmetic needed by games like Marathon.

use std::sync::OnceLock;

use crate::cpu::{CpuOps, Register};
use crate::memory::{MacMemoryBus, MemoryBus};
use crate::Result;

// Opt-in diagnostic for SANE Elems68K calls that produce NaN or +/-inf.
// Helps localize game-side bugs that pass invalid inputs (e.g. log(0) →
// -inf, sqrt(-1) → NaN). Set `SYSTEMLESS_TRACE_SANE_NAN=1` to enable.
// Cheap when unset.
static TRACE_SANE_NAN: OnceLock<bool> = OnceLock::new();
static TRACE_SANE: OnceLock<bool> = OnceLock::new();
static TRACE_SANE_PC_FILTER: OnceLock<Option<Vec<u32>>> = OnceLock::new();

#[inline]
fn trace_sane_nan_enabled() -> bool {
    *TRACE_SANE_NAN.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_SANE_NAN").is_some())
}

#[inline]
fn trace_sane_enabled() -> bool {
    *TRACE_SANE.get_or_init(|| std::env::var_os("SYSTEMLESS_TRACE_SANE").is_some())
}

#[inline]
fn trace_sane_pc_matches(pc: u32) -> bool {
    TRACE_SANE_PC_FILTER
        .get_or_init(|| {
            let value = std::env::var("SYSTEMLESS_TRACE_SANE_PC").ok()?;
            let pcs = value
                .split(',')
                .filter_map(|part| {
                    u32::from_str_radix(
                        part.trim()
                            .trim_start_matches("0x")
                            .trim_start_matches("0X"),
                        16,
                    )
                    .ok()
                })
                .collect::<Vec<_>>();
            (!pcs.is_empty()).then_some(pcs)
        })
        .as_ref()
        .map(|pcs| pcs.contains(&pc))
        .unwrap_or(true)
}

#[inline]
fn trace_sane_bytes(bus: &MacMemoryBus, addr: u32, len: u32) -> String {
    use std::fmt::Write;

    let mut out = String::with_capacity(len as usize * 2);
    for i in 0..len {
        let _ = write!(out, "{:02X}", bus.read_byte(addr + i));
    }
    out
}

#[inline]
fn sane_op_name(op: u16) -> &'static str {
    match op {
        0x00 => "FLN",
        0x02 => "FLOG2",
        0x04 => "FLN1",
        0x06 => "FLOG21",
        0x08 => "FEXP",
        0x0A => "FEXP2",
        0x0C => "FEXP1",
        0x0E => "FEXP21",
        0x18 => "FSIN",
        0x1A => "FCOS",
        0x1C => "FTAN",
        0x1E => "FATAN",
        0x20 => "FRAND",
        _ => "Felems",
    }
}

#[inline]
fn elems_op_name(opcode: u16) -> &'static str {
    match (opcode & 0x8000 != 0, opcode & 0x00FF) {
        (true, 0x10) => "FXPWRI",
        (true, 0x12) => "FXPWRY",
        (true, 0x14) => "FCOMPOUND",
        (true, 0x16) => "FANNUITY",
        (_, op) => sane_op_name(op),
    }
}

/// FCOMPOUND: (1 + rate) ^ periods.
/// Apple Numerics Manual, 2nd ed. (1988), pp. 64-65.
fn compound(rate: f64, periods: f64) -> f64 {
    if rate.is_nan() || periods.is_nan() || rate < -1.0 || (rate == 0.0 && periods.is_infinite()) {
        return f64::NAN;
    }
    let base = 1.0 + rate;
    if base - 1.0 == rate {
        libm::pow(base, periods)
    } else {
        // Keep the digits of a small rate that 1 + rate rounds away.
        libm::exp(periods * libm::log1p(rate))
    }
}

/// FANNUITY: (1 - (1 + rate) ^ -periods) / rate, or periods for a zero rate.
/// Apple Numerics Manual, 2nd ed. (1988), p. 65.
fn annuity(rate: f64, periods: f64) -> f64 {
    if rate.is_nan() || periods.is_nan() || rate < -1.0 {
        return f64::NAN;
    }
    if rate == 0.0 || periods == 0.0 {
        return periods;
    }
    let growth = libm::expm1(-periods * libm::log1p(rate));
    if growth.is_infinite() {
        // The quotient can still be finite: divide between two half powers.
        let half = compound(rate, -periods / 2.0);
        return -(half / rate) * half;
    }
    -growth / rate
}

/// The neighbour of `x` in the direction of `y`. Each value is a sign and a
/// magnitude that steps by one between neighbours; NaNs lie above `infinity`.
/// Apple Numerics Manual, 2nd ed. (1988), pp. 41 and 50.
fn next_after(x: (bool, u128), y: (bool, u128), infinity: u128, quiet_bit: u128) -> (bool, u128) {
    if x.1 > infinity {
        return (x.0, x.1 | quiet_bit);
    }
    if y.1 > infinity {
        return (y.0, y.1 | quiet_bit);
    }
    if x == y || (x.1 == 0 && y.1 == 0) {
        x
    } else if x.1 == 0 {
        (y.0, 1)
    } else if x.0 == y.0 && y.1 > x.1 {
        (x.0, x.1 + 1)
    } else {
        (x.0, x.1 - 1)
    }
}

/// FNEXT: replace the value at `src` with its neighbour toward the one at
/// `dst`. Both have format `fmt`: extended, double or single.
/// Apple Numerics Manual, 2nd ed. (1988), p. 151 and Table E-12 (p. 270).
fn step_toward(bus: &mut MacMemoryBus, src: u32, dst: u32, fmt: u16) {
    use super::extended80::Extended80;
    match fmt {
        0 => {
            let read = |addr| {
                let value = Extended80::read_from_bus(bus, addr);
                (value.sign, value.magnitude())
            };
            let (x, y) = (read(src), read(dst));
            let next = next_after(x, y, Extended80::INFINITE_MAGNITUDE, 1 << 62);
            if next != x {
                Extended80::from_magnitude(next.0, next.1).write_to_bus(bus, src);
            }
        }
        1 => {
            let read = |addr| {
                let (high, low) = (bus.read_long(addr), bus.read_long(addr + 4));
                let bits = (u64::from(high) << 32) | u64::from(low);
                (bits >> 63 != 0, u128::from(bits & !(1 << 63)))
            };
            let infinity = u128::from(f64::INFINITY.to_bits());
            let next = next_after(read(src), read(dst), infinity, 1 << 51);
            let bits = (u64::from(next.0) << 63) | next.1 as u64;
            bus.write_long(src, (bits >> 32) as u32);
            bus.write_long(src + 4, bits as u32);
        }
        2 => {
            let read = |addr| {
                let bits = bus.read_long(addr);
                (bits >> 31 != 0, u128::from(bits & !(1 << 31)))
            };
            let infinity = u128::from(f32::INFINITY.to_bits());
            let next = next_after(read(src), read(dst), infinity, 1 << 22);
            bus.write_long(src, (u32::from(next.0) << 31) | next.1 as u32);
        }
        _ => {}
    }
}

fn write_sane_decimal(bus: &mut MacMemoryBus, dst: u32, value: f64, style: u8, digits: i16) {
    let negative = value.is_sign_negative();
    let absolute = value.abs();
    let (exponent, significand) = if absolute.is_nan() {
        (0, "N".to_string())
    } else if absolute.is_infinite() {
        (0, "I".to_string())
    } else if absolute == 0.0 {
        (0, "0".to_string())
    } else if style == 1 {
        let decimal_places = i32::from(digits);
        if decimal_places.unsigned_abs() > 19 {
            (0, "?".to_string())
        } else {
            let (exponent, text) = if decimal_places >= 0 {
                let precision = decimal_places as usize;
                (
                    -decimal_places,
                    format!("{:.*}", precision, absolute).replace('.', ""),
                )
            } else {
                let exponent = -decimal_places;
                let scale = libm::pow(10.0, f64::from(exponent));
                (exponent, format!("{:.0}", absolute / scale))
            };
            let text = text.trim_start_matches('0');
            let text = if text.is_empty() { "0" } else { text };
            if text.len() > 19 {
                (0, "?".to_string())
            } else {
                (exponent as i16, text.to_string())
            }
        }
    } else {
        let significant_digits = digits.clamp(1, 19) as usize;
        let scientific = format!("{:.*e}", significant_digits - 1, absolute);
        let (mantissa, exponent) = scientific
            .split_once('e')
            .expect("Rust scientific formatting always includes an exponent");
        let text = mantissa.replace('.', "");
        let exponent = exponent.parse::<i16>().unwrap_or(0) - (text.len() as i16 - 1);
        (exponent, text)
    };

    // SANE.h defines the 68K Decimal record as a high-byte sign, an
    // exponent word, and a 20-character Pascal string.
    bus.write_byte(dst, u8::from(negative));
    bus.write_byte(dst + 1, 0);
    bus.write_word(dst + 2, exponent as u16);
    bus.write_byte(dst + 4, significand.len() as u8);
    for offset in 0..=20 {
        bus.write_byte(dst + 5 + offset, 0);
    }
    bus.write_bytes(dst + 5, significand.as_bytes());
}

/// SANE memory-load reporter. Fires when a SANE handler reads a NaN or
/// +/-inf value from guest memory — meaning the value was created somewhere
/// we don't trace (earlier SANE ops, game arithmetic, or uninit memory).
#[inline]
fn report_loaded_nan_if_enabled(
    pc: u32,
    caller: Option<u32>,
    addr: u32,
    fmt_label: &str,
    role: &str,
    value: f64,
) {
    if !trace_sane_nan_enabled() || value.is_finite() {
        return;
    }
    let caller_str = caller
        .map(|c| format!(" caller=${:08X}", c))
        .unwrap_or_default();
    eprintln!(
        "[SANE-NAN] LOAD {} ${:08X} fmt={} = {} ({}) pc=${:08X}{}",
        role,
        addr,
        fmt_label,
        value,
        if value.is_nan() { "NaN" } else { "inf" },
        pc,
        caller_str,
    );
}

/// Shared NaN/inf reporter. Logs an `op_name(inputs) → result` line when
/// the result is non-finite, flagging "newly produced" (input finite →
/// output non-finite) vs "propagated" cases.
#[inline]
fn report_nan_if_enabled(
    pc: u32,
    caller: Option<u32>,
    op_name: &str,
    x: f64,
    y: Option<f64>,
    result: f64,
) {
    if !trace_sane_nan_enabled() || result.is_finite() {
        return;
    }
    let inputs_finite = x.is_finite() && y.map(|v| v.is_finite()).unwrap_or(true);
    let tag = if inputs_finite { "NEW" } else { "PROP" };
    let kind = if result.is_nan() { "NaN" } else { "inf" };
    let caller_str = caller
        .map(|c| format!(" caller=${:08X}", c))
        .unwrap_or_default();
    match y {
        Some(v) => eprintln!(
            "[SANE-NAN] {} {}({}, {}) → {} ({}) pc=${:08X}{}",
            tag, op_name, x, v, result, kind, pc, caller_str,
        ),
        None => eprintln!(
            "[SANE-NAN] {} {}({}) → {} ({}) pc=${:08X}{}",
            tag, op_name, x, result, kind, pc, caller_str,
        ),
    }
}

impl super::TrapDispatcher {
    pub(crate) fn dispatch_sane<C: CpuOps>(
        &mut self,
        is_tool: bool,
        trap_num: u16,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
    ) -> Option<Result<()>> {
        let result = match (is_tool, trap_num) {
            // Pack4 / FP68K ($A9EB)
            // SANE floating-point arithmetic package.
            // Apple Numerics Manual Second Edition 1988
            // Pack4 / FP68K ($A9EB): Full SANE floating-point engine; see sub-operations below
            (true, 0x1EB) => {
                let sp = cpu.read_reg(Register::A7);
                let opcode = bus.read_word(sp);
                self.handle_fp68k(opcode, sp, cpu, bus)
            }

            // Pack5 / Elems68K ($A9EC)
            // SANE elementary functions package (sin, cos, exp, ln, etc).
            // Apple Numerics Manual Second Edition 1988
            // Pack5 / Elems68K ($A9EC): Full transcendental functions; see sub-operations below
            (true, 0x1EC) => {
                let sp = cpu.read_reg(Register::A7);
                let opcode = bus.read_word(sp);
                self.handle_elems68k(opcode, sp, cpu, bus)
            }

            _ => return None,
        };

        Some(result)
    }

    /// Handle FP68K (Pack4) operations.
    ///
    /// Stack layout for two-address ops:
    ///   SP+0: opcode (2), SP+2: dst_ptr (4), SP+6: src_ptr (4) = 10 bytes
    /// Stack layout for binary-to-decimal conversion:
    ///   SP+0: opcode (2), SP+2: dst_ptr (4), SP+6: src_ptr (4),
    ///   SP+10: decform_ptr (4) = 14 bytes
    /// Stack layout for one-address ops:
    ///   SP+0: opcode (2), SP+2: dst_ptr (4) = 6 bytes
    fn handle_fp68k<C: CpuOps>(
        &mut self,
        opcode: u16,
        sp: u32,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
    ) -> Result<()> {
        // SANE opcode format:
        // Bits 14-11: operand format (0=ext, 1=dbl, 2=sgl, 3=?, 4=int16, 5=lint32, 6=comp)
        // Bits 10-0: operation code (but really only ~6 bits used)
        let op = opcode & 0x00FF; // operation (lower 8 bits seems safer)
        let fmt = (opcode >> 11) & 0x07; // operand format (bits 13-11)

        // Determine if this is a two-address or one-address operation
        // Two-address ops have: SP+0: opcode(2), SP+2: dst_ptr(4), SP+6: src_ptr(4) = 10 bytes
        // One-address ops have: SP+0: opcode(2), SP+2: dst_ptr(4) = 6 bytes
        let is_two_addr = matches!(
            op,
            0x00 | 0x02 | 0x04 | 0x06 | // add, sub, mul, div
            0x08 | 0x09 | 0x0A | 0x0C |  // cmp, decimal-to-binary, cpx, rem
            0x0E | 0x10 |                 // z2x, x2z (conversions)
            0x11 | 0x13 |                 // cpysgn, next (both change src)
            0x18 |                         // scalb (scale binary, two-address)
            0x1C // class (classify, two-address: src=ext, dst=int16)
        );
        let trace_sane_env = trace_sane_enabled();
        let trace_sane_nan = trace_sane_nan_enabled();
        // PC reflects the post-trap address (m68k step advances pc += 2
        // past the A-line word). Only read it when diagnostics need it.
        let trap_pc = if trace_sane_env || trace_sane_nan {
            cpu.read_reg(Register::PC).wrapping_sub(2)
        } else {
            0
        };
        let trace_sane = trace_sane_env && trace_sane_pc_matches(trap_pc);
        // When the trap was called via auto-pop (e.g. through a jump-table
        // trampoline), surface the original JSR-er PC too.
        let trap_caller = if trace_sane_env || trace_sane_nan {
            self.current_trap_caller
        } else {
            None
        };

        use super::extended80::Extended80;

        if op == 0x0B {
            // F{X,D,S,C,I,L}2DEC ($A9EB, opword $000B)
            // Converts the opcode-selected binary source into a decimal
            // record according to a decform record.
            // PROCEDURE Num2Dec(f: DecForm; x: extended; VAR d: Decimal);
            // Apple Numerics Manual, 2nd ed. (1988), pp. 157-158 and
            // Appendix E, Table E-14 (p. 271).
            let dst_ptr = bus.read_long(sp + 2);
            let src_ptr = bus.read_long(sp + 6);
            let decform_ptr = bus.read_long(sp + 10);
            cpu.write_reg(Register::A7, sp + 14);

            let value = f64::from(Extended80::read_format(bus, src_ptr, fmt));
            let style = bus.read_byte(decform_ptr);
            let digits = bus.read_word(decform_ptr + 2) as i16;
            write_sane_decimal(bus, dst_ptr, value, style, digits);
            return Ok(());
        }

        if is_two_addr {
            // Two-address: SP+0: opcode(2), SP+2: dst_ptr(4), SP+6: src_ptr(4)
            let dst_ptr = bus.read_long(sp + 2);
            let src_ptr = bus.read_long(sp + 6);
            cpu.write_reg(Register::A7, sp + 10);

            if op == 0x09 {
                // FOD2B / FDEC2{X,D,S,C,I,L}: convert a decimal record
                // at SRC into the opcode-selected binary format at DST.
                // Apple Numerics Manual (1988), Decimal-to-Binary
                // Conversion; MPW SANEMacs.a defines FOD2B=$0009 and
                // requires destination and source addresses on the stack.
                let negative = bus.read_byte(src_ptr) != 0;
                let exponent = bus.read_word(src_ptr + 2) as i16;
                let length = usize::from(bus.read_byte(src_ptr + 4)).min(20);
                let digits = bus.read_bytes(src_ptr + 5, length);
                let text = String::from_utf8_lossy(&digits);
                let mut value = match text.as_ref() {
                    "INF" | "Inf" | "inf" => f64::INFINITY,
                    value if value.starts_with("NAN") || value.starts_with("NaN") => f64::NAN,
                    _ => {
                        digits
                            .iter()
                            .filter(|digit| digit.is_ascii_digit())
                            .fold(0.0, |value, digit| value * 10.0 + f64::from(*digit - b'0'))
                            * libm::pow(10.0, f64::from(exponent))
                    }
                };
                if negative {
                    value = -value;
                }
                Extended80::from(value).write_format(bus, dst_ptr, fmt);
                return Ok(());
            }

            if op == 0x11 {
                // FCPYSGN: SRC takes the sign of DST. The sign is the top bit
                // in each of the formats allowed: single, double, extended.
                // Apple Numerics Manual, 2nd ed. (1988), p. 150.
                let sign = bus.read_byte(dst_ptr) & 0x80;
                let magnitude = bus.read_byte(src_ptr) & 0x7F;
                bus.write_byte(src_ptr, sign | magnitude);
                return Ok(());
            }
            if op == 0x13 {
                step_toward(bus, src_ptr, dst_ptr, fmt);
                return Ok(());
            }

            if !trace_sane && !trace_sane_nan {
                match op {
                    0x0E => {
                        // FZ2X: convert src format to extended dst. The generic
                        // path also reads the old extended dst even though this
                        // operation overwrites it.
                        Extended80::read_format(bus, src_ptr, fmt).write_to_bus(bus, dst_ptr);
                        return Ok(());
                    }
                    0x10 => {
                        // FX2Z: convert extended src to dst format. Avoid the
                        // generic path's unused dst and src-format reads.
                        self.convert_from_extended(bus, src_ptr, dst_ptr, fmt);
                        return Ok(());
                    }
                    0x18 => {
                        // FSCALB: src is an int16 scale, not a formatted float.
                        let dst_f = f64::from(Extended80::read_from_bus(bus, dst_ptr));
                        let n = bus.read_word(src_ptr) as i16;
                        Extended80::from(libm::scalbn(dst_f, n as i32)).write_to_bus(bus, dst_ptr);
                        return Ok(());
                    }
                    0x1C => {
                        // FCLASS: writes an int16 classification of src.
                        let src_ext = Extended80::read_format(bus, src_ptr, fmt);
                        bus.write_word(dst_ptr, src_ext.classify() as u16);
                        return Ok(());
                    }
                    _ => {}
                }
            }

            let src_ext = Extended80::read_format(bus, src_ptr, fmt);
            let dst_ext = Extended80::read_from_bus(bus, dst_ptr);
            let src_f = f64::from(src_ext);
            let dst_f = f64::from(dst_ext);
            if trace_sane {
                eprintln!(
                    "[SANE] FP68K pc=${:08X} caller={} opcode=0x{:04X} op=0x{:02X} fmt={} two=1 sp=${:08X} dst=${:08X} src=${:08X} dst={} src={} dst_raw={} src_raw={}",
                    trap_pc,
                    trap_caller
                        .map(|c| format!("${:08X}", c))
                        .unwrap_or_else(|| "-".to_string()),
                    opcode,
                    op,
                    fmt,
                    sp,
                    dst_ptr,
                    src_ptr,
                    dst_f,
                    src_f,
                    trace_sane_bytes(bus, dst_ptr, 10),
                    trace_sane_bytes(bus, src_ptr, if fmt == 0 { 10 } else { 8 }),
                );
            }
            // Report any non-finite SANE input load.
            if trace_sane_nan {
                let src_fmt = format!("{}", fmt);
                report_loaded_nan_if_enabled(trap_pc, trap_caller, src_ptr, &src_fmt, "src", src_f);
                report_loaded_nan_if_enabled(trap_pc, trap_caller, dst_ptr, "ext", "dst", dst_f);
            }

            // Helper for the FP68K result + NaN/inf report.
            let fp_result = |op_name: &str, r: f64| {
                if trace_sane_nan {
                    report_nan_if_enabled(trap_pc, trap_caller, op_name, dst_f, Some(src_f), r);
                }
                Some(Extended80::from(r))
            };
            let result = match op {
                0x00 => fp_result("FADD", dst_f + src_f),
                0x02 => fp_result("FSUB", dst_f - src_f),
                0x04 => fp_result("FMUL", dst_f * src_f),
                0x06 => fp_result("FDIV", dst_f / src_f),
                0x08 | 0x0A => {
                    // MC68000 FP68K comparisons return the relation for
                    // DST compared with SRC in the CCR bits.
                    let ccr = if dst_f.is_nan() || src_f.is_nan() {
                        0x02 // V: unordered
                    } else if dst_f == src_f {
                        0x04 // Z
                    } else if dst_f < src_f {
                        0x19 // X + N + C
                    } else {
                        0x00
                    };
                    cpu.set_ccr(ccr);
                    return Ok(());
                }
                0x0C => {
                    // FREM: IEEE remainder in f64
                    let rem = dst_f - (dst_f / src_f).round() * src_f;
                    Some(Extended80::from(rem))
                }
                0x0E => {
                    // FZ2X: convert src format to extended dst
                    src_ext.write_to_bus(bus, dst_ptr);
                    return Ok(());
                }
                0x10 => {
                    // FX2Z: convert extended src to dst format
                    self.convert_from_extended(bus, src_ptr, dst_ptr, fmt);
                    return Ok(());
                }
                0x18 => {
                    // FSCALB: dst = dst * 2^src (src is always int16)
                    let n = bus.read_word(src_ptr) as i16;
                    Some(Extended80::from(libm::scalbn(dst_f, n as i32)))
                }
                0x1C => {
                    // FCLASS: classify src, write int16 to dst
                    bus.write_word(dst_ptr, src_ext.classify() as u16);
                    return Ok(());
                }
                _ => None,
            };

            if let Some(r) = result {
                if trace_sane {
                    eprintln!(
                        "[SANE] FP68K result pc=${:08X} opcode=0x{:04X} dst=${:08X} result={}",
                        trap_pc,
                        opcode,
                        dst_ptr,
                        f64::from(r)
                    );
                }
                r.write_to_bus(bus, dst_ptr);
            }
        } else {
            // One-address: SP+0: opcode(2), SP+2: dst_ptr(4)
            let dst_ptr = bus.read_long(sp + 2);
            cpu.write_reg(Register::A7, sp + 6);

            let dst_ext = Extended80::read_from_bus(bus, dst_ptr);
            let dst_f = f64::from(dst_ext);
            if trace_sane {
                eprintln!(
                    "[SANE] FP68K pc=${:08X} caller={} opcode=0x{:04X} op=0x{:02X} fmt={} two=0 sp=${:08X} dst=${:08X} dst={} dst_raw={}",
                    trap_pc,
                    trap_caller
                        .map(|c| format!("${:08X}", c))
                        .unwrap_or_else(|| "-".to_string()),
                    opcode,
                    op,
                    fmt,
                    sp,
                    dst_ptr,
                    dst_f,
                    trace_sane_bytes(bus, dst_ptr, 10),
                );
            }
            // Report any non-finite SANE input load.
            if trace_sane_nan {
                report_loaded_nan_if_enabled(trap_pc, trap_caller, dst_ptr, "ext", "dst", dst_f);
            }

            // Same NaN/inf reporter for one-address FP68K ops.
            let fp1_result = |op_name: &str, r: f64| {
                if trace_sane_nan {
                    report_nan_if_enabled(trap_pc, trap_caller, op_name, dst_f, None, r);
                }
                Some(Extended80::from(r))
            };
            let result = match op {
                0x0D => fp1_result("FNEG", -dst_f),
                0x0F => fp1_result("FABS", dst_f.abs()),
                0x12 => fp1_result("FSQRT", libm::sqrt(dst_f)),
                0x14 => fp1_result("FRTI", self.round_to_integral(dst_f)),
                0x16 => fp1_result("FTTI", libm::trunc(dst_f)),
                0x1A => {
                    let result_ext = dst_ext.logb();
                    if trace_sane_nan {
                        report_nan_if_enabled(
                            trap_pc,
                            trap_caller,
                            "FLOGB",
                            dst_f,
                            None,
                            f64::from(result_ext),
                        );
                    }
                    Some(result_ext)
                }
                // Environmental control: Apple Numerics Manual, 2nd ed.
                // (1988), pp. 164-165 and Table E-21 (p. 274).
                0x01 => {
                    self.sane_environment = bus.read_word(dst_ptr);
                    return Ok(());
                } // FSETENV
                0x03 => {
                    bus.write_word(dst_ptr, self.sane_environment);
                    return Ok(());
                } // FGETENV
                0x17 => {
                    bus.write_word(dst_ptr, self.sane_environment);
                    self.sane_environment = 0;
                    return Ok(());
                } // FPROCENTRY
                0x19 => {
                    let exceptions = self.sane_environment & 0x1F00;
                    self.sane_environment = bus.read_word(dst_ptr) | exceptions;
                    return Ok(());
                } // FPROCEXIT
                0x15 => {
                    let exception = bus.read_word(dst_ptr);
                    if exception <= 4 {
                        self.sane_environment |= 0x0100 << exception;
                    }
                    return Ok(());
                } // FSETXCP
                0x1B => {
                    // The result replaces only the high byte of the index.
                    let exception = bus.read_word(dst_ptr);
                    let raised =
                        exception <= 4 && self.sane_environment & (0x0100 << exception) != 0;
                    bus.write_byte(dst_ptr, u8::from(raised));
                    return Ok(());
                } // FTESTXCP
                // Halt control: pp. 168-169 and Table E-22 (p. 274).
                0x05 => {
                    self.sane_halt_vector = bus.read_long(dst_ptr);
                    return Ok(());
                } // FSETHV
                0x07 => {
                    bus.write_long(dst_ptr, self.sane_halt_vector);
                    return Ok(());
                } // FGETHV
                _ => None,
            };

            if let Some(r) = result {
                if trace_sane {
                    eprintln!(
                        "[SANE] FP68K result pc=${:08X} opcode=0x{:04X} dst=${:08X} result={}",
                        trap_pc,
                        opcode,
                        dst_ptr,
                        f64::from(r)
                    );
                }
                r.write_to_bus(bus, dst_ptr);
            }
        }

        Ok(())
    }

    /// Round to an integral value in the current SANE rounding direction.
    /// Apple Numerics Manual, 2nd ed. (1988), pp. 52 and 163.
    fn round_to_integral(&self, value: f64) -> f64 {
        match self.sane_environment & 0x6000 {
            0x2000 => value.ceil(),
            0x4000 => value.floor(),
            0x6000 => value.trunc(),
            _ => libm::rint(value),
        }
    }

    /// FX2Z: convert the extended value at `src` to format `fmt` at `dst`.
    /// The integer formats (4 to 6) follow the current rounding direction.
    fn convert_from_extended(&self, bus: &mut MacMemoryBus, src: u32, dst: u32, fmt: u16) {
        use super::extended80::Extended80;
        let mut value = Extended80::read_from_bus(bus, src);
        if matches!(fmt, 4..=6) {
            value = Extended80::from(self.round_to_integral(f64::from(value)));
        }
        value.write_format(bus, dst, fmt);
    }

    /// Handle Elems68K (Pack5) transcendental operations.
    ///
    /// Opcode format is the same as FP68K: format bits in 13-11, operation in lower bits.
    /// When format != 0 (i.e. source is not extended), it's a two-address operation
    /// with src in the specified format and dst as extended.
    ///
    /// Two-address: SP+0: opcode(2), SP+2: dst_ptr(4), SP+6: src_ptr(4) = 10 bytes
    /// One-address: SP+0: opcode(2), SP+2: dst_ptr(4) = 6 bytes
    /// Three-address: SP+0: opcode(2), SP+2: dst_ptr(4), SP+6: periods_ptr(4),
    ///   SP+10: rate_ptr(4) = 14 bytes
    fn handle_elems68k<C: CpuOps>(
        &mut self,
        opcode: u16,
        sp: u32,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
    ) -> Result<()> {
        let op = opcode & 0x00FF;
        let fmt = (opcode >> 11) & 0x07;

        // Same trap-PC capture as in handle_fp68k.
        let trap_pc = cpu.read_reg(Register::PC).wrapping_sub(2);
        let trap_caller = self.current_trap_caller;
        let trace_sane = trace_sane_enabled() && trace_sane_pc_matches(trap_pc);
        let trace_sane_nan = trace_sane_nan_enabled();
        if trace_sane {
            eprintln!(
                "[SANE] Elems68K opcode=0x{:04X} op=0x{:02X} fmt={} SP=${:08X}",
                opcode, op, fmt, sp
            );
        }

        use super::extended80::Extended80;

        if matches!(opcode, 0xC014 | 0xC016) {
            // FCOMPOUND / FANNUITY: DST = op(SRC2 = rate, SRC = periods), all
            // extended. Apple Numerics Manual, 2nd ed. (1988), p. 174 and
            // Table E-23 (p. 275).
            let dst_ptr = bus.read_long(sp + 2);
            let periods_ptr = bus.read_long(sp + 6);
            let rate_ptr = bus.read_long(sp + 10);
            cpu.write_reg(Register::A7, sp + 14);

            let periods = f64::from(Extended80::read_from_bus(bus, periods_ptr));
            let rate = f64::from(Extended80::read_from_bus(bus, rate_ptr));
            let result = if opcode == 0xC014 {
                compound(rate, periods)
            } else {
                annuity(rate, periods)
            };
            let name = elems_op_name(opcode);
            report_nan_if_enabled(trap_pc, trap_caller, name, rate, Some(periods), result);
            Extended80::from(result).write_to_bus(bus, dst_ptr);
            return Ok(());
        }

        // The high bit marks Elems68K's two-address power forms.
        // Abuse uses opcode 0x8012; treating that as one-address leaves the
        // source pointer on the stack and corrupts the caller's return sequence.
        let is_two_addr_elem = (opcode & 0x8000) != 0;

        if is_two_addr_elem {
            let dst_ptr = bus.read_long(sp + 2);
            let src_ptr = bus.read_long(sp + 6);
            cpu.write_reg(Register::A7, sp + 10);

            let src_val = Extended80::read_format(bus, src_ptr, fmt);
            let dst_val = Extended80::read_from_bus(bus, dst_ptr);
            if trace_sane {
                eprintln!(
                    "[SANE] Elems68K pc=${:08X} caller={} opcode=0x{:04X} op={} fmt={} two=1 sp=${:08X} dst=${:08X} src=${:08X} dst={} src={} dst_raw={} src_raw={}",
                    trap_pc,
                    trap_caller
                        .map(|c| format!("${:08X}", c))
                        .unwrap_or_else(|| "-".to_string()),
                    opcode,
                    elems_op_name(opcode),
                    fmt,
                    sp,
                    dst_ptr,
                    src_ptr,
                    f64::from(dst_val),
                    f64::from(src_val),
                    trace_sane_bytes(bus, dst_ptr, 10),
                    trace_sane_bytes(bus, src_ptr, if fmt == 0 { 10 } else { 8 }),
                );
            }
            // Report any non-finite SANE input load.
            if trace_sane_nan {
                let src_fmt = format!("{}", fmt);
                report_loaded_nan_if_enabled(
                    trap_pc,
                    trap_caller,
                    src_ptr,
                    &src_fmt,
                    "src",
                    f64::from(src_val),
                );
                report_loaded_nan_if_enabled(
                    trap_pc,
                    trap_caller,
                    dst_ptr,
                    "ext",
                    "dst",
                    f64::from(dst_val),
                );
            }

            let result = match op {
                0x10 if (opcode & 0x8000) != 0 => {
                    // FXPWRI: dst^(int)src in f64. The high-bit Pack5 form
                    // is the two-address power entry; one-address 0x0010 is
                    // unrelated/unsupported here.
                    let base = f64::from(dst_val);
                    let i = f64::from(src_val) as i32;
                    let r = libm::pow(base, i as f64);
                    if trace_sane_nan {
                        report_nan_if_enabled(
                            trap_pc,
                            trap_caller,
                            "FXPWRI",
                            base,
                            Some(i as f64),
                            r,
                        );
                    }
                    Extended80::from(r)
                }
                0x12 if (opcode & 0x8000) != 0 => {
                    // FXPWRY: dst^src. The high-bit Pack5 form carries two
                    // extended operands and stores the result in dst.
                    let base = f64::from(dst_val);
                    let exponent = f64::from(src_val);
                    let r = libm::pow(base, exponent);
                    if trace_sane_nan {
                        report_nan_if_enabled(
                            trap_pc,
                            trap_caller,
                            "FXPWRY",
                            base,
                            Some(exponent),
                            r,
                        );
                    }
                    Extended80::from(r)
                }
                _ => Self::apply_elems_op(trace_sane_nan, trap_pc, trap_caller, op, src_val),
            };

            if trace_sane {
                eprintln!(
                    "[SANE] Elems68K result pc=${:08X} opcode=0x{:04X} op={} dst=${:08X} result={}",
                    trap_pc,
                    opcode,
                    elems_op_name(opcode),
                    dst_ptr,
                    f64::from(result)
                );
            }
            result.write_to_bus(bus, dst_ptr);
            return Ok(());
        }

        let dst_ptr = bus.read_long(sp + 2);
        cpu.write_reg(Register::A7, sp + 6);

        let val = Extended80::read_from_bus(bus, dst_ptr);
        if trace_sane {
            eprintln!(
                "[SANE] Elems68K pc=${:08X} caller={} opcode=0x{:04X} op={} fmt={} two=0 sp=${:08X} dst=${:08X} val={} raw={}",
                trap_pc,
                trap_caller
                    .map(|c| format!("${:08X}", c))
                    .unwrap_or_else(|| "-".to_string()),
                opcode,
                elems_op_name(opcode),
                fmt,
                sp,
                dst_ptr,
                f64::from(val),
                trace_sane_bytes(bus, dst_ptr, 10),
            );
        }
        // Report any non-finite SANE input load.
        if trace_sane_nan {
            report_loaded_nan_if_enabled(
                trap_pc,
                trap_caller,
                dst_ptr,
                "ext",
                "dst",
                f64::from(val),
            );
        }
        let result = Self::apply_elems_op(trace_sane_nan, trap_pc, trap_caller, op, val);

        if trace_sane {
            eprintln!(
                "[SANE] Elems68K result pc=${:08X} opcode=0x{:04X} op={} dst=${:08X} result={}",
                trap_pc,
                opcode,
                elems_op_name(opcode),
                dst_ptr,
                f64::from(result)
            );
        }
        result.write_to_bus(bus, dst_ptr);
        Ok(())
    }

    /// Evaluate an Elems68K operation using f64 + libm.
    /// This matches the libm-bridge's ext80_elems_op pipeline exactly:
    /// Extended80 → f64 → libm function → f64 → Extended80
    fn apply_elems_op(
        trace_sane_nan: bool,
        pc: u32,
        caller: Option<u32>,
        op: u16,
        val: super::extended80::Extended80,
    ) -> super::extended80::Extended80 {
        use super::extended80::Extended80;
        let x = f64::from(val);
        let result = match op {
            0x00 => libm::log(x),
            0x02 => libm::log2(x),
            0x04 => libm::log(1.0 + x),
            0x06 => libm::log2(1.0 + x),
            0x08 => libm::exp(x),
            0x0A => libm::exp2(x),
            0x0C => libm::exp(x) - 1.0,
            0x0E => libm::exp2(x) - 1.0,
            0x18 => libm::sin(x),
            0x1A => libm::cos(x),
            0x1C => libm::tan(x),
            0x1E => libm::atan(x),
            // FRANDX: the next value in the sequence for the seed x.
            // Apple Numerics Manual, 2nd ed. (1988), p. 67.
            0x20 => libm::fmod(16_807.0 * x, 2_147_483_647.0),
            _ => return val,
        };
        // Warn when result is NaN/inf via the shared reporter.
        if trace_sane_nan {
            report_nan_if_enabled(pc, caller, sane_op_name(op), x, None, result);
        }
        Extended80::from(result)
    }

    /// Read a floating-point value from guest memory in the specified SANE format.
    /// Format: 0=extended(10), 1=double(8), 2=single(4), 4=integer(2), 5=longint(4), 6=comp(8)
    /// Kept as infrastructure for future SANE op coverage.
    #[allow(dead_code)]
    fn read_fp_value(&self, bus: &MacMemoryBus, addr: u32, fmt: u16) -> f64 {
        match fmt {
            0 => self.read_fp_extended(bus, addr),
            1 => self.read_fp_double(bus, addr),
            2 => self.read_fp_single(bus, addr),
            4 => bus.read_word(addr) as i16 as f64,
            5 => bus.read_long(addr) as i32 as f64,
            6 => self.read_fp_comp(bus, addr),
            _ => {
                eprintln!("[SANE] Unknown format {} at ${:08X}", fmt, addr);
                0.0
            }
        }
    }

    /// Write a floating-point value to guest memory in the specified SANE format.
    /// Kept as infrastructure (paired with read_fp_value).
    #[allow(dead_code)]
    fn write_fp_value(&self, bus: &mut MacMemoryBus, addr: u32, fmt: u16, val: f64) {
        match fmt {
            0 => self.write_fp_extended(bus, addr, val),
            1 => self.write_fp_double(bus, addr, val),
            2 => self.write_fp_single(bus, addr, val),
            4 => bus.write_word(addr, (val as i16) as u16),
            5 => bus.write_long(addr, (val as i32) as u32),
            6 => self.write_fp_comp(bus, addr, val),
            _ => eprintln!("[SANE] Cannot write unknown format {}", fmt),
        }
    }

    /// Read 80-bit extended precision from guest memory (big-endian Motorola format).
    ///
    /// Format: sign(1) + exponent(15) + integer_bit(1) + fraction(63) = 80 bits = 10 bytes
    fn read_fp_extended(&self, bus: &MacMemoryBus, addr: u32) -> f64 {
        // Read 10 bytes in big-endian order
        let w0 = bus.read_word(addr);
        let w1 = bus.read_word(addr + 2);
        let w2 = bus.read_word(addr + 4);
        let w3 = bus.read_word(addr + 6);
        let w4 = bus.read_word(addr + 8);

        let sign = (w0 >> 15) & 1;
        let exponent = w0 & 0x7FFF;
        let significand: u64 =
            ((w1 as u64) << 48) | ((w2 as u64) << 32) | ((w3 as u64) << 16) | (w4 as u64);

        // Handle special cases
        if exponent == 0 && significand == 0 {
            return if sign == 1 { -0.0 } else { 0.0 };
        }
        if exponent == 0x7FFF {
            if significand == 0 {
                return if sign == 1 {
                    f64::NEG_INFINITY
                } else {
                    f64::INFINITY
                };
            }
            return f64::NAN;
        }

        // Convert: value = (-1)^sign * 2^(exponent - 16383) * significand/2^63
        // The integer bit is explicit in extended format (bit 63 of significand)
        let exp = exponent as i32 - 16383;
        let frac = significand as f64 / (1u64 << 63) as f64;
        let val = frac * (2.0f64).powi(exp);

        if sign == 1 {
            -val
        } else {
            val
        }
    }

    /// Write f64 as 80-bit extended precision to guest memory (big-endian Motorola format).
    fn write_fp_extended(&self, bus: &mut MacMemoryBus, addr: u32, val: f64) {
        if val.is_nan() {
            // NaN
            bus.write_word(addr, 0x7FFF);
            bus.write_word(addr + 2, 0xFFFF);
            bus.write_word(addr + 4, 0xFFFF);
            bus.write_word(addr + 6, 0xFFFF);
            bus.write_word(addr + 8, 0xFFFF);
            return;
        }
        if val.is_infinite() {
            let sign_bit = if val < 0.0 { 0x8000u16 } else { 0u16 };
            bus.write_word(addr, sign_bit | 0x7FFF);
            bus.write_word(addr + 2, 0x0000);
            bus.write_word(addr + 4, 0x0000);
            bus.write_word(addr + 6, 0x0000);
            bus.write_word(addr + 8, 0x0000);
            return;
        }
        if val == 0.0 {
            let sign_bit = if val.is_sign_negative() {
                0x8000u16
            } else {
                0u16
            };
            bus.write_word(addr, sign_bit);
            bus.write_word(addr + 2, 0);
            bus.write_word(addr + 4, 0);
            bus.write_word(addr + 6, 0);
            bus.write_word(addr + 8, 0);
            return;
        }

        let sign = if val < 0.0 { 1u16 } else { 0u16 };
        let abs_val = val.abs();

        // Decompose: abs_val = frac * 2^exp where 1.0 <= frac < 2.0
        // frexp returns (frac, exp) where 0.5 <= frac < 1.0, so adjust
        let bits = abs_val.to_bits();
        let ieee_exp = ((bits >> 52) & 0x7FF) as i32;
        let ieee_frac = bits & 0x000FFFFFFFFFFFFF;

        if ieee_exp == 0 {
            // Subnormal double - just write zero for simplicity
            bus.write_word(addr, sign << 15);
            bus.write_word(addr + 2, 0);
            bus.write_word(addr + 4, 0);
            bus.write_word(addr + 6, 0);
            bus.write_word(addr + 8, 0);
            return;
        }

        // IEEE 754 double: 1.fraction * 2^(ieee_exp - 1023)
        // Extended:         integer.fraction * 2^(ext_exp - 16383)
        let ext_exp = (ieee_exp - 1023 + 16383) as u16;

        // Build 64-bit significand with explicit integer bit
        // Double has 52 fraction bits, extended has 63 fraction bits
        let significand: u64 = (1u64 << 63) | (ieee_frac << 11);

        let w0 = (sign << 15) | ext_exp;
        let w1 = (significand >> 48) as u16;
        let w2 = (significand >> 32) as u16;
        let w3 = (significand >> 16) as u16;
        let w4 = significand as u16;

        bus.write_word(addr, w0);
        bus.write_word(addr + 2, w1);
        bus.write_word(addr + 4, w2);
        bus.write_word(addr + 6, w3);
        bus.write_word(addr + 8, w4);
    }

    /// Read IEEE 754 double (64-bit) from guest memory (big-endian).
    fn read_fp_double(&self, bus: &MacMemoryBus, addr: u32) -> f64 {
        let hi = bus.read_long(addr) as u64;
        let lo = bus.read_long(addr + 4) as u64;
        f64::from_bits((hi << 32) | lo)
    }

    /// Write IEEE 754 double (64-bit) to guest memory (big-endian).
    fn write_fp_double(&self, bus: &mut MacMemoryBus, addr: u32, val: f64) {
        let bits = val.to_bits();
        bus.write_long(addr, (bits >> 32) as u32);
        bus.write_long(addr + 4, bits as u32);
    }

    /// Read IEEE 754 single (32-bit) from guest memory (big-endian).
    fn read_fp_single(&self, bus: &MacMemoryBus, addr: u32) -> f64 {
        let bits = bus.read_long(addr);
        f32::from_bits(bits) as f64
    }

    /// Write IEEE 754 single (32-bit) to guest memory (big-endian).
    fn write_fp_single(&self, bus: &mut MacMemoryBus, addr: u32, val: f64) {
        let bits = (val as f32).to_bits();
        bus.write_long(addr, bits);
    }

    /// Read SANE Comp (64-bit signed integer) from guest memory.
    fn read_fp_comp(&self, bus: &MacMemoryBus, addr: u32) -> f64 {
        let hi = bus.read_long(addr) as u64;
        let lo = bus.read_long(addr + 4) as u64;
        let val = ((hi << 32) | lo) as i64;
        val as f64
    }

    /// Write SANE Comp (64-bit signed integer) to guest memory.
    fn write_fp_comp(&self, bus: &mut MacMemoryBus, addr: u32, val: f64) {
        let ival = val as i64;
        bus.write_long(addr, (ival >> 32) as u32);
        bus.write_long(addr + 4, ival as u32);
    }
}

#[cfg(test)]
mod tests {
    use super::super::extended80::Extended80;
    use super::super::test_helpers::{setup, MockCpu, TEST_SP};
    use super::super::TrapDispatcher;
    use crate::cpu::{CpuOps, Register};
    use crate::memory::{MacMemoryBus, MemoryBus};

    const DST_ADDR: u32 = 0x300000;
    const SRC_ADDR: u32 = 0x300100;
    const DECFORM_ADDR: u32 = 0x300200;
    const NON_STACK_REGS: [Register; 15] = [
        Register::D0,
        Register::D1,
        Register::D2,
        Register::D3,
        Register::D4,
        Register::D5,
        Register::D6,
        Register::D7,
        Register::A0,
        Register::A1,
        Register::A2,
        Register::A3,
        Register::A4,
        Register::A5,
        Register::A6,
    ];

    fn seed_non_stack_registers(cpu: &mut MockCpu) -> Vec<(Register, u32)> {
        NON_STACK_REGS
            .iter()
            .enumerate()
            .map(|(idx, reg)| {
                let value = 0x1111_0000u32.wrapping_add((idx as u32) * 0x101);
                cpu.write_reg(*reg, value);
                (*reg, value)
            })
            .collect()
    }

    fn assert_non_stack_registers_unchanged(cpu: &MockCpu, expected: &[(Register, u32)]) {
        for (reg, value) in expected {
            assert_eq!(
                cpu.read_reg(*reg),
                *value,
                "register {:?} changed across SANE call",
                reg
            );
        }
    }

    /// Helper: set up a two-address FP68K operation on the stack and dispatch it.
    /// Stack layout: SP+0: opcode(2), SP+2: dst_ptr(4), SP+6: src_ptr(4)
    fn run_fp68k_two_addr(
        opcode: u16,
        dst_val: f64,
        src_val: f64,
    ) -> (f64, u32, crate::trap::test_helpers::MockCpu) {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, DST_ADDR, dst_val);
        disp.write_fp_extended(&mut bus, SRC_ADDR, src_val);

        bus.write_word(sp, opcode);
        bus.write_long(sp + 2, DST_ADDR);
        bus.write_long(sp + 6, SRC_ADDR);

        disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

        let result = disp.read_fp_extended(&bus, DST_ADDR);
        let new_sp = cpu.read_reg(Register::A7);
        (result, new_sp, cpu)
    }

    /// Helper: set up a one-address FP68K operation on the stack and dispatch it.
    /// Stack layout: SP+0: opcode(2), SP+2: dst_ptr(4)
    fn run_fp68k_one_addr(opcode: u16, dst_val: f64) -> (f64, u32) {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, DST_ADDR, dst_val);

        bus.write_word(sp, opcode);
        bus.write_long(sp + 2, DST_ADDR);

        disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

        let result = disp.read_fp_extended(&bus, DST_ADDR);
        let new_sp = cpu.read_reg(Register::A7);
        (result, new_sp)
    }

    /// Helper: set up a one-address Elems68K operation and dispatch it.
    fn run_elems_one_addr(opcode: u16, dst_val: f64) -> (f64, u32) {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, DST_ADDR, dst_val);

        bus.write_word(sp, opcode);
        bus.write_long(sp + 2, DST_ADDR);

        disp.dispatch_sane(true, 0x1EC, &mut cpu, &mut bus);

        let result = disp.read_fp_extended(&bus, DST_ADDR);
        let new_sp = cpu.read_reg(Register::A7);
        (result, new_sp)
    }

    // -----------------------------------------------------------------------
    // FP68K (Pack4, trap 0x1EB) tests
    // -----------------------------------------------------------------------

    #[test]
    fn pack4_and_pack5_complete_through_full_dispatch() {
        // Full dispatch routes Pack4 and Pack5 straight to the SANE adapter;
        // the adapter-registry check in `dispatch_inner` confirms it is the
        // declared one, and the results match the direct calls.
        let (mut disp, mut cpu, mut bus) = setup();
        disp.write_fp_extended(&mut bus, DST_ADDR, 3.0);
        disp.write_fp_extended(&mut bus, SRC_ADDR, 2.0);
        bus.write_word(TEST_SP, 0x0000); // FADD
        bus.write_long(TEST_SP + 2, DST_ADDR);
        bus.write_long(TEST_SP + 6, SRC_ADDR);
        assert!(disp.dispatch(0xA9EB, &mut cpu, &mut bus).is_ok());
        assert_eq!(disp.read_fp_extended(&bus, DST_ADDR), 5.0);
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 10);

        cpu.write_reg(Register::A7, TEST_SP);
        disp.write_fp_extended(&mut bus, DST_ADDR, 0.0);
        bus.write_word(TEST_SP, 0x0008); // FEXPX (e^x)
        bus.write_long(TEST_SP + 2, DST_ADDR);
        assert!(disp.dispatch(0xA9EC, &mut cpu, &mut bus).is_ok());
        assert_eq!(disp.read_fp_extended(&bus, DST_ADDR), 1.0);
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 6);
    }

    #[test]
    fn test_fadd() {
        let (result, new_sp, _) = run_fp68k_two_addr(0x0000, 3.0, 2.0);
        assert!((result - 5.0).abs() < 1e-10, "expected 5.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 10);
    }

    #[test]
    fn pack4_two_address_call_consumes_opword_and_two_pointers() {
        // IM:II (1985) p. II-406: _FP68K/_Pack4 macros push a 2-byte opword.
        // Two-address calls in this runtime then consume dst/src pointers.
        let (result, new_sp, _) = run_fp68k_two_addr(0x0000, 3.0, 2.0);
        assert!((result - 5.0).abs() < 1e-10, "expected 5.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 10);
    }

    #[test]
    fn pack4_non_remainder_ops_preserve_non_stack_registers() {
        // IM:II (1985) p. II-406 notes Pack4 preserves MC68000 registers
        // across calls (with remainder op as a documented exception).
        let (mut disp, mut cpu, mut bus) = setup();
        let saved = seed_non_stack_registers(&mut cpu);
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, DST_ADDR, 3.0);
        disp.write_fp_extended(&mut bus, SRC_ADDR, 2.0);
        bus.write_word(sp, 0x0000); // FADD
        bus.write_long(sp + 2, DST_ADDR);
        bus.write_long(sp + 6, SRC_ADDR);

        disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

        assert_non_stack_registers_unchanged(&cpu, &saved);
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 10);
    }

    #[test]
    fn test_fsub() {
        let (result, new_sp, _) = run_fp68k_two_addr(0x0002, 5.0, 3.0);
        assert!((result - 2.0).abs() < 1e-10, "expected 2.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 10);
    }

    #[test]
    fn test_fmul() {
        let (result, new_sp, _) = run_fp68k_two_addr(0x0004, 3.0, 4.0);
        assert!(
            (result - 12.0).abs() < 1e-10,
            "expected 12.0, got {}",
            result
        );
        assert_eq!(new_sp, TEST_SP + 10);
    }

    #[test]
    fn test_fdiv() {
        let (result, new_sp, _) = run_fp68k_two_addr(0x0006, 10.0, 4.0);
        assert!((result - 2.5).abs() < 1e-10, "expected 2.5, got {}", result);
        assert_eq!(new_sp, TEST_SP + 10);
    }

    #[test]
    fn test_fdiv_by_zero() {
        let (result, new_sp, _) = run_fp68k_two_addr(0x0006, 1.0, 0.0);
        assert!(result.is_infinite(), "expected infinity, got {}", result);
        assert!(result > 0.0, "expected positive infinity");
        assert_eq!(new_sp, TEST_SP + 10);
    }

    #[test]
    fn fp68k_decimal_to_binary_converts_record_and_consumes_two_addresses() {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        // Apple Numerics Manual (1988), Decimal-to-Binary Conversion:
        // decimal = (-1)^sgn × integer(sig.text) × 10^exp.
        bus.write_byte(SRC_ADDR, 1); // negative
        bus.write_byte(SRC_ADDR + 1, 0);
        bus.write_word(SRC_ADDR + 2, (-1i16) as u16);
        bus.write_byte(SRC_ADDR + 4, 2);
        bus.write_bytes(SRC_ADDR + 5, b"12");
        bus.write_byte(SRC_ADDR + 25, 0);
        disp.write_fp_extended(&mut bus, DST_ADDR, 0.0);

        // FOD2B ($0009): destination binary pointer is on top, followed
        // by the source decimal pointer.
        bus.write_word(sp, 0x0009);
        bus.write_long(sp + 2, DST_ADDR);
        bus.write_long(sp + 6, SRC_ADDR);

        disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

        let result = disp.read_fp_extended(&bus, DST_ADDR);
        assert!((result + 1.2).abs() < 1e-10, "expected -1.2, got {result}");
        assert_eq!(cpu.read_reg(Register::A7), sp + 10);
    }

    #[test]
    fn pack4_binary_to_decimal_consumes_three_addresses_and_writes_fixed_record() {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, SRC_ADDR, 3.321_428_571_428_571_6);
        bus.write_bytes(DST_ADDR, &[0xCC; 26]);
        bus.write_byte(DECFORM_ADDR, 1); // FixedDecimal
        bus.write_byte(DECFORM_ADDR + 1, 0);
        bus.write_word(DECFORM_ADDR + 2, 2); // two digits right of decimal

        // Apple Numerics Manual, 2nd ed., pp. 157-158: push SRC2
        // (decform), SRC, then DST. The opword makes a 14-byte frame.
        bus.write_word(sp, 0x000B); // FX2DEC
        bus.write_long(sp + 2, DST_ADDR);
        bus.write_long(sp + 6, SRC_ADDR);
        bus.write_long(sp + 10, DECFORM_ADDR);

        disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

        assert_eq!(cpu.read_reg(Register::A7), sp + 14);
        assert_eq!(bus.read_byte(DST_ADDR), 0);
        assert_eq!(bus.read_byte(DST_ADDR + 1), 0);
        assert_eq!(bus.read_word(DST_ADDR + 2) as i16, -2);
        assert_eq!(bus.read_byte(DST_ADDR + 4), 3);
        assert_eq!(bus.read_bytes(DST_ADDR + 5, 3), b"332");
        assert_eq!(bus.read_byte(DST_ADDR + 25), 0);
    }

    #[test]
    fn test_fcmp_equal() {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, DST_ADDR, 5.0);
        disp.write_fp_extended(&mut bus, SRC_ADDR, 5.0);

        bus.write_word(sp, 0x0008); // FCMP opcode
        bus.write_long(sp + 2, DST_ADDR);
        bus.write_long(sp + 6, SRC_ADDR);

        disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

        assert_eq!(
            cpu.ccr, 0x04,
            "expected Z flag (0x04), got 0x{:02X}",
            cpu.ccr
        );
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 10);
    }

    #[test]
    fn test_fcmp_destination_less_than_source() {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, DST_ADDR, 3.0);
        disp.write_fp_extended(&mut bus, SRC_ADDR, 5.0);

        bus.write_word(sp, 0x0008);
        bus.write_long(sp + 2, DST_ADDR);
        bus.write_long(sp + 6, SRC_ADDR);

        disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

        assert_eq!(
            cpu.ccr, 0x19,
            "expected X+N+C flags (0x19), got 0x{:02X}",
            cpu.ccr
        );
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 10);
    }

    #[test]
    fn test_fcmp_destination_greater_than_source() {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, DST_ADDR, 7.0);
        disp.write_fp_extended(&mut bus, SRC_ADDR, 5.0);

        bus.write_word(sp, 0x0008);
        bus.write_long(sp + 2, DST_ADDR);
        bus.write_long(sp + 6, SRC_ADDR);

        disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

        assert_eq!(
            cpu.ccr, 0x00,
            "expected no flags (0x00), got 0x{:02X}",
            cpu.ccr
        );
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 10);
    }

    #[test]
    fn test_frem() {
        let (result, new_sp, _) = run_fp68k_two_addr(0x000C, 7.0, 3.0);
        assert!((result - 1.0).abs() < 1e-10, "expected 1.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 10);
    }

    #[test]
    fn test_fneg() {
        let (result, new_sp) = run_fp68k_one_addr(0x000D, 3.0);
        assert!(
            (result - (-3.0)).abs() < 1e-10,
            "expected -3.0, got {}",
            result
        );
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fabs() {
        let (result, new_sp) = run_fp68k_one_addr(0x000F, -5.0);
        assert!((result - 5.0).abs() < 1e-10, "expected 5.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fsqrt() {
        let (result, new_sp) = run_fp68k_one_addr(0x0012, 9.0);
        assert!((result - 3.0).abs() < 1e-10, "expected 3.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_frti() {
        let (result, new_sp) = run_fp68k_one_addr(0x0014, 3.7);
        assert!((result - 4.0).abs() < 1e-10, "expected 4.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_ftti() {
        let (result, new_sp) = run_fp68k_one_addr(0x0016, 3.7);
        assert!((result - 3.0).abs() < 1e-10, "expected 3.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_flogb() {
        // PowerPC Numerics (1994), pp. 10-27 to 10-28: denormals are
        // normalized first; zero, infinity and NaN retain floating results.
        let test_cases = [
            (Extended80::from(8.0), Some(Extended80::from(3.0))),
            (
                Extended80 {
                    sign: false,
                    exponent: 0,
                    significand: 1,
                },
                Some(Extended80::from(-16445.0)),
            ),
            (Extended80::ZERO, Some(Extended80::NEG_INFINITY)),
            (Extended80::NEG_ZERO, Some(Extended80::NEG_INFINITY)),
            (Extended80::INFINITY, Some(Extended80::INFINITY)),
            (Extended80::NEG_INFINITY, Some(Extended80::INFINITY)),
            (Extended80::NAN, None),
        ];

        for (input, expected) in test_cases {
            let (mut disp, mut cpu, mut bus) = setup();
            let saved = seed_non_stack_registers(&mut cpu);
            let sp = TEST_SP;

            input.write_to_bus(&mut bus, DST_ADDR);
            bus.write_long(DST_ADDR + 10, 0x5A5A_A5A5);

            bus.write_word(sp, 0x001A); // FLOGB opcode
            bus.write_long(sp + 2, DST_ADDR);
            bus.write_long(sp + 6, 0xCAFE_BEEF);

            disp.dispatch_sane(true, 0x1EB, &mut cpu, &mut bus);

            assert_eq!(cpu.read_reg(Register::A7), sp + 6);
            assert_eq!(bus.read_long(sp + 6), 0xCAFE_BEEF);
            assert_eq!(bus.read_long(DST_ADDR + 10), 0x5A5A_A5A5);
            assert_non_stack_registers_unchanged(&cpu, &saved);

            let result = Extended80::read_from_bus(&bus, DST_ADDR);
            match expected {
                Some(expected) => assert_eq!(result, expected, "input: {input:?}"),
                None => assert!(result.is_nan(), "input: {input:?}, result: {result:?}"),
            }
        }
    }

    fn call_fp68k(
        opcode: u16,
        disp: &mut TrapDispatcher,
        cpu: &mut MockCpu,
        bus: &mut MacMemoryBus,
        operands: &[u32],
    ) {
        call_sane(0x1EB, opcode, disp, cpu, bus, operands);
    }

    fn call_sane(
        trap: u16,
        opcode: u16,
        disp: &mut TrapDispatcher,
        cpu: &mut MockCpu,
        bus: &mut MacMemoryBus,
        operands: &[u32],
    ) {
        cpu.write_reg(Register::A7, TEST_SP);
        bus.write_word(TEST_SP, opcode);
        for (index, operand) in operands.iter().enumerate() {
            bus.write_long(TEST_SP + 2 + 4 * index as u32, *operand);
        }
        disp.dispatch_sane(true, trap, cpu, bus);
        assert_eq!(
            cpu.read_reg(Register::A7),
            TEST_SP + 2 + 4 * operands.len() as u32
        );
    }

    #[test]
    fn pack4_environment_calls_set_get_save_and_restore_the_word() {
        let (mut disp, mut cpu, mut bus) = setup();
        let env = |disp: &mut TrapDispatcher, cpu: &mut MockCpu, bus: &mut MacMemoryBus| {
            call_fp68k(0x0003, disp, cpu, bus, &[SRC_ADDR]);
            bus.read_word(SRC_ADDR)
        };
        assert_eq!(env(&mut disp, &mut cpu, &mut bus), 0);

        bus.write_word(DST_ADDR, 0x2010);
        call_fp68k(0x0001, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
        assert_eq!(bus.read_word(DST_ADDR), 0x2010, "FSETENV only reads");
        assert_eq!(env(&mut disp, &mut cpu, &mut bus), 0x2010);

        bus.write_word(DST_ADDR, 0xFFFF);
        call_fp68k(0x0017, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
        assert_eq!(bus.read_word(DST_ADDR), 0x2010, "FPROCENTRY saves the word");
        assert_eq!(env(&mut disp, &mut cpu, &mut bus), 0);

        // FPROCEXIT keeps exception flags raised since the entry.
        disp.sane_environment = 0x4100;
        call_fp68k(0x0019, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
        assert_eq!(env(&mut disp, &mut cpu, &mut bus), 0x2110);
    }

    #[test]
    fn pack4_exception_calls_set_and_test_one_flag() {
        let (mut disp, mut cpu, mut bus) = setup();
        disp.sane_environment = 0x601F;
        for index in 0..5u16 {
            let flag = 0x0100 << index;
            let test = |disp: &mut TrapDispatcher, cpu: &mut MockCpu, bus: &mut MacMemoryBus| {
                bus.write_long(DST_ADDR, u32::from(index) << 16 | 0xA5A5);
                call_fp68k(0x001B, disp, cpu, bus, &[DST_ADDR]);
                bus.read_long(DST_ADDR)
            };
            let clear = u32::from(index) << 16 | 0xA5A5;
            assert_eq!(test(&mut disp, &mut cpu, &mut bus), clear);

            bus.write_long(SRC_ADDR, clear);
            call_fp68k(0x0015, &mut disp, &mut cpu, &mut bus, &[SRC_ADDR]);
            assert_eq!(bus.read_long(SRC_ADDR), clear, "FSETXCP only reads");
            assert_eq!(disp.sane_environment, 0x601F | flag);
            assert_eq!(test(&mut disp, &mut cpu, &mut bus), 0x0100_0000 | clear);
            disp.sane_environment = 0x601F;
        }

        // Only indexes 0 to 4 name an exception.
        disp.sane_environment = 0x7F1F;
        for index in [5, 16, 0xFFFF] {
            bus.write_word(DST_ADDR, index);
            call_fp68k(0x0015, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
            assert_eq!(disp.sane_environment, 0x7F1F);
            call_fp68k(0x001B, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
            assert_eq!(bus.read_word(DST_ADDR), index & 0x00FF);
        }
    }

    #[test]
    fn pack4_halt_vector_calls_store_and_return_the_vector() {
        let (mut disp, mut cpu, mut bus) = setup();
        bus.write_long(DST_ADDR, 0x0012_3456);
        call_fp68k(0x0005, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
        assert_eq!(bus.read_long(DST_ADDR), 0x0012_3456, "FSETHV only reads");

        bus.write_bytes(SRC_ADDR, &[0xA5; 12]);
        call_fp68k(0x0007, &mut disp, &mut cpu, &mut bus, &[SRC_ADDR + 4]);
        assert_eq!(bus.read_long(SRC_ADDR), 0xA5A5_A5A5);
        assert_eq!(bus.read_long(SRC_ADDR + 4), 0x0012_3456);
        assert_eq!(bus.read_long(SRC_ADDR + 8), 0xA5A5_A5A5);
        assert_eq!(disp.sane_environment, 0);
    }

    #[test]
    fn pack4_copysign_changes_only_the_source_sign() {
        let (mut disp, mut cpu, mut bus) = setup();
        // The leading words of zero, one, infinity and a signaling NaN.
        let leading = [
            0x0000, 0x3F80, 0x3FF0, 0x3FFF, 0x7F80, 0x7FF0, 0x7FFF, 0x7FA0,
        ];
        for source in leading.into_iter().flat_map(|word| [word, word | 0x8000]) {
            for destination in [0x0000, 0x8000, 0x3FFF, 0xBFFF, 0x7FFF, 0xFFFF] {
                bus.write_bytes(SRC_ADDR, &[0x5A; 12]);
                bus.write_bytes(DST_ADDR, &[0xA5; 12]);
                bus.write_word(SRC_ADDR, source);
                bus.write_word(DST_ADDR, destination);
                let operands = [DST_ADDR, SRC_ADDR];
                call_fp68k(0x0011, &mut disp, &mut cpu, &mut bus, &operands);
                let expected = source & 0x7FFF | destination & 0x8000;
                assert_eq!(bus.read_word(SRC_ADDR), expected);
                assert_eq!(bus.read_bytes(SRC_ADDR + 2, 10), [0x5A; 10]);
                assert_eq!(bus.read_word(DST_ADDR), destination);
                assert_eq!(bus.read_bytes(DST_ADDR + 2, 10), [0xA5; 10]);
            }
        }
    }

    /// FNEXT on left-aligned operand bytes. Checks that the direction operand
    /// and the bytes after the source are unchanged.
    fn run_fnext(opcode: u16, size: usize, source: u128, direction: u128) -> u128 {
        let (mut disp, mut cpu, mut bus) = setup();
        let mut source_bytes = [0xA5; 16];
        source_bytes[..size].copy_from_slice(&source.to_be_bytes()[16 - size..]);
        let mut direction_bytes = [0x5A; 16];
        direction_bytes[..size].copy_from_slice(&direction.to_be_bytes()[16 - size..]);
        bus.write_bytes(SRC_ADDR, &source_bytes);
        bus.write_bytes(DST_ADDR, &direction_bytes);
        let operands = [DST_ADDR, SRC_ADDR];
        call_fp68k(opcode, &mut disp, &mut cpu, &mut bus, &operands);
        assert_eq!(bus.read_bytes(DST_ADDR, 16), direction_bytes);
        let result = bus.read_bytes(SRC_ADDR, 16);
        assert_eq!(result[size..], source_bytes[size..]);
        result[..size]
            .iter()
            .fold(0, |bits, byte| bits << 8 | u128::from(*byte))
    }

    #[test]
    fn pack4_nextafter_steps_the_source_in_its_own_format() {
        let single = |x: f32, y: f32| {
            let bits = run_fnext(0x1013, 4, x.to_bits().into(), y.to_bits().into());
            bits as u32
        };
        let double = |x: f64, y: f64| {
            let bits = run_fnext(0x0813, 8, x.to_bits().into(), y.to_bits().into());
            bits as u64
        };
        assert_eq!(single(1.0, 2.0), 0x3F80_0001);
        assert_eq!(single(1.0, -2.0), 0x3F7F_FFFF);
        assert_eq!(single(-1.0, -2.0), 0xBF80_0001);
        assert_eq!(single(-1.0, 2.0), 0xBF7F_FFFF);
        assert_eq!(single(0.0, -1.0), 0x8000_0001);
        assert_eq!(single(-0.0, 1.0), 0x0000_0001);
        assert_eq!(single(-0.0, 0.0), 0x8000_0000);
        assert_eq!(single(f32::from_bits(1), -1.0), 0);
        assert_eq!(single(f32::MAX, f32::INFINITY), 0x7F80_0000);
        assert_eq!(single(f32::INFINITY, 0.0), f32::MAX.to_bits());
        assert_eq!(single(f32::INFINITY, f32::INFINITY), 0x7F80_0000);

        assert_eq!(double(1.0, 2.0), 0x3FF0_0000_0000_0001);
        assert_eq!(double(1.0, f64::NEG_INFINITY), 0x3FEF_FFFF_FFFF_FFFF);
        assert_eq!(double(0.0, -1.0), 0x8000_0000_0000_0001);
        assert_eq!(double(f64::MIN_POSITIVE, 0.0), 0x000F_FFFF_FFFF_FFFF);
        assert_eq!(double(f64::MIN, f64::NEG_INFINITY), 0xFFF0_0000_0000_0000);
        assert_eq!(double(3.0, 3.0), 3.0f64.to_bits());

        // A NaN operand is the result, made quiet if it was signaling.
        assert_eq!(run_fnext(0x1013, 4, 0x7F80_2600, 0), 0x7FC0_2600);
        assert_eq!(run_fnext(0x1013, 4, 0, 0xFFC0_2600), 0xFFC0_2600);
        let signaling = 0x7FF0_04C0_0000_0000;
        assert_eq!(run_fnext(0x0813, 8, 0, signaling), 0x7FF8_04C0_0000_0000);
    }

    #[test]
    fn pack4_nextafter_steps_extended_values() {
        const ONE: u64 = 1 << 63;
        for (source, direction, expected) in [
            ((0x3FFF, ONE), (0x4000, ONE), (0x3FFF, ONE + 1)),
            ((0x3FFF, ONE), (0x0000, 0), (0x3FFE, u64::MAX)),
            ((0xBFFF, ONE), (0xC000, ONE), (0xBFFF, ONE + 1)),
            ((0x3FFF, u64::MAX), (0x7FFF, 0), (0x4000, ONE)),
            // Zero and the denormalized range.
            ((0x0000, 0), (0x3FFF, ONE), (0x0000, 1)),
            ((0x0000, 0), (0xBFFF, ONE), (0x8000, 1)),
            ((0x8000, 0), (0x0000, 0), (0x8000, 0)),
            ((0x8000, 1), (0x3FFF, ONE), (0x8000, 0)),
            ((0x0000, ONE - 1), (0x3FFF, ONE), (0x0000, ONE)),
            ((0x0000, u64::MAX), (0x3FFF, ONE), (0x0001, ONE)),
            ((0x0001, ONE), (0x0000, 0), (0x0000, u64::MAX)),
            // The largest finite value and infinity.
            ((0x7FFE, u64::MAX), (0x7FFF, 0), (0x7FFF, 0)),
            ((0x7FFF, 0), (0x0000, 0), (0x7FFE, u64::MAX)),
            ((0xFFFF, ONE), (0x0000, 0), (0xFFFE, u64::MAX)),
            ((0x7FFF, ONE), (0x7FFF, 0), (0x7FFF, ONE)),
            // 1.0 without the integer bit set.
            ((0x4000, ONE >> 1), (0x4000, ONE), (0x3FFF, ONE + 1)),
            ((0x4000, ONE >> 1), (0x3FFF, ONE), (0x4000, ONE >> 1)),
            // NaNs.
            (
                (0x7FFF, 0xC026 << 48),
                (0x3FFF, ONE),
                (0x7FFF, 0xC026 << 48),
            ),
            (
                (0x3FFF, ONE),
                (0xFFFF, 0x8026 << 48),
                (0xFFFF, 0xC026 << 48),
            ),
        ] {
            let bits =
                |(head, significand): (u16, u64)| u128::from(head) << 64 | u128::from(significand);
            let result = run_fnext(0x0013, 10, bits(source), bits(direction));
            assert_eq!(result, bits(expected), "{source:X?} toward {direction:X?}");
        }
    }

    #[test]
    fn pack4_integral_rounding_follows_the_environment() {
        let values = [2.5, 3.5, -2.5, 0.000_001, -0.000_001];
        for (environment, expected) in [
            (0x0000, [2.0, 4.0, -2.0, 0.0, 0.0]),
            (0x2000, [3.0, 4.0, -2.0, 1.0, 0.0]),
            (0x4000, [2.0, 3.0, -3.0, 0.0, -1.0]),
            (0x6000, [2.0, 3.0, -2.0, 0.0, 0.0]),
        ] {
            let (mut disp, mut cpu, mut bus) = setup();
            bus.write_word(DST_ADDR, environment);
            call_fp68k(0x0001, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
            for (value, expected) in values.into_iter().zip(expected) {
                disp.write_fp_extended(&mut bus, DST_ADDR, value);
                call_fp68k(0x0014, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
                assert_eq!(disp.read_fp_extended(&bus, DST_ADDR), expected);

                // FTINTX truncates in every rounding direction.
                disp.write_fp_extended(&mut bus, DST_ADDR, value);
                call_fp68k(0x0016, &mut disp, &mut cpu, &mut bus, &[DST_ADDR]);
                assert_eq!(disp.read_fp_extended(&bus, DST_ADDR), value.trunc());

                disp.write_fp_extended(&mut bus, SRC_ADDR, value);
                let operands = [DST_ADDR, SRC_ADDR];
                call_fp68k(0x2010, &mut disp, &mut cpu, &mut bus, &operands);
                assert_eq!(f64::from(bus.read_word(DST_ADDR) as i16), expected);
                call_fp68k(0x2810, &mut disp, &mut cpu, &mut bus, &operands);
                assert_eq!(f64::from(bus.read_long(DST_ADDR) as i32), expected);
                call_fp68k(0x3010, &mut disp, &mut cpu, &mut bus, &operands);
                assert_eq!(disp.read_fp_comp(&bus, DST_ADDR), expected);
            }
        }
    }

    // -----------------------------------------------------------------------
    // Elems68K (Pack5, trap 0x1EC) tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_fln() {
        let e = std::f64::consts::E;
        let (result, new_sp) = run_elems_one_addr(0x0000, e);
        assert!((result - 1.0).abs() < 1e-10, "expected 1.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn pack5_one_address_call_consumes_opword_and_pointer() {
        // IM:II (1985) p. II-407: _Elems68K/_Pack5 macros push a 2-byte opword.
        // One-address calls in this runtime then consume one destination pointer.
        let (result, new_sp) = run_elems_one_addr(0x0018, 0.0); // FSIN
        assert!(result.abs() < 1e-10, "expected 0.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn pack5_high_bit_8012_raises_destination_to_source_power() {
        let (mut disp, mut cpu, mut bus) = setup();
        let sp = TEST_SP;

        let base = 0.623_529_411_764_705_9;
        let exponent = 1.500_706_818_165_993_7;
        disp.write_fp_extended(&mut bus, DST_ADDR, base);
        disp.write_fp_extended(&mut bus, SRC_ADDR, exponent);

        bus.write_word(sp, 0x8012);
        bus.write_long(sp + 2, DST_ADDR);
        bus.write_long(sp + 6, SRC_ADDR);

        disp.dispatch_sane(true, 0x1EC, &mut cpu, &mut bus);

        let result = disp.read_fp_extended(&bus, DST_ADDR);
        let expected = libm::pow(base, exponent);
        assert!(
            (result - expected).abs() < 1e-10,
            "expected {expected}, got {result}"
        );
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 10);
    }

    #[test]
    fn pack5_randomx_steps_the_seed() {
        for (seed, next) in [
            (1.0, 16_807.0),
            (16_807.0, 282_475_249.0),
            (282_475_249.0, 1_622_650_073.0),
            (2_147_483_646.0, 2_147_466_840.0),
        ] {
            assert_eq!(run_elems_one_addr(0x0020, seed), (next, TEST_SP + 6));
        }
    }

    /// FCOMPOUND or FANNUITY. Checks that only the ten result bytes change.
    fn run_financial(opcode: u16, rate: f64, periods: f64) -> f64 {
        let (mut disp, mut cpu, mut bus) = setup();
        let rate_addr = DECFORM_ADDR;
        bus.write_bytes(DST_ADDR, &[0xA5; 16]);
        disp.write_fp_extended(&mut bus, SRC_ADDR, periods);
        disp.write_fp_extended(&mut bus, rate_addr, rate);
        let inputs = [bus.read_bytes(SRC_ADDR, 16), bus.read_bytes(rate_addr, 16)];
        let operands = [DST_ADDR, SRC_ADDR, rate_addr];
        call_sane(0x1EC, opcode, &mut disp, &mut cpu, &mut bus, &operands);
        assert_eq!(bus.read_bytes(SRC_ADDR, 16), inputs[0]);
        assert_eq!(bus.read_bytes(rate_addr, 16), inputs[1]);
        assert_eq!(bus.read_bytes(DST_ADDR + 10, 6), [0xA5; 6]);
        disp.read_fp_extended(&bus, DST_ADDR)
    }

    fn assert_financial(opcode: u16, cases: &[(f64, f64, f64)]) {
        for &(rate, periods, expected) in cases {
            let result = run_financial(opcode, rate, periods);
            let close = expected.is_finite()
                && (result - expected).abs() <= expected.abs() * 1e-14;
            assert!(
                result == expected || close || (result.is_nan() && expected.is_nan()),
                "{opcode:04X}({rate}, {periods}) = {result}, expected {expected}"
            );
        }
    }

    #[test]
    fn pack5_compound_takes_a_rate_and_a_number_of_periods() {
        const INF: f64 = f64::INFINITY;
        const NAN: f64 = f64::NAN;
        assert_eq!(run_financial(0xC014, 1.0, 10.0), 1024.0);
        assert_financial(
            0xC014,
            &[
                (0.05, 2.0, 1.1025),
                (0.1, -2.0, 1.0 / 1.21),
                (3.0, 0.5, 2.0),
                (1e-20, 1e20, std::f64::consts::E),
                (0.0, 5.0, 1.0),
                (0.1, 0.0, 1.0),
                (0.1, INF, INF),
                (0.1, -INF, 0.0),
                (0.0, INF, NAN),
                (0.0, -INF, NAN),
                (-1.0, 2.0, 0.0),
                (-1.0, 0.0, 1.0),
                (-1.0, -2.0, INF),
                (-1.5, 2.0, NAN),
                (-INF, 2.0, NAN),
                (NAN, 0.0, NAN),
                (0.0, NAN, NAN),
            ],
        );
    }

    #[test]
    fn pack5_annuity_takes_a_rate_and_a_number_of_periods() {
        const INF: f64 = f64::INFINITY;
        const NAN: f64 = f64::NAN;
        assert_financial(
            0xC016,
            &[
                (1.0, 2.0, 0.75),
                (0.1, 2.0, 0.21 / 0.121),
                (0.1, -2.0, -2.1),
                (1e-20, 12.0, 12.0),
                (0.0, 12.0, 12.0),
                (0.0, -12.0, -12.0),
                (0.0, INF, INF),
                (0.1, 0.0, 0.0),
                (0.25, INF, 4.0),
                (0.25, -INF, -INF),
                (1e100, -4.0, -1e300),
                (1e100, -5.0, -INF),
                (-1.0, 2.0, INF),
                (-1.0, 0.0, 0.0),
                (-1.0, -2.0, -1.0),
                (-1.5, 2.0, NAN),
                (NAN, 0.0, NAN),
                (0.0, NAN, NAN),
            ],
        );
    }

    #[test]
    fn pack5_one_address_0012_is_unimplemented_noop() {
        let (result, new_sp) = run_elems_one_addr(0x0012, 81.0);
        assert!(
            (result - 81.0).abs() < 1e-10,
            "expected 81.0, got {}",
            result
        );
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn pack5_ops_preserve_non_stack_registers() {
        // IM:II (1985) p. II-407 notes Pack5 preserves MC68000 registers
        // across calls while updating floating-point condition codes.
        let (mut disp, mut cpu, mut bus) = setup();
        let saved = seed_non_stack_registers(&mut cpu);
        let sp = TEST_SP;

        disp.write_fp_extended(&mut bus, DST_ADDR, std::f64::consts::E);
        bus.write_word(sp, 0x0000); // FLN
        bus.write_long(sp + 2, DST_ADDR);

        disp.dispatch_sane(true, 0x1EC, &mut cpu, &mut bus);

        assert_non_stack_registers_unchanged(&cpu, &saved);
        assert_eq!(cpu.read_reg(Register::A7), TEST_SP + 6);
    }

    #[test]
    fn test_flog2() {
        let (result, new_sp) = run_elems_one_addr(0x0002, 8.0);
        assert!((result - 3.0).abs() < 1e-10, "expected 3.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fexp() {
        let (result, new_sp) = run_elems_one_addr(0x0008, 1.0);
        assert!(
            (result - std::f64::consts::E).abs() < 1e-6,
            "expected e (~2.71828), got {}",
            result
        );
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fexp2() {
        let (result, new_sp) = run_elems_one_addr(0x000A, 3.0);
        assert!((result - 8.0).abs() < 1e-10, "expected 8.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fsin() {
        // FSINX ($0018): sin(0) = 0
        // Apple Numerics Manual Second Edition 1988, p. 11017
        let (result, new_sp) = run_elems_one_addr(0x0018, 0.0);
        assert!(result.abs() < 1e-10, "expected 0.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fcos() {
        // FCOSX ($001A): cos(0) = 1
        // Apple Numerics Manual Second Edition 1988, p. 11018
        let (result, new_sp) = run_elems_one_addr(0x001A, 0.0);
        assert!((result - 1.0).abs() < 1e-10, "expected 1.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_ftan() {
        let (result, new_sp) = run_elems_one_addr(0x001C, 0.0);
        assert!(result.abs() < 1e-10, "expected 0.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fatan() {
        let (result, new_sp) = run_elems_one_addr(0x001E, 1.0);
        let expected = std::f64::consts::FRAC_PI_4;
        assert!(
            (result - expected).abs() < 1e-6,
            "expected pi/4 (~0.7854), got {}",
            result
        );
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fexp1() {
        let (result, new_sp) = run_elems_one_addr(0x000C, 1.0);
        let expected = std::f64::consts::E - 1.0;
        assert!(
            (result - expected).abs() < 1e-10,
            "expected {}, got {}",
            expected,
            result
        );
        assert_eq!(new_sp, TEST_SP + 6);
    }

    #[test]
    fn test_fexp21() {
        let (result, new_sp) = run_elems_one_addr(0x000E, 3.0);
        assert!((result - 7.0).abs() < 1e-10, "expected 7.0, got {}", result);
        assert_eq!(new_sp, TEST_SP + 6);
    }

    // -----------------------------------------------------------------------
    // Extended round-trip tests
    // -----------------------------------------------------------------------

    #[test]
    fn test_write_read_extended_positive() {
        let (disp, _, mut bus) = setup();
        disp.write_fp_extended(&mut bus, DST_ADDR, 42.5);
        let result = disp.read_fp_extended(&bus, DST_ADDR);
        assert!(
            (result - 42.5).abs() < 1e-10,
            "expected 42.5, got {}",
            result
        );
    }

    #[test]
    fn test_write_read_extended_negative() {
        let (disp, _, mut bus) = setup();
        disp.write_fp_extended(&mut bus, DST_ADDR, -100.0);
        let result = disp.read_fp_extended(&bus, DST_ADDR);
        assert!(
            (result - (-100.0)).abs() < 1e-10,
            "expected -100.0, got {}",
            result
        );
    }

    #[test]
    fn test_extended_zero() {
        let (disp, _, mut bus) = setup();
        disp.write_fp_extended(&mut bus, DST_ADDR, 0.0);
        let result = disp.read_fp_extended(&bus, DST_ADDR);
        assert_eq!(result, 0.0, "expected 0.0, got {}", result);
    }

    #[test]
    fn test_extended_nan() {
        let (disp, _, mut bus) = setup();
        disp.write_fp_extended(&mut bus, DST_ADDR, f64::NAN);
        let result = disp.read_fp_extended(&bus, DST_ADDR);
        assert!(result.is_nan(), "expected NaN, got {}", result);
    }

    #[test]
    fn test_extended_infinity() {
        let (disp, _, mut bus) = setup();
        disp.write_fp_extended(&mut bus, DST_ADDR, f64::INFINITY);
        let result = disp.read_fp_extended(&bus, DST_ADDR);
        assert!(result.is_infinite(), "expected infinity, got {}", result);
        assert!(result > 0.0, "expected positive infinity");
    }

    // -----------------------------------------------------------------------
    // Format conversion round-trip tests
    // -----------------------------------------------------------------------

    #[test]
    #[allow(clippy::approx_constant)] // 3.14159… used as a test bit-pattern, not as π
    fn test_write_read_double() {
        let (disp, _, mut bus) = setup();
        let val = 3.141592653589793;
        disp.write_fp_double(&mut bus, DST_ADDR, val);
        let result = disp.read_fp_double(&bus, DST_ADDR);
        assert!(
            (result - val).abs() < 1e-15,
            "expected {}, got {}",
            val,
            result
        );
    }

    #[test]
    fn test_write_read_single() {
        let (disp, _, mut bus) = setup();
        let val = 2.5;
        disp.write_fp_single(&mut bus, DST_ADDR, val);
        let result = disp.read_fp_single(&bus, DST_ADDR);
        assert!(
            (result - val).abs() < 1e-6,
            "expected {}, got {}",
            val,
            result
        );
    }

    #[test]
    fn test_write_read_comp() {
        let (disp, _, mut bus) = setup();
        let val = 123456789.0;
        disp.write_fp_comp(&mut bus, DST_ADDR, val);
        let result = disp.read_fp_comp(&bus, DST_ADDR);
        assert!(
            (result - val).abs() < 1e-10,
            "expected {}, got {}",
            val,
            result
        );
    }
}
