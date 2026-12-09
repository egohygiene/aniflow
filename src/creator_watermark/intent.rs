use super::*;
use crate::final_video::{self, FinalVideoVariant};
use crate::destination::video::{GeometryRule, resolve_geometry};

pub(crate) fn geometry(a: &FinalVideoArtifact) -> Result<ResolvedGeometry> {
    resolve_geometry(a.width, a.height,
        &GeometryRule::ExactAspect { width:a.width, height:a.height }, false)
}

pub(crate) fn check_source(a:&FinalVideoArtifact, configuration:&Configuration)->Result<()> {
    configuration.validate()?;
    check_master(a,&configuration.tools)
}

pub(crate) fn check_master(a: &FinalVideoArtifact, tools: &AssemblyConfiguration) -> Result<()> {
    tools.validate()?;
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
        return Err(invalid("creator text requires a current clean FFV1 RGB/BT709 master and optional exact 48k mono/stereo AAC; no implicit conversion"));
    }
    geometry(a)?;
    Ok(())
}

/// Current accepted parent and local font inspection only; no native tool/render.
pub fn intent(request: &Request, token: &crate::CancellationToken) -> Result<Intent> {
    cancelled(token)?;
    request.validate()?;
    let (source,artifact,geometry)=observe_clean(&request.source_run_directory,&request.artifact_id,&request.configuration.tools)?;
    let text = text::bind(&request.configuration.text, artifact.width, artifact.height, token)?;
    if final_video::observe(&request.source_run_directory)? != source {
        return Err(invalid("accepted clean parent changed during creator text intent"));
    }
    text::recheck(&text, token)?;
    let payload = IntentPayload { request:request.clone(),source,artifact,geometry,text };
    cancelled(token)?;
    Ok(Intent {
        schema:INTENT_SCHEMA.into(),intent_sha256:canonical_sha256(&payload)?,payload,
        drawtext_capability:"not_probed_by_read_only_intent".into(),
        creative_review:"awaiting; cmap/metrics are not shaping or visual approval".into(),
        publication_authority:"none".into(),
    })
}

pub fn recheck(expected: &Intent, token: &crate::CancellationToken) -> Result<()> {
    if expected.schema != INTENT_SCHEMA
        || expected.intent_sha256 != canonical_sha256(&expected.payload)?
        || intent(&expected.payload.request, token)? != *expected
    {
        return Err(invalid("creator text parent/font/configuration intent changed"));
    }
    Ok(())
}

pub(crate) fn observe_clean(root:&std::path::Path, artifact_id:&str, tools:&AssemblyConfiguration)->Result<(FinalVideoHandoff,FinalVideoArtifact,ResolvedGeometry)> {
    // Initial clean-parent support is assembly/recipe-owned. Refuse recursive
    // derivative roots before following any authored parent pointer.
    if !root.join("intent.json").try_exists()
        .map_err(|_| invalid("cannot inspect creator source entry"))?
        && !root.join("recovered-intent.json").try_exists()
            .map_err(|_| invalid("cannot inspect creator recovered entry"))?
        && !root.join("recovered-rife-intent.json").try_exists()
            .map_err(|_| invalid("cannot inspect creator recovered entry"))?
    {
        let workspace = crate::PipelineV3Workspace::open_read_only(&root)?;
        let value: serde_json::Value = read_document(&workspace.plan())?;
        if value.get("payload").and_then(|p| p.get("pipeline_name"))
            .and_then(serde_json::Value::as_str) != Some("verified-processed-frame-assembly")
        {
            return Err(invalid("select an original accepted clean assembly/recipe master; recursive derivative parents are unsupported"));
        }
    }
    let source = final_video::observe(&root)?;
    let matches: Vec<_> = source.artifacts.iter().filter(|a| a.artifact_id == artifact_id).collect();
    if matches.len() != 1 {
        return Err(invalid("selected accepted clean master is missing or ambiguous"));
    }
    let artifact = (*matches[0]).clone();
    check_master(&artifact, tools)?;
    let geometry = geometry(&artifact)?;
    Ok((source,artifact,geometry))
}
