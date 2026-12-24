//! Guest FONT, NFNT, FOND and sfnt resource decoding.
use super::*;

/// Bitmap strikes supplied by the currently loaded Classic Mac application.
/// The decoded storage is leaked deliberately: font resources are tiny and
/// glyph references are handed through the renderer as `'static` slices.
/// A Systemless process hosts one guest application, while replacement lets a
/// later resource fork with the same family/size take precedence.
pub(super) static RESOURCE_FACES: LazyLock<Mutex<HashMap<(i16, i16), &'static FontFace>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
pub(super) static RESOURCE_MACROMAN_FACES: LazyLock<
    Mutex<HashMap<(i16, i16), &'static MacRomanFace>>,
> = LazyLock::new(|| Mutex::new(HashMap::new()));
pub(super) static RESOURCE_OUTLINE_FONTS: LazyLock<Mutex<HashMap<i16, &'static [u8]>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

type DecodedFace = (&'static FontFace, Option<&'static MacRomanFace>);

/// The most memory kept for fonts from resource files. Fonts stay allocated
/// after their file closes, because drawing holds `'static` references to them.
const FONT_STORAGE_LIMIT: usize = 128 << 20;

static FONT_STORAGE: LazyLock<Mutex<FontStorage>> =
    LazyLock::new(|| Mutex::new(FontStorage::new(FONT_STORAGE_LIMIT)));

/// Every font loaded from a resource file so far, so that opening a file again
/// reuses its fonts. A font that does not fit in `limit` is not loaded, and its
/// family is drawn as if the file did not contain it.
struct FontStorage {
    limit: usize,
    used: usize,
    /// Bitmap strikes with their resource bytes, by family and size.
    strikes: HashMap<(i16, i16), Vec<(Box<[u8]>, DecodedFace)>>,
    outlines: HashSet<&'static [u8]>,
    /// Faces rasterized from an outline, by its address, the family and the
    /// size.
    rasterized: HashMap<(usize, i16, i16), DecodedFace>,
}

impl FontStorage {
    fn new(limit: usize) -> Self {
        Self {
            limit,
            used: 0,
            strikes: HashMap::new(),
            outlines: HashSet::new(),
            rasterized: HashMap::new(),
        }
    }

    /// Account for `size` more bytes if they fit.
    fn reserve(&mut self, size: usize) -> bool {
        let fits = size <= self.limit.saturating_sub(self.used);
        if fits {
            self.used += size;
        }
        fits
    }
}

fn lock_storage(storage: &Mutex<FontStorage>) -> std::sync::MutexGuard<'_, FontStorage> {
    storage.lock().expect("font storage poisoned")
}

/// The memory a decoded face with `glyphs` and `extended` glyphs and
/// `coverage` bytes occupies.
fn face_storage_size(glyphs: usize, extended: usize, coverage: usize) -> usize {
    glyphs * size_of::<Glyph>()
        + extended * size_of::<MacRomanGlyph>()
        + coverage
        + size_of::<FontFace>()
        + size_of::<MacRomanFace>()
}

fn use_resource_face(family_id: i16, size: i16, (face, extended): DecodedFace) {
    RESOURCE_FACES
        .lock()
        .expect("resource font cache poisoned")
        .insert((family_id, size), face);
    let mut extended_faces = RESOURCE_MACROMAN_FACES
        .lock()
        .expect("resource Mac Roman font cache poisoned");
    match extended {
        Some(extended) => extended_faces.insert((family_id, size), extended),
        None => extended_faces.remove(&(family_id, size)),
    };
}

/// Stop using the faces rasterized from any outline of a family, leaving its
/// bitmap strikes.
fn discard_rasterized_faces(storage: &Mutex<FontStorage>, family_id: i16) {
    let rasterized = lock_storage(storage)
        .rasterized
        .iter()
        .filter(|((_, family, _), _)| *family == family_id)
        .map(|((_, _, size), (face, _))| (*size, *face))
        .collect::<Vec<_>>();
    for (size, face) in rasterized {
        let in_use = RESOURCE_FACES
            .lock()
            .expect("resource font cache poisoned")
            .get(&(family_id, size))
            .is_some_and(|used| std::ptr::eq(*used, face));
        if in_use {
            unregister_resource_font_strike(family_id, size);
        }
    }
}

