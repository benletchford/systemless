//! Seed-fill masks: CalcMask ($A838), CalcCMask ($AA4F) and SeedCFill ($AA50).
//!
//! The colour calls follow the ROM's two-stage MaskAsm.a design. The source
//! rectangle is first reduced to a one-bit image through a search procedure
//! (the caller's matchProc or the ROM's default exact-RGB procedures), then
//! CalcMask or SeedFill turns that image into the destination mask.
use super::*;

/// Low-memory global holding the current GDevice handle (TheGDevice).
const THE_GDEVICE: u32 = 0x0CC8;
/// Offset of gdRefCon in a GDevice record (Inside Macintosh Volume V, V-119).
const GD_REF_CON: u32 = 26;
/// Pascal frame shared by CalcCMask and SeedCFill.
const COLOR_MASK_FRAME_BYTES: u32 = 28;
/// The most distinct source colours handed to an application matchProc.
const COLOR_MASK_MAX_PROC_COLORS: usize = 4096;
/// Bytes per matchProc colour in the guest block: an RGBColor and a result.
const COLOR_MASK_PROC_ENTRY_BYTES: u32 = 6 + 4;
/// The matchRec handed to the matchProc through gdRefCon: RGB plus matchData.
const COLOR_MASK_MATCH_REC_BYTES: u32 = 10;
/// A matchProc that declines a colour leaves this in its result slot.
const COLOR_MASK_PROC_DECLINED: u32 = u32::MAX;

/// The guest loop that asks the application's matchProc about each colour,
/// then re-issues the trap so the HLE can finish the mask.
///
/// Entry: A2 = RGBColor array, A3 = LONGINT results, A4 = matchProc,
/// D3 = colour count - 1. Each call is the Color Manager search-procedure
/// ABI, FUNCTION SearchProc(VAR rgb: RGBColor; VAR position: LONGINT):
/// BOOLEAN (Inside Macintosh Volume V, V-148).
const COLOR_MASK_STUB_LOOP: [u16; 12] = [
    0x4267, // loop: CLR.W   -(SP)      ; BOOLEAN result
    0x2F0A, //       MOVE.L  A2,-(SP)   ; VAR rgb
    0x2F0B, //       MOVE.L  A3,-(SP)   ; VAR position
    0x4E94, //       JSR     (A4)
    0x301F, //       MOVE.W  (SP)+,D0
    0x6604, //       BNE.S   next
    0x70FF, //       MOVEQ   #-1,D0     ; declined
    0x2680, //       MOVE.L  D0,(A3)
    0x5C8A, // next: ADDQ.L  #6,A2
    0x588B, //       ADDQ.L  #4,A3
    0x51CB, //       DBRA    D3,loop
    0xFFEA,
];
/// Byte offset of the PC just past the stub's re-issued trap word.
const COLOR_MASK_STUB_RESUME: u32 = COLOR_MASK_STUB_LOOP.len() as u32 * 2 + 2;

/// A CalcCMask or SeedCFill call waiting for its guest matchProc loop.
#[derive(Clone, Debug)]
pub(crate) struct PendingColorMask {
    frame_sp: u32,
    resume_pc: u32,
    return_pc: u32,
    gdevice: u32,
    saved_ref_con: u32,
    saved_registers: [u32; 4],
    block: u32,
    colors: Vec<u32>,
}

/// The arguments of CalcCMask or SeedCFill.
#[derive(Clone, Copy)]
struct ColorMaskCall {
    src_bits: u32,
    dst_bits: u32,
    src_rect: (i16, i16, i16, i16),
    dst_rect: (i16, i16, i16, i16),
    /// SeedCFill's (seedH, seedV); CalcCMask has a seed colour instead.
    seed_point: Option<(i16, i16)>,
    seed_rgb: [u16; 3],
    match_proc: u32,
    match_data: u32,
}

