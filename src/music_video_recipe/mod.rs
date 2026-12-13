//! One fixed source or indexed-frame recipe over existing child Pipeline v3 runs.
//! The immutable intent locates children; only their existing acceptance
//! records can authorize a handoff. No recipe completion file is written.
mod audio;
mod cpu;
pub mod finishing;
mod interpolation;
pub mod lyrics;
pub mod manual;
pub mod prepared_review;
mod prior;
pub mod publishing;
pub mod recipe_lyrics;
pub mod recovered;
mod source;
mod source_handoff;
pub(crate) mod remaining_storage;
mod source_types;
pub mod stages;
mod target;
mod types;
mod workspace;

use crate::audio_inspection::AudioToolPin;
use crate::audio_inspection::process::verify_pin;
use crate::frame_import::{FrameImportConfiguration, FrameImportRequest};
use crate::frame_io::identity;
use crate::frame_repair::allenk::AllenkRepairRequest;
use crate::provider::{canonical_sha256, decode_json};
use crate::upscayl_recovery::UpscaylRecoveryRequest;
use crate::video_assembly::AssemblyRequest;
use crate::{CancellationToken, Error, ErrorCategory, Result};
pub use source::{entry_kind, plan_source, resume_source, run_source, status_source};
pub use source_types::*;
use std::path::{Path, PathBuf};
pub use types::*;

const MAXIMUM_DOCUMENT_BYTES: u64 = 67_108_864;
fn invalid(message: impl Into<String>) -> Error {
    Error::new(ErrorCategory::Input, message)
}
fn state(message: impl Into<String>) -> Error {
    Error::new(ErrorCategory::State, message)
}
fn cancelled(token: &CancellationToken) -> Result<()> {
    if token.is_cancelled() {
        return Err(Error::new(
            ErrorCategory::Execution,
            "music-video recipe cancelled",
        ));
    }
    Ok(())
}

impl MusicVideoConfiguration {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 65_536 {
            return Err(invalid("music-video recipe configuration exceeds 64 KiB"));
        }
        let value: Self = decode_json(bytes, "music-video recipe configuration")?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<()> {
        if self.schema != MUSIC_VIDEO_CONFIGURATION_SCHEMA_V1 {
            return Err(invalid("unsupported music-video recipe schema"));
        }
        let reason = |reason: &str| -> Result<()> {
            if reason.trim().is_empty()
                || reason.len() > 256
                || reason.chars().any(char::is_control)
            {
                return Err(invalid(
                    "a disabled step requires a printable reason of 1..256 bytes",
                ));
            }
            Ok(())
        };
        match &self.repair {
            MusicVideoRepair::Disabled {
                reason: why,
                import,
            } => {
                reason(why)?;
                import.validate()?;
            }
            MusicVideoRepair::Allenk {
                configuration,
                ranges,
            } => {
                configuration.validate()?;
                if ranges.is_empty() {
                    return Err(invalid(
                        "named repair requires explicit nonempty frame ranges",
                    ));
                }
            }
        }
        match &self.upscale {
            MusicVideoUpscale::Disabled { reason: why } => reason(why)?,
            MusicVideoUpscale::Upscayl { configuration } => configuration.validate()?,
            MusicVideoUpscale::CpuRealesrgan{configuration}=>cpu::validate(self,configuration)?,
            MusicVideoUpscale::CpuTargetResolution{policy,configuration}=>{
                policy.validate()?;cpu::validate(self,configuration)?;
            }
            MusicVideoUpscale::TargetBypass{policy}=>{
                policy.validate()?;
                if policy.force_reprocess{return Err(invalid("policy-only target bypass cannot force neural work"));}
            }
            MusicVideoUpscale::TargetResolution {
                policy,
                configuration,
            } => {
                policy.validate()?;
                configuration.validate()?;
            }
        }
        if self.audio_signal.as_ref().is_some_and(|s| {
            !(1024..=crate::audio_inspection::AUDIO_INSPECTION_MAXIMUM_BYTES)
                .contains(&s.maximum_pcm_bytes)
        }) {
            return Err(invalid(
                "recipe audio_signal needs a finite supported PCM byte bound",
            ));
        }
        if self.interpolation.is_some() && self.interpolation_run.is_some() {
            return Err(invalid(
                "select either accepted RIFE reuse or a fresh interpolation_run, never both",
            ));
        }
        if let Some(configuration) = self
            .interpolation_run
            .as_ref()
            .or_else(|| self.interpolation.as_ref().map(|i| &i.configuration))
        {
            configuration.validate()?;
            if !configuration.enabled {
                return Err(invalid(
                    "RIFE recipe mode requires enabled serial interpolation; selected spatial processing precedes its explicit derived-clock bridge",
                ));
            }
        }
        self.assembly.validate()
    }
    fn import(&self) -> &FrameImportConfiguration {
        match &self.repair {
            MusicVideoRepair::Disabled { import, .. } => import,
            MusicVideoRepair::Allenk { configuration, .. } => &configuration.import,
        }
    }
    fn uses_interpolation(&self) -> bool {
        self.interpolation.is_some() || self.interpolation_run.is_some()
    }
}

fn phase_sequence(configuration: &MusicVideoConfiguration) -> Vec<MusicVideoPhase> {
    let mut phases = vec![MusicVideoPhase::PrepareFrames, MusicVideoPhase::Upscale];
    if configuration.interpolation_run.is_some() {
        phases.push(MusicVideoPhase::Interpolate);
    }
    phases.push(MusicVideoPhase::Assembly);
    phases
}