fn resource_word(data: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_be_bytes([
        *data.get(offset)?,
        *data.get(offset + 1)?,
    ]))
}

/// One entry from a font family (`FOND`) resource's association table.
///
/// `font_resource_id` identifies an `NFNT`, `FONT`, or `sfnt` resource;
/// unlike old-style `FONT` IDs, an `NFNT` ID does not encode its family or
/// point size. *Inside Macintosh: Text* (1993), pp. 4-47–4-48 and 4-95–4-96.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FondAssociation {
    pub family_id: i16,
    pub size: i16,
    pub style: u16,
    pub font_resource_id: i16,
}

/// Decode the mandatory association table that immediately follows a
/// `FOND` resource's 52-byte `FamRec` header.
pub(crate) fn parse_fond_associations(
    fond_resource_id: i16,
    bytes: &[u8],
) -> Option<Vec<FondAssociation>> {
    const FAM_REC_LEN: usize = 52;
    const ASSOCIATION_LEN: usize = 6;
    let count_minus_one = resource_word(bytes, FAM_REC_LEN)? as i16;
    if count_minus_one < -1 {
        return None;
    }
    let count = usize::try_from(i32::from(count_minus_one) + 1).ok()?;
    let table_len = count.checked_mul(ASSOCIATION_LEN)?;
    let table_end = FAM_REC_LEN.checked_add(2)?.checked_add(table_len)?;
    if table_end > bytes.len() {
        return None;
    }

    let mut associations = Vec::with_capacity(count);
    for index in 0..count {
        let offset = FAM_REC_LEN + 2 + index * ASSOCIATION_LEN;
        associations.push(FondAssociation {
            // The family number used by Font Manager clients is the FOND
            // resource ID. FamRec.ffFamID redundantly records that value.
            family_id: fond_resource_id,
            size: resource_word(bytes, offset)? as i16,
            style: resource_word(bytes, offset + 2)?,
            font_resource_id: resource_word(bytes, offset + 4)? as i16,
        });
    }
    Some(associations)
}

/// The font number and point size in the ID of a `FONT` resource. Size 0 marks
/// the resource whose name is the family name. Numbers above 255 make the
/// signed resource ID negative. *Inside Macintosh* Volume I (1985), p. I-234.
pub(crate) fn font_resource_family_and_size(resource_id: i16) -> (i16, i16) {
    ((resource_id as u16 >> 7) as i16, resource_id & 0x7F)
}

/// Decode a classic `FONT` bitmap strike whose resource ID uses the original
/// `family * 128 + pointSize` encoding. `NFNT` resources normally use the
/// arbitrary IDs recorded by a `FOND` association table and should call
/// [`register_resource_font_strike_for_family`] instead.
pub(crate) fn register_resource_font_strike(resource_id: i16, bytes: &[u8]) -> bool {
    let (family_id, size) = font_resource_family_and_size(resource_id);
    if size <= 0 {
        return false;
    }
    register_resource_font_strike_for_family(family_id, size, bytes)
}

/// Decode and register a bitmap strike under the family and point size from
/// its `FOND` association entry. The resource bytes stay in the user's
/// application; Systemless expands their 1-bit glyph bitmap into the same
/// runtime coverage representation used by its built-in faces.
pub(crate) fn register_resource_font_strike_for_family(
    family_id: i16,
    size: i16,
    bytes: &[u8],
) -> bool {
    register_strike(&FONT_STORAGE, family_id, size, bytes)
}