fn read_rect(bus: &MacMemoryBus, ptr: u32) -> (i16, i16, i16, i16) {
    (
        bus.read_word(ptr) as i16,
        bus.read_word(ptr + 2) as i16,
        bus.read_word(ptr + 4) as i16,
        bus.read_word(ptr + 6) as i16,
    )
}

/// The bits paint reaches (SeedFill) or cannot reach (CalcMask) in a one-bit
/// image of `width` x `height` pixels.
///
/// SeedFill floods the 4-connected pixels equal to the seed pixel and clears
/// everything else, including when the seed lies outside the image. CalcMask
/// floods 0 pixels inward from every edge and keeps what paint never reached
/// (Inside Macintosh Volume IV (1986), p. IV-22).
pub(super) fn flood_bit_mask(
    source: &[bool],
    width: usize,
    height: usize,
    seed: Option<(i32, i32)>,
) -> Vec<bool> {
    let mut reached = vec![false; width * height];
    if width == 0 || height == 0 {
        return reached;
    }
    let mut stack = Vec::new();
    let passable = match seed {
        Some((h, v)) => {
            let (Ok(x), Ok(y)) = (usize::try_from(h), usize::try_from(v)) else {
                return reached;
            };
            if x >= width || y >= height {
                return reached;
            }
            stack.push((x, y));
            source[y * width + x]
        }
        None => {
            for y in 0..height {
                stack.extend([(0, y), (width - 1, y)]);
            }
            for x in 0..width {
                stack.extend([(x, 0), (x, height - 1)]);
            }
            false
        }
    };
    while let Some((x, y)) = stack.pop() {
        let index = y * width + x;
        if reached[index] || source[index] != passable {
            continue;
        }
        reached[index] = true;
        if x > 0 {
            stack.push((x - 1, y));
        }
        if x + 1 < width {
            stack.push((x + 1, y));
        }
        if y > 0 {
            stack.push((x, y - 1));
        }
        if y + 1 < height {
            stack.push((x, y + 1));
        }
    }
    if seed.is_none() {
        for bit in &mut reached {
            *bit = !*bit;
        }
    }
    reached
}

impl super::super::TrapDispatcher {
    /// CalcMask ($A838): computes a one-bit mask of the pixels paint cannot
    /// reach from the image's outer edges through 0 bits.
    ///
    /// PROCEDURE CalcMask(srcPtr, dstPtr: Ptr; srcRow, dstRow, height,
    /// words: INTEGER); Inside Macintosh Volume IV (1986), p. IV-22. The call
    /// is raw-bitmap based: it is not clipped and not recorded in pictures.
    pub(super) fn calc_mask_1bpp(
        bus: &mut MacMemoryBus,
        src_ptr: u32,
        dst_ptr: u32,
        src_row: i16,
        dst_row: i16,
        height: i16,
        words: i16,
    ) -> bool {
        let (Ok(src_row), Ok(dst_row), Ok(height), Ok(words)) = (
            usize::try_from(src_row),
            usize::try_from(dst_row),
            usize::try_from(height),
            usize::try_from(words),
        ) else {
            return false;
        };
        let width_bytes = words * 2;
        let width = width_bytes * 8;
        if src_ptr == 0
            || dst_ptr == 0
            || height == 0
            || words == 0
            || src_row < width_bytes
            || dst_row < width_bytes
            || width * height > SEEDFILL_MAX_PIXELS
        {
            return false;
        }
        let image_len = |row: usize| u32::try_from((height - 1) * row + width_bytes).ok();
        let (Some(src_len), Some(dst_len)) = (image_len(src_row), image_len(dst_row)) else {
            return false;
        };
        if !Self::guest_range_in_ram(bus, src_ptr, src_len)
            || !Self::guest_range_in_ram(bus, dst_ptr, dst_len)
        {
            return false;
        }
        let mut source = Vec::with_capacity(width * height);
        let mut row = vec![0u8; width_bytes];
        for y in 0..height {
            bus.read_bytes_into(src_ptr + (y * src_row) as u32, &mut row);
            source.extend((0..width).map(|x| row[x / 8] & (0x80 >> (x % 8)) != 0));
        }
        let mask = flood_bit_mask(&source, width, height, None);
        Self::write_bit_mask_rows(bus, &mask, width, dst_ptr, dst_row);
        true
    }

