//! Managed-source delivery into the existing read-only operator observer.
//! This module plans dependencies; it never resolves/acquires/retains them.
use super::{local_ffmpeg_pin, ManagedMusicVideoConfiguration};
use crate::audio_inspection::AudioToolPin;
use crate::provider::canonical_sha256;
use crate::temporal::read_only;
use crate::toolchain::managed::{ManagedCatalog, ManagedPlanState, ManagedProvider};
use crate::upscayl_recovery::operator_preflight::{self, Reserves, WorkspacePaths};
use crate::upscayl_recovery::storage_preflight::AdditionalAllowances;
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub mod advice;
pub mod native_policy;
pub mod cache;
pub mod remaining;
pub mod temporal;
mod target;
mod cpu;

pub const REPORT_SCHEMA: &str = "aniflow.managed-source-storage-preflight/v1";
const TOOL_COPY_ALLOWANCE: u64 = 134_217_728;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanOptions {
    pub maximum_elapsed_milliseconds: u64,
    pub maximum_capture_bytes: u64,
}
impl Default for ScanOptions {
    fn default() -> Self {
        Self { maximum_elapsed_milliseconds: 120_000, maximum_capture_bytes: 67_108_864 }
    }
}
impl ScanOptions {
    pub fn validate(&self) -> Result<()> {
        if !(1..=21_600_000).contains(&self.maximum_elapsed_milliseconds)
            || !(8192..=268_435_456).contains(&self.maximum_capture_bytes)
        {
            return Err(configuration("unsupported finite managed preflight scan limits"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone)]
pub struct Request {
    pub source_video: PathBuf,
    /// Prospective normal recipe parent; observation never creates it.
    pub output_directory: PathBuf,
    pub configuration: ManagedMusicVideoConfiguration,
    pub scan: ScanOptions,
}

#[derive(Debug, Clone, Serialize)]
pub struct RoleSummary {
    pub role: String,
    pub origin: String,
    /// Existing resolver observation, not model execution or readiness.
    pub observed_present: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct AcquisitionSummary {
    pub state: ManagedPlanState,
    pub planned_network_bytes: u64,
    pub planned_installed_bytes: u64,
}
#[derive(Debug, Clone, Serialize)]
pub struct Selection {
    pub package_id: String,
    pub version: String,
    pub model: String,
    pub backend: String,
    pub declared_native_scale: u8,
    pub native_scale_basis: String,
    pub requested_output_scale: u8,
    #[serde(skip_serializing_if="Option::is_none")]
    pub target_geometry:Option<crate::upscale_target::GeometryDecision>,
    pub frames_per_checkpoint: u32,
    pub offline: bool,
    pub no_download: bool,
    pub roles: Vec<RoleSummary>,
    pub acquisition: Option<AcquisitionSummary>,
}
#[derive(Debug, Clone, Serialize)]
pub struct ProcessingPolicy {
    pub maximum_source_bytes: u64,
    pub maximum_video_output_bytes: u64,
    pub maximum_capture_bytes_per_native_call: usize,
    pub maximum_input_frame_bytes: u64,
    pub maximum_output_frame_bytes: u64,
    pub maximum_output_pixels: u64,
    pub maximum_frames: u64,
    pub maximum_total_frame_bytes: u64,
    pub maximum_working_bytes: u64,
    pub minimum_free_bytes: u64,
    pub chunk_timeout_milliseconds: u64,
    pub delivery_crf: u8,
    pub preset: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct AllowanceBasis {
    pub catalog_declared_closure_bytes: u64,
    /// Existing selected prefix is not copied into each CPU chunk.
    #[serde(skip_serializing_if="Option::is_none")]
    pub cpu_runtime_declared_bytes:Option<u64>,
    pub observed_explicit_role_bytes: u64,
    pub declared_external_tool_copy_allowance_bytes: u64,
    pub selected_component_allowance_bytes: u64,
    pub source_copy_allowance_count: u64,
    pub final_output_allowance_bytes_per_role: u64,
    pub mux_copy_allowance_count: u64,
    pub measured_full_peak: bool,
    pub cache_acquisition_compared_with_workspace_free_space: bool,
    pub interpretation: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub schema: String,
    pub configuration_sha256: String,
    pub selected: Selection,
    pub processing_policy: ProcessingPolicy,
    pub allowance_basis: AllowanceBasis,
    pub operator: operator_preflight::Report,
    pub selection_elapsed_milliseconds: u64,
    pub acquisition_performed: bool,
    pub processing_authorized: bool,
    pub application_outputs_created: bool,
    pub native_qualified: bool,
    pub selected_processing_compatibility_established: bool,
}

fn configuration(message: &str) -> Error { Error::new(ErrorCategory::Configuration, message) }
fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(|| configuration("managed preflight byte sum overflow"))
}
fn mul(a: u64, b: u64) -> Result<u64> {
    a.checked_mul(b).ok_or_else(|| configuration("managed preflight byte product overflow"))
}
fn check(token: &CancellationToken) -> Result<()> {
    if token.is_cancelled() {
        return Err(Error::new(ErrorCategory::Execution, "managed preflight cancelled"));
    }
    Ok(())
}
fn canonical_pin(candidate: &Path, explicit: bool) -> Result<Option<AudioToolPin>> {
    let unavailable = || configuration("explicit FFprobe is unavailable; no alternate tool was selected");
    let canonical = match candidate.canonicalize() {
        Ok(path) => path,
        Err(error) if matches!(error.kind(), std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied) => {
            return if explicit { Err(unavailable()) } else { Ok(None) };
        }
        Err(_) => return Err(configuration("selected FFprobe path cannot be resolved")),
    };
    let metadata = std::fs::symlink_metadata(&canonical)
        .map_err(|_| configuration("selected FFprobe metadata changed during selection"))?;
    if !metadata.is_file() || metadata.len() == 0 || metadata.len() > TOOL_COPY_ALLOWANCE {
        return Err(configuration("selected FFprobe is outside the existing native executable-copy profile"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if metadata.permissions().mode() & 0o111 == 0 {
            return if explicit { Err(unavailable()) } else { Ok(None) };
        }
    }
    let pin = local_ffmpeg_pin(Some(&canonical), "ffprobe")
        .map_err(|_| Error::new(ErrorCategory::State, "selected FFprobe changed or could not retain its observed byte pin"))?;
    Ok(Some(pin))
}
fn available_probe(configuration: &ManagedMusicVideoConfiguration) -> Result<Option<AudioToolPin>> {
    if let Some(path) = &configuration.ffprobe {
        // A bad explicit choice never falls back to another PATH executable.
        return canonical_pin(&super::resolve::absolute(path.clone())?, true);
    }
    let candidate = std::env::var_os("PATH").and_then(|value| {
        std::env::split_paths(&value).map(|directory| directory.join("ffprobe"))
            .find(|path| path.is_file())
    });
    match candidate {
        Some(path) => canonical_pin(&path, false),
        None => Ok(None),
    }
}

/// Compose the managed selection with the existing explicit operator observer.
/// Only the fixed source-upscale profile is represented; no selected processing
/// step is silently omitted, and no configuration/fingerprint is rewritten.
pub fn observe(request:&Request,catalog:&ManagedCatalog,token:&CancellationToken)->Result<Report>{
    if request.configuration.interpolation.is_some(){return Err(configuration("selected RIFE needs the complete temporal resource review"));}
    observe_spatial(request,catalog,token)
}
pub(super) fn observe_spatial(request:&Request,catalog:&ManagedCatalog,token:&CancellationToken)->Result<Report>{
    if request.configuration.upscale_target.is_some(){
        let started=Instant::now();
        if let Some(report)=target::observe_without_neural(request,token)?{return Ok(report);}
        let elapsed=u64::try_from(started.elapsed().as_millis()).map_err(|_|configuration("target observation elapsed overflow"))?;
        let mut selected=request.clone();
        selected.scan.maximum_elapsed_milliseconds=request.scan.maximum_elapsed_milliseconds.checked_sub(elapsed)
            .filter(|left|*left>0).ok_or_else(||configuration("target observation exhausted source scan deadline"))?;
        return observe_selected(&selected,catalog,token);
    }
    observe_selected(request,catalog,token)
}
pub(super) fn spatial_dependencies(settings:&ManagedMusicVideoConfiguration,catalog:&ManagedCatalog,token:&CancellationToken)
    ->Result<super::ManagedExperiencePlan>{
    if super::cpu::selected(settings).is_some(){super::cpu::plan_execution(settings,token)}
    else{super::plan_experience(catalog,&settings.tools,true,false)}
}
fn observe_selected(request: &Request, catalog: &ManagedCatalog, token: &CancellationToken) -> Result<Report> {
    check(token)?;
    request.scan.validate()?;
    let settings = &request.configuration;
    settings.validate().map_err(|_| configuration("invalid bounded managed source configuration"))?;
    let source = super::resolve::absolute(request.source_video.clone())?;
    let parent = super::resolve::absolute(request.output_directory.clone())?;
    let source_limits = read_only::Limits {
        maximum_source_bytes: settings.maximum_source_bytes,
        timeout_milliseconds: request.scan.maximum_elapsed_milliseconds,
        maximum_capture_bytes: request.scan.maximum_capture_bytes,
        maximum_video_frames: usize::try_from(settings.maximum_frames)
            .map_err(|_| configuration("managed frame limit cannot be represented on this host"))?,
        maximum_observations: 1_000_000,
        maximum_source_pixels: settings.maximum_source_pixels,
    };
    source_limits.validate().map_err(|_| configuration("selected settings exceed the bounded source observer profile"))?;
    read_only::validate_selection_intent(&settings.source_selection)?;
    let started = Instant::now();
    let cpu_selected=super::cpu::selected(settings).is_some();
    let planned = spatial_dependencies(settings,catalog,token)
        .map_err(|_| configuration("selected managed dependencies are invalid or unavailable; inspect explicit paths and catalog selection"))?;
    check(token)?;
    if planned.tools.len() != 1 || planned.tools[0].provider != (if cpu_selected{ManagedProvider::CpuRealesrgan}else{ManagedProvider::Upscayl}) {
        return Err(configuration("managed storage preflight represents exactly one selected Upscayl profile"));
    }
    let tool = &planned.tools[0];
    let (catalog_bytes,version,native_scale,explicit_bytes,cpu_copy,cpu_runtime_bytes)=if cpu_selected {
        let meta=cpu::metadata(settings,token)?;
        (meta.catalog_bytes,meta.version,meta.scale,meta.explicit_model_bytes,
            Some(add(add(meta.model_copy_allowance,TOOL_COPY_ALLOWANCE)?,1_048_576)?),Some(meta.runtime_declared_bytes))
    }else{
        let (catalog_bytes, package_version, native_scale) = if tool.package_id.is_empty() {
        (0, settings.tools.upscayl.version.clone().unwrap_or_default(), 4)
    } else {
        let package = catalog.package(&tool.package_id)
            .map_err(|_| configuration("selected managed package is absent from the supplied catalog"))?;
        let bytes = package.files().try_fold(0_u64, |sum, file| add(sum, file.length))?;
        (bytes, package.version.clone(), package.model_scale)
    };
    if native_scale != 4 {
        return Err(configuration("selected managed preflight requires a declared native 4x model"));
    }
    let version = if settings.tools.upscayl.executable.is_some() {
        settings.tools.upscayl.version.clone().unwrap_or_default()
    } else { package_version };
    let mut explicit_bytes = 0;
    for role in &tool.roles {
        check(token)?;
        if role.origin == "explicit" {
            let (_, bytes) = super::resolve::hash_file(&role.path, role.role == "executable")
                .map_err(|_| configuration("an explicit Upscayl/model path became unavailable or changed"))?;
            explicit_bytes = add(explicit_bytes, bytes)?;
        }
    }
        (catalog_bytes,version,native_scale,explicit_bytes,None,None)
    };
    // FFmpeg is not needed to probe the source. A supplied explicit selection
    // is still checked rather than silently ignored; no FFmpeg process starts.
    if let Some(path) = &settings.ffmpeg {
        let absolute = super::resolve::absolute(path.clone())?;
        let (_, bytes) = super::resolve::hash_file(&absolute, true)
            .map_err(|_| configuration("explicit FFmpeg is not an available bounded executable"))?;
        if bytes > TOOL_COPY_ALLOWANCE {
            return Err(configuration("explicit FFmpeg exceeds the existing future native tool-copy ceiling"));
        }
    }
    check(token)?;
    let ffprobe = available_probe(settings)?;
    check(token)?;
    let tool_copies = mul(2, TOOL_COPY_ALLOWANCE)?;
    let selected_components = match cpu_copy{Some(bytes)=>bytes,None=>add(add(catalog_bytes, explicit_bytes)?, tool_copies)?};
    let output_cap = settings.maximum_video_output_bytes;
    let input = operator_preflight::Request {
        schema:(if cpu_selected{operator_preflight::CPU_REQUEST_SCHEMA}else{operator_preflight::REQUEST_SCHEMA}).into(),
        source_video: source, ffprobe,
        stream_selection: settings.source_selection.clone(),
        source_limits, maximum_elapsed_milliseconds: request.scan.maximum_elapsed_milliseconds,
        native_scale, output_scale: settings.output_scale,
        frames_per_checkpoint: u16::try_from(settings.frames_per_chunk)
            .map_err(|_| configuration("managed chunk size cannot be represented"))?,
        selected_component_bytes: selected_components,
        // A real run creates fresh children beneath this parent. Inspect that
        // parent filesystem, not unrelated pre-existing named child folders.
        workspaces: WorkspacePaths {
            extracted: parent.clone(), upscaled: parent.clone(),
            assembly: parent.clone(), components: parent,
        },
        reserves: Reserves {
            extracted: settings.minimum_free_bytes, upscaled: settings.minimum_free_bytes,
            assembly: settings.minimum_free_bytes, components: settings.minimum_free_bytes,
        },
        additional_allowances: AdditionalAllowances {
            source_copy_bytes: mul(3, settings.maximum_source_bytes)?,
            master_bytes: output_cap, delivery_bytes: output_cap,
            mux_and_faststart_bytes: mul(2, output_cap)?,
            future_retained_failure_bytes: 0,
        },
    };
    input.validate()?;
    let selection_elapsed_milliseconds = u64::try_from(started.elapsed().as_millis())
        .map_err(|_| configuration("managed selection elapsed-time overflow"))?;
    let (operator,target_geometry)=if let Some(policy)=&settings.upscale_target{
        operator_preflight::observe_target(&input,policy,token)?
    }else{(operator_preflight::observe(&input,token)?,None)};
    check(token)?;
    if let Some(source) = &operator.source_observation {
        let scale = u64::from(target_geometry.as_ref().map(|t|t.output_scale.unwrap_or(1)).unwrap_or(settings.output_scale));
        let requested_pixels = mul(mul(u64::from(source.width), u64::from(source.height))?, mul(scale, scale)?)?;
        if requested_pixels > settings.maximum_output_pixels {
            return Err(configuration("observed requested output geometry exceeds --maximum-output-pixels; select a supported lower --output-scale or explicitly review the pixel policy and GPU/storage requirements"));
        }
    }
    Ok(Report {
        schema: REPORT_SCHEMA.into(),
        configuration_sha256: canonical_sha256(settings)?,
        selected: Selection {
            package_id: tool.package_id.clone(), version, model: tool.model.clone(),
            backend: tool.backend.clone(), declared_native_scale: native_scale,
            native_scale_basis: if cpu_selected{"explicit_cpu_model_profile".into()}else if tool.package_id.is_empty() {
                "current_manual_provider_profile_assumption".into()
            } else { "catalog_declaration".into() },
            requested_output_scale: settings.output_scale,target_geometry,
            frames_per_checkpoint: settings.frames_per_chunk,
            offline: planned.offline, no_download: planned.no_download,
            roles: tool.roles.iter().map(|role| RoleSummary {
                role: role.role.clone(), origin: role.origin.clone(), observed_present: role.ready,
            }).collect(),
            acquisition: tool.acquisition.as_ref().map(|acquisition| AcquisitionSummary {
                state: acquisition.state.clone(), planned_network_bytes: acquisition.network_bytes,
                planned_installed_bytes: acquisition.installed_bytes,
            }),
        },
        processing_policy: ProcessingPolicy {
            maximum_source_bytes: settings.maximum_source_bytes,
            maximum_video_output_bytes: settings.maximum_video_output_bytes,
            maximum_capture_bytes_per_native_call: settings.maximum_capture_bytes,
            maximum_input_frame_bytes: settings.maximum_input_frame_bytes,
            maximum_output_frame_bytes: settings.maximum_output_frame_bytes,
            maximum_output_pixels: settings.maximum_output_pixels,
            maximum_frames: settings.maximum_frames,
            maximum_total_frame_bytes: settings.maximum_total_frame_bytes,
            maximum_working_bytes: settings.maximum_working_bytes,
            minimum_free_bytes: settings.minimum_free_bytes,
            chunk_timeout_milliseconds: settings.chunk_timeout_milliseconds,
            delivery_crf: settings.delivery_crf, preset: settings.preset.clone(),
        },
        allowance_basis: AllowanceBasis {
            catalog_declared_closure_bytes: catalog_bytes,
            cpu_runtime_declared_bytes:cpu_runtime_bytes,
            observed_explicit_role_bytes: explicit_bytes,
            declared_external_tool_copy_allowance_bytes: tool_copies,
            selected_component_allowance_bytes: selected_components,
            source_copy_allowance_count: 3, final_output_allowance_bytes_per_role: output_cap,
            mux_copy_allowance_count: 2, measured_full_peak: false,
            cache_acquisition_compared_with_workspace_free_space: false,
            interpretation: if cpu_selected{"CPU checkpoint, one decoder and bounded job/script copy allowances; the selected prefix stays external/read-only. Declared prefix/package bytes and acquisition demand are separate; no RSS/native peak is measured".into()}else{"declared processing allowances: whole catalog closure plus observed explicit roles and two existing native tool-copy ceilings; three selected-maximum source copies, one selected-maximum master and delivery each, two mux/faststart copies. Extra future failures remain zero beyond the estimator's existing bounded copy terms; repeated retries are unbounded. Managed cache acquisition costs stay separate and are not compared with workspace capacity; this is not a measured full-run peak.".into()},
        },
        operator, selection_elapsed_milliseconds,
        acquisition_performed: false, processing_authorized: false,
        application_outputs_created: false, native_qualified: false,
        selected_processing_compatibility_established: false,
    })
}