fn register_strike(storage: &Mutex<FontStorage>, family_id: i16, size: i16, bytes: &[u8]) -> bool {
    const HEADER_LEN: usize = 26;
    if family_id < 0 || size <= 0 || bytes.len() < HEADER_LEN {
        return false;
    }
    let decoded = lock_storage(storage)
        .strikes
        .get(&(family_id, size))
        .and_then(|strikes| strikes.iter().find(|(source, _)| **source == *bytes))
        .map(|(_, decoded)| *decoded);
    if let Some(decoded) = decoded {
        use_resource_face(family_id, size, decoded);
        return true;
    }

    let first_char = resource_word(bytes, 2)
        .map(usize::from)
        .unwrap_or(usize::MAX);
    let last_char = resource_word(bytes, 4).map(usize::from).unwrap_or(0);
    let wid_max = resource_word(bytes, 6).map(|v| v as i16).unwrap_or(0);
    let kern_max = resource_word(bytes, 8).map(|v| v as i16).unwrap_or(0);
    let f_rect_height = resource_word(bytes, 14).map(usize::from).unwrap_or(0);
    let ow_t_loc = resource_word(bytes, 16).map(usize::from).unwrap_or(0);
    let ascent = resource_word(bytes, 18).map(|v| v as i16).unwrap_or(0);
    let descent = resource_word(bytes, 20).map(|v| v as i16).unwrap_or(0);
    let leading = resource_word(bytes, 22).map(|v| v as i16).unwrap_or(0);
    let row_words = resource_word(bytes, 24).map(usize::from).unwrap_or(0);
    if first_char > last_char
        || last_char > 255
        || f_rect_height == 0
        || f_rect_height > u8::MAX as usize
        || row_words == 0
    {
        return false;
    }

    let bitmap_len = match row_words
        .checked_mul(2)
        .and_then(|row_bytes| row_bytes.checked_mul(f_rect_height))
    {
        Some(len) => len,
        None => return false,
    };
    let location_offset = HEADER_LEN + bitmap_len;
    // One glyph per encoded character plus the missing-character glyph; the
    // location table has one additional terminal entry.
    let glyph_count = last_char - first_char + 2;
    let location_count = glyph_count + 1;
    let location_end = match location_offset.checked_add(location_count * 2) {
        Some(end) => end,
        None => return false,
    };
    // FontRec.owTLoc is measured in words from the owTLoc field itself
    // (byte offset 16), not from the start of the resource.
    let ow_offset = match 16usize.checked_add(ow_t_loc * 2) {
        Some(offset) => offset,
        None => return false,
    };
    if HEADER_LEN + bitmap_len > bytes.len()
        || location_end > bytes.len()
        || ow_offset < location_end
        || ow_offset.saturating_add(glyph_count * 2) > bytes.len()
    {
        return false;
    }
    let bitmap_width = row_words * 16;
    let missing_index = last_char - first_char + 1;
    let mut coverage = Vec::new();

    let mut decode_index = |mut index: usize| -> Option<Glyph> {
        if index >= glyph_count {
            index = missing_index;
        }
        let mut ow = resource_word(bytes, ow_offset + index * 2)?;
        if ow == 0xFFFF && index != missing_index {
            index = missing_index;
            ow = resource_word(bytes, ow_offset + index * 2)?;
        }
        if ow == 0xFFFF {
            return None;
        }
        let start = resource_word(bytes, location_offset + index * 2)? as usize;
        let end = resource_word(bytes, location_offset + (index + 1) * 2)? as usize;
        if end < start || end > bitmap_width || end - start > u8::MAX as usize {
            return None;
        }
        let width = end - start;
        let data_offset = coverage.len();
        coverage.reserve(width.saturating_mul(f_rect_height));
        let row_bytes = row_words * 2;
        for row in 0..f_rect_height {
            let row_start = HEADER_LEN + row * row_bytes;
            for column in start..end {
                let byte = *bytes.get(row_start + column / 8)?;
                let mask = 0x80 >> (column & 7);
                coverage.push(if byte & mask != 0 { 255 } else { 0 });
            }
        }
        // The offset byte is unsigned; adding the (normally negative)
        // kernMax converts it to the signed displacement from the pen.
        let origin_x = kern_max.saturating_add(i16::from((ow >> 8) as u8));
        Some(Glyph {
            width: width as u8,
            height: f_rect_height as u8,
            advance: (ow & 0x00FF) as u8,
            origin_x: origin_x.clamp(i8::MIN as i16, i8::MAX as i16) as i8,
            origin_y: (-ascent).clamp(i8::MIN as i16, i8::MAX as i16) as i8,
            data_offset,
        })
    };

    let mut ascii = Vec::with_capacity(95);
    for code in 0x20usize..=0x7E {
        let index = code
            .checked_sub(first_char)
            .filter(|_| code <= last_char)
            .unwrap_or(missing_index);
        let mut glyph = decode_index(index).unwrap_or(Glyph {
            width: 0,
            height: 0,
            advance: wid_max.clamp(0, u8::MAX as i16) as u8,
            origin_x: 0,
            origin_y: 0,
            data_offset: 0,
        });
        if code == 0x20 {
            // QuickDraw never images the space character: DrawText.a's
            // character loop tests for 32 before the missing-glyph lookup
            // and only advances the pen by the width table's space entry
            // (SPACECH). Fonts that omit the space (Civilization's nation
            // fonts) would otherwise paint the missing-symbol bar.
            glyph.width = 0;
        }
        ascii.push(glyph);
    }
    let mut macroman = Vec::new();
    // Some application icon fonts use DEL as an ordinary glyph.
    for code in [4usize, 0x10].into_iter().chain(0x7F..=0xFF) {
        let index = if (first_char..=last_char).contains(&code) {
            code - first_char
        } else if matches!(code, 4 | 0x10) {
            missing_index
        } else {
            continue;
        };
        if let Some(glyph) = decode_index(index) {
            macroman.push(MacRomanGlyph {
                mac_code: code as u8,
                glyph,
            });
        }
    }

    let stored = bytes.len() + face_storage_size(ascii.len(), macroman.len(), coverage.len());
    if !lock_storage(storage).reserve(stored) {
        return false;
    }
    let coverage: &'static [u8] = Box::leak(coverage.into_boxed_slice());
    let ascii: &'static [Glyph] = Box::leak(ascii.into_boxed_slice());
    let face: &'static FontFace = Box::leak(Box::new(FontFace {
        font_id: family_id,
        size,
        metrics: FontMetrics {
            ascent,
            descent,
            wid_max,
            leading,
        },
        glyphs: ascii,
        data: coverage,
    }));
    let extended = (!macroman.is_empty()).then(|| {
        &*Box::leak(Box::new(MacRomanFace {
            font_id: family_id,
            size,
            glyphs: Box::leak(macroman.into_boxed_slice()),
            data: coverage,
        }))
    });
    lock_storage(storage)
        .strikes
        .entry((family_id, size))
        .or_default()
        .push((bytes.into(), (face, extended)));
    use_resource_face(family_id, size, (face, extended));
    true
}

