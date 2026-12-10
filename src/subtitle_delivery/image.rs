//! Explicit pinned-PNG plus supplied-SRT/exact-font direct-master profile.
//! Static layout admission and sampled preview approval are separate facts.
use super::*;
use crate::creator_watermark::{image as logo, text::{FontFacts, Position}};
use serde::{Deserialize, Serialize};
pub const REQUEST_SCHEMA: &str = "aniflow.caption-request/v4";
pub const OPERATION_SCHEMA: &str = "aniflow.caption-operation/v4";
pub const DELIVERY_SCHEMA: &str = "aniflow.caption-delivery-report/v4";
pub const REPORT_SCHEMA: &str = "aniflow.caption-master-delivery-report/v3";
pub(crate) const LAYOUT_POLICY: &str = "top_static_RGBA8_PNG_then_bottom_single_line_captions; static_font_metrics; minimum_16px_gap; genuine_combined_preview_required";
pub(crate) const PIXEL_POLICY: &str = "direct_archival_master_sRGB_PNG_then_supplied_captions_single_H264_encode; original_frame_identity_not_asserted";
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PngCaptionBinding {
    pub logo: logo::ImageBinding,
    pub caption_font_facts: FontFacts,
    pub layout_policy: String,
    pub filter_program_sha256: String,
}
pub(crate) fn request_shape(value: &serde_json::Value) -> Result<()> {
    if value["schema"].as_str() != Some(REQUEST_SCHEMA) {
        if value.get("creator_image").is_some() { return Err(invalid("legacy captions exclude creator_image, including null")); }
        return Ok(());
    }
    if !value["creator_image"].is_object() || value.get("creator_text").is_some() {
        return Err(invalid("PNG captions require explicit image settings and exclude text branding"));
    }
    logo::Request::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":logo::REQUEST_SCHEMA, "source_run_directory":value["video_run_directory"],
        "artifact_id":value["artifact_id"], "configuration":value["creator_image"],
        "provider_executable":"/png-caption-shape-only"
    }))?)?;
    Ok(())
}
pub(crate) fn validate_request(request: &CaptionRequest) -> Result<()> {
    if request.schema != REQUEST_SCHEMA {
        if request.creator_image.is_some() { return Err(invalid("PNG branding requires caption request v4")); }
        return Ok(());
    }
    let selected = request.creator_image.as_ref().ok_or_else(|| invalid("PNG caption configuration missing"))?;
    selected.validate()?;
    if request.creator_text.is_some() || request.configuration.schema != MASTER_CONFIGURATION_SCHEMA
        || request.configuration.mode != CaptionMode::BurnIn || selected.tools != request.configuration.settings
        || !matches!(selected.image.style.position, Position::TopLeft | Position::TopRight)
    { return Err(invalid("PNG captions require matching direct-master settings, top-positioned PNG and bottom burn-in captions")); }
    Ok(())
}
pub(crate) fn layout(binding: &PngCaptionBinding, request: &CaptionRequest,
    source: &crate::final_video::FinalVideoArtifact, cues: &[CaptionCue]) -> Result<()>
{
    validate_request(request)?;
    binding.logo.validate()?;
    let selected = request.creator_image.as_ref().ok_or_else(|| invalid("PNG caption settings missing"))?;
    let p = &binding.logo.payload;
    let f = &binding.caption_font_facts;
    let characters = branded::selected_characters(cues)?;
    if p.settings != selected.image || p.width != source.width || p.height != source.height
        || binding.layout_policy != LAYOUT_POLICY || !(16..=16384).contains(&f.units_per_em)
        || f.maximum_advance_units == 0 || !(1..=65535).contains(&f.bounding_width_units)
        || !(1..=65535).contains(&f.bounding_height_units)
        || usize::from(f.mapped_characters) != characters.chars().count() || !matches!(f.cmap_format, 4 | 12)
    { return Err(invalid("PNG caption placement/font facts differ from the selected source and assets")); }
    let size = u64::from(request.configuration.style.font_size);
    let units = u64::from(f.units_per_em);
    let caption_height = (u64::from(f.bounding_height_units) * size).div_ceil(units) + 16;
    let margin = u64::from(request.configuration.style.bottom_margin);
    let caption_top = u64::from(source.height).checked_sub(margin).and_then(|v| v.checked_sub(caption_height));
    let top_end = u64::from(p.margin_y) + u64::from(p.logo_height);
    if margin < 8 || caption_top.is_none_or(|y| top_end + 16 > y)
        || cues.iter().any(|cue| {
            let count = cue.text.chars().count() as u64;
            ((count * u64::from(f.maximum_advance_units) + u64::from(f.bounding_width_units)) * size).div_ceil(units) + 16 > u64::from(source.width)
        })
    { return Err(invalid("PNG/caption safe areas overlap or text exceeds the canvas; choose explicit smaller styling or different authored text")); }
    if binding.filter_program_sha256 != local::hash(program(&binding.logo, cues, &request.configuration.style)?.as_bytes()) {
        return Err(invalid("PNG caption fixed program differs from its bound identity"));
    }
    Ok(())
}
/// Both preview and delivery reserve input 1 for source metadata/optional AAC;
/// the PNG is input 2 in both. No arbitrary filter text enters this program.
fn program(binding: &logo::ImageBinding, cues: &[CaptionCue], style: &CaptionStyle) -> Result<String> {
    let image = logo::filter(binding)?;
    if !image.ends_with("[creator_image]") { return Err(invalid("PNG owner output label unavailable")); }
    Ok(format!("{image};[creator_image]{}[caption_image]", crate::video_assembly::media::captions::filter_parameters(cues, style)))
}
pub(crate) fn filter(operation: &CaptionOperation) -> Result<String> {
    validate_operation(operation)?;
    program(&operation.creator_image.as_ref().ok_or_else(|| invalid("PNG caption binding missing"))?.logo,
        &operation.cues, &operation.request.configuration.style)
}
pub(crate) fn capture(request: &CaptionRequest, source: &crate::final_video::FinalVideoArtifact,
    cues: &[CaptionCue], token: &CancellationToken) -> Result<Option<PngCaptionBinding>>
{
    if request.schema != REQUEST_SCHEMA { return Ok(None); }
    validate_request(request)?;
    let selected = request.creator_image.as_ref().ok_or_else(|| invalid("PNG caption settings missing"))?;
    let logo = logo::bind(&selected.image, source.width, source.height, token)?;
    let binding = PngCaptionBinding {
        filter_program_sha256:local::hash(program(&logo, cues, &request.configuration.style)?.as_bytes()),
        logo, caption_font_facts:branded::font_facts(request, cues)?, layout_policy:LAYOUT_POLICY.into(),
    };
    layout(&binding, request, source, cues)?;
    Ok(Some(binding))
}
pub(crate) fn validate_operation(operation: &CaptionOperation) -> Result<()> {
    if operation.request.schema != REQUEST_SCHEMA {
        if operation.creator_image.is_some() { return Err(invalid("legacy caption operations exclude PNG bindings")); }
        return Ok(());
    }
    if operation.creator_text.is_some() {
        return Err(invalid("PNG caption v4 excludes text-branding bindings"));
    }
    layout(operation.creator_image.as_ref().ok_or_else(|| invalid("PNG caption binding missing"))?,
        &operation.request, &operation.source.artifact, &operation.cues)
}
pub(crate) fn recheck(operation: &CaptionOperation, token: &CancellationToken) -> Result<()> {
    if operation.creator_image != capture(&operation.request, &operation.source.artifact, &operation.cues, token)? {
        return Err(invalid("PNG caption assets, safe areas, font facts or filter changed"));
    }
    Ok(())
}
pub(crate) fn decoded_image(operation: &CaptionOperation, settings: &crate::video_assembly::AssemblyConfiguration,
    root: &Path, token: &CancellationToken) -> Result<()>
{
    let Some(binding) = &operation.creator_image else { return Ok(()); };
    logo::asset::verify_materialized(&binding.logo, root, token)?;
    crate::video_assembly::media::creator_watermark::require_image_filters(settings, root, token)?;
    crate::video_assembly::media::creator_watermark::decode_image_binding(&binding.logo, settings, root, token)?;
    Ok(())
}
pub(crate) fn operation_shape(value: &serde_json::Value) -> Result<()> {
    request_shape(&value["request"])?;
    if value["schema"].as_str() != Some(OPERATION_SCHEMA) {
        if value.get("creator_image").is_some() { return Err(invalid("legacy caption JSON excludes PNG bindings, including null")); }
    } else if !value["creator_image"].is_object() || !value["creator_image"]["logo"].is_object()
        || !value["creator_image"]["logo"]["payload"].is_object()
        || !value["creator_image"]["logo"]["payload"]["settings"].is_object()
        || !value["creator_image"]["logo"]["payload"]["settings"]["style"].is_object()
        || !value["creator_image"]["logo"]["payload"]["settings"]["style"]["position"].is_string()
        || !value["creator_image"]["logo"]["payload"]["settings"]["color_intent"].is_string()
        || !value["creator_image"]["logo"]["payload"]["settings"]["alpha_mode"].is_string()
        || !value["creator_image"]["caption_font_facts"].is_object()
        || !value["creator_image"]["layout_policy"].is_string()
        || !value["creator_image"]["filter_program_sha256"].is_string()
    { return Err(invalid("PNG caption operation requires object assets/font facts and fixed program identity")); }
    Ok(())
}
#[cfg(test)]
mod tests;
