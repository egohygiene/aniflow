//! One frozen typed text overlay; no caller text/path enters filter grammar.
mod font;
pub use font::FontFacts;
use super::invalid;
use crate::destination::local::hash;
use crate::provider::canonical_sha256;
use crate::subtitle_delivery::CaptionFont;
use crate::{CancellationToken, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const BINDING_SCHEMA: &str = "aniflow.creator-text-binding/v1";
pub const MAXIMUM_FONT_BYTES: u64 = 16_777_216;
pub const MAXIMUM_TEXT_BYTES: usize = 512;
pub const FONT_FILENAME: &str = "watermark-font.ttf";
pub const TEXT_FILENAME: &str = "watermark.txt";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    BottomRight,
    BottomLeft,
    TopRight,
    TopLeft,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextStyle {
    pub size_width_basis_points: u16,
    pub margin_x_width_basis_points: u16,
    pub margin_y_width_basis_points: u16,
    pub foreground: String,
    pub opacity_basis_points: u16,
    pub position: Position,
    pub box_color: String,
    pub box_opacity_basis_points: u16,
    pub box_padding_pixels: u16,
    pub outline_color: String,
    pub outline_pixels: u16,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            // The reviewed reference used 350; 400 is the requested larger default.
            size_width_basis_points: 400,
            margin_x_width_basis_points: 200,
            margin_y_width_basis_points: 200,
            foreground: "ffffff".into(), opacity_basis_points: 4500,
            position: Position::BottomRight, box_color: "000000".into(),
            box_opacity_basis_points: 0, box_padding_pixels: 0,
            outline_color: "000000".into(), outline_pixels: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextSettings {
    pub text: String,
    pub font: CaptionFont,
    #[serde(default)]
    pub style: TextStyle,
}

impl TextSettings {
    #[must_use]
    pub fn incompris(font: CaptionFont) -> Self {
        Self { text: "Incompris".into(), font, style: TextStyle::default() }
    }

    pub fn validate(&self) -> Result<()> {
        let s = &self.style;
        let color = |v: &str| v.len() == 6 && v.bytes().all(|b| b.is_ascii_hexdigit());
        if self.text.is_empty() || self.text.trim().is_empty()
            || self.text.len() > MAXIMUM_TEXT_BYTES || self.text.chars().count() > 128
            || self.text.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
            || !(1..=2500).contains(&s.size_width_basis_points)
            || s.margin_x_width_basis_points > 2500 || s.margin_y_width_basis_points > 2500
            || !(1..=10_000).contains(&s.opacity_basis_points)
            || s.box_opacity_basis_points > 10_000
            || s.box_padding_pixels > 64 || s.outline_pixels > 16
            || !color(&s.foreground) || !color(&s.box_color) || !color(&s.outline_color)
            || !self.font.file.is_absolute()
        {
            return Err(invalid("creator text/style requires the bounded visible single-line profile and explicit absolute font file"));
        }
        crate::provider::require_sha256(&self.font.sha256, "creator text font")?;
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextPayload {
    pub settings: TextSettings,
    pub width: u32,
    pub height: u32,
    pub font_byte_count: u64,
    pub text_byte_count: u64,
    pub text_sha256: String,
    pub font_facts: FontFacts,
    pub font_size_pixels: u32,
    pub margin_x_pixels: u32,
    pub margin_y_pixels: u32,
    pub planning_text_width_pixels: u32,
    pub planning_text_height_pixels: u32,
    pub filter_program_sha256: String,
    /// Includes the program, exact font/text bytes and geometry, not just filenames.
    pub filter_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TextBinding {
    pub schema: String,
    pub binding_sha256: String,
    pub payload: TextPayload,
}

fn cancelled(token: &CancellationToken) -> Result<()> {
    if token.is_cancelled() {
        Err(crate::Error::new(crate::ErrorCategory::Execution, "creator text binding cancelled"))
    } else { Ok(()) }
}

fn layout(settings: &TextSettings, facts: &FontFacts, width: u32, height: u32) -> Result<(u32, u32, u32, u32, u32)> {
    settings.validate()?;
    if !(2..=16_384).contains(&width) || !(2..=16_384).contains(&height)
        || u64::from(width) * u64::from(height) > 134_217_728
        || !(16..=16_384).contains(&facts.units_per_em)
        || facts.maximum_advance_units == 0
        || !(1..=65_535).contains(&facts.bounding_width_units)
        || !(1..=65_535).contains(&facts.bounding_height_units)
        || usize::from(facts.mapped_characters) != settings.text.chars().count()
        || !matches!(facts.cmap_format, 4 | 12)
    {
        return Err(invalid("creator text geometry/font facts exceed the closed profile"));
    }
    let ratio = |value: u16| u64::from(width) * u64::from(value) / 10_000;
    let pixels = ratio(settings.style.size_width_basis_points);
    let x = ratio(settings.style.margin_x_width_basis_points);
    let y = ratio(settings.style.margin_y_width_basis_points);
    if !(8..=512).contains(&pixels) {
        return Err(invalid("creator text resolved size must be within 8..512 pixels"));
    }
    let count = u64::from(facts.mapped_characters);
    let units = u64::from(facts.units_per_em);
    let text_width = (count * u64::from(facts.maximum_advance_units)
        + u64::from(facts.bounding_width_units)).checked_mul(pixels)
        .ok_or_else(|| invalid("creator text metric width overflow"))?.div_ceil(units);
    let text_height = u64::from(facts.bounding_height_units).checked_mul(pixels)
        .ok_or_else(|| invalid("creator text metric height overflow"))?.div_ceil(units);
    let border = u64::from(settings.style.box_padding_pixels) + u64::from(settings.style.outline_pixels);
    if text_width + 2 * (x + border) > u64::from(width)
        || text_height + 2 * (y + border) > u64::from(height)
    {
        return Err(invalid("creator text global-font metric allowance exceeds the selected safe area"));
    }
    Ok((pixels as u32, x as u32, y as u32, text_width as u32, text_height as u32))
}

fn opacity(value: u16) -> String {
    format!("{}.{:04}", value / 10_000, value % 10_000)
}

fn program(payload: &TextPayload) -> String {
    let s = &payload.settings.style;
    let x = match s.position {
        Position::BottomRight | Position::TopRight => format!("w-text_w-{}", payload.margin_x_pixels),
        Position::BottomLeft | Position::TopLeft => payload.margin_x_pixels.to_string(),
    };
    let y = match s.position {
        Position::BottomRight | Position::BottomLeft => format!("h-text_h-{}", payload.margin_y_pixels),
        Position::TopRight | Position::TopLeft => payload.margin_y_pixels.to_string(),
    };
    format!(
        "drawtext=fontfile={FONT_FILENAME}:textfile={TEXT_FILENAME}:expansion=none:fontsize={}:fontcolor=0x{}@{}:x={x}:y={y}:box={}:boxcolor=0x{}@{}:boxborderw={}:borderw={}:bordercolor=0x{}",
        payload.font_size_pixels, s.foreground, opacity(s.opacity_basis_points),
        u8::from(s.box_opacity_basis_points != 0), s.box_color,
        opacity(s.box_opacity_basis_points), s.box_padding_pixels, s.outline_pixels, s.outline_color,
    )
}

fn filter_identity(payload: &TextPayload) -> Result<String> {
    canonical_sha256(&(
        "aniflow.creator-text-filter/v1", &payload.filter_program_sha256,
        &payload.settings.font.sha256, payload.font_byte_count,
        &payload.text_sha256, payload.text_byte_count, payload.width, payload.height,
    ))
}

impl TextBinding {
    pub fn validate(&self) -> Result<()> {
        let p = &self.payload;
        let resolved = layout(&p.settings, &p.font_facts, p.width, p.height)?;
        if self.schema != BINDING_SCHEMA
            || self.binding_sha256 != canonical_sha256(&(BINDING_SCHEMA, p))?
            || p.font_byte_count == 0 || p.font_byte_count > MAXIMUM_FONT_BYTES
            || p.text_byte_count != p.settings.text.len() as u64
            || p.text_sha256 != hash(p.settings.text.as_bytes())
            || resolved != (p.font_size_pixels, p.margin_x_pixels, p.margin_y_pixels,
                p.planning_text_width_pixels, p.planning_text_height_pixels)
            || p.filter_program_sha256 != hash(program(p).as_bytes())
            || p.filter_sha256 != filter_identity(p)?
        {
            return Err(invalid("creator text binding differs from its exact typed asset/filter identity"));
        }
        Ok(())
    }

    #[must_use]
    pub fn filter_sha256(&self) -> &str { &self.payload.filter_sha256 }
    #[must_use]
    pub fn font_byte_count(&self) -> u64 { self.payload.font_byte_count }
    #[must_use]
    pub fn text_byte_count(&self) -> u64 { self.payload.text_byte_count }
}

/// Reads the pinned font and maps selected codepoints. No tools or rendering run.
pub fn bind(settings: &TextSettings, width: u32, height: u32, token: &CancellationToken) -> Result<TextBinding> {
    use std::io::Read as _;
    cancelled(token)?;
    settings.validate()?;
    let observed = crate::subtitle_delivery::observe_font(&settings.font)?;
    let file = crate::audio_inspection::process::open_regular(&settings.font.file)
        .map_err(|_| invalid("creator text font is unavailable"))?;
    let mut data = Vec::new();
    file.take(MAXIMUM_FONT_BYTES + 1).read_to_end(&mut data)
        .map_err(|_| invalid("creator text font cannot be read"))?;
    if data.len() as u64 != observed.1 || hash(&data) != observed.0 {
        return Err(invalid("creator text font changed during bounded inspection"));
    }
    let facts = font::inspect(&data, &settings.text)?;
    let (size, x, y, text_width, text_height) = layout(settings, &facts, width, height)?;
    let mut payload = TextPayload {
        settings: settings.clone(), width, height, font_byte_count: observed.1,
        text_byte_count: settings.text.len() as u64, text_sha256: hash(settings.text.as_bytes()),
        font_facts: facts, font_size_pixels: size, margin_x_pixels: x, margin_y_pixels: y,
        planning_text_width_pixels: text_width, planning_text_height_pixels: text_height,
        filter_program_sha256: String::new(), filter_sha256: String::new(),
    };
    payload.filter_program_sha256 = hash(program(&payload).as_bytes());
    payload.filter_sha256 = filter_identity(&payload)?;
    let binding = TextBinding {
        schema: BINDING_SCHEMA.into(), binding_sha256: canonical_sha256(&(BINDING_SCHEMA, &payload))?,
        payload,
    };
    if crate::subtitle_delivery::observe_font(&settings.font)? != observed {
        return Err(invalid("creator text font changed before binding completed"));
    }
    cancelled(token)?;
    binding.validate()?;
    Ok(binding)
}

pub fn recheck(binding: &TextBinding, token: &CancellationToken) -> Result<()> {
    binding.validate()?;
    let p = &binding.payload;
    if bind(&p.settings, p.width, p.height, token)? != *binding {
        return Err(invalid("creator text/font binding is stale"));
    }
    Ok(())
}

/// Pure fixed filter grammar. Text and font paths never appear in this program.
pub fn filter(binding: &TextBinding) -> Result<String> {
    binding.validate()?;
    Ok(program(&binding.payload))
}

/// Materialize once in a fresh owned scratch directory before either share pass.
/// Existing asset paths are refused; this does not adopt arbitrary cached files.
pub fn materialize(
    binding: &TextBinding, root: &Path, token: &CancellationToken, minimum_free_bytes: u64,
) -> Result<()> {
    recheck(binding, token)?;
    crate::frame_io::ensure_canonical_directory(root)?;
    let font = root.join(FONT_FILENAME);
    let text = root.join(TEXT_FILENAME);
    crate::frame_io::require_absent(&font)?;
    crate::frame_io::require_absent(&text)?;
    crate::frame_io::copy_pinned_with_reserve(
        &binding.payload.settings.font.file, &font,
        &(binding.payload.settings.font.sha256.clone(), binding.payload.font_byte_count),
        MAXIMUM_FONT_BYTES, token, minimum_free_bytes,
    )?;
    let guard = crate::cache_v3::storage_guard::StorageGuard::new(root, minimum_free_bytes)?;
    guard.check()?;
    cancelled(token)?;
    crate::destination::local::write(&text, binding.payload.settings.text.as_bytes())?;
    guard.check()?;
    verify_materialized(binding, root, token)
}

pub fn verify_materialized(binding: &TextBinding, root: &Path, token: &CancellationToken) -> Result<()> {
    binding.validate()?;
    cancelled(token)?;
    crate::frame_io::ensure_canonical_directory(root)?;
    if crate::frame_io::identity(&root.join(FONT_FILENAME), MAXIMUM_FONT_BYTES)?
        != (binding.payload.settings.font.sha256.clone(), binding.payload.font_byte_count)
        || crate::frame_io::identity(&root.join(TEXT_FILENAME), MAXIMUM_TEXT_BYTES as u64)?
            != (binding.payload.text_sha256.clone(), binding.payload.text_byte_count)
    {
        return Err(invalid("private creator font/text assets differ from the frozen binding"));
    }
    cancelled(token)
}

/// Existing bounded static SFNT inspection shared with the explicit combined
/// caption profile. Codepoint/global metrics are not shaping or appearance proof.
pub(crate) fn inspect_font_bytes(data: &[u8], text: &str) -> Result<FontFacts> {
    font::inspect(data, text)
}

#[cfg(test)]
mod tests;