impl MusicVideoIntent {
    pub fn validate(&self) -> Result<()> {
        self.payload.configuration.validate()?;
        interpolation::validate_declared(
            &self.payload.configuration,
            self.payload.accepted_interpolation.as_ref(),
        )?;
        match (
            &self.payload.configuration.upscale,
            &self.payload.target_resolution,
        ) {
            (
                MusicVideoUpscale::TargetResolution {
                    policy,
                    configuration,
                },
                Some(resolution),
            ) => {
                resolution.decision.validate()?;
                if resolution.input_phase != MusicVideoTargetInputPhase::OriginalInput
                    || resolution.decision.policy.as_ref() != Some(policy)
                    || resolution.resources != resolution.decision.resources(configuration)?
                {
                    return Err(state(
                        "recipe intent has an incompatible initial target decision",
                    ));
                }
            }
            (MusicVideoUpscale::CpuTargetResolution{policy,configuration},Some(resolution))=>{
                resolution.decision.validate()?;
                if resolution.input_phase!=MusicVideoTargetInputPhase::OriginalInput
                    ||resolution.decision.policy.as_ref()!=Some(policy)
                    ||resolution.resources!=crate::cpu_upscale::target::resources(&resolution.decision,configuration)?{
                    return Err(state("CPU target intent differs from its actual original-frame operation"));
                }
            }
            (MusicVideoUpscale::TargetBypass{policy},Some(resolution))=>{
                resolution.decision.validate()?;
                if resolution.input_phase!=MusicVideoTargetInputPhase::OriginalInput
                    ||resolution.decision.policy.as_ref()!=Some(policy)
                    ||resolution.resources!=resolution.decision.bypass_resources()?{
                    return Err(state("recipe bypass intent does not bind its actual original frames/target"));
                }
            }
            (MusicVideoUpscale::TargetResolution { .. }|MusicVideoUpscale::CpuTargetResolution{..}|MusicVideoUpscale::TargetBypass{..}, None) | (_, Some(_)) => {
                return Err(state(
                    "recipe intent target decision does not match its selected mode",
                ));
            }
            (_, None) => (),
        }
        if self.schema != MUSIC_VIDEO_INTENT_SCHEMA_V1
            || canonical_sha256(&self.payload)? != self.intent_sha256
        {
            return Err(state(
                "recipe intent is malformed or differs from its immutable digest",
            ));
        }
        Ok(())
    }
    fn request(&self) -> MusicVideoRequest {
        let mut request = MusicVideoRequest::new(
            &self.payload.source_video,
            &self.payload.frames_directory,
            &self.payload.frame_index,
            self.payload.configuration.clone(),
            &self.payload.provider_executable,
        );
        if let Some(prior) = &self.payload.prior_upscale {
            request.prior_upscale_run = Some(prior.run_directory.clone());
        }
        request
    }
}

fn import_request(request: &MusicVideoRequest) -> FrameImportRequest {
    FrameImportRequest::new(
        &request.source_video,
        &request.frames_directory,
        &request.frame_index,
        request.configuration.import().clone(),
        &request.provider_executable,
    )
}
fn repair_request(request: &MusicVideoRequest) -> Result<AllenkRepairRequest> {
    let MusicVideoRepair::Allenk {
        configuration,
        ranges,
    } = &request.configuration.repair
    else {
        return Err(invalid("named repair is disabled"));
    };
    Ok(AllenkRepairRequest::new(
        &request.source_video,
        &request.frames_directory,
        &request.frame_index,
        configuration.clone(),
        ranges.clone(),
        &request.provider_executable,
    ))
}
fn initial_plan(
    request: &MusicVideoRequest,
    token: &CancellationToken,
) -> Result<crate::PipelineV3Plan> {
    if request.prior_upscale_run.is_some() {
        return prior::initial_plan(request, token);
    }
    match &request.configuration.repair {
        MusicVideoRepair::Disabled { .. } => {
            crate::frame_import::plan(&import_request(request), token)
        }
        MusicVideoRepair::Allenk { .. } => {
            crate::frame_repair::allenk::plan(&repair_request(request)?, token)
        }
    }
}

fn components_for_configuration(
    configuration: &MusicVideoConfiguration,
    provider_executable: &Path,
    upscale: Option<&crate::upscayl_recovery::UpscaylRecoveryConfiguration>,
    token: &CancellationToken,
) -> Result<Vec<MusicVideoComponent>> {
    let mut values = Vec::new();
    let mut tool = |id: &str, pin: &AudioToolPin| -> Result<()> {
        cancelled(token)?;
        verify_pin(pin, id).map_err(|_| {
            Error::new(
                ErrorCategory::Dependency,
                format!("selected recipe tool {id} is unavailable or changed"),
            )
        })?;
        let observed = identity(&pin.executable, 134_217_728)?;
        if observed.0 != pin.sha256 {
            return Err(invalid("selected recipe tool changed during admission"));
        }
        values.push(MusicVideoComponent {
            id: id.to_owned(),
            path: pin.executable.clone(),
            sha256: observed.0,
            byte_count: observed.1,
        });
        Ok(())
    };
    tool("import-ffmpeg", &configuration.import().ffmpeg)?;
    if let MusicVideoRepair::Allenk { configuration, .. } = &configuration.repair {
        tool("allenk", &configuration.tool)?;
    }
    if let Some(configuration) = upscale {
        tool("upscayl", &configuration.upscayl)?;
        tool("upscayl-ffmpeg", &configuration.import.ffmpeg)?;
    }
    tool("assembly-ffmpeg", &configuration.assembly.ffmpeg)?;
    tool("assembly-ffprobe", &configuration.assembly.ffprobe)?;
    if let Some(configuration) = upscale {
        for (id, file) in [
            ("upscayl-param", &configuration.model.param),
            ("upscayl-weights", &configuration.model.weights),
        ] {
            cancelled(token)?;
            let observed = identity(&file.path, 1_073_741_824)?;
            if observed.0 != file.sha256 || observed.1 == 0 {
                return Err(Error::new(
                    ErrorCategory::Dependency,
                    "selected recipe model is empty or changed",
                ));
            }
            values.push(MusicVideoComponent {
                id: id.to_owned(),
                path: file.path.clone(),
                sha256: observed.0,
                byte_count: observed.1,
            });
        }
    }
    if let Some(runtime) = upscale.and_then(|value| value.managed_runtime.as_ref()) {
        runtime.observed_bytes()?;
        for (ordinal, file) in runtime.runtime_files.iter().enumerate() {
            cancelled(token)?;
            values.push(MusicVideoComponent {
                id: format!("upscayl-runtime-{ordinal:02}"),
                path: file.path.clone(),
                sha256: file.sha256.clone(),
                byte_count: file.byte_count,
            });
        }
    }
    values.extend(cpu::components(configuration,token)?);
    cancelled(token)?;
    let observed = identity(provider_executable, 1_073_741_824)?;
    values.push(MusicVideoComponent {
        id: "aniflow-provider".to_owned(),
        path: provider_executable.to_path_buf(),
        sha256: observed.0,
        byte_count: observed.1,
    });
    if let Some(rife) = &configuration.interpolation_run {
        values.extend(
            crate::video_interpolation::runtime::observe_components(rife, token)?
                .into_iter()
                .map(|c| MusicVideoComponent {
                    id: c.id,
                    path: c.path,
                    sha256: c.sha256,
                    byte_count: c.byte_count,
                }),
        );
    }
    Ok(values)
}

