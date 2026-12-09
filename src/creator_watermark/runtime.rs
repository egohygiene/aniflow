use super::*;
use super::native::{NativeOperation, NativeReport};
use crate::destination::cancelled;
use crate::frame_io::{ensure_canonical_directory, identity};
use crate::{CancellationToken, PipelineV3Plan, PipelineV3RunOutcome, PipelineV3RunProgress};
use serde_json::json;
use std::path::{Path, PathBuf};
pub(crate) struct Prepared {
    pub plan: PipelineV3Plan,
    pub registry: crate::ProviderRegistry,
    pub bindings: Vec<crate::PipelineInputBinding>,
    pub operation: NativeOperation,
}
pub(crate) fn prepare(request: &Request, token: &CancellationToken) -> Result<Prepared> {
    prepare_native(NativeOperation::Text(Operation { schema:OPERATION_SCHEMA.into(),intent:intent(request,token)? }),token)
}
fn prepare_image(request:&image::Request,token:&CancellationToken)->Result<Prepared> {
    prepare_native(NativeOperation::Image(image::Operation { schema:image::OPERATION_SCHEMA.into(),intent:image::intent(request,token)? }),token)
}
fn prepare_native(operation:NativeOperation,token:&CancellationToken)->Result<Prepared> {
    operation.validate()?;
    operation.working_bytes()?;
    let tools = operation.tools();
    let profile=operation.profile();
    let asset=operation.asset();
    crate::video_assembly::observe_components(tools)?;
    let selection = operation.selection();
    let value = json!({"schema":"aniflow.pipeline/v3","name":profile.pipeline,"inputs":[{"id":"source_video","artifact_type":"video/mp4","artifact_role":"temporal_source","stream_role":"video"},{"id":profile.asset_id,"artifact_type":profile.asset_type,"artifact_role":"intermediate","stream_role":"attachment"}],
        "stages":[{"id":profile.stage,"depends_on":[],"capability":{"id":profile.capability,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":profile.stage},"fallbacks":[]},"inputs":[{"port":"source","artifacts":["source_video"]},{"port":profile.asset_port,"artifacts":[profile.asset_id]}],
            "outputs":[{"port":"media","artifacts":[{"id":"watermarked_delivery","relative_path":"artifacts/watermark/delivery.mp4","kind":"file"}]},{"port":"evidence","artifacts":[{"id":"watermark_evidence","relative_path":"artifacts/watermark/private.json","kind":"file"}]}],
            "validations":[{"id":"watermark_temporal","artifact":"watermarked_delivery","contract":crate::validation::TEMPORAL_MEDIA_VALIDATION_CONTRACT_V1,
                "validator":{"capability":{"id":crate::validation::native::NATIVE_VALIDATION_CAPABILITY_ID,"version_requirement":"=1.0.0"},"provider":{"primary":{"registration_id":"creator_validator"},"fallbacks":[]}},
                "temporal":{"source_artifact":"source_video","source_selection":selection,"artifact_selection":selection,"allow_authored_subtitles":false}},
                {"id":"watermark_integrity","artifact":"watermarked_delivery","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1},{"id":"watermark_evidence_integrity","artifact":"watermark_evidence","contract":crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1}]}],
        "outputs":[{"id":"watermarked_delivery","artifact":"watermarked_delivery","required_validations":["watermark_temporal","watermark_integrity"]},{"id":"watermark_evidence","artifact":"watermark_evidence","required_validations":["watermark_evidence_integrity"]}]});
    let pipeline = crate::PipelineV3Configuration::from_yaml_slice(&canonical_json_bytes(&value)?)
        .map_err(|e| invalid(&e.message))?;
    let mut registry = crate::ProviderRegistry::new();
    registry.register(crate::ProviderRegistration::new(
        profile.stage,
        operation.manifest()?,
        operation.configuration()?,
        operation.provider_executable().to_path_buf(),
        profile.registration_label,
        crate::video_assembly::component_inventory(tools),
    )?)?;
    registry.register(crate::validation::native::registration(
        "creator_validator",
        operation.provider_executable().to_path_buf(),
        crate::video_assembly::native_validation_settings(&validator_tools(&operation)),
        "video/mp4",
        "video/mp4",
    )?)?;
    let bindings = vec![
        crate::PipelineInputBinding::new("source_video", &operation.artifact().locator),
        crate::PipelineInputBinding::new(profile.asset_id, asset.path),
    ];
    let plan = crate::resolve_pipeline_v3(
        &pipeline,
        &bindings,
        &registry,
        &crate::audio_inspection::context(),
    )
    .map_err(|e| invalid(&e.message))?;
    let source_input = plan.payload.inputs.iter().find(|i| i.id == "source_video");
    let font_input = plan.payload.inputs.iter().find(|i| i.id == profile.asset_id);
    if plan.payload.inputs.len() != 2
        || source_input.is_none_or(|i| i.content_sha256 != operation.artifact().sha256
            || i.byte_count != operation.artifact().byte_count)
        || font_input.is_none_or(|i| i.content_sha256 != asset.sha256
            || i.byte_count != asset.bytes)
    {
        return Err(invalid(
            "accepted creator text source changed during planning",
        ));
    }
    operation.recheck(token)?;
    Ok(Prepared {
        plan,
        registry,
        bindings,
        operation,
    })
}
fn bounds(op: &NativeOperation) -> crate::ProviderExecutionLimits {
    crate::ProviderExecutionLimits {
        timeout: std::time::Duration::from_millis(
            op.tools().timeout_milliseconds
                .saturating_add(120_000),
        ),
        termination_grace_period: std::time::Duration::from_millis(2_000),
        maximum_stdout_bytes: 1_048_576,
        maximum_stderr_bytes: 1_048_576,
        maximum_artifact_files: 2,
        maximum_artifact_bytes: op.output_limit() + REPORT_BYTES,
    }
}
fn validator_tools(op: &NativeOperation) -> crate::video_assembly::AssemblyConfiguration {
    let mut tools = op.tools().clone();
    tools.maximum_source_bytes = op.artifact().byte_count;
    tools.maximum_output_bytes = op.output_limit();
    tools
}
fn disjoint(root: &Path, request: &Request) -> Result<()> {
    for input in [
        &request.source_run_directory,
        &request.configuration.tools.ffmpeg.executable,
        &request.configuration.tools.ffprobe.executable,
        &request.configuration.text.font.file,
        &request.provider_executable,
    ] {
        if root.starts_with(input) || input.starts_with(root) {
            return Err(invalid(
                "creator text output overlaps its source evidence or tools",
            ));
        }
    }
    Ok(())
}

fn disjoint_image(root:&Path,request:&image::Request)->Result<()> {
    for input in [&request.source_run_directory,&request.configuration.tools.ffmpeg.executable,
        &request.configuration.tools.ffprobe.executable,&request.configuration.image.file,&request.provider_executable] {
        if root.starts_with(input)||input.starts_with(root) {return Err(invalid("image output overlaps source/PNG/tools"));}
    }
    Ok(())
}
pub fn plan(request:&Request,token:&CancellationToken)->Result<PipelineV3Plan> {Ok(prepare(request,token)?.plan)}
pub fn image_plan(request:&image::Request,token:&CancellationToken)->Result<PipelineV3Plan> {Ok(prepare_image(request,token)?.plan)}
fn run_prepared<F:FnMut(&PipelineV3RunProgress)>(p:Prepared,parent:&Path,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome> {
    crate::video_assembly::require_storage(parent,p.operation.working_bytes()?,p.operation.tools().minimum_free_bytes)?;
    crate::video_assembly::require_validator_storage(&validator_tools(&p.operation))?;
    let limits=bounds(&p.operation);
    let result=crate::run_v3_with_progress_and_cancellation(
        crate::PipelineV3RunRequest::new(p.plan,p.bindings,p.registry).with_output_directory(parent).with_execution_limits(limits),token,progress)?;
    p.operation.recheck(token)?; Ok(result)
}
pub fn run<F:FnMut(&PipelineV3RunProgress)>(request:Request,parent:&Path,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome> {
    ensure_canonical_directory(parent)?;disjoint(parent,&request)?;
    run_prepared(prepare(&request,token)?,parent,token,progress)
}
pub fn image_run<F:FnMut(&PipelineV3RunProgress)>(request:image::Request,parent:&Path,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome> {
    ensure_canonical_directory(parent)?;disjoint_image(parent,&request)?;
    run_prepared(prepare_image(&request,token)?,parent,token,progress)
}
pub(crate) fn run_at<F:FnMut(&PipelineV3RunProgress)>(request:Request,root:&Path,expected:&PipelineV3Plan,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome> {
    let parent=crate::run_v3::exact_run_parent(root)?;disjoint(root,&request)?;let p=prepare(&request,token)?;
    if p.plan!=*expected {return Err(invalid("creator text child intent changed before initialization"));}
    crate::video_assembly::require_storage(&parent,p.operation.working_bytes()?,p.operation.tools().minimum_free_bytes)?;
    crate::video_assembly::require_validator_storage(&validator_tools(&p.operation))?;
    let limits=bounds(&p.operation);
    let result=crate::run_v3::run_v3_at_with_progress_and_cancellation(
        crate::PipelineV3RunRequest::new(p.plan,p.bindings,p.registry).with_output_directory(parent).with_execution_limits(limits),root,token,progress)?;
    p.operation.recheck(token)?;Ok(result)
}
pub(crate) fn image_run_at<F:FnMut(&PipelineV3RunProgress)>(request:image::Request,root:&Path,expected:&PipelineV3Plan,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome> {
    let parent=crate::run_v3::exact_run_parent(root)?;disjoint_image(root,&request)?;let p=prepare_image(&request,token)?;
    if p.plan!=*expected {return Err(invalid("creator image child intent changed before initialization"));}
    crate::video_assembly::require_storage(&parent,p.operation.working_bytes()?,p.operation.tools().minimum_free_bytes)?;
    crate::video_assembly::require_validator_storage(&validator_tools(&p.operation))?;
    let limits=bounds(&p.operation);
    let result=crate::run_v3::run_v3_at_with_progress_and_cancellation(
        crate::PipelineV3RunRequest::new(p.plan,p.bindings,p.registry).with_output_directory(parent).with_execution_limits(limits),root,token,progress)?;
    p.operation.recheck(token)?;Ok(result)
}
fn resume_prepared<F:FnMut(&PipelineV3RunProgress)>(p:Prepared,root:&Path,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome> {
    let workspace=crate::PipelineV3Workspace::open_read_only(root)?;
    let v:serde_json::Value=read_document(&workspace.plan())?;
    if PipelineV3Plan::from_json_slice(&canonical_json_bytes(&v)?).map_err(|e|invalid(&e.message))?!=p.plan {
        return Err(invalid("creator source/profile/asset/metadata/tools changed; no stale resume"));
    }
    crate::video_assembly::require_storage(root,p.operation.working_bytes()?,p.operation.tools().minimum_free_bytes)?;
    crate::video_assembly::require_validator_storage(&validator_tools(&p.operation))?;
    let limits=bounds(&p.operation);
    let result=crate::resume_v3_with_progress_and_cancellation(
        crate::PipelineV3ResumeRequest::new(root,p.bindings,p.registry).with_execution_limits(limits),token,progress)?;
    p.operation.recheck(token)?;Ok(result)
}
pub fn resume<F:FnMut(&PipelineV3RunProgress)>(request:Request,root:&Path,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome> {
    ensure_canonical_directory(root)?;resume_prepared(prepare(&request,token)?,root,token,progress)
}
pub fn image_resume<F:FnMut(&PipelineV3RunProgress)>(request:image::Request,root:&Path,token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome> {
    ensure_canonical_directory(root)?;disjoint_image(root,&request)?;resume_prepared(prepare_image(&request,token)?,root,token,progress)
}
pub(crate) fn accepted_native(
    root: &Path,
    is_image: bool,
    token: &CancellationToken,
) -> Result<(
    PipelineV3Plan,
    crate::PipelineV3RunManifest,
    NativeReport,
    PathBuf,
)> {
    cancelled(token)?;
    ensure_canonical_directory(root)?;
    let workspace = crate::PipelineV3Workspace::open_read_only(root)?;
    let v: serde_json::Value = read_document(&workspace.plan())?;
    let plan = PipelineV3Plan::from_json_slice(&canonical_json_bytes(&v)?)
        .map_err(|e| invalid(&e.message))?;
    let before = crate::status_v3(root)?;
    if plan.payload.pipeline_name != if is_image { "creator-image-watermark" } else { "creator-text-watermark" }
        || plan.payload.stages.len() != 1
        || plan.payload.outputs.len() != 2
        || plan.payload.stages[0].provider_lock.payload.provider.id != if is_image { image::PROVIDER_ID } else { PROVIDER_ID }
        || before.payload.plan_sha256 != plan.plan_sha256
        || before.payload.state != crate::PipelineV3RunState::Complete
        || before.payload.delivery.is_none()
    {
        return Err(invalid(
            "creator text observation requires exact current native completion",
        ));
    }
    let select = |id: &str| -> Result<&crate::ArtifactEvidence> {
        let values = before
            .payload
            .outputs
            .iter()
            .filter(|a| a.id == id)
            .collect::<Vec<_>>();
        if values.len() != 1 {
            return Err(invalid("creator text output missing or ambiguous"));
        }
        Ok(values[0])
    };
    let media = select("watermarked_delivery")?;
    let evidence = select("watermark_evidence")?;
    let locate = |a: &crate::ArtifactEvidence| -> Result<PathBuf> {
        let path = root.join(
            a.relative_path
                .as_deref()
                .ok_or_else(|| invalid("creator text output locator missing"))?,
        );
        if !path.starts_with(root)
            || identity(&path, REPORT_BYTES.max(a.byte_count))? != (a.sha256.clone(), a.byte_count)
        {
            return Err(invalid("accepted creator text output changed"));
        }
        Ok(path)
    };
    let media_path = locate(media)?;
    let report_path = locate(evidence)?;
    let report = NativeReport::read(&report_path,is_image)?;
    let operation=report.operation();
    if operation.is_image()!=is_image {return Err(invalid("creator native report family changed"));}
    operation.validate()?;report.validate_specific()?;
    let expected=prepare_native(operation.refresh(token)?,token)?;
    if expected.plan != plan || expected.operation != operation {
        return Err(invalid("creator native plan differs from its current accepted source/font/provider closure"));
    }
    let stage = &plan.payload.stages[0];
    let observed=report.media();
    if report.provider_lock_sha256() != stage.provider_lock.lock_sha256
        || operation.configuration()?
            .effective_configuration_sha256
            != stage.provider_lock.payload.effective_configuration_sha256
        || report.output_sha256() != media.sha256
        || report.output_bytes() != media.byte_count
        || report.output_bytes() == 0
        || report.output_bytes() > operation.output_limit()
        || !observed.audio_packets_preserved
        || !observed.complete_clock_preserved
        || !observed.full_decode_observed
        || observed.native_qualified
        || observed.source.source_sha256 != operation.artifact().sha256
        || observed.source.source_size_bytes
            != operation.artifact().byte_count
        || observed.candidate.source_sha256 != media.sha256
        || observed.candidate.source_size_bytes != media.byte_count
        || &observed.geometry != operation.geometry()
        || observed.metadata.source_sha256 != observed.source.source_sha256
        || observed.metadata.candidate_sha256 != media.sha256
        || observed.metadata.public_summary.status
            != crate::delivery_metadata::MetadataInspectionStatus::CleanWithinScope
        || observed.playback.audio != operation.artifact().audio
        || observed.playback.video_codec != "h264"
        || observed.playback.pixel_format != "yuv420p"
        || observed.playback.color_primaries != "bt709"
        || observed.playback.color_transfer != "bt709"
        || observed.playback.color_matrix != "bt709"
        || observed.playback.color_range != "tv"
        || !crate::final_video::square_pixels(&observed.playback.sample_aspect_ratio)
        || observed.playback.orientation_degrees != 0
        || !observed.playback.faststart
        || observed.metadata.effective_policy
            != operation.tools().delivery_metadata
                .clone()
                .ok_or_else(|| invalid("accepted creator text metadata policy missing"))?
        || report.filter_sha256() != operation.filter_sha256()
    {
        return Err(invalid(
            "creator text report differs from current native identities/profile/acceptance",
        ));
    }
    let checkpoint_ref = before
        .payload
        .stages
        .iter()
        .find(|s| s.stage_id == operation.profile().stage)
        .and_then(|s| s.checkpoint.as_ref())
        .ok_or_else(|| invalid("creator text native checkpoint missing"))?;
    let checkpoint = crate::load_stage_checkpoint(&workspace, checkpoint_ref)?;
    if checkpoint.payload.plan_sha256 != plan.plan_sha256
        || checkpoint.payload.provider_lock_sha256 != stage.provider_lock.lock_sha256
        || !checkpoint.payload.validations.iter().any(|v| {
            v.artifact_id == media.id
                && v.artifact_sha256 == media.sha256
                && v.accepted
                && v.contract == crate::validation::TEMPORAL_MEDIA_VALIDATION_CONTRACT_V1
        })
        || !checkpoint.payload.validations.iter().any(|v| {
            v.artifact_id == evidence.id
                && v.artifact_sha256 == evidence.sha256
                && v.accepted
                && v.contract == crate::ARTIFACT_INTEGRITY_VALIDATION_CONTRACT_V1
        })
    {
        return Err(invalid(
            "creator text lacks exact accepted native temporal/report gates",
        ));
    }
    crate::delivery_metadata::mp4::agrees(&observed.container, &observed.metadata.after)?;
    operation.recheck(token)?;
    crate::temporal::validate_reconstruction(&observed.source, &observed.candidate, false)
        .map_err(|_| invalid("accepted creator text report clock changed"))?;
    if crate::status_v3(root)? != before
        || identity(&report_path, REPORT_BYTES)? != (evidence.sha256.clone(), evidence.byte_count)
    {
        return Err(invalid(
            "creator text native authority changed during observation",
        ));
    }
    Ok((plan, before, report, media_path))
}
pub(crate) fn accepted(root:&Path,token:&CancellationToken)->Result<(PipelineV3Plan,crate::PipelineV3RunManifest,Report,PathBuf)> {
    let (plan,status,report,path)=accepted_native(root,false,token)?;
    match report {NativeReport::Text(report)=>Ok((plan,status,report,path)),
        NativeReport::Image(_)=>Err(invalid("text observation refuses an image profile"))}
}
pub fn observe(root:&Path,token:&CancellationToken)->Result<Report> {Ok(accepted(root,token)?.2)}
pub fn image_observe(root:&Path,token:&CancellationToken)->Result<image::Report> {
    match accepted_native(root,true,token)?.2 {NativeReport::Image(report)=>Ok(report),
        NativeReport::Text(_)=>Err(invalid("image observation refuses a text profile"))}
}

/// Current accepted branded candidate, with its original clean parent retained.
pub fn completion(root: &Path, token: &CancellationToken) -> Result<FinalVideoHandoff> {
    cancelled(token)?;
    crate::final_video::observe_creator_text(root)
}
