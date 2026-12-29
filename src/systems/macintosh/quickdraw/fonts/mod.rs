//! Font routing, guest resources, and bundled TrueType outlines.
//! Guest FONT/NFNT/sfnt resources and explicit local overrides take precedence.

mod bundled;
mod classic_metrics;
mod compatibility;
pub mod families;
mod resources;
pub mod style;
use resources::*;
pub(crate) use resources::{
    font_resource_family_and_size, parse_fond_associations, register_resource_font_strike,
    register_resource_font_strike_for_family, register_resource_outline_font,
    unregister_resource_font_strike, unregister_resource_outline_font, FondAssociation,
};
pub(crate) mod outline;
pub mod override_format;

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};

use self::families::FONT_BUNDLED_ROMAN_BOLD;
pub use self::families::{
    FONT_APPLICATION, FONT_ATHENS, FONT_CAIRO, FONT_CHICAGO, FONT_COURIER, FONT_GENEVA,
    FONT_HELVETICA, FONT_LONDON, FONT_LOSANGELES, FONT_MOBILE, FONT_MONACO, FONT_NEWYORK,
    FONT_PALATINO, FONT_SANFRAN, FONT_SEATTLE, FONT_SYMBOL, FONT_TIMES, FONT_TORONTO, FONT_VENICE,
};

/// Rasterized glyph dimensions and offset into a shared coverage buffer.
#[derive(Clone, Copy)]
pub struct Glyph {
    pub width: u8,
    pub height: u8,
    pub advance: u8,
    pub origin_x: i8,
    pub origin_y: i8,
    pub data_offset: usize,
}

// Each row uses the low width bits, most significant pixel first.
fn rows<const N: usize>(width: usize, bits: impl AsRef<[u16]>) -> [u8; N] {
    std::array::from_fn(|i| {
        let bit = width - 1 - i % width;
        if bits.as_ref()[i / width] & (1 << bit) != 0 { 255 } else { 0 }
    })
}

/// Fallback for control bytes drawn by the Chicago 12 strike in #1753.
/// Generate control symbols from their measured ink bounds.
pub(crate) fn system_control_glyph(
    family: i16,
    size: i16,
    ch: char,
) -> Option<(&'static Glyph, &'static [u8])> {
    if family != FONT_CHICAGO || !matches!(size, 0 | 12) {
        return None;
    }
    const ARROW: Glyph = Glyph {
        width: 5, height: 10, origin_x: 1, origin_y: -9, advance: 9, data_offset: 0,
    };
    // Help and the page keys share the same Chicago 12 metrics on Mac OS 8.1.
    const WIDE_ARROW: Glyph = Glyph {
        width: 12, height: 9, origin_x: 1, origin_y: -9, advance: 14, data_offset: 0,
    };
    static HELP: LazyLock<[u8; 108]> = LazyLock::new(|| {
        std::array::from_fn(|pixel| {
            let (x, y) = (pixel % 12, pixel / 12);
            let inset = x.min(11 - x);
            let head = y <= 5 && (5..=6).contains(&(inset + y));
            let shoulder = y == 5 && inset <= 3;
            let stem = y >= 6 && inset == 3;
            let base = y == 8 && inset >= 3;
            if head || shoulder || stem || base { 255 } else { 0 }
        })
    });
    static PAGE_UP: LazyLock<[u8; 108]> = LazyLock::new(|| {
        std::array::from_fn(|pixel| {
            let (x, y) = (pixel % 12, pixel / 12);
            let head = x <= 2 && (5 - x..=6 + x).contains(&y);
            let shaft = (5..=6).contains(&y) && x + y <= 16;
            let stem = x >= 10 && (1..=5).contains(&y);
            let cap = y <= 1 && (7..=10).contains(&x);
            if head || shaft || stem || cap { 255 } else { 0 }
        })
    });
    static PAGE_DOWN: LazyLock<[u8; 108]> = LazyLock::new(|| {
        std::array::from_fn(|pixel| PAGE_UP[pixel / 12 * 12 + (11 - pixel % 12)])
    });
    const MISSING: Glyph = Glyph {
        width: 4, height: 9, origin_x: 0, origin_y: -9, advance: 6, data_offset: 0,
    };
    // In Chicago 12, Home is inset by one pixel and End has a wider
    // advance for the chevron under its horizontal bar.
    const HOME: Glyph = Glyph { origin_x: 1, ..MISSING };
    const END: Glyph = Glyph {
        width: 11, height: 7, origin_x: 1, origin_y: -9, advance: 13, data_offset: 0,
    };
    static END_INK: LazyLock<[u8; 77]> = LazyLock::new(|| {
        std::array::from_fn(|pixel| {
            let (x, y) = (pixel % 11, pixel / 11);
            let distance = x.abs_diff(5);
            if y < 2 || (distance + 2..=distance + 3).contains(&y) { 255 } else { 0 }
        })
    });
    static ARROW_INK: std::sync::LazyLock<[u8; 50]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|pixel| {
            let (x, y) = (pixel % 5, pixel / 5);
            let ink = if y < 7 { x == 2 && y % 3 != 2 } else { x.abs_diff(2) <= 9 - y };
            if ink { 255 } else { 0 }
        })
    });
    static MISSING_INK: std::sync::LazyLock<[u8; 36]> = std::sync::LazyLock::new(|| {
        std::array::from_fn(|pixel| {
            let (x, y) = (pixel % 4, pixel / 4);
            if x == 0 || x == 3 || y == 0 || y == 8 { 255 } else { 0 }
        })
    });
    // Chicago 12 control symbols measured in a Mac OS 8.1 edit field.
    const TEN_WIDE: Glyph = Glyph { width: 10, advance: 12, ..WIDE_ARROW };
    const NINE_WIDE: Glyph = Glyph { width: 9, advance: 11, ..WIDE_ARROW };
    static TAB_INK: LazyLock<[u8; 90]> = LazyLock::new(|| {
        rows(10, [0, 3, 3, 0x13, 0x3fb, 0x3ff, 0x13, 3, 3])
    });
    const CHEVRON: Glyph = Glyph { width: 7, height: 5, origin_x: 2, ..NINE_WIDE };
    static CHEVRON_INK: LazyLock<[u8; 35]> = LazyLock::new(|| {
        rows(7, [0x08, 0x1c, 0x36, 0x77, 0x22])
    });
    static CIRCULAR_INK: LazyLock<[u8; 81]> = LazyLock::new(|| {
        rows(9, [0x1ec, 0x1c2, 0x1e1, 0x171, 0x021, 0x101, 0x101, 0x082, 0x07c])
    });
    static OPTION_INK: LazyLock<[u8; 108]> = LazyLock::new(|| {
        rows(12, [0xf1f, 0xf9f, 0xc0, 0xc0, 0x60, 0x60, 0x30, 0x3f, 0x1f])
    });
    // Chicago 12 control slots observed in the Mac OS 8.1 player-name field.
    static COMMAND: LazyLock<[u8; 81]> = LazyLock::new(|| {
        rows(9, [0xc6, 0x129, 0x129, 0xfe, 0x28, 0xfe, 0x129, 0x129, 0xc6])
    });
    static CHECK: LazyLock<[u8; 81]> = LazyLock::new(|| {
        rows(9, [0, 1, 3, 6, 0xc, 0x198, 0x1f0, 0xe0, 0x40])
    });
    const DIAMOND: Glyph = Glyph { width: 7, advance: 9, ..WIDE_ARROW };
    static DIAMOND_INK: LazyLock<[u8; 63]> = LazyLock::new(|| {
        rows(7, [0, 0, 8, 0x1c, 0x3e, 0x7f, 0x3e, 0x1c, 8])
    });
    const APPLE: Glyph = Glyph {
        width: 8, height: 10, advance: 11, origin_y: -10, ..WIDE_ARROW
    };
    static APPLE_INK: LazyLock<[u8; 80]> = LazyLock::new(|| {
        rows(8, [4, 8, 0x7e, 0xff, 0xfe, 0xfe, 0xfe, 0xff, 0x7f, 0x3e])
    });
    const DELETE: Glyph = Glyph { width: 14, advance: 16, ..WIDE_ARROW };
    static DELETE_INK: LazyLock<[u8; 126]> = LazyLock::new(|| {
        rows(14, [0x3ff, 0x601, 0xc89, 0x1851, 0x3021, 0x1851, 0xc89, 0x601, 0x3ff])
    });
    // Chicago draws Control-J as the horizontal reflection of Control-W.
    static FORWARD_DELETE_INK: LazyLock<[u8; 126]> = LazyLock::new(|| {
        std::array::from_fn(|i| DELETE_INK[i / 14 * 14 + (13 - i % 14)])
    });
    static LEFT: LazyLock<[u8; 90]> = LazyLock::new(|| {
        rows(10, [0, 0, 0x80, 0x180, 0x3eb, 0x3eb, 0x180, 0x80, 0])
    });
    static RIGHT: LazyLock<[u8; 90]> = LazyLock::new(|| {
        rows(10, [0, 0, 4, 6, 0x35f, 0x35f, 6, 4, 0])
    });
    const UP: Glyph = Glyph {
        width: 6, height: 11, advance: 9, origin_x: 2, origin_y: -10, data_offset: 0,
    };
    static UP_INK: LazyLock<[u8; 66]> = LazyLock::new(|| {
        rows(6, [12, 30, 63, 12, 12, 0, 12, 12, 0, 12, 12])
    });
    match ch {
        '\x11' => Some((&NINE_WIDE, &COMMAND[..])),
        '\x12' => Some((&NINE_WIDE, &CHECK[..])),
        '\x13' => Some((&DIAMOND, &DIAMOND_INK[..])),
        '\x14' => Some((&APPLE, &APPLE_INK[..])),
        '\x15' | '\x16' => Some((&HOME, &MISSING_INK[..])),
        '\n' => Some((&DELETE, &FORWARD_DELETE_INK[..])),
        '\x17' => Some((&DELETE, &DELETE_INK[..])),
        '\x18' => Some((&TEN_WIDE, &LEFT[..])),
        '\x19' => Some((&UP, &UP_INK[..])),
        '\x1a' => Some((&TEN_WIDE, &RIGHT[..])),
        '\u{2}' => Some((&TEN_WIDE, &TAB_INK[..])),
        '\u{6}' => Some((&CHEVRON, &CHEVRON_INK[..])),
        '\x1b' => Some((&NINE_WIDE, &CIRCULAR_INK[..])),
        '\u{7}' => Some((&WIDE_ARROW, &OPTION_INK[..])),
        '\u{e}' | '\u{f}' => Some((&HOME, &MISSING_INK[..])),
        '\u{5}' => Some((&WIDE_ARROW, &HELP[..])),
        '\u{b}' => Some((&WIDE_ARROW, &PAGE_UP[..])),
        '\u{c}' => Some((&WIDE_ARROW, &PAGE_DOWN[..])),
        '\u{10}' => Some((&ARROW, &ARROW_INK[..])),
        '\u{1}' => Some((&HOME, &MISSING_INK[..])),
        '\u{4}' => Some((&END, &END_INK[..])),
        '\u{7f}' => Some((&MISSING, &MISSING_INK[..])),
        _ => None,
    }
}