/// Read-only admission. Downstream file digests do not exist until an accepted
/// predecessor supplies them, so those child plans remain explicitly pending.
pub fn plan(request: &MusicVideoRequest, token: &CancellationToken) -> Result<MusicVideoPlan> {
    cancelled(token)?;
    request.configuration.validate()?;
    audio::request(request)?;
    let first = initial_plan(request, token)?;
    let (index, index_identity) = crate::video_assembly::read_index(&request.frame_index)?;
    if let Some(configuration) = &request.configuration.interpolation_run {
        let preview = match &index {
            crate::video_assembly::AssemblyFrameIndex::Original(original) => {
                crate::video_interpolation::plan(configuration, original)?
            }
            crate::video_assembly::AssemblyFrameIndex::Upscaled(spatial) => {
                crate::video_interpolation::spatial::plan(configuration, spatial)?
            }
            _ => {
                return Err(invalid(
                    "recipe requires original or currently accepted spatial prepared input",
                ));
            }
        };
        if preview.output_frame_count > crate::video_interpolation::RIFE_MAXIMUM_FRAMES {
            return Err(invalid(
                "fresh recipe RIFE exceeds the original/derived frame count bounds",
            ));
        }
    }
    if !first.payload.inputs.iter().any(|input| {
        input.id == "source_index"
            && input.content_sha256 == index_identity.0
            && input.byte_count == index_identity.1
    }) || !first.payload.inputs.iter().any(|input| {
        input.id == "source_video"
            && input.content_sha256 == index.temporal().source_sha256
            && input.byte_count == index.temporal().source_size_bytes
    }) {
        return Err(invalid(
            "recipe initial index or temporal source changed during plan admission",
        ));
    }
    let target_resolution = target::initial(request, &first, token)?;
    let upscale_configuration = target::configuration(request, target_resolution.as_ref())?;
    let (width, height) = if let Some(dimensions)=cpu::geometry(request,&index)? {dimensions} else {match &upscale_configuration {
        None => index.dimensions(),
        Some(configuration) => {
            let count = index.frames().len();
            let supported = match configuration.execution {
                crate::upscayl_recovery::UpscaylExecutionPolicy::PerFrame => {
                    count <= crate::upscayl_recovery::UPSCAYL_MAXIMUM_FRAMES
                }
                crate::upscayl_recovery::UpscaylExecutionPolicy::BoundedChunk {
                    frames_per_chunk,
                    ..
                } => {
                    count <= crate::upscayl_recovery::UPSCAYL_MAXIMUM_CHUNK_FRAMES
                        && count.div_ceil(frames_per_chunk as usize)
                            <= crate::upscayl_recovery::UPSCAYL_MAXIMUM_CHUNKS
                }
            };
            if !supported {
                return Err(invalid(
                    "recipe frame count exceeds the selected Upscayl per-frame or bounded-chunk policy",
                ));
            }
            let crate::video_assembly::AssemblyFrameIndex::Original(original) = &index else {
                return Err(invalid(
                    "prior spatial input only supports disabled or target-bypassed upscaling; select a new explicit processing workflow for further transforms",
                ));
            };
            crate::frame_import::admit_geometry(&configuration.import, original)?;
            configuration.output_dimensions(original.width, original.height)?
        }
    }};
    if width < 2
        || height < 2
        || width % 2 != 0
        || height % 2 != 0
        || u64::from(width) * u64::from(height) > request.configuration.assembly.maximum_pixels
    {
        return Err(invalid(
            "recipe's final geometry is outside the selected H264 assembly profile",
        ));
    }
    if let Some(rife) = &request.configuration.interpolation_run {
        crate::video_interpolation::spatial::admit_geometry(rife, width, height)?;
    }
    if request.configuration.interpolation.is_some() && upscale_configuration.is_some() {
        return Err(invalid(
            "an external original-frame RIFE run cannot authorize newly upscaled pixels; select fresh interpolation_run",
        ));
    }
    if index.temporal().source_size_bytes > request.configuration.assembly.maximum_source_bytes {
        return Err(invalid(
            "recipe source exceeds the selected assembly source bound",
        ));
    }
    let payload = MusicVideoIntentPayload {
        accepted_interpolation: interpolation::binding(&request.configuration)?,
        prior_upscale: prior::binding(request)?,
        configuration: request.configuration.clone(),
        source_video: request.source_video.clone(),
        frames_directory: request.frames_directory.clone(),
        frame_index: request.frame_index.clone(),
        provider_executable: request.provider_executable.clone(),
        components: {
            let mut selected=components_for_configuration(&request.configuration,&request.provider_executable,
                upscale_configuration.as_ref(),token)?;
            if cpu::policy(&request.configuration).is_some()
                &&target_resolution.as_ref().is_some_and(|r|r.decision.output_scale.is_some()){
                selected.extend(cpu::execution_components(&request.configuration,token)?);
            }
            selected
        },
        initial_inputs: first.payload.inputs.clone(),
        initial_plan_sha256: first.plan_sha256.clone(),
        target_resolution: target_resolution.clone(),
    };
    let intent = MusicVideoIntent {
        schema: MUSIC_VIDEO_INTENT_SCHEMA_V1.to_owned(),
        intent_sha256: canonical_sha256(&payload)?,
        payload,
    };
    let upscale = match &request.configuration.upscale {
        MusicVideoUpscale::Disabled { reason } => MusicVideoPhasePlan {
            phase: MusicVideoPhase::Upscale,
            state: MusicVideoPhaseState::Disabled,
            reason: Some(reason.clone()),
            plan: None,
        },
        MusicVideoUpscale::Upscayl { .. }|MusicVideoUpscale::CpuRealesrgan{..} => MusicVideoPhasePlan {
            phase: MusicVideoPhase::Upscale,
            state: MusicVideoPhaseState::Pending,
            reason: Some("awaiting accepted prepared frames".to_owned()),
            plan: None,
        },
        MusicVideoUpscale::TargetResolution { .. }|MusicVideoUpscale::CpuTargetResolution{..}|MusicVideoUpscale::TargetBypass{..} => {
            let resolution = target_resolution
                .as_ref()
                .ok_or_else(|| state("target plan lost its original input decision"))?;
            MusicVideoPhasePlan {
                phase: MusicVideoPhase::Upscale,
                state: target::bypass(resolution).unwrap_or(MusicVideoPhaseState::Pending),
                reason: Some(format!(
                    "{}; rechecked against accepted prepared frames before handoff",
                    resolution.decision.reason
                )),
                plan: None,
            }
        }
    };
    let mut phases = vec![
        MusicVideoPhasePlan {
            phase: MusicVideoPhase::PrepareFrames,
            state: if request.prior_upscale_run.is_some() {
                MusicVideoPhaseState::Complete
            } else {
                MusicVideoPhaseState::Ready
            },
            reason: request.prior_upscale_run.as_ref().map(|_| {
                "reuse exact accepted prior Upscayl outputs; no import or repair".to_owned()
            }),
            plan: if request.prior_upscale_run.is_some() {
                None
            } else {
                Some(first)
            },
        },
        upscale,
    ];
    if request.configuration.interpolation_run.is_some() {
        phases.push(MusicVideoPhasePlan {
            phase: MusicVideoPhase::Interpolate,
            state: MusicVideoPhaseState::Pending,
            reason: Some(
                "awaiting accepted prepared original frames; no future child digest is guessed"
                    .into(),
            ),
            plan: None,
        });
    }
    phases.push(MusicVideoPhasePlan {
        phase: MusicVideoPhase::Assembly,
        state: MusicVideoPhaseState::Pending,
        reason: Some("awaiting accepted processed frames".into()),
        plan: None,
    });
    Ok(MusicVideoPlan {
        schema: MUSIC_VIDEO_PLAN_SCHEMA_V1.to_owned(),
        intent,
        output_width: width,
        output_height: height,
        target_resolution,
        phases,
    })
}

