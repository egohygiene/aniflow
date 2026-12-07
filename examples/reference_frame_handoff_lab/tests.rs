//! Synthetic protocol controls, authored/unrun; no native/media qualification.
use super::{model::*, store};
use aniflow::frame_extraction::references::{ReferenceImage, ReferenceManifest, SamplingPolicy};
use aniflow::temporal::{RationalTime, TimeRange};
use std::{fs, path::PathBuf};

fn crc32(bytes: &[u8]) -> u32 {
    let mut value = !0u32;
    for byte in bytes {
        value ^= u32::from(*byte);
        for _ in 0..8 { value = (value >> 1) ^ (0xedb8_8320 & (0u32.wrapping_sub(value & 1))); }
    }
    !value
}
fn png(rgb: [u8; 3]) -> Vec<u8> {
    let mut output = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], body: &[u8]| {
        output.extend_from_slice(&(body.len() as u32).to_be_bytes());
        output.extend_from_slice(kind); output.extend_from_slice(body);
        let mut checked = kind.to_vec(); checked.extend_from_slice(body);
        output.extend_from_slice(&crc32(&checked).to_be_bytes());
    };
    let mut header = Vec::new();
    header.extend_from_slice(&2u32.to_be_bytes()); header.extend_from_slice(&2u32.to_be_bytes());
    header.extend_from_slice(&[8, 2, 0, 0, 0]); chunk(b"IHDR", &header);
    let mut raw = Vec::new();
    for _ in 0..2 { raw.push(0); for _ in 0..2 { raw.extend_from_slice(&rgb); } }
    let length = raw.len() as u16;
    let mut compressed = vec![0x78, 0x01, 0x01];
    compressed.extend_from_slice(&length.to_le_bytes());
    compressed.extend_from_slice(&(!length).to_le_bytes()); compressed.extend_from_slice(&raw);
    let (mut a, mut b) = (1u32, 0u32);
    for byte in raw { a = (a + u32::from(byte)) % 65521; b = (b + a) % 65521; }
    compressed.extend_from_slice(&((b << 16) | a).to_be_bytes());
    chunk(b"IDAT", &compressed); chunk(b"IEND", &[]);
    output
}
struct Fixture {
    _temp: tempfile::TempDir, root: PathBuf, frames: PathBuf, manifest: PathBuf,
    review: PathBuf, private: PathBuf, returned: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap(); let root = temp.path().canonicalize().unwrap();
        let frames = root.join("frames"); fs::create_dir(&frames).unwrap();
        let period = RationalTime::new(1, 2).unwrap();
        let policy = SamplingPolicy { schema: "aniflow.reference-sampling/v1".into(),
            every_n_frames: 1, maximum_samples: 2, include_first: true,
            include_last: true, overflow: "reject".into() };
        let images = policy.select(2).unwrap().into_iter().enumerate().map(|(i, selected)| {
            let rgb = if i == 0 { [10, 20, 30] } else { [30, 20, 10] };
            let bytes = png(rgb); let filename = format!("frame-{i:08}.png");
            fs::write(frames.join(&filename), &bytes).unwrap();
            ReferenceImage { sample_ordinal: i as u64, source_ordinal: selected.source_ordinal,
                source_time: TimeRange::new(period.checked_mul(i as u64).unwrap(), period.checked_mul(i as u64 + 1).unwrap()).unwrap(),
                reasons: selected.reasons, filename, sha256: sha256(&bytes),
                byte_count: bytes.len() as u64, decoded_rgb24_sha256: sha256(&rgb.repeat(4)) }
        }).collect();
        let tool = |id: &str| aniflow::audio_inspection::AudioToolObservation {
            id: id.into(), version: "8.0.1".into(), sha256: "d".repeat(64) };
        let manifest_value = ReferenceManifest { schema: "aniflow.reference-manifest/v1".into(),
            source_sha256: "a".repeat(64), source_byte_count: 1000, source_frames: 2,
            source_period: period, width: 2, height: 2, policy, ffmpeg: tool("ffmpeg"),
            ffprobe: tool("ffprobe"), images,
            conversion: "explicit_bt709_source_to_full_range_rgb24".into(), native_qualified: false };
        let manifest_bytes = json_bytes(&manifest_value).unwrap();
        let manifest = root.join("manifest.json"); fs::write(&manifest, &manifest_bytes).unwrap();
        let review = root.join("review.json");
        fs::write(&review, json_bytes(&Review {
            schema: "aniflow.reference-handoff-review-lab/v1".into(),
            manifest_sha256: sha256(&manifest_bytes),
            selected_sha256: manifest_value.images.iter().map(|i| i.sha256.clone()).collect(),
            reviewer: "synthetic-fixture-reviewer-not-a-human-approval".into(),
            reviewed_at: "2026-12-07T12:00:00Z".into(), decision: "reviewed-for-handoff".into(),
        }).unwrap()).unwrap();
        let private = root.join("private.json");
        fs::write(&private, json_bytes(&PrivateRequest {
            schema: "aniflow.reference-handoff-private-lab/v1".into(),
            producer_label: "PRIVATE-PRODUCER-CANARY".into(), account_label: "PRIVATE-ACCOUNT-CANARY".into(),
            prompt: "PRIVATE-PROMPT-CANARY".into(), upload_approval: None, spending_approval: None,
            maximum_cost_minor: 0, currency: "USD".into(), deadline_unix_seconds: 2000,
            maximum_attempts: 1, maximum_returned_bytes: 1024,
        }).unwrap()).unwrap();
        let returned = root.join("return.media");
        fs::write(&returned, b"synthetic transport bytes; deliberately not native video").unwrap();
        Self { _temp: temp, root, frames, manifest, review, private, returned }
    }
    fn workspace(&self) -> PathBuf { self.root.join("lab") }
    fn prepare(&self) -> LabResult<PublicStatus> {
        store::prepare(&self.workspace(), "fixture-001", &self.manifest, &self.frames, &self.review, &self.private, 1000)
    }
    fn pin(&self) -> String { sha256(&fs::read(&self.returned).unwrap()) }
}
#[test]
fn reviewed_endpoints_preserve_original_bytes_and_export_no_private_material() {
    let f = Fixture::new(); let before = fs::read(&f.manifest).unwrap();
    let status = f.prepare().unwrap(); assert_eq!(status.state, "prepared");
    let handoff: Handoff = store::read_json(&f.workspace().join("handoff.json")).unwrap();
    assert_eq!(handoff.first.source_ordinal, 0); assert_eq!(handoff.last.source_ordinal, 1);
    assert_ne!(handoff.first.source_time, handoff.last.source_time);
    assert_eq!(fs::read(&f.manifest).unwrap(), before);
    let portable = format!("{}{}", serde_json::to_string(&status).unwrap(), serde_json::to_string(&handoff).unwrap());
    for secret in ["PRIVATE-PROMPT", "PRIVATE-ACCOUNT", "PRIVATE-PRODUCER", f.root.to_str().unwrap()] {
        assert!(!portable.contains(secret));
    }
    assert!(!status.external_generation_provider_called); assert!(!status.human_review_authenticated);
}
#[test]
fn review_digest_order_and_shifted_timing_are_refused_without_a_workspace() {
    for mutation in 0..3 {
        let f = Fixture::new();
        if mutation < 2 {
            let mut review: Review = store::read_json(&f.review).unwrap();
            if mutation == 0 { review.manifest_sha256 = "f".repeat(64); } else { review.selected_sha256.reverse(); }
            fs::write(&f.review, json_bytes(&review).unwrap()).unwrap();
        } else {
            let mut manifest: ReferenceManifest = store::read_json(&f.manifest).unwrap();
            manifest.images[1].source_time = manifest.images[0].source_time;
            fs::write(&f.manifest, json_bytes(&manifest).unwrap()).unwrap();
        }
        assert!(f.prepare().is_err()); assert!(!f.workspace().exists());
    }
}
#[test]
fn missing_spending_authority_expired_deadline_and_unbounded_attempts_refuse() {
    for mutation in 0..4 {
        let f = Fixture::new(); let mut p: PrivateRequest = store::read_json(&f.private).unwrap();
        match mutation { 0 => p.maximum_cost_minor = 1, 1 => p.deadline_unix_seconds = 999,
            2 => p.maximum_attempts = 2, _ => p.maximum_returned_bytes = MAX_RETURNED + 1 }
        fs::write(&f.private, json_bytes(&p).unwrap()).unwrap();
        assert!(f.prepare().is_err()); assert!(!f.workspace().exists());
    }
}
#[test]
fn interrupted_ack_reuses_one_reserved_submission_even_after_deadline() {
    let f = Fixture::new(); f.prepare().unwrap();
    assert!(store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 1000, true).is_err());
    let candidate = fs::read(f.workspace().join("candidate.mp4")).unwrap();
    assert_eq!(store::status(&f.workspace()).unwrap().state, "returned-awaiting-admission");
    let result = store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 3000, false).unwrap();
    assert_eq!(result.state, "returned-awaiting-admission");
    assert!(result.admission.is_none());
    let submission: Submission = store::read_json(&f.workspace().join("submission.json")).unwrap();
    assert_eq!(submission.submissions, 1);
    store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 4000, false).unwrap();
    assert_eq!(fs::read(f.workspace().join("candidate.mp4")).unwrap(), candidate);
}
#[test]
fn partial_reserved_response_is_ambiguous_and_never_submitted_again() {
    let f = Fixture::new(); f.prepare().unwrap();
    store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 1000, false).unwrap();
    fs::remove_file(f.workspace().join("candidate.mp4")).unwrap();
    assert_eq!(store::status(&f.workspace()).unwrap().state, "ambiguous-retained-submission");
    assert!(store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 1000, false).is_err());
    assert!(!f.workspace().join("candidate.mp4").exists());
}
#[test]
fn changed_private_request_or_retained_image_refuses_before_submission() {
    for image in [false, true] {
        let f = Fixture::new(); f.prepare().unwrap();
        if image { fs::write(f.workspace().join("references/frame-00000000.png"), b"changed").unwrap(); }
        else {
            let path = f.workspace().join("private-request.json");
            let mut p: PrivateRequest = store::read_json(&path).unwrap(); p.prompt.push_str("-changed");
            fs::write(path, json_bytes(&p).unwrap()).unwrap();
        }
        assert!(store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 1000, false).is_err());
        assert!(!f.workspace().join("submission.json").exists());
    }
}
#[test]
fn changed_fixture_pin_and_existing_destination_are_preserved() {
    let f = Fixture::new(); f.prepare().unwrap();
    assert!(f.prepare().is_err());
    assert!(store::fake_submit(&f.workspace(), &f.returned, &"f".repeat(64), 1000, false).is_err());
    assert!(!f.workspace().join("submission.json").exists());
}
#[test]
fn unknown_private_fields_fail_closed() {
    let f = Fixture::new();
    let mut value: serde_json::Value = store::read_json(&f.private).unwrap();
    value["implicit_upload"] = serde_json::json!(true);
    fs::write(&f.private, serde_json::to_vec(&value).unwrap()).unwrap();
    assert!(f.prepare().is_err());
}
#[cfg(unix)]
#[test]
fn symlinked_fixture_and_concurrent_writer_refuse_without_submission() {
    let f = Fixture::new(); f.prepare().unwrap();
    let linked = f.root.join("linked.media");
    std::os::unix::fs::symlink(&f.returned, &linked).unwrap();
    assert!(store::fake_submit(&f.workspace(), &linked, &f.pin(), 1000, false).is_err());
    fs::write(f.workspace().join("writer.lock"), b"another writer").unwrap();
    assert!(store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 1000, false).is_err());
    assert!(!f.workspace().join("submission.json").exists());
}
#[test]
fn missing_native_tools_cannot_mark_a_returned_fixture_admitted() {
    let f = Fixture::new(); f.prepare().unwrap();
    store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 1000, false).unwrap();
    assert!(store::admit(&f.workspace(), &f.root.join("absent-extraction.json"),
        &f.root.join("absent-aniflow"), &f.root, None).is_err());
    let state: State = store::read_json(&f.workspace().join("state.json")).unwrap();
    assert_eq!(state.phase, Phase::Returned); assert!(state.admission.is_none());
}