/// Mac-style font metrics for a single (face, size) pair.
/// Returned by `GetFontInfo` ($A88B) via `get_font_metrics`.
#[derive(Copy, Clone)]
pub struct FontMetrics {
    pub ascent: i16,
    pub descent: i16,
    pub wid_max: i16,
    pub leading: i16,
}

/// One rasterized (font_id, size) face: metrics plus a slice of glyph
/// descriptors and a shared coverage-byte buffer that the descriptors'
/// `data_offset` fields index into.
pub struct FontFace {
    pub font_id: i16,
    pub size: i16,
    pub metrics: FontMetrics,
    pub glyphs: &'static [Glyph],
    pub data: &'static [u8],
}

/// Glyph for a Mac Roman extended character (code 0x80..=0xFF).
pub struct MacRomanGlyph {
    pub mac_code: u8,
    pub glyph: Glyph,
}

/// Rasterized Mac Roman extension of a face.
pub struct MacRomanFace {
    pub font_id: i16,
    pub size: i16,
    pub glyphs: &'static [MacRomanGlyph],
    pub data: &'static [u8],
}

/// Coverage threshold used by QuickDraw binary transfer modes.
pub const MONO_COVERAGE_THRESHOLD: u8 = 128;

// --- Font ID ↔ name lookup -----------------------------------------------

pub static FONT_NAMES: &[(i16, &str)] = &[
    (0, "Chicago"),
    (1, "Application"),
    (2, "New York"),
    (3, "Geneva"),
    (4, "Monaco"),
    (5, "Venice"),
    (6, "London"),
    (7, "Athens"),
    (8, "San Francisco"),
    (9, "Toronto"),
    (11, "Cairo"),
    (12, "Los Angeles"),
    (16, "Palatino"),
    (20, "Times"),
    (21, "Helvetica"),
    (22, "Courier"),
    (23, "Symbol"),
    (24, "Mobile"),
];

/// The built-in families, one entry each, as a System file lists its font
/// family resources. The application font is a number that stands for another
/// family and has no resource of its own, and a later entry that repeats a
/// number or name is another spelling of the first.
pub fn system_font_families() -> impl Iterator<Item = (i16, &'static str)> {
    FONT_NAMES
        .iter()
        .enumerate()
        .filter(|(index, (id, name))| {
            *id != FONT_APPLICATION
                && !FONT_NAMES[..*index].iter().any(|(earlier_id, earlier)| {
                    earlier_id == id || earlier.eq_ignore_ascii_case(name)
                })
        })
        .map(|(_, family)| *family)
}

pub fn font_name_for_id(font_id: i16) -> Option<&'static str> {
    FONT_NAMES
        .iter()
        .find(|(id, _)| *id == font_id)
        .map(|(_, name)| *name)
}

pub fn font_id_for_name(name: &str) -> Option<i16> {
    let needle = name.trim();
    FONT_NAMES
        .iter()
        .find(|(_, n)| n.eq_ignore_ascii_case(needle))
        .map(|(id, _)| *id)
}

#[derive(Default)]
struct OverrideCache {
    env_dir: Option<OsString>,
    faces: HashMap<(i16, i16), &'static FontFace>,
}

/// Optional runtime override map populated from `SYSTEMLESS_ORIGINAL_FONTS_DIR`.
/// Entries here win over the built-in systemless catalogue — the opt-in hook for
/// substituting authentic Mac bitmap glyphs at runtime without committing
/// Apple-copyrighted data into this repo.
///
/// The directory is resolved on the first lookup and reused after that.
/// `get_font_face` sits on the per-glyph drawing path, where consulting
/// the environment means walking it and allocating: a CPU profile of EV
/// Override attributed several percent of the process to exactly that,
/// across the handful of lookups each character performs.
///
/// Embedders and test harnesses that set or clear
/// `SYSTEMLESS_ORIGINAL_FONTS_DIR` after other code has already queried
/// font metrics must call [`refresh_font_overrides`] to pick the change
/// up.
static OVERRIDES: LazyLock<Mutex<OverrideCache>> =
    LazyLock::new(|| Mutex::new(OverrideCache::default()));