fn require_intent(
    request: &MusicVideoRequest,
    expected: &MusicVideoIntent,
    token: &CancellationToken,
) -> Result<MusicVideoPlan> {
    let current = plan(request, token)?;
    if current.intent != *expected {
        return Err(state(
            "recipe source, frames, configuration, tool/model pins or provider identity changed; start a new recipe run",
        ));
    }
    Ok(current)
}

struct FrameHandoff {
    owner_run: PathBuf,
    frames: PathBuf,
    index: PathBuf,
    index_sha256: String,
    directory: crate::PipelineInputIdentity,
    frame_hashes: Vec<String>,
    source_sha256: String,
    target_resolution: Option<MusicVideoTargetResolution>,
}

fn output<'a>(
    manifest: &'a crate::PipelineV3RunManifest,
    id: &str,
) -> Result<&'a crate::ArtifactEvidence> {
    let mut matches = manifest
        .payload
        .outputs
        .iter()
        .filter(|output| output.id == id);
    let value = matches
        .next()
        .ok_or_else(|| state(format!("accepted child is missing its {id} output")))?;
    if matches.next().is_some() {
        return Err(state("accepted child repeats an output identity"));
    }
    Ok(value)
}

fn output_path(root: &Path, evidence: &crate::ArtifactEvidence) -> Result<PathBuf> {
    evidence.validate()?;
    let relative = evidence
        .relative_path
        .as_ref()
        .ok_or_else(|| state("accepted child output has no owned workspace locator"))?;
    let path = root.join(relative);
    workspace::require_existing_canonical(&path)?;
    Ok(path)
}

fn handoff(
    request: &MusicVideoRequest,
    phase: MusicVideoPhase,
    child: &Path,
    manifest: &crate::PipelineV3RunManifest,
    token: &CancellationToken,
) -> Result<FrameHandoff> {
    if manifest.payload.state != crate::PipelineV3RunState::Complete
        || manifest.payload.delivery.is_none()
    {
        return Err(state(
            "only a complete accepted child can supply the next frame set",
        ));
    }
    let (frames_id, index_id) = match phase {
        MusicVideoPhase::PrepareFrames => match &request.configuration.repair {
            MusicVideoRepair::Disabled { .. } => ("imported_frames", None),
            MusicVideoRepair::Allenk { .. } => ("repaired_frames", Some("repaired_index")),
        },
        MusicVideoPhase::Upscale if cpu::settings(&request.configuration).is_some()=>("cpu_frames",Some("cpu_index")),
        MusicVideoPhase::Upscale => ("upscaled_frames", Some("upscaled_index")),
        MusicVideoPhase::Assembly | MusicVideoPhase::Interpolate => {
            return Err(state(
                "delivery/interpolation requires its dedicated accepted carrier bridge",
            ));
        }
    };
    let frames_evidence = output(manifest, frames_id)?;
    let frames = output_path(child, frames_evidence)?;
    let (index, index_sha256) = if let Some(id) = index_id {
        let evidence = output(manifest, id)?;
        (output_path(child, evidence)?, evidence.sha256.clone())
    } else {
        let retained = workspace::retained_plan(child)?;
        let original = retained
            .payload
            .inputs
            .iter()
            .find(|input| input.id == "source_index")
            .ok_or_else(|| state("import child lost its original index binding"))?;
        (request.frame_index.clone(), original.content_sha256.clone())
    };
    let (observed_index, observed_identity) = crate::video_assembly::read_index(&index)?;
    if observed_identity.0 != index_sha256 {
        return Err(state("accepted frame index changed during handoff"));
    }
    let declaration = crate::AuthoredPipelineInput {
        id: "source_frames".to_owned(),
        artifact_type: "application/vnd.aniflow.assembly-frames".to_owned(),
        artifact_role: crate::ArtifactRole::Intermediate,
        stream_role: Some(crate::StreamRole::Video),
    };
    let directory = crate::pipeline_v3::hash_pipeline_input(&declaration, &frames)
        .map_err(|failure| Error::new(failure.category(), failure.message))?;
    if directory.file_count != frames_evidence.file_count
        || directory.byte_count != frames_evidence.byte_count
    {
        return Err(state("accepted frame directory changed during handoff"));
    }
    // v3 output and planning directories use distinct digest contracts. Bridge
    // them only while the same accepted child is verified before and after.
    if crate::status_v3(child)? != *manifest {
        return Err(state(
            "accepted child changed while observing its next input identities",
        ));
    }
    let mut result = FrameHandoff {
        owner_run: child.to_path_buf(),
        frames,
        index,
        index_sha256,
        directory,
        frame_hashes: observed_index
            .frames()
            .iter()
            .map(|frame| frame.sha256.clone())
            .collect(),
        source_sha256: observed_index.temporal().source_sha256.clone(),
        target_resolution: None,
    };
    if phase == MusicVideoPhase::PrepareFrames {
        result.target_resolution = target::prepared(request, &result, token)?;
        if crate::status_v3(child)? != *manifest {
            return Err(state(
                "accepted preparation changed during target-resolution observation",
            ));
        }
    }
    Ok(result)
}

fn upscale_request(
    request: &MusicVideoRequest,
    handoff: &FrameHandoff,
) -> Result<UpscaylRecoveryRequest> {
    let configuration = target::configuration(request, handoff.target_resolution.as_ref())?
        .ok_or_else(|| {
            invalid("upscale is disabled or the target decision preserves the current input")
        })?;
    Ok(UpscaylRecoveryRequest::new(
        &request.source_video,
        &handoff.frames,
        &handoff.index,
        configuration,
        &request.provider_executable,
    ))
}
fn assembly_request(request: &MusicVideoRequest, handoff: &FrameHandoff) -> AssemblyRequest {
    AssemblyRequest::new(
        &request.source_video,
        &handoff.frames,
        &handoff.index,
        request.configuration.assembly.clone(),
        &request.provider_executable,
    )
}
fn interpolation_request(
    request: &MusicVideoRequest,
    frames: &FrameHandoff,
) -> Result<crate::video_interpolation::runtime::RifeRunRequest> {
    let configuration = request
        .configuration
        .interpolation_run
        .clone()
        .ok_or_else(|| invalid("fresh RIFE is not selected"))?;
    Ok(crate::video_interpolation::runtime::RifeRunRequest::new(
        &frames.frames,
        &frames.index,
        configuration,
        &request.provider_executable,
    ))
}

