use super::*;

fn word(data: &mut [u8], at: usize, value: u16) {
    data[at..at + 2].copy_from_slice(&value.to_be_bytes());
}
fn long(data: &mut [u8], at: usize, value: u32) {
    data[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

/// Synthetic cmap/header carrier only; not an engine-renderable or licensed font.
fn sfnt(format: u16) -> Vec<u8> {
    let subtable = if format == 12 {
        let groups = [(32_u32, 126_u32, 1_u32), (233, 233, 100), (0x1f600, 0x1f600, 101)];
        let mut data = vec![0; 16 + groups.len() * 12];
        word(&mut data, 0, 12);
        let length = data.len() as u32;
        long(&mut data, 4, length);
        long(&mut data, 12, groups.len() as u32);
        for (i, (start, end, glyph)) in groups.iter().copied().enumerate() {
            long(&mut data, 16 + i * 12, start);
            long(&mut data, 20 + i * 12, end);
            long(&mut data, 24 + i * 12, glyph);
        }
        data
    } else {
        let values = [4_u16, 32, 0, 4, 4, 1, 0, 126, 0xffff, 0, 32, 0xffff, 0xffe1, 1, 0, 0];
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    };
    let mut cmap = vec![0; 12];
    word(&mut cmap, 2, 1);
    word(&mut cmap, 4, 3);
    word(&mut cmap, 6, if format == 12 { 10 } else { 1 });
    long(&mut cmap, 8, 12);
    cmap.extend(subtable);
    from_cmap(cmap)
}

fn from_cmap(cmap: Vec<u8>) -> Vec<u8> {
    let mut head = vec![0; 54];
    long(&mut head, 12, 0x5f0f3cf5);
    word(&mut head, 18, 1000);
    word(&mut head, 36, 0);
    word(&mut head, 38, (-200_i16) as u16);
    word(&mut head, 40, 1000);
    word(&mut head, 42, 800);
    let mut hhea = vec![0; 36];
    word(&mut hhea, 10, 600);
    let mut maxp = vec![0; 6];
    word(&mut maxp, 4, 128);
    let tables = [(*b"cmap", cmap), (*b"head", head), (*b"hhea", hhea), (*b"maxp", maxp)];
    let mut data = vec![0; 12 + tables.len() * 16];
    data[0..4].copy_from_slice(b"\0\x01\0\0");
    word(&mut data, 4, tables.len() as u16);
    for (i, (tag, table)) in tables.into_iter().enumerate() {
        while data.len() % 4 != 0 { data.push(0); }
        let offset = data.len() as u32;
        data[12 + i * 16..16 + i * 16].copy_from_slice(&tag);
        long(&mut data, 20 + i * 16, offset);
        long(&mut data, 24 + i * 16, table.len() as u32);
        data.extend(table);
    }
    data
}

fn configured(format: u16) -> (tempfile::TempDir, TextSettings) {
    let root = tempfile::tempdir().unwrap();
    let canonical = root.path().canonicalize().unwrap();
    let path = canonical.join("font's é %.ttf");
    let data = sfnt(format);
    std::fs::write(&path, &data).unwrap();
    let settings = TextSettings::incompris(CaptionFont { file: path, sha256: hash(&data) });
    (root, settings)
}

#[test]
fn larger_default_preserves_reference_opacity_and_width_based_vertical_margin() {
    let (_root, settings) = configured(12);
    assert_eq!(settings.style.size_width_basis_points, 400);
    assert_eq!(settings.style.margin_x_width_basis_points, 200);
    assert_eq!(settings.style.margin_y_width_basis_points, 200);
    let binding = bind(&settings, 1920, 1080, &CancellationToken::default()).unwrap();
    assert_eq!(binding.payload.font_size_pixels, 76);
    assert_eq!(binding.payload.margin_x_pixels, 38);
    assert_eq!(binding.payload.margin_y_pixels, 38);
    let program = filter(&binding).unwrap();
    assert!(program.contains("fontcolor=0xffffff@0.4500"));
    assert!(program.contains("x=w-text_w-38:y=h-text_h-38"));
}

#[test]
fn unicode_and_grammar_metacharacters_stay_in_asset_bytes_not_the_filter() {
    let (_root, mut settings) = configured(12);
    settings.text = "é:'%\\ 😀".into();
    let binding = bind(&settings, 1920, 1080, &CancellationToken::default()).unwrap();
    let program = filter(&binding).unwrap();
    assert!(!program.contains(&settings.text));
    assert!(!program.contains(settings.font.file.to_str().unwrap()));
    assert!(program.contains("textfile=watermark.txt:expansion=none"));
    assert_eq!(binding.payload.text_sha256, hash(settings.text.as_bytes()));
}

#[test]
fn same_program_with_different_assets_has_a_different_complete_filter_identity() {
    let (_root, settings) = configured(12);
    let first = bind(&settings, 1920, 1080, &CancellationToken::default()).unwrap();
    let mut changed = settings.clone();
    changed.text = "Othername".into();
    let second = bind(&changed, 1920, 1080, &CancellationToken::default()).unwrap();
    assert_eq!(filter(&first).unwrap(), filter(&second).unwrap());
    assert_ne!(first.filter_sha256(), second.filter_sha256());
    let mut font = std::fs::read(&settings.font.file).unwrap();
    font.extend(b"new pinned synthetic trailing bytes");
    std::fs::write(&changed.font.file, &font).unwrap();
    changed.font.sha256 = hash(&font);
    let third = bind(&changed, 1920, 1080, &CancellationToken::default()).unwrap();
    assert_eq!(filter(&second).unwrap(), filter(&third).unwrap());
    assert_ne!(second.filter_sha256(), third.filter_sha256());
}

#[test]
fn missing_glyph_and_unsupported_non_bmp_cmap_are_refused() {
    let (_root, mut settings) = configured(4);
    let binding = bind(&settings, 1920, 1080, &CancellationToken::default()).unwrap();
    assert_eq!(binding.payload.font_facts.cmap_format, 4);
    settings.text = "😀".into();
    assert!(bind(&settings, 1920, 1080, &CancellationToken::default()).is_err());
    let (_root, mut settings) = configured(12);
    settings.text = "Ж".into();
    assert!(bind(&settings, 1920, 1080, &CancellationToken::default()).is_err());
}

#[test]
fn bounded_font_parser_refuses_truncation_overlaps_and_invalid_metrics() {
    let original = sfnt(12);
    for length in [0, 4, 11, 50, original.len() - 1] {
        assert!(font::inspect(&original[..length], "Incompris").is_err());
    }
    let mut overlap = original.clone();
    let offset = u32::from_be_bytes(overlap[20..24].try_into().unwrap());
    long(&mut overlap, 36, offset);
    assert!(font::inspect(&overlap, "Incompris").is_err());
    let mut unsupported = original.clone();
    unsupported[12..16].copy_from_slice(b"fvar");
    assert!(font::inspect(&unsupported, "Incompris").is_err());
}

#[test]
fn text_and_style_bounds_do_not_silently_shrink_or_normalize() {
    let (_root, settings) = configured(12);
    for text in ["", " ", "line\nbreak", "control\u{85}", "line\u{2028}break", "line\u{2029}break"] {
        let mut request = settings.clone();
        request.text = text.into();
        assert!(request.validate().is_err());
    }
    let mut oversized = settings.clone();
    oversized.text = "a".repeat(129);
    assert!(oversized.validate().is_err());
    assert!(bind(&settings, 16, 16, &CancellationToken::default()).is_err());
    let mut unsafe_style = settings.clone();
    unsafe_style.style.foreground = "white:evil=1".into();
    assert!(unsafe_style.validate().is_err());
    unsafe_style = settings.clone();
    unsafe_style.style.size_width_basis_points = 2500;
    assert!(bind(&unsafe_style, 320, 180, &CancellationToken::default()).is_err());
}

#[test]
fn source_font_drift_and_cancelled_binding_do_not_acquire_asset_authority() {
    let (_root, settings) = configured(12);
    let token = CancellationToken::default();
    let binding = bind(&settings, 1920, 1080, &token).unwrap();
    std::fs::write(&settings.font.file, b"changed").unwrap();
    assert!(recheck(&binding, &token).is_err());
    let token = CancellationToken::default();
    token.cancel();
    let error = bind(&settings, 1920, 1080, &token).unwrap_err();
    assert_eq!(error.category(), crate::ErrorCategory::Execution);
}

#[cfg(unix)]
#[test]
fn materialized_assets_are_exact_new_only_and_rechecked_for_both_share_passes() {
    let (_root, settings) = configured(12);
    let binding = bind(&settings, 1920, 1080, &CancellationToken::default()).unwrap();
    let work = tempfile::tempdir().unwrap();
    let path = work.path().canonicalize().unwrap();
    let token = CancellationToken::default();
    materialize(&binding, &path, &token, 0).unwrap();
    assert_eq!(std::fs::read(path.join(TEXT_FILENAME)).unwrap(), settings.text.as_bytes());
    assert_eq!(std::fs::read(path.join(FONT_FILENAME)).unwrap(), std::fs::read(&settings.font.file).unwrap());
    verify_materialized(&binding, &path, &token).unwrap();
    assert!(materialize(&binding, &path, &token, 0).is_err());
    std::fs::write(path.join(TEXT_FILENAME), b"tampered").unwrap();
    assert!(verify_materialized(&binding, &path, &token).is_err());
}

#[test]
fn unicode_cmap_conflicts_refuse_instead_of_selecting_an_arbitrary_first_table() {
    let original = sfnt(12);
    let offset = u32::from_be_bytes(original[20..24].try_into().unwrap()) as usize;
    let length = u32::from_be_bytes(original[24..28].try_into().unwrap()) as usize;
    let selected = &original[offset + 12..offset + length];
    let mut cmap = vec![0; 20];
    word(&mut cmap, 2, 2);
    word(&mut cmap, 4, 0);
    word(&mut cmap, 6, 4);
    long(&mut cmap, 8, 20);
    word(&mut cmap, 12, 3);
    word(&mut cmap, 14, 10);
    long(&mut cmap, 16, (20 + selected.len()) as u32);
    cmap.extend(selected);
    cmap.extend(selected);
    let consistent = from_cmap(cmap.clone());
    assert!(font::inspect(&consistent, "Incompris").is_ok());
    let second = 20 + selected.len();
    long(&mut cmap, second + 24, 2);
    let conflicting = from_cmap(cmap);
    assert!(font::inspect(&conflicting, "Incompris").is_err());
}
