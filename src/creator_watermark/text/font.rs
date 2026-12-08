//! Bounded static single-face SFNT cmap/metric admission, not shaping approval.
use crate::creator_watermark::invalid;
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FontFacts {
    pub units_per_em: u16,
    pub maximum_advance_units: u16,
    pub bounding_width_units: u32,
    pub bounding_height_units: u32,
    pub mapped_characters: u16,
    pub cmap_format: u16,
}

fn bytes(data: &[u8], offset: usize, length: usize) -> Result<&[u8]> {
    let end = offset.checked_add(length).ok_or_else(|| invalid("font range overflow"))?;
    data.get(offset..end).ok_or_else(|| invalid("font range is truncated"))
}
fn word(data: &[u8], offset: usize) -> Result<u16> {
    let b = bytes(data, offset, 2)?;
    Ok(u16::from_be_bytes([b[0], b[1]]))
}
fn long(data: &[u8], offset: usize) -> Result<u32> {
    let b = bytes(data, offset, 4)?;
    Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

fn table<'a>(tables: &BTreeMap<[u8; 4], &'a [u8]>, tag: &[u8; 4]) -> Result<&'a [u8]> {
    tables.get(tag).copied().ok_or_else(|| invalid("font lacks a required static SFNT table"))
}

fn mapped4(cmap: &[u8], codepoint: u32, glyph_count: u16) -> Result<u16> {
    if codepoint > 0xffff {
        return Err(invalid("selected font cmap cannot map the requested Unicode text"));
    }
    let length = usize::from(word(cmap, 2)?);
    let cmap = bytes(cmap, 0, length)?;
    let doubled = usize::from(word(cmap, 6)?);
    if doubled == 0 || doubled % 2 != 0 || doubled / 2 > 8192 {
        return Err(invalid("font cmap segment count is unsupported"));
    }
    let count = doubled / 2;
    let minimum = 16 + count * 8;
    if length < minimum || word(cmap, 14 + count * 2)? != 0 {
        return Err(invalid("font cmap arrays are invalid"));
    }
    let ends = 14;
    let starts = 16 + count * 2;
    let deltas = 16 + count * 4;
    let ranges = 16 + count * 6;
    let glyphs = 16 + count * 8;
    let mut previous = None;
    let mut selected = None;
    for index in 0..count {
        let start = word(cmap, starts + index * 2)?;
        let end = word(cmap, ends + index * 2)?;
        if start > end || previous.is_some_and(|last| start <= last) {
            return Err(invalid("font cmap segments overlap or are unordered"));
        }
        previous = Some(end);
        let range = usize::from(word(cmap, ranges + index * 2)?);
        if range != 0 {
            let base = ranges + index * 2;
            let first = base.checked_add(range).ok_or_else(|| invalid("font cmap range overflow"))?;
            let last = first.checked_add(usize::from(end - start) * 2)
                .ok_or_else(|| invalid("font cmap glyph range overflow"))?;
            if range % 2 != 0 || first < glyphs || bytes(cmap, last, 2).is_err() {
                return Err(invalid("font cmap glyph range is outside its table"));
            }
        }
        if codepoint >= u32::from(start) && codepoint <= u32::from(end) {
            let raw = if range == 0 {
                codepoint as u16
            } else {
                word(cmap, ranges + index * 2 + range + (codepoint as usize - usize::from(start)) * 2)?
            };
            let glyph = if range != 0 && raw == 0 { 0 }
                else { raw.wrapping_add(word(cmap, deltas + index * 2)?) };
            selected = Some(glyph);
        }
    }
    if previous != Some(0xffff) {
        return Err(invalid("font cmap requires its final sentinel segment"));
    }
    let glyph = selected.unwrap_or(0);
    if glyph == 0 || glyph >= glyph_count {
        return Err(invalid("selected font has no admitted cmap glyph for the requested text"));
    }
    Ok(glyph)
}

fn mapped12(cmap: &[u8], codepoint: u32, glyph_count: u16) -> Result<u16> {
    if word(cmap, 2)? != 0 {
        return Err(invalid("font cmap reserved field is invalid"));
    }
    let length = usize::try_from(long(cmap, 4)?)
        .map_err(|_| invalid("font cmap length is unsupported"))?;
    let cmap = bytes(cmap, 0, length)?;
    let count = usize::try_from(long(cmap, 12)?)
        .map_err(|_| invalid("font cmap group count is unsupported"))?;
    if count == 0 || count > 65_536 || length != 16 + count * 12 {
        return Err(invalid("font cmap group inventory is unsupported"));
    }
    let mut previous = None;
    let mut selected = 0_u32;
    for index in 0..count {
        let start = long(cmap, 16 + index * 12)?;
        let end = long(cmap, 20 + index * 12)?;
        let glyph = long(cmap, 24 + index * 12)?;
        let last_glyph = glyph.checked_add(end.checked_sub(start)
            .ok_or_else(|| invalid("font cmap group is reversed"))?)
            .ok_or_else(|| invalid("font cmap glyph overflow"))?;
        if end > 0x10ffff || previous.is_some_and(|last| start <= last)
            || last_glyph >= u32::from(glyph_count)
        {
            return Err(invalid("font cmap groups overlap or exceed glyph/Unicode bounds"));
        }
        previous = Some(end);
        if codepoint >= start && codepoint <= end {
            selected = glyph + codepoint - start;
        }
    }
    if selected == 0 {
        return Err(invalid("selected font has no admitted cmap glyph for the requested text"));
    }
    u16::try_from(selected).map_err(|_| invalid("font cmap glyph exceeds its static profile"))
}