/// Register a scalable `sfnt` resource for lazy rasterization at the point
/// size requested by QuickDraw. Inside Macintosh: Text (1993), pp. 4-47–4-48
/// and 4-97–4-98, describes `sfnt` resources as the outline data associated
/// with a FOND and specifies that the Font Manager scales outline fonts.
pub(crate) fn register_resource_outline_font(family_id: i16, bytes: &[u8]) -> bool {
    register_outline(&FONT_STORAGE, family_id, bytes)
}

fn register_outline(storage: &Mutex<FontStorage>, family_id: i16, bytes: &[u8]) -> bool {
    if family_id < 0 || skrifa::FontRef::new(bytes).is_err() {
        return false;
    }
    let bytes = {
        let mut storage = lock_storage(storage);
        match storage.outlines.get(bytes) {
            Some(bytes) => *bytes,
            None => {
                if !storage.reserve(bytes.len()) {
                    return false;
                }
                let bytes: &'static [u8] = Box::leak(bytes.into());
                storage.outlines.insert(bytes);
                bytes
            }
        }
    };
    discard_rasterized_faces(storage, family_id);
    RESOURCE_OUTLINE_FONTS
        .lock()
        .expect("resource outline font cache poisoned")
        .insert(family_id, bytes);
    true
}

pub(crate) fn unregister_resource_font_strike(family_id: i16, size: i16) {
    RESOURCE_FACES
        .lock()
        .expect("resource font cache poisoned")
        .remove(&(family_id, size));
    RESOURCE_MACROMAN_FACES
        .lock()
        .expect("resource Mac Roman font cache poisoned")
        .remove(&(family_id, size));
}

pub(crate) fn unregister_resource_outline_font(family_id: i16) {
    unregister_outline(&FONT_STORAGE, family_id);
}

fn unregister_outline(storage: &Mutex<FontStorage>, family_id: i16) {
    discard_rasterized_faces(storage, family_id);
    RESOURCE_OUTLINE_FONTS
        .lock()
        .expect("resource outline font cache poisoned")
        .remove(&family_id);
}

pub(super) fn rasterize_resource_outline_face(
    font_id: i16,
    size: i16,
) -> Option<&'static FontFace> {
    rasterize_outline(&FONT_STORAGE, font_id, size)
}

