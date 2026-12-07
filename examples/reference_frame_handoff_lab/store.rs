//! Local, single-writer experiment. No network, cloud submission or key access.
use super::model::*;
use aniflow::frame_extraction::{
    self, FrameExtractionConfiguration, FrameExtractionReport, FrameExtractionRequest,
};
use aniflow::frame_extraction::references::ReferenceManifest;
use aniflow::CancellationToken;
use serde::{de::DeserializeOwned, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

pub fn read_regular(path: &Path, limit: u64) -> LabResult<Vec<u8>> {
    let before = fs::symlink_metadata(path)?;
    if !before.is_file() || before.file_type().is_symlink() || before.len() > limit {
        return Err("expected a bounded regular input, without a symbolic-link leaf".into());
    }
    let mut bytes = Vec::new();
    let read_limit = limit.checked_add(1).ok_or("input limit overflows its bounded read")?;
    File::open(path)?.take(read_limit).read_to_end(&mut bytes)?;
    let after = fs::symlink_metadata(path)?;
    if bytes.len() as u64 > limit || bytes.len() as u64 != before.len()
        || after.len() != before.len() || !after.is_file() || after.file_type().is_symlink()
    {
        return Err("input changed or exceeded its finite bound".into());
    }
    Ok(bytes)
}
pub fn read_json<T: DeserializeOwned>(path: &Path) -> LabResult<T> {
    Ok(serde_json::from_slice(&read_regular(path, MAX_DOCUMENT)?)?)
}
fn write_new(path: &Path, bytes: &[u8]) -> LabResult<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}
fn write_json<T: Serialize>(path: &Path, value: &T) -> LabResult<()> {
    write_new(path, &json_bytes(value)?)
}
fn root_directory(path: &Path) -> LabResult<PathBuf> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err("lab root must be a regular existing directory".into());
    }
    Ok(path.canonicalize()?)
}
struct Lease(PathBuf);
impl Drop for Lease {
    fn drop(&mut self) { let _ = fs::remove_file(&self.0); }
}
fn lease(root: &Path) -> LabResult<Lease> {
    let path = root.join("writer.lock");
    write_new(&path, b"single-writer lab lease; inspect a crash-retained lock manually\n")?;
    Ok(Lease(path))
}
fn replace_state(root: &Path, state: &State) -> LabResult<()> {
    let next = root.join("state.next");
    write_json(&next, state)?;
    // Same-directory rename, not a power-loss or hostile-filesystem guarantee.
    fs::rename(next, root.join("state.json"))?;
    Ok(())
}
fn load(root: &Path) -> LabResult<(Handoff, PrivateRequest, State)> {
    let handoff: Handoff = read_json(&root.join("handoff.json"))?;
    let private: PrivateRequest = read_json(&root.join("private-request.json"))?;
    let state: State = read_json(&root.join("state.json"))?;
    private.validate_static()?;
    let raw_manifest = read_regular(&root.join("reference-manifest.json"), MAX_DOCUMENT)?;
    let manifest: ReferenceManifest = serde_json::from_slice(&raw_manifest)?;
    let raw_review = read_regular(&root.join("review.json"), MAX_DOCUMENT)?;
    let review: Review = serde_json::from_slice(&raw_review)?;
    let reconstructed = Handoff::from_review(
        &handoff.request_id, &raw_manifest, &manifest, &raw_review, &review,
    )?;
    if reconstructed != handoff {
        return Err("frozen reference/review snapshots no longer reconstruct the handoff".into());
    }
    if handoff.schema != "aniflow.reference-handoff-lab/v1"
        || !identifier(&handoff.request_id)
        || state.schema != "aniflow.reference-handoff-state-lab/v1"
        || state.handoff_sha256 != digest(&handoff)?
        || state.private_request_sha256 != digest(&private)?
        || !valid_digest(&state.handoff_sha256)
        || !valid_digest(&state.private_request_sha256)
        || (state.phase == Phase::Admitted) != state.admission.is_some()
    {
        return Err("retained handoff/private state differs from its bound identity".into());
    }
    for image in [&handoff.first, &handoff.last] {
        // The name came from ReferenceManifest::validate; recheck on readback.
        if image.filename != format!("frame-{:08}.png", image.sample_ordinal) {
            return Err("retained reference name is not a fixed generated filename".into());
        }
        let bytes = read_regular(&root.join("references").join(&image.filename), MAX_RETURNED)?;
        if sha256(&bytes) != image.sha256 || bytes.len() as u64 != image.byte_count {
            return Err("retained reference bytes changed".into());
        }
    }
    if let Some(admission) = &state.admission {
        validate_admission(admission)?;
        let submission = returned(root, &state, &private)?.ok_or("admission has no returned candidate")?;
        let report = read_regular(&report_path(root, &admission.report_sha256), MAX_RETURNED)?;
        if &admission_from_report(&report, &submission)? != admission {
            return Err("stored admission differs from retained owner evidence".into());
        }
    }
    Ok((handoff, private, state))
}
fn validate_admission(value: &Admission) -> LabResult<()> {
    if !valid_digest(&value.candidate_sha256) || !valid_digest(&value.report_sha256)
        || value.width == 0 || value.height == 0
        || !(1..=100_000).contains(&value.frame_count)
        || value.frame_period <= aniflow::temporal::RationalTime::ZERO
        || value.duration != value.frame_period.checked_mul(value.frame_count)?
    {
        return Err("admission summary is malformed or not a fixed positive media clock".into());
    }
    Ok(())
}
fn report_path(root: &Path, sha256: &str) -> PathBuf {
    root.join(format!("admission-report-{sha256}.json"))
}
fn admission_from_report(bytes: &[u8], submission: &Submission) -> LabResult<Admission> {
    let report: FrameExtractionReport = serde_json::from_slice(bytes)?;
    let period = report.media.temporal_inspection.video_timeline()?.frame_period
        .ok_or("actual extraction evidence omitted a fixed frame period")?;
    if report.schema != "aniflow.frame-extraction-report/v1"
        || report.source_sha256 != submission.candidate_sha256
        || report.source_byte_count != submission.candidate_bytes
        || report.media.temporal_inspection.source_sha256 != submission.candidate_sha256
        || report.media.temporal_inspection.source_size_bytes != submission.candidate_bytes
        || report.frame_count != report.media.frame_count
        || report.width != report.media.width || report.height != report.media.height
    {
        return Err("owner evidence does not bind the returned candidate and media observations".into());
    }
    let value = Admission {
        candidate_sha256: submission.candidate_sha256.clone(),
        report_sha256: sha256(bytes), width: report.width, height: report.height,
        frame_count: report.frame_count, frame_period: period,
        duration: period.checked_mul(report.frame_count)?,
    };
    validate_admission(&value)?;
    Ok(value)
}
pub fn prepare(
    root: &Path, request_id: &str, manifest_path: &Path, frames: &Path,
    review_path: &Path, private_path: &Path, now: u64,
) -> LabResult<PublicStatus> {
    let raw_manifest = read_regular(manifest_path, MAX_DOCUMENT)?;
    let manifest: ReferenceManifest = serde_json::from_slice(&raw_manifest)?;
    let raw_review = read_regular(review_path, MAX_DOCUMENT)?;
    let review: Review = serde_json::from_slice(&raw_review)?;
    let private: PrivateRequest = read_json(private_path)?;
    private.validate(now)?;
    let handoff = Handoff::from_review(request_id, &raw_manifest, &manifest, &raw_review, &review)?;
    let frames = root_directory(frames)?;
    let mut selected = Vec::new();
    for image in [&handoff.first, &handoff.last] {
        if selected.iter().any(|(name, _)| name == &image.filename) { continue; }
        let path = frames.join(&image.filename);
        let bytes = read_regular(&path, MAX_RETURNED)?;
        if bytes.len() as u64 != image.byte_count || sha256(&bytes) != image.sha256 {
            return Err("selected reference bytes differ from the exact reviewed manifest".into());
        }
        selected.push((image.filename.clone(), bytes));
    }
    if root.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("lab destination must not contain parent traversal".into());
    }
    let parent = root.parent().ok_or("lab needs an existing parent")?.canonicalize()?;
    let leaf = root.file_name().ok_or("lab needs a new explicit leaf")?;
    let root = parent.join(leaf);
    if root.starts_with(&frames) || frames.starts_with(&root) {
        return Err("lab destination must be disjoint from input reference images".into());
    }
    if fs::symlink_metadata(&root).is_ok() { return Err("lab destination already exists".into()); }
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)] {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(&root)?;
    let _lease = lease(&root)?;
    builder.create(root.join("references"))?;
    for (name, bytes) in &selected { write_new(&root.join("references").join(name), bytes)?; }
    write_new(&root.join("reference-manifest.json"), &raw_manifest)?;
    write_new(&root.join("review.json"), &raw_review)?;
    write_json(&root.join("handoff.json"), &handoff)?;
    write_json(&root.join("private-request.json"), &private)?;
    write_json(&root.join("state.json"), &State {
        schema: "aniflow.reference-handoff-state-lab/v1".into(),
        handoff_sha256: digest(&handoff)?, private_request_sha256: digest(&private)?,
        phase: Phase::Prepared, admission: None,
    })?;
    if read_regular(manifest_path, MAX_DOCUMENT)? != raw_manifest
        || read_regular(review_path, MAX_DOCUMENT)? != raw_review
        || read_json::<PrivateRequest>(private_path)? != private
    {
        return Err("caller inputs changed; partial new lab retained for inspection".into());
    }
    for (name, bytes) in &selected {
        if read_regular(&frames.join(name), MAX_RETURNED)? != *bytes {
            return Err("reference changed during preparation; partial lab retained".into());
        }
    }
    status(&root)
}
fn returned(root: &Path, state: &State, private: &PrivateRequest) -> LabResult<Option<Submission>> {
    let path = root.join("submission.json");
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
        Ok(_) => {}
    }
    let submission: Submission = read_json(&path)?;
    if submission.schema != "aniflow.reference-handoff-submission-lab/v1"
        || submission.handoff_sha256 != state.handoff_sha256
        || submission.private_request_sha256 != state.private_request_sha256
        || submission.submissions != 1 || !valid_digest(&submission.candidate_sha256)
        || !(1..=private.maximum_returned_bytes).contains(&submission.candidate_bytes)
    {
        return Err("submission record differs from the frozen request".into());
    }
    let bytes = read_regular(&root.join("candidate.mp4"), private.maximum_returned_bytes)
        .map_err(|_| "ambiguous local submission: inspect retained state; never resubmit automatically")?;
    if sha256(&bytes) != submission.candidate_sha256 || bytes.len() as u64 != submission.candidate_bytes {
        return Err("ambiguous or changed candidate; never resubmit automatically".into());
    }
    Ok(Some(submission))
}
pub fn status(root: &Path) -> LabResult<PublicStatus> {
    let root = root_directory(root)?;
    let (handoff, private, state) = load(&root)?;
    let submission = match returned(&root, &state, &private) {
        Ok(value) => value,
        Err(_) => return Ok(PublicStatus {
            schema: "aniflow.reference-handoff-status-lab/v1",
            request_id: handoff.request_id,
            handoff_sha256: state.handoff_sha256,
            state: "ambiguous-retained-submission",
            candidate_sha256: None, admission: None,
            external_generation_provider_called: false, human_review_authenticated: false,
        }),
    };
    if state.phase != Phase::Prepared && submission.is_none() {
        return Err("returned/admitted state has no matching candidate".into());
    }
    Ok(PublicStatus {
        schema: "aniflow.reference-handoff-status-lab/v1",
        request_id: handoff.request_id,
        handoff_sha256: state.handoff_sha256,
        state: match state.phase {
            Phase::Admitted => "admitted-by-existing-extraction-owner",
            _ if submission.is_some() => "returned-awaiting-admission",
            _ => "prepared",
        },
        candidate_sha256: submission.map(|s| s.candidate_sha256),
        admission: state.admission, external_generation_provider_called: false,
        human_review_authenticated: false,
    })
}
pub fn fake_submit(
    root: &Path, fixture: &Path, expected_sha256: &str, now: u64,
    interrupt_after_copy: bool,
) -> LabResult<PublicStatus> {
    let root = root_directory(root)?;
    let _lease = lease(&root)?;
    let (_, private, mut state) = load(&root)?;
    if let Some(previous) = returned(&root, &state, &private)? {
        if previous.candidate_sha256 != expected_sha256 {
            return Err("retry asks for a different fixture; create a new handoff".into());
        }
        // Cached acknowledgement may be read after deadline; no fresh submission.
        if state.phase != Phase::Admitted { state.phase = Phase::Returned; replace_state(&root, &state)?; }
        return status(&root);
    }
    if state.phase != Phase::Prepared { return Err("submission phase is incompatible".into()); }
    private.validate(now)?;
    if private.upload_approval.is_some() {
        return Err("this local fixture producer performs no upload; do not select remote authority".into());
    }
    let bytes = read_regular(fixture, private.maximum_returned_bytes)?;
    if bytes.is_empty() || !valid_digest(expected_sha256) || sha256(&bytes) != expected_sha256 {
        return Err("fixture is empty, changed or not exactly pinned".into());
    }
    let submission = Submission {
        schema: "aniflow.reference-handoff-submission-lab/v1".into(),
        handoff_sha256: state.handoff_sha256.clone(),
        private_request_sha256: state.private_request_sha256.clone(),
        candidate_sha256: expected_sha256.into(), candidate_bytes: bytes.len() as u64,
        submissions: 1,
    };
    // Reserve the request before copying. A crash between these files is ambiguous.
    write_json(&root.join("submission.json"), &submission)?;
    write_new(&root.join("candidate.mp4"), &bytes)?;
    if read_regular(fixture, private.maximum_returned_bytes)? != bytes {
        return Err("fixture changed; retained submission is not silently retried".into());
    }
    if interrupt_after_copy { return Err("injected interrupted acknowledgement; result retained".into()); }
    state.phase = Phase::Returned;
    replace_state(&root, &state)?;
    status(&root)
}
pub fn admit(
    root: &Path, configuration: &Path, aniflow_executable: &Path,
    run_parent: &Path, resume_run: Option<&Path>,
) -> LabResult<PublicStatus> {
    let root = root_directory(root)?;
    let _lease = lease(&root)?;
    let (_, private, mut state) = load(&root)?;
    let submission = returned(&root, &state, &private)?.ok_or("no returned candidate")?;
    if state.phase == Phase::Admitted { return status(&root); }
    let candidate = root.join("candidate.mp4");
    let settings = FrameExtractionConfiguration::from_json_slice(&read_regular(configuration, 65_536)?)?;
    let request = FrameExtractionRequest::new(&candidate, settings, aniflow_executable);
    let token = CancellationToken::default();
    // Only the existing production owner launches/probes/decodes and accepts media.
    let outcome = if let Some(run) = resume_run {
        frame_extraction::resume(request, run, &token, |_| {})?
    } else {
        frame_extraction::run(request, Some(run_parent.to_path_buf()), &token, |_| {})?
    };
    let evidence = outcome.outputs.iter().find(|o| o.id == "extraction_evidence")
        .ok_or("actual extraction outcome omitted evidence")?;
    let report_bytes = read_regular(&evidence.path, MAX_RETURNED)?;
    if sha256(&report_bytes) != evidence.sha256 {
        return Err("accepted extraction evidence changed before readback".into());
    }
    let admission = admission_from_report(&report_bytes, &submission)?;
    returned(&root, &state, &private)?.ok_or("candidate disappeared during admission")?;
    let retained = report_path(&root, &admission.report_sha256);
    if fs::symlink_metadata(&retained).is_ok() {
        if read_regular(&retained, MAX_RETURNED)? != report_bytes {
            return Err("retained owner report differs from accepted bytes".into());
        }
    } else {
        write_new(&retained, &report_bytes)?;
    }
    state.admission = Some(admission);
    state.phase = Phase::Admitted;
    replace_state(&root, &state)?;
    status(&root)
}