/// Checks selected codepoint mapping and global metrics only. This does not
/// validate a font engine, complex shaping, kerning, appearance or licensing.
pub(super) fn inspect(data: &[u8], text: &str) -> Result<FontFacts> {
    let signature = bytes(data, 0, 4)?;
    if signature != b"\0\x01\0\0" && signature != b"OTTO" {
        return Err(invalid("creator text requires a pinned static single-face TTF/OTF font"));
    }
    let count = usize::from(word(data, 4)?);
    if count == 0 || count > 128 {
        return Err(invalid("font table count exceeds the static profile"));
    }
    let directory_end = 12 + count * 16;
    bytes(data, 0, directory_end)?;
    let mut tables = BTreeMap::new();
    let mut extents = Vec::new();
    for index in 0..count {
        let record = bytes(data, 12 + index * 16, 16)?;
        let tag = [record[0], record[1], record[2], record[3]];
        let offset = usize::try_from(long(record, 8)?).map_err(|_| invalid("font table offset unsupported"))?;
        let length = usize::try_from(long(record, 12)?).map_err(|_| invalid("font table length unsupported"))?;
        let end = offset.checked_add(length).ok_or_else(|| invalid("font table range overflow"))?;
        if length == 0 || offset < directory_end || offset % 4 != 0
            || tables.contains_key(&tag)
            || extents.iter().any(|&(a, b)| offset < b && a < end)
        {
            return Err(invalid("font table inventory is ambiguous or overlapping"));
        }
        tables.insert(tag, bytes(data, offset, length)?);
        extents.push((offset, end));
    }
    if tables.contains_key(b"fvar") || tables.contains_key(b"gvar") {
        return Err(invalid("initial creator text profile requires a static rather than variable font"));
    }
    let head = table(&tables, b"head")?;
    if long(head, 12)? != 0x5f0f3cf5 {
        return Err(invalid("font head marker is invalid"));
    }
    let units = word(head, 18)?;
    let xmin = i32::from(word(head, 36)? as i16);
    let ymin = i32::from(word(head, 38)? as i16);
    let xmax = i32::from(word(head, 40)? as i16);
    let ymax = i32::from(word(head, 42)? as i16);
    let advance = word(table(&tables, b"hhea")?, 10)?;
    let glyph_count = word(table(&tables, b"maxp")?, 4)?;
    if !(16..=16_384).contains(&units) || advance == 0 || glyph_count < 2
        || xmin >= xmax || ymin >= ymax
    {
        return Err(invalid("font metrics are outside the static text profile"));
    }
    let cmap = table(&tables, b"cmap")?;
    if word(cmap, 0)? != 0 {
        return Err(invalid("font cmap version is unsupported"));
    }
    let records = usize::from(word(cmap, 2)?);
    if records == 0 || records > 64 {
        return Err(invalid("font cmap inventory exceeds the static profile"));
    }
    bytes(cmap, 0, 4 + records * 8)?;
    let mut candidates = Vec::new();
    let mut offsets = std::collections::BTreeSet::new();
    let mut visits = 0_usize;
    for index in 0..records {
        let record = 4 + index * 8;
        let platform = word(cmap, record)?;
        let encoding = word(cmap, record + 2)?;
        if platform != 0 && !(platform == 3 && matches!(encoding, 1 | 10)) {
            continue;
        }
        let offset = usize::try_from(long(cmap, record + 4)?)
            .map_err(|_| invalid("font cmap offset unsupported"))?;
        if offset < 4 + records * 8 {
            return Err(invalid("font cmap subtable overlaps its records"));
        }
        let subtable = cmap.get(offset..).ok_or_else(|| invalid("font cmap subtable unavailable"))?;
        let format = word(subtable, 0)?;
        if !matches!(format, 4 | 12) {
            continue;
        }
        if offsets.insert(offset) {
            let entries = if format == 12 {
                usize::try_from(long(subtable, 12)?).map_err(|_| invalid("font cmap group count unsupported"))?
            } else { usize::from(word(subtable, 6)?) / 2 };
            visits = visits.checked_add(entries.checked_mul(text.chars().count())
                .ok_or_else(|| invalid("font cmap/text inspection budget overflow"))?)
                .ok_or_else(|| invalid("font cmap/text inspection budget overflow"))?;
            if candidates.len() >= 8 || visits > 1_048_576 {
                return Err(invalid("font cmap/text mapping exceeds the bounded inspection profile"));
            }
            candidates.push((format, subtable));
        }
    }
    if candidates.is_empty() {
        return Err(invalid("font has no supported Unicode cmap format4/12"));
    }
    for character in text.chars() {
        let point = u32::from(character);
        let mut mapped = None;
        for (format, subtable) in &candidates {
            // BMP-only tables cannot represent supplementary characters.
            if *format == 4 && point > 0xffff { continue; }
            let glyph = if *format == 12 { mapped12(subtable, point, glyph_count)? }
                else { mapped4(subtable, point, glyph_count)? };
            if mapped.is_some_and(|previous| previous != glyph) {
                return Err(invalid("supported Unicode cmap subtables disagree for selected text"));
            }
            mapped = Some(glyph);
        }
        if mapped.is_none() {
            return Err(invalid("font cmap cannot represent the requested Unicode text"));
        }
    }
    let format = if candidates.iter().any(|(format, _)| *format == 12) { 12 } else { 4 };
    Ok(FontFacts {
        units_per_em: units, maximum_advance_units: advance,
        bounding_width_units: (xmax - xmin) as u32,
        bounding_height_units: (ymax - ymin) as u32,
        mapped_characters: u16::try_from(text.chars().count())
            .map_err(|_| invalid("creator text count exceeds the bounded profile"))?,
        cmap_format: format,
    })
}
