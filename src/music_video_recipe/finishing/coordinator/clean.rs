//! Explicit clean delivery composes the existing destination-video native owner.
use super::*;
use crate::destination::video::{GeometryRule, VideoExportRequest};
use crate::final_video::{FinalVideoArtifact, FinalVideoVariant};

pub const REQUEST_SCHEMA_V3: &str = "aniflow.finishing-coordinator-request/v3";
pub const PLAN_SCHEMA_V3: &str = "aniflow.finishing-coordinator-plan/v3";
pub const STATUS_SCHEMA_V3: &str = "aniflow.finishing-coordinator-status/v3";

pub(super) fn validate(request: &Request) -> Result<()> {
    let selected = request.project.variants.iter().any(|v| v.role == VariantRole::Clean);
    match request.schema.as_str() {
        REQUEST_SCHEMA | REQUEST_SCHEMA_V2 => {
            if selected || request.clean_delivery.is_some() {
                return Err(invalid("clean delivery requires explicit coordinator v3; legacy requests remain unchanged"));
            }
        }
        REQUEST_SCHEMA_V4 | REQUEST_SCHEMA_V5 | REQUEST_SCHEMA_V6 | REQUEST_SCHEMA_V7 | REQUEST_SCHEMA_V8 | REQUEST_SCHEMA_V9 if !selected => {
            if request.clean_delivery.is_some() { return Err(invalid("unselected clean delivery settings cannot be adopted by combined coordination")); }
        }
        REQUEST_SCHEMA_V3 | REQUEST_SCHEMA_V4 | REQUEST_SCHEMA_V5 | REQUEST_SCHEMA_V6 | REQUEST_SCHEMA_V7 | REQUEST_SCHEMA_V8 | REQUEST_SCHEMA_V9 => {
            let config = request.clean_delivery.as_ref()
                .ok_or_else(|| invalid("coordinator v3 requires an explicit clean-delivery configuration"))?;
            config.validate()?;
            if !selected || config.tools != request.project.delivery || config.allow_upscale
                || !matches!(config.geometry, GeometryRule::ExactAspect { .. })
            {
                return Err(invalid("coordinator v3 requires a selected clean role, identical delivery tools and unchanged exact geometry"));
            }
        }
        _ => return Err(invalid("unsupported finite coordinator request version")),
    }
    Ok(())
}
/// Same master dimensions are observed, rather than inferred from a filename or
/// accepted-looking request. Other native source/profile gates remain owned.
pub(super) fn master(request: &Request, artifact: &FinalVideoArtifact) -> Result<()> {
    let Some(config) = &request.clean_delivery else { return Ok(()); };
    if artifact.variant != FinalVideoVariant::CleanArchivalMaster
        || artifact.video_codec != "ffv1"
        || !matches!(artifact.pixel_format.as_str(), "bgr0" | "rgb24" | "gbrp")
        || !matches!(config.geometry, GeometryRule::ExactAspect { width, height }
            if width == artifact.width && height == artifact.height)
    {
        return Err(invalid("clean delivery requires the same currently accepted FFV1 master geometry; no alternate lossy parent or resize"));
    }
    Ok(())
}
pub(super) fn owner(request: &Request) -> Result<VideoExportRequest> {
    validate(request)?;
    Ok(VideoExportRequest {
        schema: "aniflow.destination-video-request/v1".into(),
        source_run_directory: request.project.video_run_directory.clone(),
        artifact_id: request.project.master_artifact_id.clone(),
        configuration: request.clean_delivery.clone()
            .ok_or_else(|| invalid("selected clean-delivery configuration missing"))?,
        provider_executable: request.provider_executable.clone(),
    })
}
/// Legacy parsers reject extension presence, even null; v3 requires object
/// records and string enums before delegating to the existing native parser.
pub(super) fn shape(value: &serde_json::Value) -> Result<()> {
    let version = value.get("schema").and_then(serde_json::Value::as_str);
    let combined = matches!(version,Some(REQUEST_SCHEMA_V4|REQUEST_SCHEMA_V5|REQUEST_SCHEMA_V6|REQUEST_SCHEMA_V7|REQUEST_SCHEMA_V8|REQUEST_SCHEMA_V9));
    let clean_selected = value["project"]["variants"].as_array().is_some_and(|rows|
        rows.iter().any(|row| row["role"].as_str() == Some("clean")));
    if version != Some(REQUEST_SCHEMA_V3) && !(combined && clean_selected) {
        if value.get("clean_delivery").is_some() {
            return Err(invalid("legacy coordinator JSON cannot contain the v3 clean-delivery field"));
        }
        return Ok(());
    }
    let config = &value["clean_delivery"];
    let profile = &config["profile"];
    if !config.is_object() || !config["tools"].is_object()
        || !config["geometry"].is_object() || !config["geometry"]["mode"].is_string()
        || !config["allow_upscale"].is_boolean() || !config["evaluated_on"].is_string()
        || !profile.is_object() || !profile["destination"].is_string() || !profile["route"].is_string()
        || !profile["evidence"].is_object() || !profile["requirements"].is_object()
        || !profile["requirements"]["kind"].is_string()
        || !config["tools"]["ffmpeg"].is_object() || !config["tools"]["ffprobe"].is_object()
        || !config["tools"]["delivery_metadata"].is_object()
        || !config["tools"]["delivery_metadata"]["mode"].is_string()
        || !config["tools"]["delivery_metadata"]["approved"].is_object()
        || !profile["maximum_duration"].is_object()
        || !profile["requirements"]["minimum_frame_rate"].is_object()
        || !profile["requirements"]["maximum_frame_rate"].is_object()
    {
        return Err(invalid("clean-delivery v3 requires closed object records and string enums"));
    }
    VideoExportRequest::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":"aniflow.destination-video-request/v1",
        "source_run_directory":value["project"]["video_run_directory"],
        "artifact_id":value["project"]["master_artifact_id"],"configuration":config,
        "provider_executable":value["provider_executable"]
    }))?)?;
    Ok(())
}