fn rasterize_outline(
    storage: &Mutex<FontStorage>,
    font_id: i16,
    size: i16,
) -> Option<&'static FontFace> {
    if !(1..=96).contains(&size) {
        return None;
    }
    let bytes = RESOURCE_OUTLINE_FONTS
        .lock()
        .expect("resource outline font cache poisoned")
        .get(&font_id)
        .copied()?;
    let key = (bytes.as_ptr() as usize, font_id, size);
    let known = {
        let storage = lock_storage(storage);
        let known = storage.rasterized.get(&key).copied();
        // Rasterizing allocates the face, so its size is only known afterwards.
        if known.is_none() && storage.used >= storage.limit {
            return None;
        }
        known
    };
    let (face, extended) = match known {
        Some(known) => known,
        None => {
            let (face, extended) = outline::rasterize(font_id, size, bytes, None, None)?;
            let mut storage = lock_storage(storage);
            storage.used = storage.used.saturating_add(face_storage_size(
                face.glyphs.len(),
                extended.glyphs.len(),
                face.data.len(),
            ));
            storage.rasterized.insert(key, (face, Some(extended)));
            (face, Some(extended))
        }
    };
    use_resource_face(font_id, size, (face, extended));
    Some(face)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinct_files_for_one_family_and_size_use_bounded_storage() {
        let (family, size) = (30_022, 9);
        let storage = Mutex::new(FontStorage::new(20_000));
        // Each file has its own strike: the same glyphs with another ascent.
        let strike = |file: u16| {
            let mut bytes = super::super::tests::minimal_nfnt();
            bytes[18..20].copy_from_slice(&file.to_be_bytes());
            bytes
        };
        let in_use = || {
            RESOURCE_FACES
                .lock()
                .unwrap()
                .get(&(family, size))
                .map(|face| face.metrics.ascent)
        };
        assert!(register_strike(&storage, family, size, &strike(1)));
        let first = get_font_face(family, size).unwrap();

        let mut loaded = 1;
        for file in 2..200 {
            let registered = register_strike(&storage, family, size, &strike(file));
            loaded += usize::from(registered);
            // Close the file, and use the font of the one still open again.
            unregister_resource_font_strike(family, size);
            assert_eq!(in_use(), None);
            assert!(register_strike(&storage, family, size, &strike(1)));
            assert!(std::ptr::eq(get_font_face(family, size).unwrap(), first));
            let storage = lock_storage(&storage);
            assert!(storage.used <= storage.limit);
            assert_eq!(storage.strikes[&(family, size)].len(), loaded);
        }
        assert!((2..199).contains(&loaded), "{loaded} files were loaded");

        // A font that does not fit leaves the font in use alone.
        assert!(!register_strike(&storage, family, size, &strike(300)));
        assert_eq!(in_use(), Some(1));
        let used = lock_storage(&storage).used;
        // The second file's font was kept, so it needs no more storage.
        assert!(register_strike(&storage, family, size, &strike(2)));
        assert_eq!(in_use(), Some(2));
        assert_eq!(lock_storage(&storage).used, used);
        unregister_resource_font_strike(family, size);
    }

    #[test]
    fn outlines_and_their_faces_use_bounded_storage() {
        let family = 30_023;
        let mono = include_bytes!("urw/NimbusMonoPS-Regular.ttf").as_slice();
        let sans = include_bytes!("noto/NotoSansSymbols2-Regular.ttf").as_slice();
        // Room for one outline and little more.
        let storage = Mutex::new(FontStorage::new(mono.len() + 1));
        assert!(register_outline(&storage, family, mono));
        assert!(!register_outline(&storage, family, sans));
        let face = rasterize_outline(&storage, family, 12).unwrap();
        // That face used up the storage; faces already drawn stay available.
        assert!(rasterize_outline(&storage, family, 13).is_none());
        assert!(std::ptr::eq(
            rasterize_outline(&storage, family, 12).unwrap(),
            face
        ));
        unregister_outline(&storage, family);
        assert!(register_outline(&storage, family, mono));
        assert!(std::ptr::eq(
            rasterize_outline(&storage, family, 12).unwrap(),
            face
        ));
        assert_eq!(lock_storage(&storage).outlines.len(), 1);
        assert_eq!(lock_storage(&storage).rasterized.len(), 1);
        unregister_outline(&storage, family);
    }
}