/// The family to take glyphs and widths from for `style` text in `font_id`
/// at `size`, and the style bits QuickDraw must still synthesize on top.
///
/// Mac OS 9 draws bold New York and Times from 12 points up with the bold
/// face's own glyphs and widths, and synthesizes bold (one pixel wider, drawn
/// twice) below that: `CharWidth` measured on Mac OS 9.0 for the 94 printable
/// ASCII characters gives plain + 1 for every one at 9 and 10 points and a
/// different face's widths at 12, 13, 14, 15, 16, 18, 20 and 24. Sizes not
/// measured (11, below 9) stay synthesized. The bundled bold face replaces
/// only the bundled regular one: a guest font or an override for the family
/// at that size is drawn as before, with bold synthesized.
pub fn styled_face(font_id: i16, size: i16, style: u8) -> (i16, u8) {
    const BOLD: u8 = 0x01;
    const ITALIC: u8 = 0x02;
    let size = if size == 0 { 12 } else { size };
    if style & BOLD != 0
        && style & ITALIC == 0
        && matches!(font_id, FONT_NEWYORK | FONT_TIMES)
        && (12..=96).contains(&size)
        && bundled_face_in_use(font_id, size)
    {
        (FONT_BUNDLED_ROMAN_BOLD, style & !BOLD)
    } else {
        (font_id, style)
    }
}

/// Whether `font_id` at `size` is drawn with a bundled face: no
/// `SYSTEMLESS_ORIGINAL_FONTS_DIR` strike for it at that size, no guest
/// FONT/NFNT strike at that size and no guest outline font for the family.
pub(crate) fn bundled_face_in_use(font_id: i16, size: i16) -> bool {
    get_override_font_face(font_id, size).is_none()
        && !RESOURCE_FACES
            .lock()
            .expect("resource font cache poisoned")
            .contains_key(&(font_id, size))
        && !RESOURCE_OUTLINE_FONTS
            .lock()
            .expect("resource outline font cache poisoned")
            .contains_key(&font_id)
}

/// The line metrics `GetFontInfo`, `FontMetrics` and `StdTxMeas` report for
/// `font_id` at `size` in `style`, when they differ from the drawn face's: a
/// built-in family drawn with a bundled face reports Mac OS 9.0's measured
/// metrics (see `classic_metrics`). `None` means the face's own metrics apply,
/// as they do whenever a guest font or a `SYSTEMLESS_ORIGINAL_FONTS_DIR`
/// strike is drawn, including a guest strike of another size that
/// `get_font_face_or_default` falls back to.
pub fn classic_font_info(font_id: i16, size: i16, style: u8) -> Option<FontMetrics> {
    let metrics = classic_metrics::classic_line_metrics(font_id, size, style)?;
    let size = if size == 0 { 12 } else { size.max(1) };
    let drawn_from_guest_strike =
        || get_font_face(font_id, size).is_none() && closest_font_face(font_id, size).is_some();
    (bundled_face_in_use(font_id, size) && !drawn_from_guest_strike()).then_some(metrics)
}

pub fn get_font_face(font_id: i16, size: i16) -> Option<&'static FontFace> {
    let size = if size == 0 { 12 } else { size };
    if let Some(face) = get_override_font_face(font_id, size) {
        return Some(face);
    }
    if let Some(face) = RESOURCE_FACES
        .lock()
        .expect("resource font cache poisoned")
        .get(&(font_id, size))
        .copied()
    {
        return Some(face);
    }
    if let Some(face) = rasterize_resource_outline_face(font_id, size) {
        return Some(face);
    }
    outline::face(font_id, size).map(|(face, _)| face)
}

#[cfg(test)]
fn get_font_face_with_overrides(
    overrides: &HashMap<(i16, i16), &'static FontFace>,
    font_id: i16,
    size: i16,
) -> Option<&'static FontFace> {
    let size = if size == 0 { 12 } else { size };
    if let Some(face) = overrides.get(&(font_id, size)) {
        return Some(*face);
    }
    outline::face(font_id, size).map(|(face, _)| face)
}

/// Re-read `SYSTEMLESS_ORIGINAL_FONTS_DIR` on the next font lookup.
///
/// Call this after setting or clearing the variable at runtime. Lookups
/// otherwise reuse the directory resolved by the first one, because
/// consulting the environment per glyph is measurably expensive.
pub fn refresh_font_overrides() {
    OVERRIDE_RESOLVED.store(false, Ordering::Release);
}

/// Whether the override directory has been resolved, and whether it
/// yielded any faces. Both are read per glyph, so they are plain atomics;
/// when no overrides exist -- the usual case, since the variable is an
/// opt-in hook -- lookups take neither the environment nor the mutex.
static OVERRIDE_RESOLVED: AtomicBool = AtomicBool::new(false);
static OVERRIDE_ANY: AtomicBool = AtomicBool::new(false);

fn get_override_font_face(font_id: i16, size: i16) -> Option<&'static FontFace> {
    if OVERRIDE_RESOLVED.load(Ordering::Acquire) {
        if !OVERRIDE_ANY.load(Ordering::Acquire) {
            return None;
        }
        let cache = OVERRIDES.lock().expect("font override cache poisoned");
        return cache.faces.get(&(font_id, size)).copied();
    }
    let env_dir = std::env::var_os("SYSTEMLESS_ORIGINAL_FONTS_DIR");
    let mut cache = OVERRIDES.lock().expect("font override cache poisoned");
    if cache.env_dir != env_dir {
        cache.faces = env_dir
            .as_ref()
            .map(|dir| override_format::load_directory(Path::new(dir)))
            .unwrap_or_default();
        cache.env_dir = env_dir;
    }
    OVERRIDE_ANY.store(!cache.faces.is_empty(), Ordering::Release);
    OVERRIDE_RESOLVED.store(true, Ordering::Release);
    cache.faces.get(&(font_id, size)).copied()
}

fn closest_font_face(font_id: i16, size: i16) -> Option<&'static FontFace> {
    RESOURCE_FACES
        .lock()
        .expect("resource font cache poisoned")
        .values()
        .copied()
        .filter(|face| face.font_id == font_id)
        .min_by_key(|face| {
            (
                (i32::from(face.size) - i32::from(size)).unsigned_abs(),
                std::cmp::Reverse(face.size),
            )
        })
}

pub fn get_font_face_or_default(font_id: i16, size: i16) -> &'static FontFace {
    let size = if size == 0 { 12 } else { size.max(1) };
    if let Some(face) = get_font_face(font_id, size) {
        return face;
    }
    if let Some(face) = closest_font_face(font_id, size) {
        return face;
    }
    // Rasterize bounded strikes; extreme sizes use the same outline face with
    // the scale ratio below rather than falling back to handwritten bitmaps.
    outline::face(font_id, size.min(96))
        .or_else(|| outline::face(FONT_APPLICATION, size.min(96)))
        .expect("bundled font must be valid")
        .0
}

pub fn get_font_face_scaled(font_id: i16, size: i16) -> (&'static FontFace, i16) {
    let face = get_font_face_or_default(font_id, size);
    (face, (size.max(1) / face.size.max(1)).max(1))
}

pub fn get_font_face_scale_ratio(font_id: i16, size: i16) -> (&'static FontFace, i32, i32) {
    let requested_size = if size == 0 { 12 } else { size }.max(1);
    let (face, _) = get_font_face_scaled(font_id, requested_size);
    (face, i32::from(requested_size), i32::from(face.size.max(1)))
}

