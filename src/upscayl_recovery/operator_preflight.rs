//! Compose bounded existing source/storage observations without acquiring or processing.
//!
//! The nested declared estimator does not observe anything itself. Actual source
//! and filesystem facts stay in this outer report; no result grants reuse,
//! processing or native acceptance, and no source snapshot is created.
use super::storage_preflight::{self as declared, filesystem};
use crate::audio_inspection::AudioToolPin;
use crate::provider::{canonical_sha256, decode_json};
use crate::temporal::{read_only, StreamSelection};
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

pub const REQUEST_SCHEMA: &str = "aniflow.upscayl-operator-preflight-request/v1";
pub const REPORT_SCHEMA: &str = "aniflow.upscayl-operator-preflight-report/v1";
pub const CPU_REQUEST_SCHEMA:&str="aniflow.cpu-operator-preflight-request/v1";
pub const CPU_REPORT_SCHEMA:&str="aniflow.cpu-operator-preflight-report/v1";
pub const MAXIMUM_REQUEST_BYTES: usize = 65_536;
const ROLES: [&str; 4] = ["extracted", "upscaled", "assembly", "components"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspacePaths {
    pub extracted: PathBuf,
    pub upscaled: PathBuf,
    pub assembly: PathBuf,
    pub components: PathBuf,
}
impl WorkspacePaths {
    fn placements(&self) -> Vec<filesystem::Placement> {
        [
            ("extracted", &self.extracted),
            ("upscaled", &self.upscaled),
            ("assembly", &self.assembly),
            ("components", &self.components),
        ]
        .into_iter()
        .map(|(role, directory)| filesystem::Placement {
            role: role.into(),
            directory: directory.clone(),
        })
        .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reserves {
    pub extracted: u64,
    pub upscaled: u64,
    pub assembly: u64,
    pub components: u64,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub source_video: PathBuf,
    /// An explicit null reports an unavailable required observer; no discovery
    /// or acquisition is performed. A supplied pin must remain exact.
    pub ffprobe: Option<AudioToolPin>,
    pub stream_selection: StreamSelection,
    pub source_limits: read_only::Limits,
    /// Cooperative checks before/after stages; not kernel-I/O preemption.
    pub maximum_elapsed_milliseconds: u64,
    pub native_scale: u8,
    pub output_scale: u8,
    pub frames_per_checkpoint: u16,
    /// A caller's future component-copy allowance, not observed model bytes.
    pub selected_component_bytes: u64,
    pub workspaces: WorkspacePaths,
    pub reserves: Reserves,
    pub additional_allowances: declared::AdditionalAllowances,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ObservationStatus {
    Observed,
    Partial,
    Unavailable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UnavailableReason {
    RequiredProbeNotSelected,
    RequiredProbeUnavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub stage: String,
    pub category: ErrorCategory,
    pub reason: UnavailableReason,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceSummary {
    pub owner_schema: String,
    /// Digest of the complete volatile in-memory owner report, not a retained
    /// receipt, authenticated attestation or immutable source snapshot.
    pub owner_report_sha256: String,
    pub source_sha256: String,
    pub source_byte_count: u64,
    pub ffprobe_sha256: String,
    pub ffprobe_version: String,
    pub width: u32,
    pub height: u32,
    pub frame_count: u64,
    pub frame_rate_numerator: u64,
    pub frame_rate_denominator: u64,
    pub selected_video_stream: Option<u32>,
    pub selected_audio_stream: Option<u32>,
    pub temporal_policy: String,
    pub temporal_policy_supported: bool,
    pub input_basis: String,
    pub applied_limits: read_only::Limits,
    pub cost: read_only::Cost,
    pub snapshot_created: bool,
    pub processing_compatibility_established: bool,
    pub decoded_pixel_acceptance_performed: bool,
    pub native_qualified: bool,
}
impl SourceSummary {
    fn from_owner(report: &read_only::Report) -> Result<Self> {
        Ok(Self {
            owner_schema: report.schema.clone(),
            owner_report_sha256: canonical_sha256(report)?,
            source_sha256: report.source_sha256.clone(),
            source_byte_count: report.source_byte_count,
            ffprobe_sha256: report.ffprobe_sha256.clone(),
            ffprobe_version: report.ffprobe_version.clone(),
            width: report.width,
            height: report.height,
            frame_count: report.frame_count,
            frame_rate_numerator: report.frame_rate_numerator,
            frame_rate_denominator: report.frame_rate_denominator,
            selected_video_stream: report.temporal_inspection.selected.as_ref().and_then(|s| s.video),
            selected_audio_stream: report.temporal_inspection.selected.as_ref().and_then(|s| s.audio),
            temporal_policy: report.temporal_inspection.processing.policy.clone(),
            temporal_policy_supported: report.temporal_inspection.processing.supported,
            input_basis: report.input_basis.clone(),
            applied_limits: report.limits.clone(),
            cost: report.cost.clone(),
            snapshot_created: false,
            processing_compatibility_established: false,
            decoded_pixel_acceptance_performed: false,
            native_qualified: false,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Report {
    pub schema: String,
    pub request_sha256: String,
    /// Completion of observations is never processing readiness or admission.
    pub observation_status: ObservationStatus,
    pub source_observation_attempted: bool,
    pub source_observation: Option<SourceSummary>,
    pub filesystem_observation: filesystem::Report,
    pub declared_estimate: Option<declared::Report>,
    pub observed_comparison: Option<filesystem::Comparison>,
    pub diagnostics: Vec<Diagnostic>,
    pub elapsed_milliseconds: u64,
    pub maximum_elapsed_milliseconds: u64,
    pub requested_source_limits: read_only::Limits,
    pub observation_consistency: String,
    pub declared_estimate_basis: String,
    pub existing_allocation_observed: bool,
    pub checkpoint_validation_performed: bool,
    pub processing_authorized: bool,
    pub output_reuse_authority: String,
    pub source_snapshot_created: bool,
    pub acquisition_performed: bool,
    pub application_outputs_created: bool,
    pub native_qualified: bool,
}

fn configuration(message: &str) -> Error {
    Error::new(ErrorCategory::Configuration, message)
}
fn execution(message: &str) -> Error {
    Error::new(ErrorCategory::Execution, message)
}
fn path_shape(path: &Path) -> Result<()> {
    let text = path.to_str().ok_or_else(|| configuration("operator paths require UTF-8"))?;
    if !path.is_absolute()
        || text.is_empty()
        || text.len() > 4096
        || text.chars().any(char::is_control)
        || text.split(['/', '\\']).any(|part| matches!(part, "." | ".."))
        || path.components().count() > 256
        || path.components().any(|part| matches!(part, Component::CurDir | Component::ParentDir))
    {
        return Err(configuration("operator paths require finite absolute UTF-8 paths without controls or raw dot components"));
    }
    Ok(())
}
fn checked_add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(|| configuration("operator declared allowance overflows its role budget"))
}

impl Request {
    /// Read only this bounded regular final-nonsymlink request. The observation
    /// deadline begins in observe, not during a potentially blocked kernel read.
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        use std::io::Read as _;
        let file = crate::audio_inspection::process::open_regular(path.as_ref())
            .map_err(|_| configuration("operator request requires an available regular nonsymlink file"))?;
        let metadata = file.metadata()
            .map_err(|_| configuration("operator request metadata is unavailable"))?;
        if !metadata.is_file() || metadata.len() > MAXIMUM_REQUEST_BYTES as u64 {
            return Err(configuration("operator request exceeds its regular-file/64 KiB limit"));
        }
        let mut bytes = Vec::new();
        file.take(MAXIMUM_REQUEST_BYTES as u64 + 1).read_to_end(&mut bytes)
            .map_err(|_| configuration("operator request cannot be read"))?;
        Self::from_json_slice(&bytes)
    }

    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAXIMUM_REQUEST_BYTES {
            return Err(configuration("operator request exceeds 64 KiB"));
        }
        let shape: serde_json::Value = decode_json(bytes, "operator storage preflight")
            .map_err(|_| configuration("operator request must contain complete bounded JSON"))?;
        let records = [
            "stream_selection", "source_limits", "workspaces", "reserves", "additional_allowances",
        ];
        let pin_shape = shape.get("ffprobe")
            .is_some_and(|value| value.is_null() || value.is_object());
        let extent_shape = shape.get("stream_selection").and_then(|value| value.get("audio_extent"))
            .is_none_or(|value| value.is_null() || value.is_string());
        if !shape.is_object()
            || !pin_shape
            || !extent_shape
            || records.iter().any(|key| !shape.get(key).is_some_and(serde_json::Value::is_object))
        {
            return Err(configuration("operator JSON requires object records, an explicit null/object FFprobe pin and string audio extent"));
        }
        // Decode the original bytes: temporary Value parsing must not erase
        // duplicate-field refusal in these closed records.
        let request: Self = decode_json(bytes, "operator storage preflight")
            .map_err(|_| configuration("operator request fields do not match the closed JSON contract"))?;
        request.validate()?;
        Ok(request)
    }

    /// Declaration-only validation; this does not observe any selected path.
    pub fn validate(&self) -> Result<()> {
        let cpu=self.schema==CPU_REQUEST_SCHEMA;
        if !matches!(self.schema.as_str(),REQUEST_SCHEMA|CPU_REQUEST_SCHEMA)
            || (if cpu {!matches!(self.native_scale,2|4)||self.output_scale!=self.native_scale||self.frames_per_checkpoint<2} else {self.native_scale!=4})
            || !(2..=4).contains(&self.output_scale)
            || !(1..=256).contains(&self.frames_per_checkpoint)
            || !(1..=21_600_000).contains(&self.maximum_elapsed_milliseconds)
            || self.source_limits.timeout_milliseconds > self.maximum_elapsed_milliseconds
        {
            return Err(configuration("unsupported operator schema, scales, checkpoint partition or finite deadline"));
        }
        self.source_limits.validate()?;
        read_only::validate_selection_intent(&self.stream_selection)?;
        path_shape(&self.source_video)?;
        for placement in self.workspaces.placements() {
            path_shape(&placement.directory)?;
        }
        if let Some(pin) = &self.ffprobe {
            path_shape(&pin.executable)?;
            if pin.version != "8.0.1" {
                return Err(configuration("operator source observation requires an explicit FFprobe 8.0.1 pin"));
            }
            self.source_request(pin.clone(), self.source_limits.clone()).validate()?;
        }
        // Refuse arithmetic that is already impossible from declarations before
        // launching a probe. Geometry-dependent budgets stay with the estimator.
        checked_add(self.additional_allowances.source_copy_bytes, self.reserves.extracted)?;
        checked_add(self.additional_allowances.future_retained_failure_bytes, self.reserves.upscaled)?;
        checked_add(
            checked_add(
                checked_add(self.additional_allowances.master_bytes, self.additional_allowances.delivery_bytes)?,
                self.additional_allowances.mux_and_faststart_bytes,
            )?,
            self.reserves.assembly,
        )?;
        checked_add(
            self.selected_component_bytes.checked_mul(2)
                .ok_or_else(|| configuration("operator component-copy allowance overflows"))?,
            self.reserves.components,
        )?;
        Ok(())
    }

    fn source_request(&self, ffprobe: AudioToolPin, limits: read_only::Limits) -> read_only::Request {
        read_only::Request {
            source_video: self.source_video.clone(),
            ffprobe,
            selection: self.stream_selection.clone(),
            limits,
        }
    }
}

struct Deadline {
    started: Instant,
    maximum_milliseconds: u64,
}
impl Deadline {
    fn new(maximum_milliseconds: u64) -> Self {
        Self { started: Instant::now(), maximum_milliseconds }
    }
    fn check(&self, token: &CancellationToken) -> Result<()> {
        if token.is_cancelled() {
            return Err(execution("operator storage preflight cancelled"));
        }
        if self.started.elapsed() >= Duration::from_millis(self.maximum_milliseconds) {
            return Err(execution("operator storage preflight exceeded its cooperative deadline"));
        }
        Ok(())
    }
    fn elapsed(&self) -> Result<u64> {
        u64::try_from(self.started.elapsed().as_millis())
            .map_err(|_| execution("operator elapsed-time conversion overflow"))
    }
    fn source_limits(&self, selected: &read_only::Limits, token: &CancellationToken) -> Result<read_only::Limits> {
        self.check(token)?;
        let mut limits = selected.clone();
        let remaining = self.maximum_milliseconds.checked_sub(self.elapsed()?)
            .filter(|value| *value > 0)
            .ok_or_else(|| execution("operator storage preflight exceeded its cooperative deadline"))?;
        limits.timeout_milliseconds = limits.timeout_milliseconds.min(remaining);
        Ok(limits)
    }
}

fn declared_request(request: &Request, source: &SourceSummary) -> declared::Request {
    declared::Request {
        schema:(if request.schema==CPU_REQUEST_SCHEMA{declared::CPU_REQUEST_SCHEMA}else{declared::REQUEST_SCHEMA}).into(),
        source: declared::Geometry {
            width: source.width,
            height: source.height,
            frame_count: source.frame_count,
            frame_rate_numerator: source.frame_rate_numerator,
            frame_rate_denominator: source.frame_rate_denominator,
        },
        native_scale: request.native_scale,
        output_scale: request.output_scale,
        frames_per_checkpoint: request.frames_per_checkpoint,
        selected_component_bytes: request.selected_component_bytes,
        placement: declared::Placement {
            extracted: "extracted".into(), upscaled: "upscaled".into(),
            assembly: "assembly".into(), components: "components".into(),
        },
        filesystems: [
            ("extracted", request.reserves.extracted),
            ("upscaled", request.reserves.upscaled),
            ("assembly", request.reserves.assembly),
            ("components", request.reserves.components),
        ].into_iter().map(|(role, reserve_bytes)| declared::FilesystemDeclaration {
            id: role.into(), available_bytes: None, reserve_bytes, other_existing_bytes: 0,
        }).collect(),
        existing_frame_claims: declared::ExistingFrameClaims {
            extracted_frames: 0, extracted_bytes: 0, upscaled_frames: 0, upscaled_bytes: 0,
        },
        additional_allowances: request.additional_allowances.clone(),
        prerequisites: ["ffmpeg", "ffprobe", if request.schema==CPU_REQUEST_SCHEMA{"python"}else{"upscayl"}, "model", "runtime"]
            .into_iter().map(|role| declared::Prerequisite {
                role: role.into(), state: declared::PrerequisiteState::Unverified,
            }).collect(),
    }
}

fn demands(report: &declared::Report) -> Result<Vec<filesystem::Demand>> {
    ROLES.into_iter().map(|role| {
        let selected = report.filesystems.iter().find(|f| f.id == role)
            .ok_or_else(|| configuration("declared estimator omitted a required operator role"))?;
        Ok(filesystem::Demand {
            role: role.into(),
            additional_bytes: selected.fresh_additional_allowance_bytes,
            minimum_free_bytes: selected.reserve_bytes,
        })
    }).collect()
}

fn unavailable(reason: UnavailableReason) -> Diagnostic {
    Diagnostic {
        stage: "source".into(),
        category: ErrorCategory::Dependency,
        reason,
        message: "Select an existing exact FFprobe 8.0.1 pin; this observation never acquires tools. No source estimate is available.".into(),
    }
}

/// Observe the selected source, then storage, then calculate declared allowances
/// and compare their fresh demand using the opaque physical observation owner.
/// Kernel I/O and parser CPU cannot be hard-preempted by stage-boundary checks.
pub fn observe(request: &Request, token: &CancellationToken) -> Result<Report> {
    Ok(observe_selected(request,None,token)?.0)
}
/// Reuse the same bounded source/filesystem observer and pure target owner.
/// Source unavailability leaves target geometry unresolved. Bypass carries no
/// neural estimate; its extraction/assembly allowances belong to the caller.
pub fn observe_target(request:&Request,policy:&crate::upscale_target::UpscaleTargetPolicy,
    token:&CancellationToken)->Result<(Report,Option<crate::upscale_target::GeometryDecision>)>{
    policy.validate()?;observe_selected(request,Some(policy),token)
}
fn observe_selected(request:&Request,policy:Option<&crate::upscale_target::UpscaleTargetPolicy>,
    token:&CancellationToken)->Result<(Report,Option<crate::upscale_target::GeometryDecision>)>{
    request.validate()?;
    let deadline = Deadline::new(request.maximum_elapsed_milliseconds);
    deadline.check(token)?;
    let attempted = request.ffprobe.is_some();
    let mut diagnostics = Vec::new();
    let source = if let Some(pin) = &request.ffprobe {
        let selected = request.source_request(
            pin.clone(), deadline.source_limits(&request.source_limits, token)?,
        );
        match read_only::inspect(&selected, token) {
            Ok(report) => Some(SourceSummary::from_owner(&report)?),
            Err(error) if error.category() == ErrorCategory::Dependency => {
                diagnostics.push(unavailable(UnavailableReason::RequiredProbeUnavailable));
                None
            }
            Err(error) => return Err(error),
        }
    } else {
        diagnostics.push(unavailable(UnavailableReason::RequiredProbeNotSelected));
        None
    };
    deadline.check(token)?;
    let storage = filesystem::observe(&request.workspaces.placements(), token)?;
    deadline.check(token)?;
    let target=match (&source,policy){
        (Some(source),Some(policy))=>Some(crate::upscale_target::decide_geometry(source.width,source.height,Some(policy))?),
        _=>None,
    };
    let report=if let Some(target)=&target {
        if let Some(scale)=target.output_scale{
            if request.schema==CPU_REQUEST_SCHEMA&&scale!=request.native_scale{
                return Err(configuration("CPU target geometry requires another native model factor; no implicit substitution or resize"));
            }
            let mut lowered=request.clone();lowered.output_scale=scale;
            finish_report(&lowered,source,storage,diagnostics,attempted,&deadline,token)?
        }else{
            let complete=storage.report().all_placements_observed;
            let mut report=finish_report(request,None,storage,diagnostics,attempted,&deadline,token)?;
            report.source_observation=source;
            report.observation_status=if complete{ObservationStatus::Observed}else{ObservationStatus::Partial};
            report.declared_estimate_basis="target bypass: no neural estimate; caller must retain extraction/import/assembly/validator allowances. Actual source admission remains separate.".into();
            report
        }
    }else{finish_report(request,source,storage,diagnostics,attempted,&deadline,token)?};
    Ok((report,target))
}

fn finish_report(
    request: &Request,
    source: Option<SourceSummary>,
    storage: filesystem::Observation,
    diagnostics: Vec<Diagnostic>,
    attempted: bool,
    deadline: &Deadline,
    token: &CancellationToken,
) -> Result<Report> {
    let (estimate, comparison, observation_status) = if let Some(source) = &source {
        let estimate = declared::estimate(&declared_request(request, source))?;
        deadline.check(token)?;
        let comparison = storage.compare(&demands(&estimate)?)?;
        let status = if storage.report().all_placements_observed {
            ObservationStatus::Observed
        } else {
            ObservationStatus::Partial
        };
        (Some(estimate), Some(comparison), status)
    } else {
        (None, None, ObservationStatus::Unavailable)
    };
    deadline.check(token)?;
    Ok(Report {
        schema:(if request.schema==CPU_REQUEST_SCHEMA{CPU_REPORT_SCHEMA}else{REPORT_SCHEMA}).into(),
        request_sha256: canonical_sha256(request)?,
        observation_status,
        source_observation_attempted: attempted,
        source_observation: source,
        filesystem_observation: storage.report().clone(),
        declared_estimate: estimate,
        observed_comparison: comparison,
        diagnostics,
        elapsed_milliseconds: deadline.elapsed()?,
        maximum_elapsed_milliseconds: request.maximum_elapsed_milliseconds,
        requested_source_limits: request.source_limits.clone(),
        observation_consistency: "sequential volatile source identity/hash and filesystem samples; not an atomic snapshot, reservation or future availability guarantee".into(),
        declared_estimate_basis: "nested role IDs are logical accounting buckets, not assertions of distinct filesystems; nested available bytes stay null and its basis stays declared_not_inspected; actual same-filesystem aggregation/free comparisons exist only in observed_comparison".into(),
        existing_allocation_observed: false,
        checkpoint_validation_performed: false,
        processing_authorized: false,
        output_reuse_authority: "none".into(),
        source_snapshot_created: false,
        acquisition_performed: false,
        application_outputs_created: false,
        native_qualified: false,
    })
}

#[cfg(test)]
mod tests;
