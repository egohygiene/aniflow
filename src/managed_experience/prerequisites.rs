//! Explicit bounded prerequisite observation, separate from read/hash-only planning.
//! Reuses the native capture owner; starts only selected tools with -version.
use super::{local_ffmpeg_pin, ManagedMusicVideoConfiguration};
use crate::audio_inspection::{AudioToolPin, process::run_tool_read_only};
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::{Serialize,Deserialize};
use std::ffi::OsString;
use std::time::{Duration, Instant};

pub const REPORT_SCHEMA: &str = "aniflow.managed-source-prerequisites/v1";
const DEADLINE_MILLISECONDS: u64 = 30_000;
const CAPTURE_PER_STREAM: u64 = 65_536;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolState { Unavailable, PinMismatch, ProbeFailed, VersionMismatch, Compatible }

#[derive(Debug, Clone, Serialize)]
pub struct ToolObservation {
    pub role: String,
    pub state: ToolState,
    pub pin: Option<AudioToolPin>,
    pub observed_version: Option<String>,
    pub diagnostic: String,
    pub captured_bytes: u64,
}
#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub schema: String,
    pub tools: Vec<ToolObservation>,
    pub all_tools_compatible: bool,
    pub elapsed_milliseconds: u64,
    pub maximum_elapsed_milliseconds: u64,
    pub maximum_capture_bytes_per_stream: u64,
    pub source_probed: bool,
    pub gpu_observed: bool,
    pub acquisition_performed: bool,
    pub application_outputs_created: bool,
    pub native_qualified: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ToolPins { pub ffmpeg: AudioToolPin, pub ffprobe: AudioToolPin }
impl<'de> Deserialize<'de> for ToolPins {
    fn deserialize<D:serde::Deserializer<'de>>(deserializer:D)->std::result::Result<Self,D::Error>{
        let value=serde_json::Value::deserialize(deserializer)?;
        if !value.is_object()||["ffmpeg","ffprobe"].iter().any(|role|value.get(*role).is_none_or(|pin|
            !pin.is_object()||pin.as_object().is_none_or(|fields|fields.len()!=3)
            ||["executable","version","sha256"].iter().any(|key|!pin[*key].is_string()))) {
            return Err(serde::de::Error::custom("expected tool pins require two closed object/string tool records"));
        }
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Closed {ffmpeg:AudioToolPin,ffprobe:AudioToolPin}
        let selected:Closed=serde_json::from_value(value).map_err(serde::de::Error::custom)?;
        Ok(Self {ffmpeg:selected.ffmpeg,ffprobe:selected.ffprobe})
    }
}
impl ToolPins {
    pub fn validate_for(&self,configuration:&ManagedMusicVideoConfiguration)->Result<()> {
        for (pin,path) in [(&self.ffmpeg,configuration.ffmpeg.as_deref()),(&self.ffprobe,configuration.ffprobe.as_deref())] {
            crate::provider::require_sha256(&pin.sha256,"expected FFmpeg tool bytes")?;
            if pin.version!="8.0.1"||!pin.executable.is_absolute()||path!=Some(pin.executable.as_path())
                ||pin.executable.to_str().is_none_or(|s|s.len()>4096||s.chars().any(char::is_control)
                    ||s.split(['/', '\\']).any(|p|matches!(p,"."|".."))) {
                return Err(Error::new(ErrorCategory::Configuration,"expected FFmpeg pins require identical explicit normalized paths, exact8.0.1 and SHA256; deliberately rebind or clear pins to change selection"));
            }
        }
        if self.ffmpeg.executable==self.ffprobe.executable{return Err(Error::new(ErrorCategory::Configuration,"FFmpeg and ffprobe require distinct selected executables"));}
        Ok(())
    }
}
/// Read/hash binding only; never probes a tool or selects a fallback.
pub fn require_pins_match(configuration:&ManagedMusicVideoConfiguration,ffmpeg:&AudioToolPin,ffprobe:&AudioToolPin)->Result<()> {
    if configuration.tool_pins.as_ref().is_some_and(|expected|&expected.ffmpeg!=ffmpeg||&expected.ffprobe!=ffprobe) {
        return Err(Error::new(ErrorCategory::State,"mandatory tool bytes changed after explicit binding; select a separately reviewed rebind instead of silently accepting a new build"));
    }
    Ok(())
}