fn downstream_plan(
    request: &MusicVideoRequest,
    phase: MusicVideoPhase,
    handoff: &FrameHandoff,
    token: &CancellationToken,
) -> Result<crate::PipelineV3Plan> {
    let plan = match phase {
        MusicVideoPhase::Upscale if cpu::settings(&request.configuration).is_some()=>{
            crate::cpu_upscale::plan(&cpu::request(request,handoff)?,token)?
        }
        MusicVideoPhase::Upscale => {
            crate::upscayl_recovery::plan(&upscale_request(request, handoff)?, token)?
        }
        MusicVideoPhase::Assembly => {
            crate::video_assembly::plan(&assembly_request(request, handoff), token)?
        }
        MusicVideoPhase::Interpolate => interpolation::fresh_plan(request, handoff, token)?,
        MusicVideoPhase::PrepareFrames => {
            return Err(invalid("initial frames are not a downstream phase"));
        }
    };
    let index = plan
        .payload
        .inputs
        .iter()
        .find(|input| input.id == "source_index")
        .ok_or_else(|| state("downstream child lost its explicit frame index"))?;
    if index.content_sha256 != handoff.index_sha256 {
        return Err(state(
            "downstream plan is not bound to the accepted index bytes",
        ));
    }
    if phase != MusicVideoPhase::Interpolate
        && !plan.payload.inputs.iter().any(|input| {
            input.id == "source_video" && input.content_sha256 == handoff.source_sha256
        })
    {
        return Err(state(
            "downstream plan lost the accepted original temporal source",
        ));
    }
    if let Some(directory) = plan
        .payload
        .inputs
        .iter()
        .find(|input| input.id == "source_frames")
    {
        if directory.content_sha256 != handoff.directory.content_sha256
            || directory.file_count != handoff.directory.file_count
            || directory.byte_count != handoff.directory.byte_count
        {
            return Err(state(
                "downstream plan is not bound to the accepted frame directory",
            ));
        }
    } else {
        // Each selected native owner expands its complete accepted PNG set.
        let prefix=if cpu::settings(&request.configuration).is_some()&&phase==MusicVideoPhase::Upscale {
            "cpu_input_"
        }else{"source_frame_"};
        let frames: Vec<_> = plan
            .payload
            .inputs
            .iter()
            .filter(|input| input.id.starts_with(prefix))
            .collect();
        if frames.len() != handoff.frame_hashes.len() {
            return Err(state(
                "downstream frame input set differs from the accepted index",
            ));
        }
        for (position, expected) in handoff.frame_hashes.iter().enumerate() {
            if !frames.iter().any(|input| {
                input.id == format!("{prefix}{position:06}")
                    && &input.content_sha256 == expected
            }) {
                return Err(state(
                    "downstream frame bytes differ from the accepted index mapping",
                ));
            }
        }
    }
    Ok(plan)
}

fn skipped(request: &MusicVideoRequest, phase: MusicVideoPhase) -> Option<String> {
    if phase == MusicVideoPhase::Upscale {
        if let MusicVideoUpscale::Disabled { reason } = &request.configuration.upscale {
            return Some(reason.clone());
        }
    }
    None
}

fn expected_plan(
    request: &MusicVideoRequest,
    phase: MusicVideoPhase,
    initial: &MusicVideoPlan,
    frames: Option<&FrameHandoff>,
    token: &CancellationToken,
) -> Result<crate::PipelineV3Plan> {
    if phase == MusicVideoPhase::PrepareFrames {
        return initial.phases[0]
            .plan
            .clone()
            .ok_or_else(|| state("recipe initial child plan is unavailable"));
    }
    downstream_plan(
        request,
        phase,
        frames.ok_or_else(|| state("downstream child requires accepted predecessor frames"))?,
        token,
    )
}

fn current_outputs(
    child: &Path,
    plan: &crate::PipelineV3Plan,
    manifest: &crate::PipelineV3RunManifest,
) -> Result<Vec<crate::PipelineV3Output>> {
    plan.payload
        .outputs
        .iter()
        .map(|declaration| {
            // Final run-manifest output evidence is keyed by the public output id;
            // its producer artifact id remains separately available in the plan.
            let evidence = output(manifest, &declaration.id)?;
            Ok(crate::PipelineV3Output {
                id: declaration.id.clone(),
                artifact: declaration.artifact.clone(),
                path: output_path(child, evidence)?,
                sha256: evidence.sha256.clone(),
            })
        })
        .collect()
}

fn observe_tail(
    request: &MusicVideoRequest,
    root: &Path,
    intent_sha256: &str,
    initial: &MusicVideoPlan,
    token: &CancellationToken,
) -> Result<MusicVideoStatus> {
    Ok(observe_tail_details(request, root, intent_sha256, initial, token)?.0)
}

