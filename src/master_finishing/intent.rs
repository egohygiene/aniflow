use super::*;
use crate::final_video::{self, FinalVideoVariant};
use crate::destination::video::{GeometryRule, resolve_geometry};

pub(crate) fn geometry(a: &FinalVideoArtifact) -> Result<ResolvedGeometry> {
    resolve_geometry(a.width, a.height,
        &GeometryRule::ExactAspect { width:a.width, height:a.height }, false)
}

pub(crate) fn check_source(a: &FinalVideoArtifact, configuration: &Configuration) -> Result<()> {
    configuration.validate()?;
    check_source_with_tools(a,&configuration.tools)?;
    if let Some(temporal)=&configuration.profile.temporal{
        temporal.buffer_bytes(a,configuration.profile.sixteen_bit())?;
        super::temporal::join_filter(a)?;
    }
    Ok(())
}
pub(crate) fn check_source_with_tools(a:&FinalVideoArtifact,tools:&AssemblyConfiguration)->Result<()> {
    tools.validate()?;
    if tools.delivery_metadata.is_none(){return Err(invalid("explicit master metadata policy required"));}
    if a.variant != FinalVideoVariant::CleanArchivalMaster || a.video_codec != "ffv1"
        || !matches!(a.pixel_format.as_str(), "bgr0" | "rgb24" | "gbrp")
        || a.color_primaries != "bt709" || a.color_transfer != "bt709"
        || !matches!(a.color_matrix.as_str(), "rgb" | "gbr") || a.color_range != "pc"
        || !final_video::square_pixels(&a.sample_aspect_ratio) || a.orientation_degrees != 0
        || a.video_interval.start != crate::temporal::RationalTime::ZERO
        || a.frame_count == 0 || a.frame_count > 100_000
        || a.byte_count == 0 || a.byte_count > tools.maximum_source_bytes
        || u64::from(a.width) * u64::from(a.height) > tools.maximum_pixels
        || a.audio.as_ref().is_some_and(|audio| {
            audio.codec != "aac" || audio.profile != "LC" || audio.sample_rate_hz != 48_000
                || !matches!((audio.channels,audio.channel_layout.as_str()), (1,"mono") | (2,"stereo"))
        })
    {
        return Err(invalid("master finishing requires a current clean FFV1 RGB/BT709 master and optional exact 48k mono/stereo AAC; no implicit conversion"));
    }
    geometry(a)?;
    Ok(())
}

pub(crate) fn observe_clean_parent(
    source_run_directory:&std::path::Path,artifact_id:&str,tools:&AssemblyConfiguration,
    token:&crate::CancellationToken,
)->Result<(FinalVideoHandoff,FinalVideoArtifact)> {
    cancelled(token)?;
    // Clean-parent support is assembly/recipe or fixed native-import owned. Refuse recursive
    // derivative roots before following any authored parent pointer.
    if !source_run_directory.join("intent.json").try_exists()
        .map_err(|_| invalid("cannot inspect master finishing source entry"))?
        && !source_run_directory.join("recovered-intent.json").try_exists()
            .map_err(|_| invalid("cannot inspect master finishing recovered entry"))?
        && !source_run_directory.join("recovered-rife-intent.json").try_exists()
            .map_err(|_| invalid("cannot inspect master finishing recovered entry"))?
    {
        let workspace = crate::PipelineV3Workspace::open_read_only(&source_run_directory)?;
        let value: serde_json::Value = read_document(&workspace.plan())?;
        if !matches!(value.get("payload").and_then(|p| p.get("pipeline_name"))
            .and_then(serde_json::Value::as_str),
            Some("verified-processed-frame-assembly" | "source-video-import"))
        {
            return Err(invalid("select an original accepted clean assembly/recipe/import master; recursive derivative parents are unsupported"));
        }
    }
    let source = final_video::observe(&source_run_directory)?;
    let matches: Vec<_> = source.artifacts.iter().filter(|a| a.artifact_id == artifact_id).collect();
    if matches.len() != 1 {
        return Err(invalid("selected accepted clean master is missing or ambiguous"));
    }
    let artifact = (*matches[0]).clone();
    check_source_with_tools(&artifact,tools)?;

    if final_video::observe(source_run_directory)?!=source {
        return Err(invalid("accepted clean parent changed during observation"));
    }
    cancelled(token)?;Ok((source,artifact))
}

/// Current accepted parent and fixed numeric profile inspection only; no native tool/render.
pub fn intent(request:&Request,token:&crate::CancellationToken)->Result<Intent> {
    cancelled(token)?;request.validate()?;
    request.configuration.profile.observe_assets(token)?;
    let(source,artifact)=observe_clean_parent(&request.source_run_directory,&request.artifact_id,
        &request.configuration.tools,token)?;
    let geometry=geometry(&artifact)?;
    let profile_sha256=request.configuration.profile.identity_sha256()?;
    let filter=request.configuration.profile.filter()?;
    if final_video::observe(&request.source_run_directory)?!=source {
        return Err(invalid("accepted clean parent changed during master finishing intent"));
    }
    request.configuration.profile.observe_assets(token)?;
    let payload=IntentPayload{request:request.clone(),source,artifact,geometry,profile_sha256,filter};
    cancelled(token)?;
    Ok(Intent{schema:request.configuration.profile.versioned_schema(INTENT_SCHEMA),
        intent_sha256:canonical_sha256(&payload)?,payload,
        filter_capability:"not_probed_by_read_only_intent".into(),
        creative_review:"awaiting; numeric processing intent is not visual or color approval".into(),
        publication_authority:"none".into()})
}

pub fn recheck(expected: &Intent, token: &crate::CancellationToken) -> Result<()> {
    if expected.schema != expected.payload.request.configuration.profile.versioned_schema(INTENT_SCHEMA)
        || expected.intent_sha256 != canonical_sha256(&expected.payload)?
        || intent(&expected.payload.request, token)? != *expected
    {
        return Err(invalid("master finishing parent/profile/configuration intent changed"));
    }
    Ok(())
}
