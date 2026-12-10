//! Wholly synthetic FFprobe protocol fixture, never native media qualification.
use aniflow::audio_inspection::AudioToolPin;
use aniflow::temporal::read_only::{Limits, Request};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy)]
pub enum Mode {
    Valid, ValidAudio, BadVersion, MalformedInventory, WrongFormat, OversizedGeometry,
    VariableClock, Flood, Diagnostic, Busy, MutateSource,
    Hdr, Alpha, Rotation, UnsupportedAudio,
}

pub struct Fixture {
    pub root: tempfile::TempDir,
    pub source: PathBuf,
    pub probe: PathBuf,
}
fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
impl Fixture {
    pub fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().canonicalize().unwrap();
        let source = parent.join("source words Ω.mp4");
        let probe = parent.join("fake-ffprobe");
        std::fs::write(&source, b"synthetic source protocol stub, not media").unwrap();
        Self { root, source, probe }
    }
    pub fn pin(&self, mode: Mode) -> AudioToolPin {
        let raw: Value = serde_json::from_str(if matches!(mode, Mode::ValidAudio | Mode::UnsupportedAudio) {
            include_str!("../fixtures/temporal/synchronized-audio-video.json")
        } else {
            include_str!("../fixtures/temporal/cfr-integer-30.json")
        }).unwrap();
        let mut inventory = raw["inventory"].clone();
        inventory["format"] = json!({"format_name": "mov,mp4,m4a,3gp,3g2,mj2"});
        let video = &mut inventory["streams"][0];
        for (key, value) in [
            ("coded_width", json!(16)), ("coded_height", json!(16)),
            ("sample_aspect_ratio", json!("1:1")), ("color_range", json!("tv")),
            ("color_space", json!("bt709")), ("color_primaries", json!("bt709")),
            ("color_transfer", json!("bt709")), ("field_order", json!("progressive")),
        ] {
            video[key] = value;
        }
        if matches!(mode, Mode::WrongFormat) {
            inventory["format"]["format_name"] = "hls".into();
        }
        if matches!(mode, Mode::OversizedGeometry) {
            inventory["streams"][0]["coded_width"] = 100_000.into();
            inventory["streams"][0]["coded_height"] = 100_000.into();
        }
        match mode {
            Mode::Hdr => inventory["streams"][0]["color_transfer"] = "smpte2084".into(),
            Mode::Alpha => inventory["streams"][0]["pix_fmt"] = "rgba".into(),
            Mode::Rotation => inventory["streams"][0]["tags"] = json!({"rotate":"90"}),
            Mode::UnsupportedAudio => inventory["streams"][1]["codec_name"] = "opus".into(),
            _ => {}
        }
        let mut frames = raw["observations"][0]["frames"].clone();
        for frame in frames["frames"].as_array_mut().unwrap() {
            for key in ["width", "height", "pix_fmt", "sample_aspect_ratio", "color_range",
                        "color_space", "color_primaries", "color_transfer"] {
                frame[key] = inventory["streams"][0][key].clone();
            }
            for key in ["interlaced_frame", "crop_left", "crop_right", "crop_top", "crop_bottom"] {
                frame[key] = 0.into();
            }
        }
        if matches!(mode, Mode::VariableClock) {
            frames["frames"][2]["pkt_duration"] = 2.into();
        }
        let packets = raw["observations"][0]["packets"].clone();
        let inventory_text = if matches!(mode, Mode::MalformedInventory) {
            "{not-json".to_owned()
        } else if matches!(mode, Mode::Flood) {
            "x".repeat(100_000)
        } else {
            serde_json::to_string(&inventory).unwrap()
        };
        let banner = if matches!(mode, Mode::BadVersion) {
            "ffprobe version 8.0.2"
        } else { "ffprobe version 8.0.1" };
        let busy = if matches!(mode, Mode::Busy) { "while :; do :; done\n" } else { "" };
        let diagnostic = if matches!(mode, Mode::Diagnostic) {
            "printf '%s' 'private-diagnostic-sentinel' >&2\n"
        } else { "" };
        let mutate = if matches!(mode, Mode::MutateSource) {
            format!("printf '%s' changed > {}\n", quote(self.source.to_str().unwrap()))
        } else { String::new() };
        let frame_response = if matches!(mode, Mode::ValidAudio | Mode::UnsupportedAudio) {
            format!("case \" $* \" in *' -select_streams 8 '*) printf '%s' {};; *) printf '%s' {};; esac",
                quote(&serde_json::to_string(&raw["observations"][1]["frames"]).unwrap()),
                quote(&serde_json::to_string(&frames).unwrap()))
        } else {
            format!("printf '%s' {}", quote(&serde_json::to_string(&frames).unwrap()))
        };
        let packet_response = if matches!(mode, Mode::ValidAudio | Mode::UnsupportedAudio) {
            format!("case \" $* \" in *' -select_streams 8 '*) printf '%s' {};; *) printf '%s' {};; esac",
                quote(&serde_json::to_string(&raw["observations"][1]["packets"]).unwrap()),
                quote(&serde_json::to_string(&packets).unwrap()))
        } else {
            format!("printf '%s' {}", quote(&serde_json::to_string(&packets).unwrap()))
        };
        let mut coded = frames.clone();
        coded["streams"] = inventory["streams"].clone();
        let coded_response = format!("printf '%s' {}", quote(&serde_json::to_string(&coded).unwrap()));
        let script = format!(
            "#!/bin/sh\n\
             test -z \"${{HOME+x}}\" || exit 91\n\
             test -z \"${{FFREPORT+x}}\" || exit 92\n\
             {busy}{diagnostic}\
             case \"$1\" in -version) printf '%s\\n' {}; exit 0;; esac\n\
             case \" $* \" in *' -protocol_whitelist file '*) ;; *) exit 93;; esac\n\
             case \" $* \" in *' -f mov '*) ;; *) exit 94;; esac\n\
             case \" $* \" in *' -enable_drefs 0 '*) ;; *) exit 95;; esac\n\
             case \" $* \" in *' -use_absolute_path 0 '*) ;; *) exit 96;; esac\n\
             case \" $* \" in *' -apply_cropping 0 '*) {coded_response};;\n\
             *' -show_streams '*)\n\
               case \" $* \" in *' -nofind_stream_info '*) ;; *) exit 97;; esac\n\
               printf '%s' {};;\n\
             *' -show_frames '*) {frame_response};;\n\
             *' -show_packets '*) {mutate}{packet_response};;\n\
             *) exit 98;; esac\n",
            quote(banner), quote(&inventory_text),
        );
        std::fs::write(&self.probe, script.as_bytes()).unwrap();
        std::fs::set_permissions(&self.probe, std::fs::Permissions::from_mode(0o755)).unwrap();
        AudioToolPin {
            executable: self.probe.clone(), version: "8.0.1".into(),
            sha256: format!("{:x}", Sha256::digest(script.as_bytes())),
        }
    }
    pub fn request(&self, mode: Mode) -> Request {
        Request {
            source_video: self.source.clone(), ffprobe: self.pin(mode),
            selection: serde_json::from_value(json!({
                "video_stream": 7, "audio_stream": if matches!(mode, Mode::ValidAudio | Mode::UnsupportedAudio) { Some(8) } else { None },
                "no_audio": !matches!(mode, Mode::ValidAudio | Mode::UnsupportedAudio),
                "discard_streams": [],
            })).unwrap(),
            limits: Limits::default(),
        }
    }
    pub fn inventory(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let mut files = std::fs::read_dir(self.root.path()).unwrap()
            .map(|e| e.unwrap().path()).collect::<Vec<_>>();
        files.sort();
        files.into_iter().map(|path| {
            let bytes = std::fs::read(&path).unwrap();
            (path, bytes)
        }).collect()
    }
}