fn observe_tail_details(
    request: &MusicVideoRequest,
    root: &Path,
    intent_sha256: &str,
    initial: &MusicVideoPlan,
    token: &CancellationToken,
) -> Result<(
    MusicVideoStatus,
    Option<prepared_review::PreparedFrameReview>,
)> {
    let audio_signal = audio::observe(request, root, intent_sha256, token)?;
    let mut review = None;
    let mut interpolation = None;
    let mut phases = Vec::new();
    let mut frames = None;
    let mut blocked = false;
    let mut outputs = Vec::new();
    let mut target_resolution = initial.target_resolution.clone();
    for phase in phase_sequence(&request.configuration) {
        cancelled(token)?;
        if phase == MusicVideoPhase::PrepareFrames && request.prior_upscale_run.is_some() {
            let (handoff, manifest) = prior::handoff(request, token)?;
            if workspace::exists(&workspace::child(root, phase))? {
                return Err(state(
                    "prior-input recipe cannot adopt an unexpected preparation child",
                ));
            }
            frames = Some(handoff);
            phases.push(MusicVideoPhaseStatus {
                phase,
                state: MusicVideoPhaseState::Complete,
                reason: Some("accepted prior Upscayl input".to_owned()),
                run_directory: request.prior_upscale_run.clone(),
                plan_sha256: None,
                manifest: Some(manifest),
            });
            continue;
        }
        if let Some(reason) = skipped(request, phase) {
            phases.push(MusicVideoPhaseStatus {
                phase,
                state: MusicVideoPhaseState::Disabled,
                reason: Some(reason),
                run_directory: None,
                plan_sha256: None,
                manifest: None,
            });
            continue;
        }
        let child = workspace::child(root, phase);
        let exists = workspace::exists(&child)?;
        if blocked {
            if exists {
                return Err(state(
                    "a later recipe child exists without a currently accepted predecessor; preserve the divergent children for explicit reconciliation",
                ));
            }
            phases.push(MusicVideoPhaseStatus {
                phase,
                state: MusicVideoPhaseState::Pending,
                reason: Some("awaiting accepted predecessor outputs".to_owned()),
                run_directory: None,
                plan_sha256: None,
                manifest: None,
            });
            continue;
        }
        if phase == MusicVideoPhase::Upscale {
            let current = frames
                .as_ref()
                .and_then(|value: &FrameHandoff| value.target_resolution.as_ref());
            target::require_same_operation(initial.target_resolution.as_ref(), current)?;
            target_resolution = current.cloned();
            if let Some(resolution) = current {
                if let Some(phase_state) = target::bypass(resolution) {
                    if exists {
                        return Err(state(
                            "a bypassed target operation has an unexpected upscale child; preserve it for explicit reconciliation",
                        ));
                    }
                    phases.push(MusicVideoPhaseStatus {
                        phase,
                        state: phase_state,
                        reason: Some(resolution.decision.reason.clone()),
                        run_directory: None,
                        plan_sha256: None,
                        manifest: None,
                    });
                    continue;
                }
            }
        }
        if phase == MusicVideoPhase::Assembly && request.configuration.uses_interpolation() {
            let original = frames
                .take()
                .ok_or_else(|| state("accepted interpolation requires prepared source frames"))?;
            match interpolation::handoff(request, root, original, false, token)? {
                Some((derived, evidence)) => {
                    frames = Some(derived);
                    interpolation = Some(evidence);
                }
                None => {
                    if exists {
                        return Err(state(
                            "assembly exists without its exact interpolation carrier",
                        ));
                    }
                    phases.push(MusicVideoPhaseStatus {
                        phase,
                        state: MusicVideoPhaseState::Ready,
                        reason: Some(
                            "awaiting exact accepted RIFE carrier binding on resume".into(),
                        ),
                        run_directory: None,
                        plan_sha256: None,
                        manifest: None,
                    });
                    blocked = true;
                    continue;
                }
            }
        }
        if phase == MusicVideoPhase::Assembly && request.configuration.review_prepared_frames {
            let frames = frames
                .as_ref()
                .ok_or_else(|| state("review requires currently accepted prepared frames"))?;
            let (context, subject) = manual::prepared_context(request, intent_sha256, frames)?;
            let pending = manual::prepared_status(&root.join("review"), &context, &subject)?;
            review = Some(prepared_review::observed(
                root,
                frames,
                context,
                pending.clone(),
            ));
            if pending.state != manual::ManualState::Approved {
                if exists {
                    return Err(state(
                        "assembly child exists without current required review; preserve it for reconciliation",
                    ));
                }
                phases.push(MusicVideoPhaseStatus {
                    phase,
                    state: MusicVideoPhaseState::AwaitingReview,
                    reason: Some(format!(
                        "{}; review checkpoint: {}",
                        pending.reason,
                        root.join("review").display()
                    )),
                    run_directory: None,
                    plan_sha256: None,
                    manifest: None,
                });
                blocked = true;
                continue;
            }
        }
        let expected = expected_plan(request, phase, initial, frames.as_ref(), token)?;
        if !exists {
            phases.push(MusicVideoPhaseStatus {
                phase,
                state: MusicVideoPhaseState::Ready,
                reason: None,
                run_directory: None,
                plan_sha256: Some(expected.plan_sha256),
                manifest: None,
            });
            blocked = true;
            continue;
        }
        let retained = match workspace::retained_plan(&child) {
            Ok(plan) => plan,
            Err(error) => {
                phases.push(MusicVideoPhaseStatus {
                    phase,
                    state: MusicVideoPhaseState::IncompleteInitialization,
                    reason: Some(error.message().to_owned()),
                    run_directory: Some(child),
                    plan_sha256: None,
                    manifest: None,
                });
                blocked = true;
                continue;
            }
        };
        if retained != expected {
            return Err(state(
                "recipe child plan differs from the exact current intent and accepted predecessor outputs; loose or stale runs cannot be adopted",
            ));
        }
        let manifest = crate::status_v3(&child).map_err(|error| state(format!("recipe child {} has no valid initialized v3 authority: {}; preserve it for explicit reconciliation",phase.id(),error.message())))?;
        let phase_state = match manifest.payload.state {
            crate::PipelineV3RunState::Complete => MusicVideoPhaseState::Complete,
            crate::PipelineV3RunState::Running => MusicVideoPhaseState::Running,
            crate::PipelineV3RunState::Cancelled => MusicVideoPhaseState::Cancelled,
            crate::PipelineV3RunState::Failed | crate::PipelineV3RunState::Interrupted => {
                MusicVideoPhaseState::Failed
            }
        };
        if phase_state == MusicVideoPhaseState::Complete {
            if phase == MusicVideoPhase::Assembly {
                outputs = current_outputs(&child, &expected, &manifest)?;
            } else if matches!(
                phase,
                MusicVideoPhase::PrepareFrames | MusicVideoPhase::Upscale
            ) {
                frames = Some(handoff(request, phase, &child, &manifest, token)?);
            }
        } else {
            blocked = true;
        }
        phases.push(MusicVideoPhaseStatus {
            phase,
            state: phase_state,
            reason: manifest.payload.diagnostic.clone(),
            run_directory: Some(child),
            plan_sha256: Some(expected.plan_sha256),
            manifest: Some(manifest),
        });
    }
    let complete = phases
        .last()
        .is_some_and(|phase| phase.state == MusicVideoPhaseState::Complete)
        && (request.configuration.audio_signal.is_none() || audio_signal.is_some());
    let lyrics_delivery =
        recipe_lyrics::observe(request, root, intent_sha256, audio_signal.as_ref(), &phases)?;
    Ok((
        MusicVideoStatus {
            schema: MUSIC_VIDEO_STATUS_SCHEMA_V1.to_owned(),
            run_directory: root.to_path_buf(),
            intent_sha256: intent_sha256.to_owned(),
            complete,
            audio_signal,
            lyrics_delivery,
            interpolation,
            target_resolution,
            phases,
            outputs,
        },
        review,
    ))
}

/// Resolve the existing immutable indexed or accepted source-entry seam.
/// Domain consumers reuse this owner rather than reconstructing child adoption.
fn resolved_request(root: &Path) -> Result<(MusicVideoRequest, String)> {
    let token = CancellationToken::default();
    match entry_kind(root)? {
        MusicVideoEntryKind::Indexed => {
            let intent = workspace::read_intent(root)?;
            workspace::validate_layout(root, &intent)?;
            require_intent(&intent.request(), &intent, &token)?;
            Ok((intent.request(), intent.intent_sha256))
        }
        MusicVideoEntryKind::Source => {
            let intent = workspace::read_source_intent(root)?;
            workspace::validate_source_layout(root, &intent)?;
            let request = intent.request();
            let initial = source::require_source_intent(&request, &intent, &token)?;
            let child = workspace::extraction_child(root);
            let manifest = crate::status_v3(&child)?;
            let (indexed, _) = source_handoff::indexed(
                &request,
                &child,
                source::extraction_plan(&initial)?,
                &manifest,
                &token,
            )?;
            Ok((indexed, intent.intent_sha256))
        }
    }
}

