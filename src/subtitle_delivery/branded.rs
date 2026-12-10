//! Explicit direct-master top-branding and reviewed single-line captions.
//! Static SFNT bounds are planning admission, never shaping or visual approval.
use super::*;
use crate::creator_watermark::text::{self, FontFacts, Position, TextBinding};
use crate::final_video::FinalVideoArtifact;
use serde::{Deserialize, Serialize};

pub const REQUEST_SCHEMA: &str = "aniflow.caption-request/v3";
pub const OPERATION_SCHEMA: &str = "aniflow.caption-operation/v3";
pub const DELIVERY_SCHEMA: &str = "aniflow.caption-delivery-report/v3";
pub const REPORT_SCHEMA: &str = "aniflow.caption-master-delivery-report/v2";
pub(crate) const LAYOUT_POLICY: &str = "top_creator_then_bottom_single_line_captions; static_global_metrics; minimum_16px_gap; genuine_combined_preview_required";
pub(crate) const PIXEL_POLICY: &str = "direct_archival_master_creator_then_caption_drawtext_single_H264_encode; original_frame_identity_not_asserted";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BrandedCaptionBinding {
    pub creator: TextBinding,
    pub caption_font_facts: FontFacts,
    pub layout_policy: String,
}
pub(super) fn selected_characters(cues: &[CaptionCue]) -> Result<String> {
    if cues.is_empty() || cues.iter().any(|cue| cue.text.lines().count() != 1 || cue.text.contains(['\n','\r'])) {
        return Err(invalid("combined captions initially require single-line cues; no silent wrapping or cropping"));
    }
    let chars: std::collections::BTreeSet<_> = cues.iter().flat_map(|cue| cue.text.chars()).collect();
    if chars.is_empty() || chars.len() > 4096 { return Err(invalid("combined caption codepoint inventory exceeds its finite bound")); }
    Ok(chars.into_iter().collect())
}
pub(crate) fn request_shape(value: &serde_json::Value) -> Result<()> {
    if value.get("schema").and_then(serde_json::Value::as_str) != Some(REQUEST_SCHEMA) {
        if value.get("creator_text").is_some() { return Err(invalid("legacy caption JSON cannot contain the v3 creator field, even null")); }
        return Ok(());
    }
    if !value["creator_text"].is_object() { return Err(invalid("combined caption v3 requires explicit object creator settings")); }
    crate::creator_watermark::Request::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":crate::creator_watermark::REQUEST_SCHEMA,"source_run_directory":value["video_run_directory"],
        "artifact_id":value["artifact_id"],"configuration":value["creator_text"],"provider_executable":"/combined-caption-shape-only"
    }))?)?;
    Ok(())
}
pub(crate) fn validate_request(request: &CaptionRequest) -> Result<()> {
    if request.schema != REQUEST_SCHEMA {
        if request.creator_text.is_some() { return Err(invalid("creator settings require explicit combined caption v3")); }
        return Ok(());
    }
    let creator = request.creator_text.as_ref().ok_or_else(|| invalid("combined captions need explicit creator settings"))?;
    creator.validate()?;
    if request.configuration.schema != MASTER_CONFIGURATION_SCHEMA || request.configuration.mode != CaptionMode::BurnIn
        || creator.tools != request.configuration.settings
        || !matches!(creator.text.style.position, Position::TopLeft | Position::TopRight)
    { return Err(invalid("combined captions require matching native master tools and explicitly top-positioned creator text")); }
    let path = creator.text.font.file.to_str().ok_or_else(|| invalid("combined creator font requires UTF-8"))?;
    if path.len() > 4096 || path.chars().any(char::is_control) || path.split(['/', '\\']).any(|p|matches!(p,"."|"..")) {
        return Err(invalid("combined creator font requires finite normalized absolute local path"));
    }
    Ok(())
}
pub(super) fn font_facts(request: &CaptionRequest, cues: &[CaptionCue]) -> Result<FontFacts> {
    use std::io::Read as _;
    let observed = observe_font(&request.configuration.font)?;
    let mut bytes = Vec::new();
    crate::audio_inspection::process::open_regular(&request.configuration.font.file)
        .map_err(|_| invalid("combined caption font unavailable"))?.take(FONT_BYTES+1).read_to_end(&mut bytes)
        .map_err(|_| invalid("combined caption font cannot be inspected"))?;
    if (local::hash(&bytes), bytes.len() as u64) != observed { return Err(invalid("combined caption font changed during metric inspection")); }
    let facts = text::inspect_font_bytes(&bytes, &selected_characters(cues)?)?;
    if observe_font(&request.configuration.font)? != observed { return Err(invalid("combined caption font changed after metric inspection")); }
    Ok(facts)
}
pub(crate) fn layout(binding: &BrandedCaptionBinding, request: &CaptionRequest, source: &FinalVideoArtifact, cues: &[CaptionCue]) -> Result<()> {
    validate_request(request)?;
    binding.creator.validate()?;
    let creator = request.creator_text.as_ref().ok_or_else(|| invalid("combined creator settings missing"))?;
    let p = &binding.creator.payload;
    let f = &binding.caption_font_facts;
    let characters = selected_characters(cues)?;
    if p.settings != creator.text || p.width != source.width || p.height != source.height
        || binding.layout_policy != LAYOUT_POLICY || !(16..=16384).contains(&f.units_per_em)
        || f.maximum_advance_units == 0 || !(1..=65535).contains(&f.bounding_width_units)
        || !(1..=65535).contains(&f.bounding_height_units)
        || usize::from(f.mapped_characters) != characters.chars().count() || !matches!(f.cmap_format,4|12)
    { return Err(invalid("combined caption metric/text/geometry binding differs from its exact selected inputs")); }
    let size = u64::from(request.configuration.style.font_size);
    let units = u64::from(f.units_per_em);
    let caption_height = (u64::from(f.bounding_height_units)*size).div_ceil(units)+16;
    let margin = u64::from(request.configuration.style.bottom_margin);
    let border = u64::from(p.settings.style.box_padding_pixels)+u64::from(p.settings.style.outline_pixels);
    let top_end = u64::from(p.margin_y_pixels)+u64::from(p.planning_text_height_pixels)+border;
    let caption_top = u64::from(source.height).checked_sub(margin).and_then(|v|v.checked_sub(caption_height));
    if margin < 8 || u64::from(p.margin_y_pixels)<border
        || caption_top.is_none_or(|y| top_end.checked_add(16).is_none_or(|end| end>y))
        || cues.iter().any(|cue| {
            let count=cue.text.chars().count() as u64;
            ((count*u64::from(f.maximum_advance_units)+u64::from(f.bounding_width_units))*size).div_ceil(units)+16>u64::from(source.width)
        })
    { return Err(invalid("combined static font allowances exceed the top/bottom safe areas; choose explicit smaller text or different authored cue layout")); }
    Ok(())
}
pub(crate) fn capture(request: &CaptionRequest, source: &FinalVideoArtifact, cues: &[CaptionCue], token: &CancellationToken) -> Result<Option<BrandedCaptionBinding>> {
    if request.schema != REQUEST_SCHEMA { return Ok(None); }
    validate_request(request)?;
    let creator = request.creator_text.as_ref().ok_or_else(|| invalid("combined creator settings missing"))?;
    let binding = BrandedCaptionBinding {creator:text::bind(&creator.text,source.width,source.height,token)?,
        caption_font_facts:font_facts(request,cues)?,layout_policy:LAYOUT_POLICY.into()};
    layout(&binding,request,source,cues)?;
    Ok(Some(binding))
}
pub(crate) fn validate_operation(operation: &CaptionOperation) -> Result<()> {
    if operation.request.schema != REQUEST_SCHEMA {
        if operation.creator_text.is_some() { return Err(invalid("legacy caption operations exclude combined bindings")); }
        return Ok(());
    }
    layout(operation.creator_text.as_ref().ok_or_else(|| invalid("combined caption binding missing"))?,
        &operation.request,&operation.source.artifact,&operation.cues)
}
pub(crate) fn recheck(operation: &CaptionOperation, token: &CancellationToken) -> Result<()> {
    if operation.creator_text != capture(&operation.request,&operation.source.artifact,&operation.cues,token)? {
        return Err(invalid("combined creator/caption fonts, glyph facts or safe-area program changed"));
    }
    Ok(())
}
pub(crate) fn preview_schema(operation: &CaptionOperation) -> &'static str {
    if operation.request.schema == super::image::REQUEST_SCHEMA { return "aniflow.caption-preview-report/v4"; }
    if operation.request.schema == REQUEST_SCHEMA {"aniflow.caption-preview-report/v3"}
    else if operation.is_archival_master_profile() {"aniflow.caption-preview-report/v2"} else {"aniflow.caption-preview-report/v1"}
}
pub(crate) fn preview_completion_schema(operation: &CaptionOperation) -> &'static str {
    if operation.request.schema == super::image::REQUEST_SCHEMA { return "aniflow.caption-preview-completion/v4"; }
    if operation.request.schema == REQUEST_SCHEMA {"aniflow.caption-preview-completion/v3"}
    else if operation.is_archival_master_profile() {"aniflow.caption-preview-completion/v2"} else {"aniflow.caption-preview-completion/v1"}
}
pub(crate) fn delivery_schema(operation: &CaptionOperation) -> &'static str {
    if operation.request.schema == super::image::REQUEST_SCHEMA { return super::image::DELIVERY_SCHEMA; }
    if operation.request.schema == REQUEST_SCHEMA {DELIVERY_SCHEMA} else if operation.is_archival_master_profile() {MASTER_DELIVERY_SCHEMA} else {"aniflow.caption-delivery-report/v1"}
}
pub(crate) fn wrapper_schema(operation: &CaptionOperation) -> &'static str {
    if operation.request.schema == super::image::REQUEST_SCHEMA { return super::image::REPORT_SCHEMA; }
    if operation.request.schema == REQUEST_SCHEMA {REPORT_SCHEMA} else {MASTER_REPORT_SCHEMA}
}
#[cfg(test)]
mod tests;

pub(crate) fn operation_shape(value: &serde_json::Value) -> Result<()> {
    request_shape(&value["request"])?;
    super::image::operation_shape(value)?;
    if value.get("schema").and_then(serde_json::Value::as_str) != Some(OPERATION_SCHEMA) {
        if value.get("creator_text").is_some() { return Err(invalid("legacy caption operation JSON cannot contain combined bindings, even null")); }
    } else if !value["creator_text"].is_object() || !value["creator_text"]["creator"].is_object()
        || !value["creator_text"]["caption_font_facts"].is_object() || !value["creator_text"]["layout_policy"].is_string()
    { return Err(invalid("combined caption operation requires closed object text/font bindings")); }
    Ok(())
}
pub(crate) fn read_report<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let value: serde_json::Value = local::read(path)?;
    let report = if value.get("delivery").is_some() { &value["delivery"] } else { &value };
    operation_shape(&report["operation"])?;
    serde_json::from_value(value).map_err(|_| invalid("caption report differs from its closed versioned shape"))
}