fn stopped(started: Instant, token: &CancellationToken) -> Result<()> {
    if token.is_cancelled() {
        return Err(Error::new(ErrorCategory::Execution, "managed prerequisite observation cancelled"));
    }
    if started.elapsed() >= Duration::from_millis(DEADLINE_MILLISECONDS) {
        return Err(Error::new(ErrorCategory::Execution, "managed prerequisite observation exceeded its deadline"));
    }
    Ok(())
}
fn version(bytes: &[u8], role: &str) -> Option<String> {
    let text = std::str::from_utf8(bytes).ok()?;
    let mut fields = text.lines().next()?.split_whitespace();
    if fields.next()? != role || fields.next()? != "version" { return None; }
    let selected = fields.next()?;
    if selected.is_empty() || selected.len() > 64
        || !selected.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b)) {
        return None;
    }
    Some(selected.to_owned())
}
/// No video/model/source inspection, cache creation, download or capability probe.
/// The selected executable remains trusted local code, not an OS sandbox.
pub fn observe(configuration: &ManagedMusicVideoConfiguration, token: &CancellationToken) -> Result<Report> {
    configuration.validate()?;
    let started = Instant::now();
    let mut tools = Vec::new();
    for (role, path) in [("ffmpeg", configuration.ffmpeg.as_deref()), ("ffprobe", configuration.ffprobe.as_deref())] {
        stopped(started, token)?;
        let pin = match local_ffmpeg_pin(path, role) {
            Ok(pin) => pin,
            Err(_) => {
                tools.push(ToolObservation {
                    role: role.into(), state: ToolState::Unavailable, pin: None,
                    observed_version: None, captured_bytes: 0,
                    diagnostic: format!("Select an existing executable {role} 8.0.1 using --{role}-executable or configuration; an invalid explicit path never falls back to PATH."),
                });
                continue;
            }
        };
        let expected=configuration.tool_pins.as_ref().map(|pins|if role=="ffmpeg"{&pins.ffmpeg}else{&pins.ffprobe});
        if expected.is_some_and(|expected|expected!=&pin) {
            tools.push(ToolObservation {role:role.into(),state:ToolState::PinMismatch,pin:Some(pin),observed_version:None,captured_bytes:0,
                diagnostic:"Selected tool bytes differ from the explicitly bound request; no changed executable was launched. Review and explicitly rebind, or select the retained exact tool.".into()});
            continue;
        }
        stopped(started, token)?;
        let remaining = DEADLINE_MILLISECONDS.saturating_sub(started.elapsed().as_millis() as u64).max(1);
        let capture = run_tool_read_only(&pin, role, &[OsString::from("-version")],
            token, remaining, CAPTURE_PER_STREAM, &|| {
                token.is_cancelled() || started.elapsed() >= Duration::from_millis(DEADLINE_MILLISECONDS)
            });
        stopped(started, token)?;
        let (state, observed_version, captured_bytes, diagnostic) = match capture {
            Ok(capture) => {
                let observed = version(&capture.stdout, role);
                let compatible = observed.as_deref() == Some("8.0.1");
                let state = if compatible { ToolState::Compatible } else { ToolState::VersionMismatch };
                let diagnostic = if compatible {
                    "Exact version banner observed against the selected byte pin; media, filters, codecs and GPU remain unqualified.".to_owned()
                } else {
                    format!("The selected {role} does not report exact 8.0.1. Select a matching pinned executable; a floating Homebrew ffmpeg dependency does not establish compatibility.")
                };
                (state, observed, (capture.stdout.len() + capture.stderr.len()) as u64, diagnostic)
            }
            Err(_) => (ToolState::ProbeFailed, None, 0,
                format!("Could not complete the bounded {role} -version observation against unchanged pinned bytes. Check executable permissions, platform/runtime dependencies and the selected path; no alternate executable was used.")),
        };
        tools.push(ToolObservation { role: role.into(), state, pin: Some(pin),
            observed_version, diagnostic, captured_bytes });
    }
    stopped(started, token)?;
    Ok(Report {
        schema: REPORT_SCHEMA.into(),
        all_tools_compatible: tools.iter().all(|tool| tool.state == ToolState::Compatible),
        tools, elapsed_milliseconds: started.elapsed().as_millis() as u64,
        maximum_elapsed_milliseconds: DEADLINE_MILLISECONDS,
        maximum_capture_bytes_per_stream: CAPTURE_PER_STREAM,
        source_probed: false, gpu_observed: false, acquisition_performed: false,
        application_outputs_created: false, native_qualified: false,
    })
}
/// Explicit execution prerequisite. Ordinary plans never call this observer.
pub fn require_compatible(configuration: &ManagedMusicVideoConfiguration, token: &CancellationToken) -> Result<ToolPins> {
    let report = observe(configuration, token)?;
    if !report.all_tools_compatible {
        return Err(Error::new(ErrorCategory::Dependency,
            "Managed preparation requires observed FFmpeg and ffprobe 8.0.1 before asset acquisition. Run video prepare-source doctor with the same request/settings and select matching --ffmpeg-executable and --ffprobe-executable paths."));
    }
    let mut tools = report.tools.into_iter();
    let ffmpeg = tools.next().and_then(|tool| tool.pin);
    let ffprobe = tools.next().and_then(|tool| tool.pin);
    match (ffmpeg, ffprobe) {
        (Some(ffmpeg), Some(ffprobe)) => Ok(ToolPins { ffmpeg, ffprobe }),
        _ => Err(Error::new(ErrorCategory::Internal, "compatible prerequisite report omitted its pins")),
    }
}
/// Bind the later recipe to the exact tools observed before any acquisition.
pub fn require_same_tools(pins: &ToolPins, ffmpeg: &AudioToolPin, ffprobe: &AudioToolPin) -> Result<()> {
    if &pins.ffmpeg != ffmpeg || &pins.ffprobe != ffprobe {
        return Err(Error::new(ErrorCategory::State, "mandatory FFmpeg/ffprobe selection or bytes changed after prerequisite observation"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn banner_identity_is_exact_and_never_accepts_another_tool_or_version() {
        assert_eq!(version(b"ffmpeg version 8.0.1 Copyright\n", "ffmpeg").as_deref(), Some("8.0.1"));
        assert_eq!(version(b"ffprobe version 8.0.1\n", "ffprobe").as_deref(), Some("8.0.1"));
        for banner in [b"ffmpeg version 8.0.2\n".as_slice(), b"ffmpeg version 8.0.1-vendor\n"] {
            assert_ne!(version(banner, "ffmpeg").as_deref(), Some("8.0.1"));
        }
        assert!(version(b"ffprobe version 8.0.1", "ffmpeg").is_none());
        assert!(version(b"ffmpeg version \xff", "ffmpeg").is_none());
    }

    #[cfg(unix)]
    mod local_protocol {
        use super::*;
        use std::os::unix::fs::PermissionsExt as _;
        fn executable(root: &std::path::Path, role: &str, selected_version: &str) -> std::path::PathBuf {
            let path = root.join(role);
            std::fs::write(&path, format!("#!/bin/sh\n[ \"$#\" -eq 1 ] && [ \"$1\" = -version ] || exit 19\nprintf '%s\\n' '{role} version {selected_version}'\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        }
        #[test]
        fn doctor_needs_no_source_model_or_cache_and_observes_both_selected_tools() {
            let root = tempfile::tempdir().unwrap();
            let settings = ManagedMusicVideoConfiguration {
                ffmpeg: Some(executable(root.path(), "ffmpeg", "8.0.1")),
                ffprobe: Some(executable(root.path(), "ffprobe", "8.0.2")),
                ..Default::default()
            };
            let report = observe(&settings, &CancellationToken::default()).unwrap();
            assert!(!report.all_tools_compatible);
            assert_eq!(report.tools[0].state, ToolState::Compatible);
            assert_eq!(report.tools[1].state, ToolState::VersionMismatch);
            assert!(!report.source_probed && !report.gpu_observed && !report.acquisition_performed);
            assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 2);
        }
        #[test]
        fn changed_tool_bytes_cannot_reuse_an_earlier_compatible_observation() {
            let root = tempfile::tempdir().unwrap();
            let settings = ManagedMusicVideoConfiguration {
                ffmpeg: Some(executable(root.path(), "ffmpeg", "8.0.1")),
                ffprobe: Some(executable(root.path(), "ffprobe", "8.0.1")),
                ..Default::default()
            };
            let pins = require_compatible(&settings, &CancellationToken::default()).unwrap();
            let mut changed = std::fs::read(settings.ffmpeg.as_ref().unwrap()).unwrap();
            changed.extend_from_slice(b"# different selected bytes\n");
            std::fs::write(settings.ffmpeg.as_ref().unwrap(), changed).unwrap();
            let current = local_ffmpeg_pin(settings.ffmpeg.as_deref(), "ffmpeg").unwrap();
            assert!(require_same_tools(&pins, &current, &pins.ffprobe).is_err());
        }
        #[test]
        fn invalid_explicit_path_is_not_replaced_and_cancellation_prevents_launch() {
            let root = tempfile::tempdir().unwrap();
            let settings = ManagedMusicVideoConfiguration {
                ffmpeg: Some(root.path().join("missing-ffmpeg")),
                ffprobe: Some(executable(root.path(), "ffprobe", "8.0.1")),
                ..Default::default()
            };
            let report = observe(&settings, &CancellationToken::default()).unwrap();
            assert_eq!(report.tools[0].state, ToolState::Unavailable);
            let token = CancellationToken::default(); token.cancel();
            assert!(observe(&settings, &token).is_err());
        }
    }
}
