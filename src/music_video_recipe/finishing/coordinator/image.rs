//! Explicit pinned PNG selection composes the existing creator-image owner.
use super::*;
pub const REQUEST_SCHEMA_V6:&str="aniflow.finishing-coordinator-request/v6";
pub const PLAN_SCHEMA_V6:&str="aniflow.finishing-coordinator-plan/v6";
pub const STATUS_SCHEMA_V6:&str="aniflow.finishing-coordinator-status/v6";
pub(super) fn validate(request:&Request)->Result<()> {
    if request.schema==REQUEST_SCHEMA_V9 { return image_caption_share::validate(request); }
    if request.schema==REQUEST_SCHEMA_V8 { return image_share::validate(request); }
    if request.schema==REQUEST_SCHEMA_V7 { return image_captions::validate(request); }
    if request.schema!=REQUEST_SCHEMA_V6 {
        if request.creator_image.is_some(){return Err(invalid("creator image requires explicit coordinator v6"));}
        return Ok(());
    }
    let config=request.creator_image.as_ref().ok_or_else(||invalid("image coordinator requires typed pinned PNG configuration"))?;
    config.validate()?;
    if request.project.schema!=variants::REQUEST_SCHEMA_V5
        ||request.creator_text.is_some()||request.project.captions.is_some()||request.caption_review.is_some()
        ||!request.project.variants.iter().any(|v|v.role==VariantRole::Watermarked)
        ||request.project.variants.iter().any(|v|!matches!(v.role,VariantRole::Watermarked|VariantRole::Clean|VariantRole::CleanShare))
        ||config.tools!=request.project.delivery
        ||request.project.watermark_owner_configuration_sha256.as_ref()!=Some(&canonical_sha256(config)?)
    {return Err(invalid("image coordinator v6 requires project v5, exact image/tool binding and only independent watermarked, clean or clean-share roles"));}
    Ok(())
}
pub(super) fn owner(request:&Request)->Result<creator_watermark::image::Request> {
    validate(request)?;
    let selected=creator_watermark::image::Request {
        schema:creator_watermark::image::REQUEST_SCHEMA.into(),
        source_run_directory:request.project.video_run_directory.clone(),artifact_id:request.project.master_artifact_id.clone(),
        configuration:request.creator_image.clone().ok_or_else(||invalid("selected PNG configuration missing"))?,
        provider_executable:request.provider_executable.clone(),
    };
    selected.validate()?;Ok(selected)
}
pub(super) fn shape(value:&serde_json::Value)->Result<()> {
    if value["schema"].as_str()==Some(REQUEST_SCHEMA_V9) { return image_caption_share::shape(value); }
    if value["schema"].as_str()==Some(REQUEST_SCHEMA_V8) { return image_share::shape(value); }
    if value["schema"].as_str()==Some(REQUEST_SCHEMA_V7) { return image_captions::shape(value); }
    if value["schema"].as_str()!=Some(REQUEST_SCHEMA_V6) {
        if value.get("creator_image").is_some(){return Err(invalid("legacy coordinator JSON cannot contain creator_image, including null"));}
        return Ok(());
    }
    if !value["creator_image"].is_object()||!value["creator_text"].is_null()
        ||value.get("caption_review").is_some()||!value["project"]["captions"].is_null()
    {return Err(invalid("image coordinator requires one explicit object PNG profile and no text/caption review fields"));}
    creator_watermark::image::Request::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":creator_watermark::image::REQUEST_SCHEMA,"source_run_directory":value["project"]["video_run_directory"],
        "artifact_id":value["project"]["master_artifact_id"],"configuration":value["creator_image"],
        "provider_executable":value["provider_executable"]
    }))?)?;
    Ok(())
}
pub(super) fn protected(request:&Request)->Vec<&Path> {
    request.creator_image.iter().map(|c|c.image.file.as_path()).collect()
}
