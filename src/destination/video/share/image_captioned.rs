//! Reviewed PNG-caption composition, reused unchanged by every share pass.
use super::*;
pub const REQUEST_SCHEMA_V4: &str = "aniflow.share-video-request/v4";
pub const INTENT_SCHEMA_V4: &str = "aniflow.share-video-intent/v4";
pub const OPERATION_SCHEMA_V4: &str = "aniflow.share-video-operation/v4";
pub const REPORT_SCHEMA_V4: &str = "aniflow.share-video-report/v4";
pub const STATUS_SCHEMA_V4: &str = "aniflow.share-video-status/v4";

pub(crate) fn validate_request(request: &ShareRequest) -> Result<()> {
    if request.schema != REQUEST_SCHEMA_V4 { return Ok(()); }
    let selected = request.captions.as_ref().ok_or_else(|| invalid("PNG-caption share requires its exact reviewed caption selection"))?;
    if selected.request.schema != crate::subtitle_delivery::PNG_REQUEST_SCHEMA
        || selected.request.creator_text.is_some()
        || selected.request.creator_image.is_none()
        || selected.request.creator_image != request.creator_image
        || request.configuration.watermark.is_some()
    {
        return Err(invalid("PNG-caption share requires one identical pinned PNG in the current reviewed compositor and share request"));
    }
    Ok(())
}
pub(crate) fn validate_operation(operation: &ShareOperation) -> Result<()> {
    let payload = &operation.intent.payload;
    if payload.request.schema != REQUEST_SCHEMA_V4 { return Ok(()); }
    validate_request(&payload.request)?;
    let caption = payload.captions.as_ref().ok_or_else(|| invalid("PNG-caption share resolved compositor missing"))?;
    let logo = payload.creator_image.as_ref().ok_or_else(|| invalid("PNG-caption share resolved logo missing"))?;
    if caption.creator_image.as_ref().map(|binding| &binding.logo) != Some(logo) {
        return Err(invalid("share PNG differs from the exact PNG in the approved caption compositor"));
    }
    Ok(())
}
pub(crate) fn filter(payload: &SharePayload) -> Result<String> {
    let caption = payload.captions.as_ref().ok_or_else(|| invalid("PNG-caption share compositor missing"))?;
    let logo = payload.creator_image.as_ref().ok_or_else(|| invalid("PNG-caption share logo missing"))?;
    if caption.creator_image.as_ref().map(|binding| &binding.logo) != Some(logo) {
        return Err(invalid("PNG-caption share program differs from its exact reviewed assets"));
    }
    // The caption owner reserves input 1 for metadata/audio and PNG input 2.
    // The share owner copies metadata/audio from source input 0. Only this
    // fixed native input label changes; authored text/paths are never grammar.
    let program = crate::video_assembly::media::captions::selected_filter(caption)?;
    if program.matches("[2:v:0]").count() != 1 || !program.ends_with("[caption_image]") {
        return Err(invalid("reviewed PNG-caption owner input/output labels changed"));
    }
    Ok(program.replacen("[2:v:0]", "[1:v:0]", 1))
}
#[cfg(test)]
pub(crate) mod tests;