fn observe(
    request: &MusicVideoRequest,
    root: &Path,
    intent: &MusicVideoIntent,
    initial: &MusicVideoPlan,
    token: &CancellationToken,
) -> Result<MusicVideoStatus> {
    workspace::validate_layout(root, intent)?;
    observe_tail(request, root, &intent.intent_sha256, initial, token)
}

/// Read-only identity and v3 acceptance inspection. It launches no media tools
/// and does not repair missing initialization or reclaim writer locks.
pub fn status(run_directory: impl AsRef<Path>) -> Result<MusicVideoStatus> {
    let root = workspace::root(run_directory.as_ref())?;
    let intent = workspace::read_intent(&root)?;
    let request = intent.request();
    let token = CancellationToken::default();
    let initial = require_intent(&request, &intent, &token)?;
    observe(&request, &root, &intent, &initial, &token)
}

fn run_child<F>(
    request: &MusicVideoRequest,
    phase: MusicVideoPhase,
    frames: Option<&FrameHandoff>,
    child: &Path,
    expected: &crate::PipelineV3Plan,
    resume: bool,
    token: &CancellationToken,
    progress: &mut F,
) -> Result<crate::PipelineV3RunOutcome>
where
    F: FnMut(&MusicVideoProgress),
{
    let mut report = |event: &crate::PipelineV3RunProgress| {
        progress(&MusicVideoProgress::Child {
            phase: phase.id().to_owned(),
            run_directory: child.to_path_buf(),
            event: event.clone(),
        })
    };
    match phase {
        MusicVideoPhase::PrepareFrames => match &request.configuration.repair {
            MusicVideoRepair::Disabled { .. } => {
                let child_request = import_request(request);
                if resume {
                    crate::frame_import::resume(child_request, child, token, report)
                } else {
                    crate::frame_import::run_at(child_request, child, expected, token, report)
                }
            }
            MusicVideoRepair::Allenk { .. } => {
                let child_request = repair_request(request)?;
                if resume {
                    crate::frame_repair::allenk::resume(child_request, child, token, report)
                } else {
                    crate::frame_repair::allenk::run_at(
                        child_request,
                        child,
                        expected,
                        token,
                        report,
                    )
                }
            }
        },
        MusicVideoPhase::Upscale if cpu::settings(&request.configuration).is_some()=>{
            let selected=cpu::request(request,frames.ok_or_else(||state("CPU has no accepted prepared frames"))?)?;
            if resume {crate::cpu_upscale::resume(selected,child,token,report)}
            else {crate::cpu_upscale::run_at(selected,child,expected,token,report)}
        }
        MusicVideoPhase::Upscale => {
            let child_request = upscale_request(
                request,
                frames.ok_or_else(|| state("upscale has no accepted frames"))?,
            )?;
            let on_progress =
                |event: &crate::upscayl_recovery::UpscaylRecoveryProgress| report(&event.runtime);
            if resume {
                crate::upscayl_recovery::resume(child_request, child, token, on_progress)
            } else {
                crate::upscayl_recovery::run_at(child_request, child, expected, token, on_progress)
            }
        }
        MusicVideoPhase::Assembly => {
            let child_request = assembly_request(
                request,
                frames.ok_or_else(|| state("assembly has no accepted frames"))?,
            );
            if resume {
                crate::video_assembly::resume(child_request, child, token, report)
            } else {
                crate::video_assembly::run_at(child_request, child, expected, token, report)
            }
        }
        MusicVideoPhase::Interpolate => interpolation::fresh_execute(
            request,
            frames.ok_or_else(|| state("fresh RIFE has no accepted prepared frames"))?,
            child,
            expected,
            resume,
            token,
            report,
        ),
    }
}

fn outcome(status: MusicVideoStatus) -> Result<MusicVideoOutcome> {
    if status.phases.iter().any(|p| {
        matches!(
            p.state,
            MusicVideoPhaseState::AwaitingInput | MusicVideoPhaseState::AwaitingReview
        )
    }) {
        return Err(state(
            "recipe awaiting_review: inspect its exact review checkpoint, supply an explicit operator decision, then resume; accepted child work is retained",
        ));
    }
    if !status.complete {
        return Err(state("recipe has not produced an accepted final assembly"));
    }
    Ok(MusicVideoOutcome {
        schema: MUSIC_VIDEO_OUTCOME_SCHEMA_V1.to_owned(),
        run_directory: status.run_directory,
        intent_sha256: status.intent_sha256,
        audio_signal: status.audio_signal,
        lyrics_delivery: status.lyrics_delivery,
        interpolation: status.interpolation,
        target_resolution: status.target_resolution,
        phases: status.phases,
        outputs: status.outputs,
    })
}

/// Only one immutable intent is persisted for either entry form. A source
/// entry derives the indexed plan in memory after extraction is accepted.
enum RecipeAuthority<'a> {
    Indexed(&'a MusicVideoIntent),
    Source(&'a SourceMusicVideoIntent),
}
impl RecipeAuthority<'_> {
    fn digest(&self) -> &str {
        match self {
            Self::Indexed(value) => &value.intent_sha256,
            Self::Source(value) => &value.intent_sha256,
        }
    }
    fn require_current(&self, root: &Path, token: &CancellationToken) -> Result<()> {
        match self {
            Self::Indexed(intent) => {
                if workspace::read_intent(root)? != **intent {
                    return Err(state("recipe intent changed during execution"));
                }
                workspace::validate_layout(root, intent)
            }
            Self::Source(intent) => {
                if workspace::read_source_intent(root)? != **intent {
                    return Err(state("source recipe intent changed during execution"));
                }
                source::require_source_intent(&intent.request(), intent, token)?;
                workspace::validate_source_layout(root, intent)
            }
        }
    }
}