    fn write_bit_mask_rows(
        bus: &mut MacMemoryBus,
        mask: &[bool],
        width: usize,
        dst_ptr: u32,
        dst_row: usize,
    ) {
        let mut row = vec![0u8; width / 8];
        for (y, bits) in mask.chunks_exact(width).enumerate() {
            row.fill(0);
            for (x, bit) in bits.iter().enumerate() {
                if *bit {
                    row[x / 8] |= 0x80 >> (x % 8);
                }
            }
            bus.write_bytes(dst_ptr + (y * dst_row) as u32, &row);
        }
    }

    fn read_color_mask_call(
        &self,
        bus: &MacMemoryBus,
        sp: u32,
        seed_c_fill: bool,
    ) -> ColorMaskCall {
        let src_bits = bus.read_long(sp + 24);
        let src_info = self.resolve_copy_bitmap(bus, src_bits);
        let seed_point =
            seed_c_fill.then(|| (bus.read_word(sp + 10) as i16, bus.read_word(sp + 8) as i16));
        let seed_rgb = match seed_point {
            // SeedCFill takes its seed colour from the pixel at the seed
            // point (MaskAsm.a: _GetCPixel), read here from srcBits.
            Some((h, v)) => Self::read_bitmap_raw_pixel(bus, &src_info, v, h)
                .map_or([0, 0, 0], |value| {
                    self.color_mask_pixel_rgb(bus, &src_info, value)
                }),
            None => {
                let ptr = bus.read_long(sp + 8);
                if ptr == 0 {
                    [0, 0, 0]
                } else {
                    [
                        bus.read_word(ptr),
                        bus.read_word(ptr + 2),
                        bus.read_word(ptr + 4),
                    ]
                }
            }
        };
        ColorMaskCall {
            src_bits,
            dst_bits: bus.read_long(sp + 20),
            src_rect: read_rect(bus, bus.read_long(sp + 16)),
            dst_rect: read_rect(bus, bus.read_long(sp + 12)),
            seed_point,
            seed_rgb,
            match_proc: bus.read_long(sp + 4),
            match_data: bus.read_long(sp),
        }
    }

    /// The RGB the Color Manager hands search procedures for a source pixel.
    fn color_mask_pixel_rgb(
        &self,
        bus: &MacMemoryBus,
        info: &CopyBitmapInfo,
        value: u32,
    ) -> [u16; 3] {
        match info.pixel_size {
            // A direct pixel's components are widened by bit replication.
            16 => [10u32, 5, 0].map(|shift| {
                let c = ((value >> shift) & 0x1F) as u16;
                (c << 11) | (c << 6) | (c << 1) | (c >> 4)
            }),
            32 => [16u32, 8, 0].map(|shift| ((value >> shift) & 0xFF) as u16 * 0x0101),
            // A plain BitMap is black ink on white.
            1 if info.ctab_handle == 0 => {
                if value == 0 {
                    [0xFFFF; 3]
                } else {
                    [0; 3]
                }
            }
            _ => self.read_ctab_handle_clut(bus, info.ctab_handle)[(value & 0xFF) as usize],
        }
    }

    /// The distinct pixel values inside `rect`, clipped to the source bounds.
    fn color_mask_source_values(
        bus: &MacMemoryBus,
        info: &CopyBitmapInfo,
        rect: (i16, i16, i16, i16),
    ) -> Vec<u32> {
        let mut values = std::collections::BTreeSet::new();
        for y in rect.0.max(info.bounds_top)..rect.2.min(info.bounds_bottom) {
            for x in rect.1.max(info.bounds_left)..rect.3.min(info.bounds_right) {
                if let Some(value) = Self::read_bitmap_raw_pixel(bus, info, y, x) {
                    values.insert(value);
                    if values.len() > COLOR_MASK_MAX_PROC_COLORS {
                        return values.into_iter().collect();
                    }
                }
            }
        }
        values.into_iter().collect()
    }

