//! Advisory projection of the existing managed/operator observations.
//! No I/O, acquisition, media admission, configuration mutation or reuse authority.
use super::{Report as StorageReport, Request, observe as observe_storage};
use crate::managed_experience::ManagedMusicVideoConfiguration;
use crate::provider::canonical_sha256;
use crate::toolchain::managed::ManagedCatalog;
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::Serialize;

pub const ADVICE_SCHEMA: &str = "aniflow.managed-source-planning-advice/v1";
pub const REPORT_SCHEMA: &str = "aniflow.managed-source-inspection/v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity { Information, Warning, Blocker }

#[derive(Debug, Clone, Serialize)]
pub struct Finding {
    pub code: String,
    pub severity: Severity,
    pub message: String,
    pub next_action: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Geometry {
    pub requested_width: u32,
    pub requested_height: u32,
    pub frame_count: u64,
    pub requested_pixels_per_frame: u64,
    pub uncompressed_rgb24_video_bytes: u64,
    pub input_png_planning_bytes_per_frame: u64,
    pub output_png_planning_bytes_per_frame: u64,
    pub extracted_png_planning_bytes: u64,
    pub upscaled_png_planning_bytes: u64,
    pub video_output_limit_bytes: u64,
    pub actual_encoded_size_measured: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct Advice {
    pub schema: String,
    pub configuration_sha256: String,
    pub storage_report_sha256: String,
    pub source_observed: bool,
    pub geometry: Option<Geometry>,
    pub findings: Vec<Finding>,
    pub configuration_changed: bool,
    pub processing_authorized: bool,
    pub output_reuse_authorized: bool,
    pub native_qualified: bool,
}
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub schema: String,
    pub storage: StorageReport,
    pub advice: Advice,
}
fn invalid(message: &str) -> Error { Error::new(ErrorCategory::Configuration, message) }
fn mul(left: u64, right: u64) -> Result<u64> {
    left.checked_mul(right).ok_or_else(|| invalid("managed planning advice arithmetic overflow"))
}
fn finding(findings: &mut Vec<Finding>, code: &str, severity: Severity, message: String, next_action: &str) {
    findings.push(Finding { code: code.into(), severity, message, next_action: next_action.into() });
}
/// Arithmetic/advice only. The exact configuration digest must match the report.
/// The report remains advisory; supplied values cannot authorize native work.
pub fn assess(configuration: &ManagedMusicVideoConfiguration, report: &StorageReport) -> Result<Advice> {
    configuration.validate()?;
    let configuration_sha256 = canonical_sha256(configuration)?;
    if report.schema != super::REPORT_SCHEMA || report.configuration_sha256 != configuration_sha256 {
        return Err(invalid("planning advice requires the exact configuration used for managed storage observation"));
    }
    let cpu=crate::managed_experience::cpu::selected(configuration).is_some();
    let expected=if cpu{crate::upscayl_recovery::operator_preflight::CPU_REPORT_SCHEMA}
        else{crate::upscayl_recovery::operator_preflight::REPORT_SCHEMA};
    if report.operator.schema!=expected{return Err(invalid("source operator profile differs from selected CPU/NCNN backend"));}
    let mut findings = Vec::new();
    let geometry = match (&report.operator.source_observation, &report.operator.declared_estimate) {
        (Some(source), Some(estimate)) => {
            let facts = &estimate.geometry;
            let scale=report.selected.target_geometry.as_ref().and_then(|t|t.output_scale).unwrap_or(configuration.output_scale);
            if facts.frame_count != source.frame_count
                || facts.input_width != source.width || facts.input_height != source.height
                || source.width.checked_mul(u32::from(scale)) != Some(facts.requested_width)
                || source.height.checked_mul(u32::from(scale)) != Some(facts.requested_height) {
                return Err(invalid("source and declared requested geometry differ in planning advice"));
            }
            let pixels = mul(u64::from(facts.requested_width), u64::from(facts.requested_height))?;
            let raw = mul(mul(pixels, 3)?, source.frame_count)?;
            let input_total = mul(facts.input_png_allowance_bytes, source.frame_count)?;
            let output_total = mul(facts.output_png_allowance_bytes, source.frame_count)?;
            if pixels > configuration.maximum_output_pixels {
                finding(&mut findings, "requested_pixel_limit", Severity::Blocker,
                    format!("Requested geometry has {pixels} pixels per frame, exceeding selected limit {}.", configuration.maximum_output_pixels),
                    "Select a supported lower --output-scale or explicitly review --maximum-output-pixels; this does not qualify the GPU.");
            }
            if !source.temporal_policy_supported {
                finding(&mut findings, "unsupported_temporal_profile", Severity::Blocker,
                    "The existing source observer did not establish support under the current temporal policy.".into(),
                    "Review source clock/stream diagnostics. Preserve the original; a different conversion must be explicitly selected and reviewed.");
            }
            for (code, planned, cap, action) in [
                ("input_frame_allowance", facts.input_png_allowance_bytes, configuration.maximum_input_frame_bytes,
                    "Review --maximum-input-frame-bytes and actual source/PNG behavior."),
                ("output_frame_allowance", facts.output_png_allowance_bytes, configuration.maximum_output_frame_bytes,
                    "Review --maximum-output-frame-bytes or explicitly select a smaller output scale."),
                ("extracted_frame_set_allowance", input_total, configuration.maximum_total_frame_bytes,
                    "Review --maximum-total-frame-bytes and workspace capacity for the extracted frame set."),
                ("upscaled_frame_set_allowance", output_total, configuration.maximum_total_frame_bytes,
                    "Review --maximum-total-frame-bytes and workspace capacity for the upscaled frame set."),
            ] {
                if planned > cap {
                    finding(&mut findings, code, Severity::Warning,
                        format!("Declared PNG planning allowance {planned} bytes exceeds selected cap {cap} bytes. Actual PNG compression is not measured."),
                        action);
                }
            }
            if raw > configuration.maximum_video_output_bytes {
                finding(&mut findings, "video_limit_below_raw_reference", Severity::Warning,
                    format!("The selected per-video cap is {} bytes; the full RGB24 reference is {raw} bytes. A lossless master may exceed the cap; actual encoded size is unknown.", configuration.maximum_video_output_bytes),
                    "Review --maximum-video-output-bytes and the resulting full workspace allowance before extraction. No cap or quality setting is changed automatically.");
            }
            Some(Geometry {
                requested_width: facts.requested_width, requested_height: facts.requested_height,
                frame_count: source.frame_count, requested_pixels_per_frame: pixels,
                uncompressed_rgb24_video_bytes: raw,
                input_png_planning_bytes_per_frame: facts.input_png_allowance_bytes,
                output_png_planning_bytes_per_frame: facts.output_png_allowance_bytes,
                extracted_png_planning_bytes: input_total, upscaled_png_planning_bytes: output_total,
                video_output_limit_bytes: configuration.maximum_video_output_bytes,
                actual_encoded_size_measured: false,
            })
        }
        (Some(_),None) if report.selected.target_geometry.as_ref().is_some_and(|target|target.output_scale.is_none())=>{
            let target=report.selected.target_geometry.as_ref().expect("guarded target");
            let pixels=mul(u64::from(target.effective_width),u64::from(target.effective_height))?;
            if pixels>configuration.maximum_output_pixels{
                finding(&mut findings,"bypass_assembly_pixel_limit",Severity::Blocker,
                    format!("Preserved source geometry has {pixels} pixels, above the selected assembly output policy."),
                    "Review explicit source/output pixel limits; bypass does not silently resize or relax assembly admission.");
            }
            finding(&mut findings,"observed_target_bypass",Severity::Information,
                "Observed source geometry meets/exceeds the selected target; no neural estimate is generated. Native resource review retains extraction/import/assembly costs.".into(),
                "Preserve exact source/target/configuration identity; full source/native acceptance still runs.");
            None
        }
        (None, None) => {
            finding(&mut findings, "source_observation_unavailable", Severity::Warning,
                "No source-derived dimensions, duration/frame count or storage estimate is available.".into(),
                "Select exact compatible --ffprobe-executable and inspect its diagnostics; do not infer that this video fits.");
            None
        }
        _ => return Err(invalid("source and declared estimate must be available together for planning advice")),
    };
    if let Some(comparison) = &report.operator.observed_comparison {
        for filesystem in &comparison.filesystems {
            if !filesystem.planning_fits {
                finding(&mut findings, "workspace_capacity_shortfall", Severity::Blocker,
                    format!("Observed filesystem {} is short by {} bytes against grouped additional allowances plus reserve.", filesystem.filesystem_id, filesystem.shortfall_bytes),
                    "Select a workspace on a filesystem with sufficient capacity, then reobserve it. Existing checkpoints do not create automatic reuse credit.");
            }
        }
    }
    if !report.operator.filesystem_observation.all_placements_observed {
        finding(&mut findings, "filesystem_observation_incomplete", Severity::Warning,
            "At least one prospective workspace filesystem could not be observed.".into(),
            "Use an accessible existing parent, check mount/permissions and reobserve; a report does not reserve future free space.");
    }
    if report.selected.roles.iter().any(|role| !role.observed_present) {
        finding(&mut findings, "selected_dependencies_pending", Severity::Information,
            "Some selected managed dependency roles are not currently installed.".into(),
            "Review the separate acquisition plan and cache capacity. Explicit acquisition must obey offline/no-download settings.");
    }
    finding(&mut findings, "source_admission_pending", Severity::Information,
        "Timing/storage observations do not establish the full native source profile. Current extraction requires supported MP4/MOV timing, even unrotated square-pixel progressive geometry, explicitly tagged opaque 8-bit BT.709 SDR and supported selected audio.".into(),
        "Inspect actual native admission diagnostics. Unsupported HDR/VFR/rotation/audio needs a separately selected evidence-preserving conversion; never relabel the original to bypass a check.");
    if cpu{
        finding(&mut findings,"native_cpu_and_codec_checks_pending",Severity::Information,
            "CPU prefix/checkpoint bytes and declared native scale do not prove interpreter relocation, dependency ABI, weights-only load, tensor/RSS behavior, performance, visual quality or codec/filter readiness.".into(),
            "Use explicit CPU preparation and the separately reviewed native pilot. No GPU is selected and no fallback is allowed.");
    }else if !report.selected.target_geometry.as_ref().is_some_and(|target|target.output_scale.is_none()){
    finding(&mut findings, "native_gpu_and_codec_checks_pending", Severity::Information,
        "The current Upscayl profile requires a working Vulkan GPU; file presence, dimensions and version banners do not prove GPU/codec/filter readiness. Automatic CPU fallback is unavailable.".into(),
        "Use the explicit prerequisite doctor, then the separately selected bounded native pilot on a supported host before the full video.");
    }
    finding(&mut findings, "independent_cache_and_retry_costs", Severity::Information,
        "Managed cache acquisition, repeated retained failures and optional finishing may add costs outside the observed workspace calculation.".into(),
        "Review cache filesystem and selected workflow/retry occupancy separately. These estimates do not authorize cleanup or reuse.");
    Ok(Advice {
        schema: ADVICE_SCHEMA.into(), configuration_sha256,
        storage_report_sha256: canonical_sha256(report)?,
        source_observed: report.operator.source_observation.is_some(), geometry, findings,
        configuration_changed: false, processing_authorized: false,
        output_reuse_authorized: false, native_qualified: false,
    })
}
/// Explicit existing FFprobe observation plus a separate advisory projection.
/// Original v1 storage reports and ordinary plans keep their existing shape.
pub fn observe(request: &Request, catalog: &ManagedCatalog, token: &CancellationToken) -> Result<Report> {
    let storage = observe_storage(request, catalog, token)?;
    let advice = assess(&request.configuration, &storage)?;
    if token.is_cancelled() {
        return Err(Error::new(ErrorCategory::Execution, "managed source inspection cancelled"));
    }
    Ok(Report { schema: REPORT_SCHEMA.into(), storage, advice })
}