/// The same indexed tail serves both entry forms; its transient indexed intent
/// is never published for a source entry. The caller owns the root writer and
/// any accepted extraction writer for this entire handoff.
fn advance_tail<F>(
    request: &MusicVideoRequest,
    root: &Path,
    intent: &MusicVideoIntent,
    authority: RecipeAuthority<'_>,
    token: &CancellationToken,
    progress: &mut F,
) -> Result<MusicVideoStatus>
where
    F: FnMut(&MusicVideoProgress),
{
    authority.require_current(root, token)?;
    let initial = require_intent(request, intent, token)?;
    let observed = observe_tail(request, root, authority.digest(), &initial, token)?;
    if observed
        .phases
        .iter()
        .any(|phase| phase.state == MusicVideoPhaseState::IncompleteInitialization)
    {
        return Err(state(
            "recipe child initialization is incomplete; preserve the named child and reconcile it explicitly before resuming",
        ));
    }
    audio::advance(request, root, authority.digest(), token)?;
    if !observed.complete
        && !observed
            .phases
            .iter()
            .any(|p| p.state == MusicVideoPhaseState::AwaitingReview)
    {
        let (index, index_identity) = crate::video_assembly::read_index(&request.frame_index)?;
        if !intent.payload.initial_inputs.iter().any(|input| {
            input.id == "source_index"
                && input.content_sha256 == index_identity.0
                && input.byte_count == index_identity.1
        }) {
            return Err(state(
                "recipe original index changed before native source admission",
            ));
        }
        // The same assembly observer refuses unsupported native source profiles
        // before import/repair/upscale. This observation grants no checkpoint.
        crate::video_assembly::admit_source(
            &request.configuration.assembly,
            &request.source_video,
            index.temporal(),
            root,
            token,
        )?;
    }
    let mut frames = None;
    let mut accepted_writers = Vec::new();
    // Assembly owns the RIFE writer across its exact current binding and native
    // work. Do not recursively acquire that same writer in the recipe parent.
    if let Some(prior) = &request.prior_upscale_run {
        if prior.starts_with(root) || root.starts_with(prior) {
            return Err(state(
                "prior accepted run and new recipe root must be disjoint",
            ));
        }
        accepted_writers.push(crate::cache_v3::ExclusiveWriter::acquire(
            prior,
            "writer.lock",
        )?);
    }
    for phase in phase_sequence(&request.configuration) {
        if phase == MusicVideoPhase::PrepareFrames && request.prior_upscale_run.is_some() {
            frames = Some(prior::handoff(request, token)?.0);
            continue;
        }
        if skipped(request, phase).is_some() {
            continue;
        }
        cancelled(token)?;
        authority.require_current(root, token)?;
        let initial = require_intent(request, intent, token)?;
        let child = workspace::child(root, phase);
        let exists = workspace::exists(&child)?;
        if phase == MusicVideoPhase::Upscale {
            let current = frames
                .as_ref()
                .and_then(|value: &FrameHandoff| value.target_resolution.as_ref());
            target::require_same_operation(initial.target_resolution.as_ref(), current)?;
            if current.is_some_and(|resolution| target::bypass(resolution).is_some()) {
                if exists {
                    return Err(state(
                        "target bypass cannot adopt or ignore an existing upscale child",
                    ));
                }
                // Keep the same accepted FrameHandoff, including raw index and
                // directory identities. There is no synthetic neural run.
                continue;
            }
        }
        if phase == MusicVideoPhase::Assembly && request.configuration.uses_interpolation() {
            let original = frames
                .take()
                .ok_or_else(|| state("accepted interpolation requires prepared frames"))?;
            frames = Some(
                interpolation::handoff(request, root, original, true, token)?
                    .ok_or_else(|| state("interpolation carrier did not commit"))?
                    .0,
            );
        }
        if phase == MusicVideoPhase::Assembly && request.configuration.review_prepared_frames {
            let frames = frames
                .as_ref()
                .ok_or_else(|| state("review requires accepted prepared frames"))?;
            let (context, subject) = manual::prepared_context(request, authority.digest(), frames)?;
            let checkpoint = root.join("review");
            manual::ensure_prepared(&checkpoint, &context, &subject)?;
            if manual::prepared_status(&checkpoint, &context, &subject)?.state
                != manual::ManualState::Approved
            {
                break;
            }
        }
        let expected = expected_plan(request, phase, &initial, frames.as_ref(), token)?;
        let complete = if exists {
            if workspace::retained_plan(&child)? != expected {
                return Err(state(
                    "existing child differs from the accepted handoff; a new child cannot replace it",
                ));
            }
            crate::status_v3(&child)?.payload.state == crate::PipelineV3RunState::Complete
        } else {
            false
        };
        if !complete {
            run_child(
                request,
                phase,
                frames.as_ref(),
                &child,
                &expected,
                exists,
                token,
                progress,
            )?;
        }
        // Block cooperating direct child writers until this recipe's handoffs
        // finish. A stale lock is preserved and never silently reclaimed.
        if phase != MusicVideoPhase::Interpolate {
            accepted_writers.push(crate::cache_v3::ExclusiveWriter::acquire(
                &child,
                "writer.lock",
            )?);
        }
        if workspace::retained_plan(&child)? != expected {
            return Err(state("child plan changed before acceptance handoff"));
        }
        let manifest = crate::status_v3(&child)?;
        if manifest.payload.state != crate::PipelineV3RunState::Complete {
            return Err(state(
                "child returned without complete verified v3 acceptance",
            ));
        }
        if matches!(
            phase,
            MusicVideoPhase::PrepareFrames | MusicVideoPhase::Upscale
        ) {
            frames = Some(handoff(request, phase, &child, &manifest, token)?);
        }
    }
    authority.require_current(root, token)?;
    let initial = require_intent(request, intent, token)?;
    let result = observe_tail(request, root, authority.digest(), &initial, token);
    drop(accepted_writers);
    result
}

fn advance<F>(
    request: MusicVideoRequest,
    root: PathBuf,
    intent: MusicVideoIntent,
    token: &CancellationToken,
    mut progress: F,
) -> Result<MusicVideoOutcome>
where
    F: FnMut(&MusicVideoProgress),
{
    progress(&MusicVideoProgress::Started {
        run_directory: root.clone(),
    });
    let _writer = crate::cache_v3::ExclusiveWriter::acquire(&root, "writer.lock")?;
    outcome(advance_tail(
        &request,
        &root,
        &intent,
        RecipeAuthority::Indexed(&intent),
        token,
        &mut progress,
    )?)
}

/// Create an isolated recipe root and run the selected fixed child sequence.
pub fn run<F>(
    request: MusicVideoRequest,
    output_directory: Option<PathBuf>,
    token: &CancellationToken,
    progress: F,
) -> Result<MusicVideoOutcome>
where
    F: FnMut(&MusicVideoProgress),
{
    let admitted = plan(&request, token)?;
    cancelled(token)?;
    let root = workspace::create(&request, output_directory, &admitted.intent)?;
    advance(request, root, admitted.intent, token, progress)
}

/// Resume only the exact intent and fixed child slots. Changed bytes or pins,
/// unknown child runs and incomplete initialization are explicit refusals.
pub fn resume<F>(
    request: MusicVideoRequest,
    run_directory: impl AsRef<Path>,
    token: &CancellationToken,
    progress: F,
) -> Result<MusicVideoOutcome>
where
    F: FnMut(&MusicVideoProgress),
{
    let root = workspace::root(run_directory.as_ref())?;
    let intent = workspace::read_intent(&root)?;
    require_intent(&request, &intent, token)?;
    workspace::validate_layout(&root, &intent)?;
    advance(request, root, intent, token, progress)
}