#[test]
fn changed_frozen_manifest_or_review_is_refused_on_readback() {
    for manifest in [false, true] {
        let f = Fixture::new(); f.prepare().unwrap();
        let path = f.workspace().join(if manifest { "reference-manifest.json" } else { "review.json" });
        let mut value: serde_json::Value = store::read_json(&path).unwrap();
        if manifest { value["width"] = serde_json::json!(4); }
        else { value["reviewer"] = serde_json::json!("changed reviewer"); }
        fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(store::status(&f.workspace()).is_err());
        assert!(store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 1000, false).is_err());
        assert!(!f.workspace().join("submission.json").exists());
    }
}
#[test]
fn editable_state_cannot_publish_private_or_unsupported_admission_claims() {
    for report_hash in ["PRIVATE-PATH-CANARY".to_string(), "e".repeat(64)] {
        let f = Fixture::new(); f.prepare().unwrap();
        store::fake_submit(&f.workspace(), &f.returned, &f.pin(), 1000, false).unwrap();
        let path = f.workspace().join("state.json");
        let mut state: State = store::read_json(&path).unwrap();
        state.phase = Phase::Admitted;
        let period = RationalTime::new(1, 2).unwrap();
        state.admission = Some(Admission { candidate_sha256: f.pin(), report_sha256: report_hash,
            width: 2, height: 2, frame_count: 2, frame_period: period,
            duration: period.checked_mul(2).unwrap() });
        fs::write(&path, json_bytes(&state).unwrap()).unwrap();
        // A malformed public digest refuses; a valid-looking digest without the
        // actual retained owner report refuses too. Neither becomes public status.
        assert!(store::status(&f.workspace()).is_err());
    }
}