    /// CalcCMask ($AA4F) and SeedCFill ($AA50).
    ///
    /// PROCEDURE CalcCMask(srcBits, dstBits: BitMap; srcRect, dstRect: Rect;
    ///   seedRGB: RGBColor; matchProc: ProcPtr; matchData: LongInt);
    /// PROCEDURE SeedCFill(srcBits, dstBits: BitMap; srcRect, dstRect: Rect;
    ///   seedH, seedV: INTEGER; matchProc: ProcPtr; matchData: LongInt);
    /// Inside Macintosh Volume V (1986), pp. V-87 to V-88.
    ///
    /// Following the ROM (MaskAsm.a), srcRect is copied into a one-bit image
    /// through a search procedure: by default CalcCMask's sets the pixels
    /// exactly matching seedRGB and SeedCFill's sets every pixel that does not
    /// match the seed pixel. CalcMask or SeedFill then writes dstRect of
    /// dstBits. A non-NIL matchProc replaces the default procedure; it runs as
    /// guest code, reading the seed colour and matchData from the matchRec at
    /// theGDevice^^.gdRefCon, and the trap re-enters to finish the mask.
    pub(super) fn dispatch_color_mask<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        seed_c_fill: bool,
    ) {
        let sp = cpu.read_reg(Register::A7);
        let call = self.read_color_mask_call(bus, sp, seed_c_fill);
        let src_info = self.resolve_copy_bitmap(bus, call.src_bits);

        let proc_results = match self.pending_color_mask.take() {
            Some(pending)
                if pending.frame_sp == sp && pending.resume_pc == cpu.read_reg(Register::PC) =>
            {
                Some(self.finish_color_mask_proc(cpu, bus, pending))
            }
            stale => {
                if let Some(pending) = stale {
                    self.restore_color_mask_proc_state(bus, &pending);
                }
                if call.match_proc != 0
                    && self.enter_color_mask_proc(cpu, bus, sp, &call, &src_info, seed_c_fill)
                {
                    return;
                }
                None
            }
        };

        self.write_color_mask(bus, &call, &src_info, proc_results.as_ref());
        cpu.write_reg(Register::A7, sp + COLOR_MASK_FRAME_BYTES);
    }

    /// Start the guest loop that classifies every source colour through the
    /// application's matchProc. Returns false when the loop cannot run.
    fn enter_color_mask_proc<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        sp: u32,
        call: &ColorMaskCall,
        src_info: &CopyBitmapInfo,
        seed_c_fill: bool,
    ) -> bool {
        let colors = Self::color_mask_source_values(bus, src_info, call.src_rect);
        if colors.is_empty() || colors.len() > COLOR_MASK_MAX_PROC_COLORS {
            return false;
        }
        let mut gdevice = bus.read_long(THE_GDEVICE);
        if gdevice == 0 {
            gdevice = self.active_gdevice_or_main(bus);
        }
        let gd = if gdevice == 0 {
            0
        } else {
            bus.read_long(gdevice)
        };
        let stub_slot = usize::from(seed_c_fill);
        if self.color_mask_stubs[stub_slot] == 0 {
            let stub = bus.alloc(COLOR_MASK_STUB_RESUME + 2);
            if stub == 0 {
                return false;
            }
            for (index, word) in COLOR_MASK_STUB_LOOP.iter().enumerate() {
                bus.write_word(stub + index as u32 * 2, *word);
            }
            let trap = if seed_c_fill { 0xAA50 } else { 0xAA4F };
            bus.write_word(stub + COLOR_MASK_STUB_RESUME - 2, trap);
            bus.write_word(stub + COLOR_MASK_STUB_RESUME, 0x4E75); // RTS
            self.color_mask_stubs[stub_slot] = stub;
        }
        let count = colors.len() as u32;
        let block = bus.alloc(COLOR_MASK_MATCH_REC_BYTES + count * COLOR_MASK_PROC_ENTRY_BYTES);
        if gd == 0 || block == 0 {
            return false;
        }
        let rgbs = block + COLOR_MASK_MATCH_REC_BYTES;
        let results = rgbs + count * 6;
        for (channel, value) in call.seed_rgb.iter().enumerate() {
            bus.write_word(block + channel as u32 * 2, *value);
        }
        bus.write_long(block + 6, call.match_data);
        for (index, value) in colors.iter().enumerate() {
            let rgb = self.color_mask_pixel_rgb(bus, src_info, *value);
            for (channel, component) in rgb.iter().enumerate() {
                bus.write_word(rgbs + index as u32 * 6 + channel as u32 * 2, *component);
            }
            bus.write_long(results + index as u32 * 4, 0);
        }

        let stub = self.color_mask_stubs[stub_slot];
        let saved_registers = [
            cpu.read_reg(Register::D3),
            cpu.read_reg(Register::A2),
            cpu.read_reg(Register::A3),
            cpu.read_reg(Register::A4),
        ];
        let return_pc = self
            .current_trap_caller
            .unwrap_or_else(|| cpu.read_reg(Register::PC));
        self.pending_color_mask = Some(PendingColorMask {
            frame_sp: sp,
            resume_pc: stub + COLOR_MASK_STUB_RESUME,
            return_pc,
            gdevice: gd,
            saved_ref_con: bus.read_long(gd + GD_REF_CON),
            saved_registers,
            block,
            colors,
        });
        bus.write_long(gd + GD_REF_CON, block);
        cpu.write_reg(Register::D3, count - 1);
        cpu.write_reg(Register::A2, rgbs);
        cpu.write_reg(Register::A3, results);
        cpu.write_reg(Register::A4, call.match_proc);
        cpu.write_reg(Register::PC, stub);
        if self.current_trap_caller.is_some() {
            self.preserve_auto_pop_pc_once = true;
        }
        true
    }

    fn restore_color_mask_proc_state(
        &mut self,
        bus: &mut MacMemoryBus,
        pending: &PendingColorMask,
    ) {
        bus.write_long(pending.gdevice + GD_REF_CON, pending.saved_ref_con);
        bus.free(pending.block);
    }

    /// Collect the matchProc answers, restore the caller's state and return
    /// to the original CalcCMask/SeedCFill caller.
    fn finish_color_mask_proc<C: CpuOps>(
        &mut self,
        cpu: &mut C,
        bus: &mut MacMemoryBus,
        pending: PendingColorMask,
    ) -> std::collections::BTreeMap<u32, Option<bool>> {
        let results = pending.block + COLOR_MASK_MATCH_REC_BYTES + pending.colors.len() as u32 * 6;
        let answers = pending
            .colors
            .iter()
            .enumerate()
            .map(|(index, value)| {
                let position = bus.read_long(results + index as u32 * 4);
                let bit = (position != COLOR_MASK_PROC_DECLINED).then_some(position != 0);
                (*value, bit)
            })
            .collect();
        self.restore_color_mask_proc_state(bus, &pending);
        let [d3, a2, a3, a4] = pending.saved_registers;
        cpu.write_reg(Register::D3, d3);
        cpu.write_reg(Register::A2, a2);
        cpu.write_reg(Register::A3, a3);
        cpu.write_reg(Register::A4, a4);
        cpu.write_reg(Register::PC, pending.return_pc);
        answers
    }

    /// Build the one-bit image of srcRect and run CalcMask or SeedFill into
    /// dstRect of dstBits, with the ROM's MaskAsm.a address arithmetic.
    fn write_color_mask(
        &self,
        bus: &mut MacMemoryBus,
        call: &ColorMaskCall,
        src_info: &CopyBitmapInfo,
        proc_results: Option<&std::collections::BTreeMap<u32, Option<bool>>>,
    ) {
        let seed_c_fill = call.seed_point.is_some();
        let (src_top, src_left, src_bottom, src_right) = call.src_rect;
        let temp_words = (i32::from(src_right) - i32::from(src_left) + 15) >> 4;
        let temp_height = i32::from(src_bottom) - i32::from(src_top);
        if temp_words <= 0 || temp_height <= 0 {
            return;
        }
        let temp_width = temp_words as usize * 16;
        let temp_height = temp_height as usize;
        if temp_width * temp_height > SEEDFILL_MAX_PIXELS {
            return;
        }
        // SeedCFill starts from all 1's and CalcCMask from all 0's; CopyBits
        // only replaces the pixels inside the source bounds.
        let mut temp = vec![seed_c_fill; temp_width * temp_height];
        let mut cache = std::collections::BTreeMap::new();
        for y in src_top.max(src_info.bounds_top)..src_bottom.min(src_info.bounds_bottom) {
            for x in src_left.max(src_info.bounds_left)..src_right.min(src_info.bounds_right) {
                let Some(value) = Self::read_bitmap_raw_pixel(bus, src_info, y, x) else {
                    continue;
                };
                let bit = *cache.entry(value).or_insert_with(|| {
                    let rgb = self.color_mask_pixel_rgb(bus, src_info, value);
                    match proc_results.and_then(|answers| answers.get(&value).copied()) {
                        Some(Some(bit)) => bit,
                        // A declined colour falls through to the one-bit
                        // device's own matching: the nearer of white or black.
                        Some(None) => rgb.iter().map(|c| u32::from(*c)).sum::<u32>() < 3 * 0x8000,
                        None => (rgb == call.seed_rgb) != seed_c_fill,
                    }
                });
                let index = (y - src_top) as usize * temp_width + (x - src_left) as usize;
                temp[index] = bit;
            }
        }

        let dst_info = self.resolve_copy_bitmap(bus, call.dst_bits);
        let dst_row = dst_info.row_bytes as usize;
        let (dst_top, dst_left, dst_bottom, dst_right) = call.dst_rect;
        let words = (i32::from(dst_right) - i32::from(dst_left) + 15) >> 4;
        let height = i32::from(dst_bottom) - i32::from(dst_top);
        if words <= 0 || height <= 0 || dst_info.base == 0 {
            return;
        }
        let width = words as usize * 16;
        let height = height as usize;
        if width * height > SEEDFILL_MAX_PIXELS || dst_row < width / 8 {
            return;
        }
        let left_offset = i32::from(dst_left) - i32::from(dst_info.bounds_left);
        let top_offset = i32::from(dst_top) - i32::from(dst_info.bounds_top);
        let dst_ptr = i64::from(dst_info.base)
            + i64::from(top_offset) * dst_row as i64
            + i64::from(left_offset >> 3);
        let Ok(dst_ptr) = u32::try_from(dst_ptr) else {
            return;
        };
        let Ok(dst_len) = u32::try_from((height - 1) * dst_row + width / 8) else {
            return;
        };
        if !Self::guest_range_in_ram(bus, dst_ptr, dst_len) {
            return;
        }

        let source: Vec<bool> = (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| {
                if x < temp_width && y < temp_height {
                    temp[y * temp_width + x]
                } else {
                    seed_c_fill
                }
            })
            .collect();
        // MaskAsm.a converts the seed with the destination bounds and offsets
        // it by dstRect's position within them.
        let seed = call.seed_point.map(|(h, v)| {
            (
                i32::from(h) - i32::from(dst_info.bounds_left) + left_offset,
                i32::from(v) - i32::from(dst_info.bounds_top) + top_offset,
            )
        });
        let mask = flood_bit_mask(&source, width, height, seed);
        Self::write_bit_mask_rows(bus, &mask, width, dst_ptr, dst_row);
    }
}
