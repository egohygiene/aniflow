//! Probe a bounded MOV-family source in place without application scratch.
//!
//! This is volatile before/after observation, not immutable snapshot, decoded
//! pixel acceptance, native qualification or permission to process/reuse output.
use super::{StreamSelection, TemporalInspection};
use crate::audio_inspection::process::{hash_regular_controlled, run_tool_read_only};
use crate::audio_inspection::{AudioInspectionDiagnosticCode as ToolCode, AudioToolPin};
use crate::provider::require_sha256;
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::time::{Duration, Instant};

pub mod compatibility;

pub const REPORT_SCHEMA: &str = "aniflow.read-only-source-inspection/v1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    pub maximum_source_bytes: u64,
    pub timeout_milliseconds: u64,
    /// Aggregate retained stdout plus stderr across every invocation.
    pub maximum_capture_bytes: u64,
    pub maximum_video_frames: usize,
    /// Aggregate frame plus packet rows across the selected video/audio.
    pub maximum_observations: usize,
    pub maximum_source_pixels: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            maximum_source_bytes: 1_073_741_824,
            timeout_milliseconds: 120_000,
            maximum_capture_bytes: 67_108_864,
            maximum_video_frames: 100_000,
            maximum_observations: 1_000_000,
            maximum_source_pixels: 134_217_728,
        }
    }
}
impl Limits {
    pub fn validate(&self) -> Result<()> {
        if !(1..=68_719_476_736).contains(&self.maximum_source_bytes)
            || !(1..=21_600_000).contains(&self.timeout_milliseconds)
            || !(8192..=268_435_456).contains(&self.maximum_capture_bytes)
            || !(1..=100_000).contains(&self.maximum_video_frames)
            || !(1..=1_000_000).contains(&self.maximum_observations)
            || !(1..=134_217_728).contains(&self.maximum_source_pixels)
        {
            return Err(input("unsupported finite read-only source limits"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Request {
    pub source_video: PathBuf,
    pub ffprobe: AudioToolPin,
    pub selection: StreamSelection,
    pub limits: Limits,
}
impl Request {
    /// Declaration checks only; no filesystem, tool or source observation.
    pub fn validate(&self) -> Result<()> {
        self.limits.validate()?;
        validate_selection_intent(&self.selection)?;
        require_sha256(&self.ffprobe.sha256, "read-only FFprobe digest")
            .map_err(|_| Error::new(ErrorCategory::Configuration, "FFprobe requires a lowercase SHA-256 declaration"))?;
        if self.ffprobe.version != "8.0.1" {
            return Err(Error::new(ErrorCategory::Configuration, "read-only source observation requires exact FFprobe 8.0.1"));
        }
        for path in [&self.source_video, &self.ffprobe.executable] {
            if !path.is_absolute() || path.components()
                .any(|part| matches!(part, Component::CurDir | Component::ParentDir))
            {
                return Err(input("read-only source paths must be absolute without traversal"));
            }
        }
        if self.source_video == self.ffprobe.executable {
            return Err(input("read-only source and FFprobe must be distinct"));
        }
        Ok(())
    }
}

/// Reject contradictory declarations without source, inventory or probe I/O.
/// Stream membership/kind and automatic selection still require observations.
pub fn validate_selection_intent(selection: &StreamSelection) -> Result<()> {
    let unique = selection.discard_streams.iter().copied().collect::<std::collections::BTreeSet<_>>();
    if selection.discard_streams.len() > 64 || unique.len() != selection.discard_streams.len()
        || (selection.no_audio && selection.audio_stream.is_some())
        || (selection.video_stream.is_some() && selection.video_stream == selection.audio_stream)
        || selection.video_stream.is_some_and(|index| unique.contains(&index))
        || selection.audio_stream.is_some_and(|index| unique.contains(&index))
    {
        return Err(input("contradictory or over-limit source stream selection"));
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Cost {
    pub source_hash_bytes: u64,
    pub source_hash_passes: u64,
    pub tool_invocations: u64,
    pub media_probe_calls: u64,
    pub captured_bytes: u64,
    pub elapsed_milliseconds: u64,
    pub probe_io_bytes_measured: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub schema: String,
    pub limits: Limits,
    pub source_sha256: String,
    pub source_byte_count: u64,
    pub ffprobe_sha256: String,
    pub ffprobe_version: String,
    pub width: u32,
    pub height: u32,
    pub frame_count: u64,
    pub frame_rate_numerator: u64,
    pub frame_rate_denominator: u64,
    pub temporal_inspection: TemporalInspection,
    pub cost: Cost,
    pub input_basis: String,
    pub snapshot_created: bool,
    pub processing_authorized: bool,
    pub output_reuse_authority: String,
    pub application_outputs_created: bool,
    pub native_qualified: bool,
}

fn input(message: &str) -> Error { Error::new(ErrorCategory::Input, message) }
fn media(message: &str) -> Error { Error::new(ErrorCategory::Media, message) }
fn execution(message: &str) -> Error { Error::new(ErrorCategory::Execution, message) }

struct Budget {
    started: Instant,
    deadline: Duration,
    maximum_capture_bytes: u64,
    captured_bytes: u64,
    invocations: u64,
    maximum_invocations: u64,
}
impl Budget {
    fn check(&self, token: &CancellationToken) -> Result<()> {
        if token.is_cancelled() {
            return Err(execution("read-only source inspection cancelled"));
        }
        if self.started.elapsed() >= self.deadline {
            return Err(execution("read-only source inspection exceeded its overall deadline"));
        }
        Ok(())
    }
    fn hash(&self, path: &Path, maximum: u64, token: &CancellationToken) -> Result<(String, u64)> {
        self.check(token)?;
        let observed = hash_regular_controlled(path, maximum, &|| {
            token.is_cancelled() || self.started.elapsed() >= self.deadline
        });
        self.check(token)?;
        observed.map_err(|_| input("source must remain a nonempty bounded regular nonsymlink file"))
    }
    fn run(&mut self, pin: &AudioToolPin, args: &[OsString], token: &CancellationToken) -> Result<Vec<u8>> {
        self.check(token)?;
        if self.invocations >= self.maximum_invocations {
            return Err(media("read-only source probe invocation limit exceeded"));
        }
        let remaining = self.maximum_capture_bytes.checked_sub(self.captured_bytes)
            .ok_or_else(|| media("aggregate source capture allowance exhausted"))?;
        let per_stream = (remaining / 2).min(67_108_864);
        if per_stream < 1024 {
            return Err(media("aggregate source capture allowance exhausted"));
        }
        let elapsed = self.started.elapsed().as_millis();
        let total = self.deadline.as_millis();
        let milliseconds = u64::try_from(total.saturating_sub(elapsed))
            .map_err(|_| execution("source deadline conversion overflow"))?;
        if milliseconds == 0 {
            return Err(execution("read-only source inspection exceeded its overall deadline"));
        }
        let capture = run_tool_read_only(
            pin, "ffprobe", args, token, milliseconds, per_stream, &|| {
                token.is_cancelled() || self.started.elapsed() >= self.deadline
            },
        );
        self.check(token)?;
        let captured = capture.map_err(|diagnostic| {
            match diagnostic.code {
                ToolCode::MissingTool | ToolCode::UnsupportedPlatform => {
                    Error::new(ErrorCategory::Dependency, "selected FFprobe is unavailable on this host")
                }
                ToolCode::InvalidTool | ToolCode::ToolDigestMismatch | ToolCode::ToolVersionMismatch => {
                    Error::new(ErrorCategory::State, "selected FFprobe changed or no longer matches its pinned invocation")
                }
                ToolCode::Cancelled | ToolCode::ToolTimeout => execution("read-only source probe stopped"),
                ToolCode::ToolOutputLimit => media("read-only source probe exceeded its aggregate capture allowance"),
                ToolCode::ToolFailed => media("read-only source probe failed; no observation is accepted"),
            }
        })?;
        let bytes = (captured.stdout.len() as u64).checked_add(captured.stderr.len() as u64)
            .ok_or_else(|| media("source capture byte sum overflow"))?;
        self.captured_bytes = self.captured_bytes.checked_add(bytes)
            .filter(|sum| *sum <= self.maximum_capture_bytes)
            .ok_or_else(|| media("aggregate source capture allowance exceeded"))?;
        self.invocations += 1;
        if !captured.stderr.is_empty() {
            return Err(media("read-only source probe emitted a diagnostic"));
        }
        Ok(captured.stdout)
    }
    fn document(
        &mut self, request: &Request, stream: Option<u32>, options: &[&str],
        token: &CancellationToken,
    ) -> Result<Value> {
        let args = probe_arguments(&request.source_video, stream, options, request.limits.maximum_source_pixels);
        let bytes = self.run(&request.ffprobe, &args, token)?;
        self.check(token)?;
        let value = serde_json::from_slice(&bytes)
            .map_err(|_| media("read-only source probe did not return complete JSON"))?;
        self.check(token)?;
        Ok(value)
    }
}

/// Positive input profile: force the MOV demuxer, file protocol only and no
/// external data references/absolute aliases. No output or report file option.
/// Interface source: FFmpeg n8.0.1 mov.c/mov_options and demux.c whitelist gate.
fn probe_arguments(source: &Path, stream: Option<u32>, options: &[&str], maximum_pixels: u64) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        "-v", "error", "-protocol_whitelist", "file",
        "-format_whitelist", "mov,mp4,m4a,3gp,3g2,mj2",
        "-f", "mov", "-enable_drefs", "0", "-use_absolute_path", "0",
        "-threads", "1",
    ].into_iter().map(OsString::from).collect();
    args.extend([OsString::from("-max_pixels"), OsString::from(maximum_pixels.to_string())]);
    if stream.is_none() {
        args.push(OsString::from("-nofind_stream_info"));
    }
    if let Some(index) = stream {
        args.extend([OsString::from("-select_streams"), OsString::from(index.to_string())]);
    }
    args.extend(options.iter().map(OsString::from));
    args.extend([OsString::from("-of"), OsString::from("json"),
                 OsString::from("-i"), source.as_os_str().to_owned()]);
    args
}
fn canonical_file(path: &Path) -> bool {
    path.is_absolute()
        && !path.components().any(|part| matches!(part, Component::CurDir | Component::ParentDir))
        && path.canonicalize().ok().is_some_and(|resolved| resolved.as_os_str() == path.as_os_str())
        && std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}
fn require_probe_file(path: &Path) -> Result<()> {
    let missing = || Error::new(ErrorCategory::Dependency, "selected FFprobe is missing or unavailable");
    let metadata = std::fs::symlink_metadata(path).map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => missing(),
        _ => Error::new(ErrorCategory::Io, "selected FFprobe metadata cannot be observed"),
    })?;
    if !metadata.is_file() || metadata.len() > 536_870_912 {
        return Err(Error::new(ErrorCategory::Configuration, "selected FFprobe must be a bounded nonsymlink regular executable"));
    }
    let resolved = path.canonicalize().map_err(|error| match error.kind() {
        std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied => missing(),
        _ => Error::new(ErrorCategory::Io, "selected FFprobe path cannot be resolved"),
    })?;
    if resolved.as_os_str() != path.as_os_str() {
        return Err(Error::new(ErrorCategory::Configuration, "selected FFprobe path must be canonical"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(missing());
        }
    }
    Ok(())
}
fn rows<'a>(document: &'a Value, name: &str, limit: usize) -> Result<&'a Vec<Value>> {
    document.get(name).and_then(Value::as_array).filter(|rows| rows.len() <= limit)
        .ok_or_else(|| media("source observation rows are missing, malformed or over the selected limit"))
}

/// Inspect a volatile source without an aniflow snapshot, run, scratch or log.
/// Cost includes complete selected frame/packet probes and two source hashes.
/// The deadline is cooperative around kernel reads/parsing and requests the
/// existing process owner's stop/wait; it is not a hard OS sandbox guarantee.
pub fn inspect(request: &Request, token: &CancellationToken) -> Result<Report> {
    inspect_profile(request, token, false)
}
fn inspect_profile(request: &Request, token: &CancellationToken, complete: bool) -> Result<Report> {
    request.validate()?;
    let mut budget = Budget {
        started: Instant::now(),
        deadline: Duration::from_millis(request.limits.timeout_milliseconds),
        maximum_capture_bytes: request.limits.maximum_capture_bytes,
        captured_bytes: 0, invocations: 0,
        maximum_invocations: if complete { 7 } else { 6 },
    };
    budget.check(token)?;
    require_probe_file(&request.ffprobe.executable)?;
    budget.check(token)?;
    if !canonical_file(&request.source_video) {
        return Err(input("source inspection requires a canonical nonsymlink regular source"));
    }
    budget.check(token)?;
    let before = budget.hash(&request.source_video, request.limits.maximum_source_bytes, token)?;
    if before.1 == 0 {
        return Err(input("source inspection requires a nonempty source"));
    }
    let banner = budget.run(&request.ffprobe, &[OsString::from("-version")], token)?;
    let text = std::str::from_utf8(&banner).map_err(|_| media("FFprobe version observation is not UTF-8"))?;
    if text.lines().next().unwrap_or_default().split_whitespace().take(3).collect::<Vec<_>>()
        != ["ffprobe", "version", "8.0.1"]
    {
        return Err(Error::new(ErrorCategory::State, "FFprobe banner differs from exact pinned 8.0.1"));
    }
    let inventory_options = if complete {
        vec!["-show_streams", "-show_format", "-show_data_hash", "sha256"]
    } else { vec!["-show_streams", "-show_format"] };
    let inventory = budget.document(request, None, &inventory_options, token)?;
    rows(&inventory, "streams", 64)?;
    if inventory.get("format").and_then(|f| f.get("format_name")).and_then(Value::as_str)
        != Some("mov,mp4,m4a,3gp,3g2,mj2")
    {
        return Err(media("source inspection supports the MOV/MP4 demuxer only"));
    }
    let initial = super::from_probe_documents(
        &before.0, before.1, &request.selection, &inventory, &[],
    ).map_err(|_| media("source inventory or stream selection is malformed"))?;
    budget.check(token)?;
    let selected = initial.selected.as_ref().ok_or_else(|| media("source stream selection is ambiguous or unsupported"))?;
    let video = selected.video.ok_or_else(|| media("source inspection requires moving video"))?;
    crate::video_assembly::media::validate_read_only_source_inventory(
        &initial, &inventory, request.limits.maximum_source_pixels,
    ).map_err(|error| media(&format!("source inventory refused by native extraction profile: {}", error.message())))?;
    if complete {
        crate::video_assembly::media::validate_read_only_audio_inventory(&initial, &inventory)
            .map_err(|error| media(&format!("source audio declarations refused: {}", error.message())))?;
    }
    budget.check(token)?;
    let mut observations = Vec::new();
    let mut observed_rows = 0_usize;
    for index in Some(video).into_iter().chain(selected.audio) {
        let frames = budget.document(request, Some(index), &[
            "-show_frames", "-show_entries",
            "frame=stream_index,pts,pkt_dts,duration,pkt_duration,key_frame,nb_samples,width,height,pix_fmt,sample_aspect_ratio,color_range,color_space,color_primaries,color_transfer,interlaced_frame,crop_top,crop_bottom,crop_left,crop_right:frame_side_data",
        ], token)?;
        let frame_limit = if index == video { request.limits.maximum_video_frames }
            else { request.limits.maximum_observations };
        let count = rows(&frames, "frames", frame_limit)?.len();
        observed_rows = observed_rows.checked_add(count)
            .filter(|total| *total <= request.limits.maximum_observations)
            .ok_or_else(|| media("aggregate source frame/packet limit exceeded"))?;
        let packet_options = if complete {
            vec!["-show_packets", "-show_data_hash", "sha256", "-show_entries",
                "packet=stream_index,pts,dts,duration,size,flags,data_hash:packet_side_data"]
        } else { vec!["-show_packets", "-show_entries", "packet=stream_index,pts,dts,duration"] };
        let packets = budget.document(request, Some(index), &packet_options, token)?;
        observed_rows = observed_rows.checked_add(rows(&packets, "packets", request.limits.maximum_observations)?.len())
            .filter(|total| *total <= request.limits.maximum_observations)
            .ok_or_else(|| media("aggregate source frame/packet limit exceeded"))?;
        if complete && index == video {
            let selected_stream = inventory["streams"].as_array()
                .and_then(|streams| streams.iter().find(|stream| stream["index"].as_u64() == Some(u64::from(index))))
                .ok_or_else(|| media("selected video stream disappeared"))?;
            let coded = if selected_stream["codec_name"].as_str() == Some("h264") {
                let coded = budget.document(request, Some(index), &[
                    "-apply_cropping", "0", "-show_frames", "-show_streams", "-show_entries",
                    "frame=stream_index,pts,pkt_dts,duration,pkt_duration,key_frame,nb_samples,width,height,pix_fmt,sample_aspect_ratio,color_range,color_space,color_primaries,color_transfer,interlaced_frame,crop_top,crop_bottom,crop_left,crop_right:frame_side_data:stream=index,codec_name,width,height,coded_width,coded_height,pix_fmt,sample_aspect_ratio,color_range,color_space,color_primaries,color_transfer",
                ], token)?;
                observed_rows = observed_rows.checked_add(rows(&coded, "frames", frame_limit)?.len())
                    .filter(|total| *total <= request.limits.maximum_observations)
                    .ok_or_else(|| media("aggregate coded/display frame/packet limit exceeded"))?;
                rows(&coded, "streams", 64)?;
                coded
            } else { frames.clone() };
            crate::video_assembly::media::validate_read_only_source_geometry(
                &inventory, index, &frames, &coded, request.limits.maximum_source_pixels,
            ).map_err(|error| media(&format!("source coded/display geometry refused: {}", error.message())))?;
        }
        observations.push((index, frames, packets));
        budget.check(token)?;
    }
    let temporal = super::from_probe_documents(
        &before.0, before.1, &request.selection, &inventory, &observations,
    ).map_err(|_| media("source temporal observations are malformed or inconsistent"))?;
    budget.check(token)?;
    let frames = observations.iter().find(|(index, _, _)| *index == video)
        .ok_or_else(|| media("source inspection lacks selected video frames"))?;
    let (width, height) = crate::video_assembly::media::validate_read_only_source_profile(
        &temporal, &inventory, &frames.1, request.limits.maximum_source_pixels,
    ).map_err(|error| media(&format!("source profile refused by native extraction checks: {}", error.message())))?;
    if complete {
        crate::video_assembly::media::validate_read_only_audio_packets(&temporal, &inventory, &observations)
            .map_err(|error| media(&format!("source audio packet profile refused: {}", error.message())))?;
    }
    budget.check(token)?;
    let timeline = temporal.video_timeline().map_err(|_| media("source video clock is unavailable"))?;
    let period = timeline.frame_period.ok_or_else(|| media("source video clock is not constant"))?;
    let denominator = u64::try_from(period.numerator()).ok().filter(|n| *n > 0)
        .ok_or_else(|| media("source frame period must be positive"))?;
    let frame_count = timeline.frames.len() as u64;
    let after = budget.hash(&request.source_video, request.limits.maximum_source_bytes, token)?;
    if before != after {
        return Err(media("source bytes changed across read-only observation"));
    }
    budget.check(token)?;
    let source_hash_bytes = before.1.checked_mul(2).ok_or_else(|| media("source hash byte count overflow"))?;
    let elapsed_milliseconds = u64::try_from(budget.started.elapsed().as_millis())
        .map_err(|_| execution("source elapsed-time conversion overflow"))?;
    Ok(Report {
        schema: REPORT_SCHEMA.into(), limits: request.limits.clone(), source_sha256: before.0, source_byte_count: before.1,
        ffprobe_sha256: request.ffprobe.sha256.clone(), ffprobe_version: "8.0.1".into(),
        width, height, frame_count,
        frame_rate_numerator: period.denominator(), frame_rate_denominator: denominator,
        temporal_inspection: temporal,
        cost: Cost {
            source_hash_bytes, source_hash_passes: 2, tool_invocations: budget.invocations,
            media_probe_calls: budget.invocations - 1, captured_bytes: budget.captured_bytes,
            elapsed_milliseconds, probe_io_bytes_measured: false,
        },
        input_basis: "volatile_before_after_identity".into(), snapshot_created: false,
        processing_authorized: false, output_reuse_authority: "none".into(),
        application_outputs_created: false, native_qualified: false,
    })
}

#[cfg(test)]
mod tests;
