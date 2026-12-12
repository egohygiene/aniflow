//! Explicit reviewed-caption selection for the finite coordinator v2.
use super::*;
use crate::music_video_recipe::manual::{ManualReview, ReviewDecision};
use crate::subtitle_delivery::{self as caption, CaptionDeliveryRequest, CaptionRequest, CaptionRunRequest};

pub const REQUEST_SCHEMA_V2: &str = "aniflow.finishing-coordinator-request/v2";
pub const PLAN_SCHEMA_V2: &str = "aniflow.finishing-coordinator-plan/v2";
pub const STATUS_SCHEMA_V2: &str = "aniflow.finishing-coordinator-status/v2";
pub const REQUEST_SCHEMA_V4: &str = "aniflow.finishing-coordinator-request/v4";
pub const PLAN_SCHEMA_V4: &str = "aniflow.finishing-coordinator-plan/v4";
pub const STATUS_SCHEMA_V4: &str = "aniflow.finishing-coordinator-status/v4";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptionReviewSelection {
    pub preview_run_directory: PathBuf,
    pub declaration: ManualReview,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CaptionOwnerRequest {
    pub request: CaptionRequest,
    pub preview_run_directory: PathBuf,
    pub declaration: ManualReview,
    pub provider_executable: PathBuf,
}
impl CaptionOwnerRequest {
    pub(crate) fn native(&self) -> CaptionDeliveryRequest {
        CaptionDeliveryRequest {
            run: CaptionRunRequest { request: self.request.clone(), provider_executable: self.provider_executable.clone() },
            preview_run_directory: self.preview_run_directory.clone(), declaration: self.declaration.clone(),
        }
    }
}
fn absolute(path: &Path) -> bool {
    path.is_absolute() && path.to_str().is_some_and(|value| value.len() <= 4096
        && !value.chars().any(char::is_control)
        && !value.split(['/', '\\']).any(|part| matches!(part, "." | "..")))
}
pub(super) fn validate(request: &Request) -> Result<()> {
    if request.schema==REQUEST_SCHEMA_V9{return image_caption_share::validate(request);}
    if request.schema==REQUEST_SCHEMA_V8{return image_share::validate(request);}
    if request.schema==REQUEST_SCHEMA_V7{return image_captions::validate(request);}
    if request.schema==REQUEST_SCHEMA_V6{return image::validate(request);}
    if request.schema==REQUEST_SCHEMA_V5{return share_captions::validate(request);}
    let combined = request.schema == REQUEST_SCHEMA_V4;
    let selected = request.project.variants.iter().any(|v| v.role == if combined { VariantRole::WatermarkedCaptioned } else { VariantRole::Captioned });
    if combined && request.project.variants.iter().any(|v| v.role == VariantRole::Captioned) {
        return Err(invalid("one current caption review cannot authorize both plain and combined programs"));
    }
    let new = combined || request.schema == REQUEST_SCHEMA_V2
        || (request.schema == REQUEST_SCHEMA_V3 && selected);
    if new {
        if !selected || request.project.schema != if combined { variants::REQUEST_SCHEMA_V3 } else { variants::REQUEST_SCHEMA_V2 } {
            return Err(invalid("caption coordinator v2 requires an explicit captioned role and finite-project v2"));
        }
        let settings = request.project.captions.as_ref().ok_or_else(|| invalid("caption coordinator requires exact lyrics/font/style selection"))?;
        let review = request.caption_review.as_ref().ok_or_else(|| invalid("caption coordinator requires a supplied current preview declaration"))?;
        if settings.configuration.schema != caption::MASTER_CONFIGURATION_SCHEMA
            || settings.configuration.mode != caption::CaptionMode::BurnIn
            || settings.configuration.settings != request.project.delivery
            || !absolute(&review.preview_run_directory)
        {
            return Err(invalid("caption coordinator supports only direct-master burn-in with matching project settings and normalized accepted preview"));
        }
        if combined {
            let creator = request.creator_text.as_ref().ok_or_else(|| invalid("combined captions require typed creator settings"))?;
            creator.validate()?;
            if creator.tools != settings.configuration.settings
                || !matches!(creator.text.style.position, crate::creator_watermark::text::Position::TopLeft | crate::creator_watermark::text::Position::TopRight)
            { return Err(invalid("combined captions require exact matching creator/caption tools and explicit top branding")); }
        }
        review.declaration.validate()?;
        if review.declaration.decision != ReviewDecision::Approve {
            return Err(invalid("caption coordinator never converts a rejected/revise preview into approval"));
        }
    } else if !matches!(request.schema.as_str(), REQUEST_SCHEMA | REQUEST_SCHEMA_V3) || selected || request.caption_review.is_some()
        || request.project.captions.is_some() || request.project.schema != variants::REQUEST_SCHEMA
    {
        return Err(invalid("legacy coordinator excludes caption selection; use the explicit reviewed v2 profile"));
    }
    Ok(())
}
pub(super) fn owner(request: &Request) -> Result<CaptionOwnerRequest> {
    if request.schema==REQUEST_SCHEMA_V9{return image_caption_share::caption_owner(request);}
    if request.schema==REQUEST_SCHEMA_V7 { return image_captions::owner(request); }
    validate(request)?;
    let selected = request.project.captions.as_ref().ok_or_else(|| invalid("caption settings missing"))?;
    let review = request.caption_review.as_ref().ok_or_else(|| invalid("caption preview declaration missing"))?;
    let combined = request.schema == REQUEST_SCHEMA_V4;
    let input = if request.schema==REQUEST_SCHEMA_V5 {share_captions::native_caption(request)?}else{CaptionRequest {
        creator_image: None,
        creator_text: if combined { request.creator_text.clone() } else { None },
        schema: if combined { caption::BRANDED_REQUEST_SCHEMA } else { caption::MASTER_REQUEST_SCHEMA }.into(),
        video_run_directory: request.project.video_run_directory.clone(),
        artifact_id: request.project.master_artifact_id.clone(),
        lyrics_run_directory: selected.lyrics_run_directory.clone(),
        lyrics_delivery_directory: selected.lyrics_delivery_directory.clone(),
        configuration: selected.configuration.clone(),
    }};
    input.validate()?;
    Ok(CaptionOwnerRequest {
        request: input, preview_run_directory: review.preview_run_directory.clone(),
        declaration: review.declaration.clone(), provider_executable: request.provider_executable.clone(),
    })
}
pub(super) fn shape(value: &serde_json::Value) -> Result<()> {
    let version = value.get("schema").and_then(serde_json::Value::as_str);
    if version==Some(REQUEST_SCHEMA_V9){return image_caption_share::shape(value);}
    if version==Some(REQUEST_SCHEMA_V8){return image_share::shape(value);}
    if version==Some(REQUEST_SCHEMA_V7){return image_captions::shape(value);}
    if version==Some(REQUEST_SCHEMA_V6){return image::shape(value);}
    if version==Some(REQUEST_SCHEMA_V5){return share_captions::shape(value);}
    let combined = version == Some(REQUEST_SCHEMA_V4);
    let reviewed = combined || version == Some(REQUEST_SCHEMA_V2)
        || (version == Some(REQUEST_SCHEMA_V3) && !value["project"]["captions"].is_null());
    if !reviewed {
        if value.get("caption_review").is_some() {
            return Err(invalid("legacy coordinator JSON cannot contain the v2 caption field"));
        }
        return Ok(());
    }
    let project = &value["project"];
    let selected = &project["captions"];
    let review = &value["caption_review"];
    if !selected.is_object() || !review.is_object() || !review["preview_run_directory"].is_string()
        || !review["declaration"].is_object() || !review["declaration"]["decision"].is_string()
    {
        return Err(invalid("caption v2 coordination requires object settings/review and string decision"));
    }
    let mut native = serde_json::json!({
        "schema":if combined { caption::BRANDED_REQUEST_SCHEMA } else { caption::MASTER_REQUEST_SCHEMA },
        "video_run_directory":project["video_run_directory"],"artifact_id":project["master_artifact_id"],
        "lyrics_run_directory":selected["lyrics_run_directory"],
        "lyrics_delivery_directory":selected["lyrics_delivery_directory"],
        "configuration":selected["configuration"]
    });
    if combined { native["creator_text"] = value["creator_text"].clone(); }
    caption::CaptionRequest::from_json_slice(&canonical_json_bytes(&native)?)?;
    Ok(())
}
pub(super) fn protected(request: &Request) -> Vec<&Path> {
    let mut paths = Vec::new();
    if let Some(settings) = &request.project.captions {
        paths.extend([settings.lyrics_run_directory.as_path(), settings.lyrics_delivery_directory.as_path(),
            settings.configuration.font.file.as_path()]);
    }
    if let Some(review) = &request.caption_review { paths.push(review.preview_run_directory.as_path()); }
    paths
}
pub(super) fn plan_schema(request: &Request) -> &'static str {
    match request.schema.as_str() {
        REQUEST_SCHEMA_V9 => PLAN_SCHEMA_V9,
        REQUEST_SCHEMA_V8 => PLAN_SCHEMA_V8,
        REQUEST_SCHEMA_V7 => PLAN_SCHEMA_V7,
        REQUEST_SCHEMA_V6 => PLAN_SCHEMA_V6,
        REQUEST_SCHEMA_V5 => PLAN_SCHEMA_V5,
        REQUEST_SCHEMA_V4 => PLAN_SCHEMA_V4,
        REQUEST_SCHEMA_V3 => PLAN_SCHEMA_V3,
        REQUEST_SCHEMA_V2 => PLAN_SCHEMA_V2,
        _ => PLAN_SCHEMA,
    }
}
pub(super) fn status_schema(request: &Request) -> &'static str {
    match request.schema.as_str() {
        REQUEST_SCHEMA_V9 => STATUS_SCHEMA_V9,
        REQUEST_SCHEMA_V8 => STATUS_SCHEMA_V8,
        REQUEST_SCHEMA_V7 => STATUS_SCHEMA_V7,
        REQUEST_SCHEMA_V6 => STATUS_SCHEMA_V6,
        REQUEST_SCHEMA_V5 => STATUS_SCHEMA_V5,
        REQUEST_SCHEMA_V4 => STATUS_SCHEMA_V4,
        REQUEST_SCHEMA_V3 => STATUS_SCHEMA_V3,
        REQUEST_SCHEMA_V2 => STATUS_SCHEMA_V2,
        _ => STATUS_SCHEMA,
    }
}