pub fn get_macroman_glyph(
    font_id: i16,
    size: i16,
    mac_code: u8,
) -> Option<(&'static Glyph, &'static [u8])> {
    let resolved = get_font_face_or_default(font_id, size);
    let (font_id, size) = (resolved.font_id, resolved.size);
    if let Some(face) = RESOURCE_MACROMAN_FACES
        .lock()
        .expect("resource Mac Roman font cache poisoned")
        .get(&(font_id, size))
        .copied()
    {
        if let Some(hit) = face.glyphs.iter().find(|entry| entry.mac_code == mac_code) {
            return Some((&hit.glyph, face.data));
        }
    }
    if get_override_font_face(font_id, size).is_none()
        && !RESOURCE_FACES
            .lock()
            .expect("resource font cache poisoned")
            .contains_key(&(font_id, size))
    {
        // In the Mac OS 8.1 Chicago 12 strike both currency signs fill their cells.
        if font_id == FONT_CHICAGO && size == 12 {
            const POUND: Glyph = Glyph {
                width: 7,
                height: 9,
                origin_x: 0,
                origin_y: -9,
                advance: 7,
                data_offset: 0,
            };
            const YEN: Glyph = Glyph { width: 8, advance: 8, ..POUND };
            static POUND_INK: LazyLock<[u8; 63]> = LazyLock::new(|| {
                rows(7, [0x1e, 0x30, 0x30, 0x30, 0x7c, 0x30, 0x30, 0x30, 0x3f])
            });
            static YEN_INK: LazyLock<[u8; 72]> = LazyLock::new(|| {
                rows(8, [0xe3, 0x62, 0x76, 0x3c, 0x18, 0x7e, 0x18, 0x7e, 0x18])
            });
            match mac_code {
                0xA3 => return Some((&POUND, &*POUND_INK)),
                0xB4 => return Some((&YEN, &*YEN_INK)),
                _ => {}
            }
        }
        // Mac OS 8.1 Chicago 12 uses the same ring and spacing for ® and ©.
        if font_id == FONT_CHICAGO && size == 12 && matches!(mac_code, 0xA8 | 0xA9) {
            const SIGN: Glyph = Glyph {
                width: 8,
                height: 8,
                origin_x: 1,
                origin_y: -8,
                advance: 9,
                data_offset: 0,
            };
            const REGISTERED: [u8; 64] = sign_bitmap([0xB9, 0xA5, 0xB9, 0xA5]);
            const COPYRIGHT: [u8; 64] = sign_bitmap([0x99, 0xA5, 0xA1, 0x99]);

            const fn sign_bitmap(middle: [u8; 4]) -> [u8; 64] {
                let [a, b, c, d] = middle;
                let rows = [0x3C, 0x42, a, b, c, d, 0x42, 0x3C];
                let mut ink = [0; 64];
                let mut i = 0;
                while i < ink.len() {
                    if rows[i / 8] & (0x80 >> (i % 8)) != 0 {
                        ink[i] = 255;
                    }
                    i += 1;
                }
                ink
            }
            return Some((&SIGN, if mac_code == 0xA8 { &REGISTERED } else { &COPYRIGHT }));
        }
        // Mac OS 8.1 Chicago 12 gives each guillemet an eight-pixel cell.
        if font_id == FONT_CHICAGO && size == 12 && matches!(mac_code, 0xC7 | 0xC8) {
            const GUILLEMET: Glyph = Glyph {
                width: 6,
                height: 6,
                origin_x: 1,
                origin_y: -6,
                advance: 8,
                data_offset: 0,
            };
            const OPEN: [u8; 36] = [
                0, 0, 255, 0, 0, 255,
                0, 255, 255, 0, 255, 255,
                255, 255, 0, 255, 255, 0,
                255, 255, 0, 255, 255, 0,
                0, 255, 255, 0, 255, 255,
                0, 0, 255, 0, 0, 255,
            ];
            const CLOSE: [u8; 36] = [
                255, 0, 0, 255, 0, 0,
                255, 255, 0, 255, 255, 0,
                0, 255, 255, 0, 255, 255,
                0, 255, 255, 0, 255, 255,
                255, 255, 0, 255, 255, 0,
                255, 0, 0, 255, 0, 0,
            ];
            return Some((&GUILLEMET, if mac_code == 0xC7 { &OPEN } else { &CLOSE }));
        }
        // Chicago 12 on Mac OS 8.1 gives curly single quotes a four-pixel cell.
        if font_id == FONT_CHICAGO && size == 12 && matches!(mac_code, 0xD4 | 0xD5) {
            const QUOTE: Glyph = Glyph {
                width: 2,
                height: 4,
                origin_x: 1,
                origin_y: -9,
                advance: 4,
                data_offset: 0,
            };
            const OPEN: [u8; 8] = [0, 255, 255, 0, 255, 255, 255, 255];
            const CLOSE: [u8; 8] = [255, 255, 255, 255, 0, 255, 255, 0];
            return Some((&QUOTE, if mac_code == 0xD4 { &OPEN } else { &CLOSE }));
        }
        // Mac OS 8.1 Chicago 12 gives each double quote a seven-pixel cell.
        if font_id == FONT_CHICAGO && size == 12 && matches!(mac_code, 0xD2 | 0xD3) {
            const QUOTE: Glyph = Glyph {
                width: 5,
                height: 4,
                origin_x: 1,
                origin_y: -9,
                advance: 7,
                data_offset: 0,
            };
            const OPEN: [u8; 20] = [
                0, 255, 0, 0, 255,
                255, 0, 0, 255, 0,
                255, 255, 0, 255, 255,
                255, 255, 0, 255, 255,
            ];
            const CLOSE: [u8; 20] = [
                255, 255, 0, 255, 255,
                255, 255, 0, 255, 255,
                0, 255, 0, 0, 255,
                255, 0, 0, 255, 0,
            ];
            return Some((&QUOTE, if mac_code == 0xD2 { &OPEN } else { &CLOSE }));
        }
        // Mac OS 8.1 Chicago 12 leaves a pixel on each side of both dashes.
        if font_id == FONT_CHICAGO && size == 12 && matches!(mac_code, 0xD0 | 0xD1) {
            const EN_DASH: Glyph = Glyph {
                width: 4,
                height: 2,
                origin_x: 1,
                origin_y: -5,
                advance: 6,
                data_offset: 0,
            };
            const EM_DASH: Glyph = Glyph {
                width: 8,
                advance: 10,
                ..EN_DASH
            };
            return Some(if mac_code == 0xD0 {
                (&EN_DASH, &[255; 8])
            } else {
                (&EM_DASH, &[255; 16])
            });
        }
        // Mac OS 8.1 Chicago 12 uses three two-pixel dots in a ten-pixel cell.
        if font_id == FONT_CHICAGO && size == 12 && mac_code == 0xC9 {
            const ELLIPSIS: Glyph = Glyph {
                width: 8,
                height: 2,
                origin_x: 1,
                origin_y: -2,
                advance: 10,
                data_offset: 0,
            };
            const INK: [u8; 16] = [
                255, 255, 0, 255, 255, 0, 255, 255,
                255, 255, 0, 255, 255, 0, 255, 255,
            ];
            return Some((&ELLIPSIS, &INK));
        }
        // Chicago 12 on Mac OS 8.1 centres a five-pixel bullet in a
        // seven-pixel cell. The bundled outline yields a smaller square.
        if font_id == FONT_CHICAGO && size == 12 && mac_code == 0xA5 {
            const BULLET: Glyph = Glyph {
                width: 5,
                height: 5,
                origin_x: 1,
                origin_y: -7,
                advance: 7,
                data_offset: 0,
            };
            const INK: [u8; 25] = {
                let mut pixels = [255; 25];
                pixels[0] = 0;
                pixels[4] = 0;
                pixels[20] = 0;
                pixels[24] = 0;
                pixels
            };
            return Some((&BULLET, &INK));
        }
        // Shift-Option-K ($F0) and Control-T share Chicago's Apple symbol.
        // The bundled outline returns a missing-glyph box for U+F8FF.
        if mac_code == 0xF0 {
            if let Some(symbol) = system_control_glyph(font_id, size, '\x14') {
                return Some(symbol);
            }
        }
        if let Some((_, face)) = outline::face(font_id, size) {
            return face
                .glyphs
                .iter()
                .find(|entry| entry.mac_code == mac_code)
                .map(|entry| (&entry.glyph, face.data));
        }
    }
    None
}

/// No separate bitmap italic strikes are bundled. QuickDraw callers synthesize
/// the requested style from the selected font.
pub fn get_italic_glyph(
    _font_id: i16,
    _size: i16,
    _ch: char,
) -> Option<(&'static Glyph, &'static [u8])> {
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn bold_times_takes_its_bold_face_from_twelve_points_unless_a_guest_strike_stands_in() {
        use super::families::FONT_BUNDLED_ROMAN_BOLD as BOLD_FACE;
        assert_eq!(styled_face(FONT_TIMES, 12, 1), (BOLD_FACE, 0));
        assert_eq!(
            styled_face(FONT_TIMES, 0, 1),
            (BOLD_FACE, 0),
            "size 0 is 12"
        );
        assert_eq!(
            styled_face(FONT_NEWYORK, 20, 0x05),
            (BOLD_FACE, 0x04),
            "underline stays"
        );
        // Measured on Mac OS 9.0: bold is synthesized at 9 and 10 points;
        // 11 and smaller sizes are not measured and stay synthesized.
        for size in [8, 9, 10, 11] {
            assert_eq!(styled_face(FONT_TIMES, size, 1), (FONT_TIMES, 1), "{size}");
        }
        assert_eq!(
            styled_face(FONT_TIMES, 20, 0x03),
            (FONT_TIMES, 0x03),
            "bold italic"
        );
        assert_eq!(styled_face(FONT_TIMES, 20, 0), (FONT_TIMES, 0));
        assert_eq!(styled_face(FONT_HELVETICA, 20, 1), (FONT_HELVETICA, 1));
        // A guest strike for the family at that size is drawn as before.
        assert_eq!(styled_face(FONT_TIMES, 37, 1), (BOLD_FACE, 0));
        let mut strike = vec![0u8; 44];
        for (at, value) in [
            (2, 65u16),
            (4, 65),
            (6, 4),
            (12, 8),
            (14, 4),
            (16, 12),
            (18, 4),
            (24, 1),
            (36, 4),
            (38, 8),
            (40, 4),
            (42, 4),
        ] {
            strike[at..at + 2].copy_from_slice(&value.to_be_bytes());
        }
        assert!(register_resource_font_strike_for_family(FONT_TIMES, 37, &strike));
        assert_eq!(styled_face(FONT_TIMES, 37, 1), (FONT_TIMES, 1));
    }

    #[test]
    fn built_in_families_report_mac_os_9_line_metrics_unless_a_guest_or_override_strike_stands_in()
    {
        use super::families::*;
        // GetFontInfo on Mac OS 9.0, bitmaps preferred: family, size, bold,
        // then ascent / descent / widMax / leading. Each family has rule
        // sizes and, where it has them, exception sizes.
        for (font, size, bold, [ascent, descent, wid_max, leading]) in [
            (FONT_CHICAGO, 9, 0, [9, 2, 12, 1]),
            (FONT_CHICAGO, 20, 1, [20, 5, 26, 2]),
            (FONT_CHICAGO, 47, 0, [47, 12, 61, 4]),
            (FONT_NEWYORK, 9, 0, [10, 2, 12, 0]),
            (FONT_NEWYORK, 10, 1, [10, 2, 14, 0]),
            (FONT_NEWYORK, 15, 1, [15, 4, 21, 1]),
            (FONT_GENEVA, 10, 1, [10, 2, 12, 1]),
            (FONT_GENEVA, 12, 0, [12, 3, 16, 1]),
            (FONT_GENEVA, 47, 0, [47, 12, 62, 4]),
            (FONT_MONACO, 9, 0, [9, 2, 6, 0]),
            (FONT_MONACO, 12, 0, [12, 3, 15, 1]),
            (FONT_MONACO, 20, 1, [20, 5, 26, 2]),
            (FONT_PALATINO, 10, 1, [9, 3, 13, 0]),
            (FONT_PALATINO, 15, 1, [12, 4, 15, 0]),
            (FONT_PALATINO, 47, 0, [39, 13, 54, 0]),
            (FONT_TIMES, 9, 0, [8, 2, 9, 1]),
            (FONT_TIMES, 10, 1, [9, 2, 11, 1]),
            (FONT_TIMES, 12, 0, [9, 3, 12, 0]),
            (FONT_TIMES, 15, 1, [11, 4, 15, 0]),
            (FONT_TIMES, 20, 1, [15, 5, 20, 0]),
            (FONT_TIMES, 47, 0, [35, 12, 47, 0]),
            (FONT_HELVETICA, 9, 0, [8, 2, 9, 1]),
            (FONT_HELVETICA, 15, 1, [12, 3, 15, 0]),
            (FONT_HELVETICA, 47, 0, [36, 11, 48, 0]),
            (FONT_COURIER, 10, 1, [9, 2, 10, 1]),
            (FONT_COURIER, 12, 0, [9, 3, 10, 0]),
            (FONT_COURIER, 20, 1, [15, 5, 17, 0]),
            (FONT_SYMBOL, 9, 0, [10, 3, 9, 0]),
            (FONT_SYMBOL, 12, 0, [8, 4, 13, 0]),
            (FONT_SYMBOL, 20, 1, [14, 6, 21, 0]),
        ] {
            let metrics = classic_font_info(font, size, bold).expect("built-in family");
            assert_eq!(
                [
                    metrics.ascent,
                    metrics.descent,
                    metrics.wid_max,
                    metrics.leading
                ],
                [ascent, descent, wid_max, leading],
                "family {font} size {size} bold {bold}"
            );
        }
        // Size 0 is 12; the application font is Geneva; other families have
        // no classic metrics.
        assert_eq!(classic_font_info(FONT_TIMES, 0, 0).unwrap().ascent, 9);
        assert_eq!(
            classic_font_info(FONT_APPLICATION, 12, 0).unwrap().wid_max,
            16
        );
        assert!(classic_font_info(FONT_VENICE, 12, 0).is_none());
        assert!(classic_font_info(1234, 12, 0).is_none());

        // A guest strike is drawn with its own metrics, both at its size and,
        // for Symbol, which has no bundled face, at the sizes it stands in for.
        assert!(classic_font_info(FONT_SYMBOL, 14, 0).is_some());
        let mut strike = vec![0u8; 44];
        for (at, value) in [
            (2, 65u16),
            (4, 65),
            (6, 4),
            (12, 8),
            (14, 4),
            (16, 12),
            (18, 4),
            (24, 1),
            (36, 4),
            (38, 8),
            (40, 4),
            (42, 4),
        ] {
            strike[at..at + 2].copy_from_slice(&value.to_be_bytes());
        }
        assert!(classic_font_info(FONT_TIMES, 41, 0).is_some());
        assert!(register_resource_font_strike_for_family(
            FONT_TIMES, 41, &strike
        ));
        assert!(classic_font_info(FONT_TIMES, 41, 0).is_none());
        assert!(register_resource_font_strike_for_family(
            FONT_SYMBOL,
            12,
            &strike
        ));
        assert!(classic_font_info(FONT_SYMBOL, 12, 0).is_none());
        assert!(classic_font_info(FONT_SYMBOL, 14, 0).is_none());

        // So does a SYSTEMLESS_ORIGINAL_FONTS_DIR strike.
        assert!(classic_font_info(FONT_COURIER, 43, 0).is_some());
        let blob = distinctive_override_blob(FONT_COURIER, 43);
        let face: &'static FontFace = Box::leak(Box::new(FontFace {
            font_id: blob.font_id,
            size: blob.size,
            metrics: blob.metrics,
            glyphs: Box::leak(blob.glyphs.into_boxed_slice()),
            data: Box::leak(blob.data.into_boxed_slice()),
        }));
        struct RemoveOverride;
        impl Drop for RemoveOverride {
            fn drop(&mut self) {
                let mut cache = OVERRIDES.lock().unwrap();
                cache.faces.remove(&(FONT_COURIER, 43));
                OVERRIDE_ANY.store(!cache.faces.is_empty(), Ordering::Release);
            }
        }
        let _ = get_override_font_face(FONT_COURIER, 43);
        let _remove = RemoveOverride;
        OVERRIDES
            .lock()
            .unwrap()
            .faces
            .insert((FONT_COURIER, 43), face);
        OVERRIDE_ANY.store(true, Ordering::Release);
        assert!(classic_font_info(FONT_COURIER, 43, 0).is_none());
    }

    use super::*;
    use std::fs;

    pub(super) fn minimal_nfnt() -> Vec<u8> {
        // One encoded character plus the missing-character glyph. The bitmap
        // is one row by one word; location and offset/width tables follow it.
        let mut bytes = vec![0u8; 38];
        bytes[2..4].copy_from_slice(&32u16.to_be_bytes()); // firstChar
        bytes[4..6].copy_from_slice(&32u16.to_be_bytes()); // lastChar
        bytes[6..8].copy_from_slice(&1u16.to_be_bytes()); // widMax
        bytes[14..16].copy_from_slice(&1u16.to_be_bytes()); // fRectHeight
        bytes[16..18].copy_from_slice(&9u16.to_be_bytes()); // owTLoc: 16 + 9*2 = 34
        bytes[18..20].copy_from_slice(&1u16.to_be_bytes()); // ascent
        bytes[24..26].copy_from_slice(&1u16.to_be_bytes()); // rowWords
        bytes[26] = 0xC0; // one pixel for each of the two glyphs
        bytes[28..30].copy_from_slice(&0u16.to_be_bytes());
        bytes[30..32].copy_from_slice(&1u16.to_be_bytes());
        bytes[32..34].copy_from_slice(&2u16.to_be_bytes());
        bytes[34..36].copy_from_slice(&1u16.to_be_bytes()); // offset 0, advance 1
        bytes[36..38].copy_from_slice(&1u16.to_be_bytes());
        bytes
    }

    #[test]
    fn fond_associations_map_arbitrary_bitmap_resource_ids() {
        let mut fond = vec![0u8; 66];
        fond[2..4].copy_from_slice(&1234u16.to_be_bytes()); // redundant ffFamID
        fond[52..54].copy_from_slice(&1u16.to_be_bytes()); // two entries minus one
        fond[54..56].copy_from_slice(&12u16.to_be_bytes());
        fond[56..58].copy_from_slice(&0u16.to_be_bytes());
        fond[58..60].copy_from_slice(&42u16.to_be_bytes());
        fond[60..62].copy_from_slice(&18u16.to_be_bytes());
        fond[62..64].copy_from_slice(&1u16.to_be_bytes());
        fond[64..66].copy_from_slice(&(-32000i16 as u16).to_be_bytes());

        assert_eq!(
            parse_fond_associations(16000, &fond),
            Some(vec![
                FondAssociation {
                    family_id: 16000,
                    size: 12,
                    style: 0,
                    font_resource_id: 42,
                },
                FondAssociation {
                    family_id: 16000,
                    size: 18,
                    style: 1,
                    font_resource_id: -32000,
                },
            ])
        );
    }

    #[test]
    fn resource_strike_can_register_under_fond_family_and_size() {
        let family_id = 30001;
        assert!(register_resource_font_strike_for_family(
            family_id,
            17,
            &minimal_nfnt(),
        ));
        let face = get_font_face(family_id, 17).expect("FOND-associated face should resolve");
        assert_eq!(face.font_id, family_id);
        assert_eq!(face.size, 17);
        assert_eq!(face.metrics.ascent, 1);
    }

    #[test]
    fn function_key_glyph_prefers_the_guest_bitmap_and_has_system_ink() {
        let mut font = minimal_nfnt();
        font[2..4].copy_from_slice(&16u16.to_be_bytes());
        font[4..6].copy_from_slice(&16u16.to_be_bytes());
        assert!(register_resource_font_strike_for_family(30016, 17, &font));
        let (guest, data) = crate::quickdraw::text::get_glyph(30016, 17, '\u{10}').unwrap();
        assert_eq!(
            (guest.width, guest.advance, data[guest.data_offset]),
            (1, 1, 255)
        );
        let (system, data) = crate::quickdraw::text::get_glyph(0, 12, '\u{10}').unwrap();
        assert_eq!((system.width, system.height, system.origin_x, system.advance), (5, 10, 1, 9));
        let stem: Vec<_> = data.chunks_exact(5).take(7).map(|row| row[2]).collect();
        assert_eq!(stem, [255, 255, 0, 255, 255, 0, 255]);
    }

    #[test]
    fn chicago_control_f_draws_a_chevron_with_escapes_advance() {
        // Mac OS 8.1 ModalDialog, Chicago 12. Both cells are 11 pixels wide.
        for size in [0, 12] {
            let (glyph, ink) = crate::quickdraw::text::get_glyph(0, size, '\x06').unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.origin_x, glyph.origin_y), (7, 5, 2, -9));
            assert_eq!(glyph.advance, 11);
            assert_eq!(ink, rows::<35>(7, [8, 28, 54, 119, 34]));
        }
    }

    #[test]
    fn chicago_control_letters_preserve_symbol_spacing_and_ink() {
        // Mac OS 8.1 Backgammon field, Control-B/Escape/G/N/O after "abc".
        let mut advance = 0;
        for (ch, width, middle) in [
            ('\x02', 10, 0x3fb), ('\x1b', 9, 0x021), ('\x07', 12, 0x060),
            ('\x0e', 4, 0x9), ('\x0f', 4, 0x9),
        ] {
            let (glyph, ink) = crate::quickdraw::text::get_glyph(0, 12, ch).unwrap();
            assert_eq!((glyph.width, glyph.height, glyph.origin_x, glyph.origin_y), (width, 9, 1, -9));
            assert_eq!(glyph.advance, width + 2);
            let row = ink.chunks_exact(width as usize).nth(4).unwrap();
            assert_eq!(row.iter().fold(0u16, |bits, &p| (bits << 1) | u16::from(p != 0)), middle);
            advance += glyph.advance;
        }
        assert_eq!(advance, 49);
    }

    #[test]
    fn chicago_modal_control_symbols_match_mac_os_81() {
        // Backgammon player name after "abc". Rows are relative to the baseline.
        for (ch, advance, y, expected) in [
            ('\n', 16, -5, 0x2103),
            ('\x11', 11, -9, 0xc6), ('\x12', 11, -4, 0x198),
            ('\x13', 9, -4, 0x7f), ('\x14', 11, -10, 4),
            ('\x15', 6, -5, 9), ('\x16', 6, -5, 9),
            ('\x17', 16, -5, 0x3021), ('\x18', 12, -5, 0x3eb),
            ('\x19', 9, 0, 12), ('\x1a', 12, -5, 0x35f),
        ] {
            let (glyph, ink) = crate::quickdraw::text::get_glyph(0, 12, ch).unwrap();
            assert_eq!(glyph.advance, advance, "{ch:?}");
            let row = ink[glyph.data_offset..].chunks_exact(glyph.width as usize)
                .nth((y - glyph.origin_y) as usize).unwrap();
            let bits = row.iter().fold(0u16, |bits, &p| (bits << 1) | u16::from(p != 0));
            assert_eq!(bits, expected, "{ch:?}");
        }
    }

    #[test]
    fn chicago_home_and_end_match_modal_field_spacing() {
        let (home, _) = crate::quickdraw::text::get_glyph(0, 12, '\u{1}').unwrap();
        assert_eq!((home.width, home.height, home.origin_x, home.advance), (4, 9, 1, 6));
        let (end, ink) = crate::quickdraw::text::get_glyph(0, 12, '\u{4}').unwrap();
        assert_eq!((end.width, end.height, end.origin_x, end.origin_y, end.advance), (11, 7, 1, -9, 13));
        let rows: Vec<_> = ink.chunks_exact(11)
            .map(|row| row.iter().fold(0u16, |bits, &p| (bits << 1) | u16::from(p != 0)))
            .collect();
        assert_eq!(rows, [0x7ff, 0x7ff, 0x020, 0x070, 0x0d8, 0x18c, 0x306]);
    }

    #[test]
    fn chicago_currency_signs_match_mac_os_81() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        for (code, ch, expected) in [
            ('\u{a3}', '£', ["..####.", ".##....", ".##....", ".##....", "#####..", ".##....", ".##....", ".##....", ".######"]),
            ('\u{b4}', '¥', ["###...##", ".##...#.", ".###.##.", "..####..", "...##...", ".######.", "...##...", ".######.", "...##..."]),
        ] {
            for (glyph, ink) in [
                get_glyph(0, 12, code).unwrap(),
                get_unicode_glyph(0, 12, ch).unwrap(),
            ] {
                let width = expected[0].len();
                assert_eq!((glyph.width as usize, glyph.height), (width, 9));
                assert_eq!((glyph.origin_x, glyph.origin_y), (0, -9));
                assert_eq!(glyph.advance as usize, width);
                let pixels = expected.concat().bytes().map(|b| if b == b'#' { 255 } else { 0 }).collect::<Vec<_>>();
                assert_eq!(ink, pixels);
            }
        }
    }

    #[test]
    fn chicago_circled_signs_match_mac_os_81_ink_and_spacing() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        for (code, ch, rows) in [
            ('\u{a9}', '©', ["..####..", ".#....#.", "#..##..#", "#.#..#.#", "#.#....#", "#..##..#", ".#....#.", "..####.."]),
            ('\u{a8}', '®', ["..####..", ".#....#.", "#.###..#", "#.#..#.#", "#.###..#", "#.#..#.#", ".#....#.", "..####.."]),
        ] {
            for (glyph, ink) in [
                get_glyph(0, 12, code).unwrap(),
                get_unicode_glyph(0, 12, ch).unwrap(),
            ] {
                assert_eq!((glyph.width, glyph.height), (8, 8));
                assert_eq!((glyph.origin_x, glyph.origin_y), (1, -8));
                assert_eq!(glyph.advance, 9);
                assert_eq!(ink.len(), 64);
                for (actual, row) in ink.chunks_exact(8).zip(rows) {
                    let expected = row.bytes().map(|b| if b == b'#' { 255 } else { 0 });
                    assert!(actual.iter().copied().eq(expected));
                }
            }
        }
    }

    #[test]
    fn chicago_guillemets_match_mac_os_81_ink_and_spacing() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        for (code, ch, rows) in [
            ('\u{c7}', '«', ["..#..#", ".##.##", "##.##.", "##.##.", ".##.##", "..#..#"]),
            ('\u{c8}', '»', ["#..#..", "##.##.", ".##.##", ".##.##", "##.##.", "#..#.."]),
        ] {
            for (glyph, ink) in [
                get_glyph(0, 12, code).unwrap(),
                get_unicode_glyph(0, 12, ch).unwrap(),
            ] {
                assert_eq!((glyph.width, glyph.height), (6, 6));
                assert_eq!((glyph.origin_x, glyph.origin_y), (1, -6));
                assert_eq!(glyph.advance, 8);
                assert_eq!(ink.len(), 36);
                for (actual, row) in ink.chunks_exact(6).zip(rows) {
                    let expected = row.bytes().map(|b| if b == b'#' { 255 } else { 0 });
                    assert!(actual.iter().copied().eq(expected));
                }
            }
        }
    }

    #[test]
    fn chicago_single_quotes_match_mac_os_81_ink_and_spacing() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        for (code, ch, rows) in [
            ('\u{d4}', '‘', [".#", "#.", "##", "##"]),
            ('\u{d5}', '’', ["##", "##", ".#", "#."]),
        ] {
            for (glyph, ink) in [
                get_glyph(0, 12, code).unwrap(),
                get_unicode_glyph(0, 12, ch).unwrap(),
            ] {
                assert_eq!((glyph.width, glyph.height), (2, 4));
                assert_eq!((glyph.origin_x, glyph.origin_y), (1, -9));
                assert_eq!(glyph.advance, 4);
                assert_eq!(ink.len(), 8);
                for (actual, row) in ink.chunks_exact(2).zip(rows) {
                    let expected = row.bytes().map(|b| if b == b'#' { 255 } else { 0 });
                    assert!(actual.iter().copied().eq(expected));
                }
            }
        }
    }

    #[test]
    fn chicago_double_quotes_match_mac_os_81_ink_and_spacing() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        for (code, ch, rows) in [
            ('\u{d2}', '“', [".#..#", "#..#.", "##.##", "##.##"]),
            ('\u{d3}', '”', ["##.##", "##.##", ".#..#", "#..#."]),
        ] {
            for (glyph, ink) in [
                get_glyph(0, 12, code).unwrap(),
                get_unicode_glyph(0, 12, ch).unwrap(),
            ] {
                assert_eq!((glyph.width, glyph.height), (5, 4));
                assert_eq!((glyph.origin_x, glyph.origin_y), (1, -9));
                assert_eq!(glyph.advance, 7);
                assert_eq!(ink.len(), 20);
                for (actual, row) in ink.chunks_exact(5).zip(rows) {
                    let expected = row.bytes().map(|b| if b == b'#' { 255 } else { 0 });
                    assert!(actual.iter().copied().eq(expected));
                }
            }
        }
    }

    #[test]
    fn chicago_dashes_match_mac_os_81_ink_and_spacing() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        for (code, ch, width) in [('\u{d0}', '–', 4), ('\u{d1}', '—', 8)] {
            for (glyph, ink) in [
                get_glyph(0, 12, code).unwrap(),
                get_unicode_glyph(0, 12, ch).unwrap(),
            ] {
                assert_eq!((glyph.width, glyph.height), (width, 2));
                assert_eq!((glyph.origin_x, glyph.origin_y), (1, -5));
                assert_eq!(glyph.advance, width + 2);
                assert_eq!(ink, vec![255; usize::from(width) * 2]);
            }
        }
    }

    #[test]
    fn chicago_ellipsis_matches_mac_os_81_ink_and_spacing() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        for (glyph, ink) in [
            get_glyph(0, 12, '\u{c9}').unwrap(),
            get_unicode_glyph(0, 12, '…').unwrap(),
        ] {
            assert_eq!((glyph.width, glyph.height, glyph.advance), (8, 2, 10));
            assert_eq!((glyph.origin_x, glyph.origin_y), (1, -2));
            assert_eq!(ink.len(), 16);
            for row in ink.chunks_exact(8) {
                assert_eq!(row, [255, 255, 0, 255, 255, 0, 255, 255]);
            }
        }
    }

    #[test]
    fn chicago_bullet_matches_mac_os_81_ink_and_spacing() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        for (glyph, ink) in [
            get_glyph(0, 12, '\u{a5}').unwrap(),
            get_unicode_glyph(0, 12, '•').unwrap(),
        ] {
            assert_eq!((glyph.width, glyph.height, glyph.advance), (5, 5, 7));
            assert_eq!((glyph.origin_x, glyph.origin_y), (1, -7));
            let rows: Vec<_> = ink
                .chunks(5)
                .map(|row| row.iter().fold(0u8, |bits, &p| (bits << 1) | u8::from(p != 0)))
                .collect();
            assert_eq!(rows, [14, 31, 31, 31, 14]);
        }
    }

    #[test]
    fn chicago_mac_roman_apple_matches_the_system_symbol() {
        use crate::quickdraw::text::{get_glyph, get_unicode_glyph};

        let (_, symbol) = get_glyph(0, 12, '\x14').unwrap();
        for (glyph, ink) in [
            get_glyph(0, 12, '\u{f0}').unwrap(),
            get_unicode_glyph(0, 12, '\u{f8ff}').unwrap(),
        ] {
            assert_eq!((glyph.width, glyph.height, glyph.advance), (8, 10, 11));
            assert_eq!((glyph.origin_x, glyph.origin_y), (1, -10));
            assert_eq!(ink, symbol);
        }
    }

    #[test]
    fn chicago_help_key_draws_a_hollow_up_arrow() {
        let (glyph, ink) = crate::quickdraw::text::get_glyph(0, 12, '\u{5}').unwrap();
        assert_eq!((glyph.width, glyph.height, glyph.advance), (12, 9, 14));
        let rows: Vec<_> = ink.chunks_exact(12)
            .map(|row| row.iter().fold(0u16, |bits, &p| (bits << 1) | u16::from(p != 0)))
            .collect();
        assert_eq!(rows, [0x060, 0x0f0, 0x198, 0x30c, 0x606, 0xf0f, 0x108, 0x108, 0x1f8]);
    }

    #[test]
    fn chicago_page_keys_have_mirrored_arrows_and_equal_advance() {
        let (up, left) = crate::quickdraw::text::get_glyph(0, 12, '\u{b}').unwrap();
        let (down, right) = crate::quickdraw::text::get_glyph(0, 12, '\u{c}').unwrap();
        assert_eq!((up.advance, down.advance), (14, 14));
        assert_eq!((left[60], left[0], left[34]), (255, 0, 255));
        for (a, b) in left.chunks_exact(12).zip(right.chunks_exact(12)) {
            assert!(a.iter().eq(b.iter().rev()));
        }
    }

    #[test]
    fn application_font_control_glyphs_follow_geneva() {
        for byte in ['\u{4}', '\u{10}'] {
            let rendered = |family| {
                crate::quickdraw::text::get_glyph(family, 12, byte).map(|(glyph, data)| {
                    let pixels = usize::from(glyph.width) * usize::from(glyph.height);
                    let ink = &data[glyph.data_offset..glyph.data_offset + pixels];
                    (glyph.width, glyph.height, glyph.origin_x, glyph.origin_y, glyph.advance, ink)
                })
            };
            assert_eq!(rendered(FONT_APPLICATION), rendered(FONT_GENEVA));
        }
    }

    #[test]
    fn resource_font_can_draw_del_character() {
        let mut font = minimal_nfnt();
        font[2..4].copy_from_slice(&127u16.to_be_bytes());
        font[4..6].copy_from_slice(&127u16.to_be_bytes());
        assert!(register_resource_font_strike_for_family(30002, 17, &font));
        let (glyph, data) = crate::quickdraw::text::get_glyph(30002, 17, '\u{7f}').unwrap();
        assert_eq!(glyph.width, 1);
        assert_eq!(data[glyph.data_offset], 255);
    }

    #[test]
    fn resource_font_without_space_advances_without_missing_symbol_ink() {
        // Civilization's nation fonts encode no space ('!' only here), so
        // char 32 maps to the missing symbol. QuickDraw's DrawText loop
        // handles 32 before the missing-glyph lookup and draws nothing.
        let mut font = minimal_nfnt();
        font[2..4].copy_from_slice(&33u16.to_be_bytes());
        font[4..6].copy_from_slice(&33u16.to_be_bytes());
        assert!(register_resource_font_strike_for_family(30003, 17, &font));
        let (space, _) = crate::quickdraw::text::get_glyph(30003, 17, ' ').unwrap();
        assert_eq!((space.width, space.advance), (0, 1));
        let (bang, data) = crate::quickdraw::text::get_glyph(30003, 17, '!').unwrap();
        assert_eq!(bang.width, 1);
        assert_eq!(data[bang.data_offset], 255);
    }

    fn distinctive_override_blob(font_id: i16, size: i16) -> override_format::Blob {
        let glyphs: Vec<Glyph> = (0..override_format::GLYPH_COUNT)
            .map(|_| Glyph {
                width: 0,
                height: 0,
                advance: 13,
                origin_x: 0,
                origin_y: 0,
                data_offset: 0,
            })
            .collect();
        override_format::Blob {
            font_id,
            size,
            style: override_format::STYLE_PLAIN,
            metrics: FontMetrics {
                ascent: 99,
                descent: 11,
                wid_max: 13,
                leading: 7,
            },
            glyphs,
            data: vec![],
        }
    }

    #[test]
    fn bundled_families_rasterize_requested_sizes() {
        for id in [
            FONT_CHICAGO,
            FONT_GENEVA,
            FONT_MONACO,
            FONT_PALATINO,
            FONT_HELVETICA,
            FONT_COURIER,
        ] {
            for size in [9, 12, 17, 40, 96] {
                let (face, numerator, denominator) = get_font_face_scale_ratio(id, size);
                assert_eq!((face.font_id, face.size), (id, size));
                assert_eq!(numerator, denominator);
                assert_eq!(face.glyphs.len(), 95);
            }
        }
    }

    #[test]
    fn bundled_chicago_12_matches_mac_os_9_character_widths() {
        let face = outline::face(FONT_CHICAGO, 12).unwrap().0;
        let advance = |byte: u8| u32::from(face.glyphs[usize::from(byte - b' ')].advance);
        assert_eq!((advance(b' '), advance(b'#'), advance(b'%')), (4, 10, 11));
        assert_eq!((b'a'..=b'z').map(advance).sum::<u32>(), 198);
    }

    #[test]
    fn space_has_advance_and_no_ink() {
        // ASCII 0x20 space: must carry a positive advance (otherwise
        // strings collapse) and must render no ink. Some faces encode
        // space as a minimal empty bitmap rather than a strictly
        // zero-sized one, so assert by scanning the data slice rather
        // than the width/height fields.
        let face = get_font_face(FONT_GENEVA, 12).unwrap();
        let space = &face.glyphs[0];
        assert!(space.advance > 0, "space must advance");
        let len = (space.width as usize) * (space.height as usize);
        let data_slice = &face.data[space.data_offset..space.data_offset + len];
        assert!(
            data_slice.iter().all(|&b| b == 0),
            "space must render no ink"
        );
    }

    #[test]
    fn override_directory_entries_win_over_bundled_faces() {
        let dir = std::env::temp_dir().join(format!(
            "systemless-font-override-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&dir).unwrap();

        let blob_path = dir.join("chicago_12_plain.bin");
        let mut buf = Vec::new();
        override_format::write_blob(&mut buf, &distinctive_override_blob(FONT_CHICAGO, 12))
            .unwrap();
        fs::write(&blob_path, &buf).unwrap();

        let overrides = override_format::load_directory(&dir);
        let face = get_font_face_with_overrides(&overrides, FONT_CHICAGO, 12)
            .expect("chicago 12 should resolve");
        assert_eq!(face.metrics.ascent, 99, "override should win over bundled");
        assert_eq!(face.metrics.descent, 11);
        assert_eq!(face.glyphs.len(), override_format::GLYPH_COUNT as usize);
        assert!(
            face.glyphs.iter().all(|g| g.advance == 13),
            "all override glyphs carry the fingerprint advance"
        );

        let geneva = get_font_face_with_overrides(&overrides, FONT_GENEVA, 12)
            .expect("bundled geneva 12 still there");
        assert_ne!(
            geneva.metrics.ascent, 99,
            "non-overridden face must keep built-in systemless metrics"
        );

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn explicit_geneva9_override_keeps_its_own_metrics() {
        let mut overrides = HashMap::new();
        let blob = distinctive_override_blob(FONT_GENEVA, 9);
        let face = Box::leak(Box::new(FontFace {
            font_id: blob.font_id,
            size: blob.size,
            metrics: blob.metrics,
            glyphs: Box::leak(blob.glyphs.into_boxed_slice()),
            data: Box::leak(blob.data.into_boxed_slice()),
        }));
        overrides.insert((FONT_GENEVA, 9), &*face);

        let resolved = get_font_face_with_overrides(&overrides, FONT_GENEVA, 9)
            .expect("explicit Geneva 9 override");
        assert!(resolved.glyphs.iter().all(|glyph| glyph.advance == 13));
        assert_eq!(resolved.metrics.wid_max, 13);
        assert!(std::ptr::eq(resolved, face));
    }
}

/// Original bundled outline bytes for Resource-Manager-visible font handles.
pub(crate) fn bundled_font_bytes(font_id: i16) -> Option<&'static [u8]> {
    bundled::bytes(font_id)
}
