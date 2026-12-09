use super::*;
use crate::frame_io::{copy_pinned_with_reserve, ensure_parent, identity, require_absent};
use crate::{ArtifactKind, ArtifactRole, ProviderInvocationArtifactBinding, ProviderInvocationRequest, StreamRole};
use std::io::Write;

fn port<'a>(values: &'a [ProviderInvocationArtifactBinding], name: &str, media: &str,
    role: ArtifactRole, stream: StreamRole) -> Result<&'a Path> {
    let found = values.iter().filter(|p| p.port == name).collect::<Vec<_>>();
    if found.len() != 1 { return Err(invalid("calendar native port missing or ambiguous")); }
    let p = found[0];
    if p.kind != ArtifactKind::File || p.artifact_role != role || p.stream_role != Some(stream) || p.artifact_type != media {
        return Err(invalid("calendar native port differs from its fixed profile"));
    }
    Ok(&p.path)
}
fn quota(root: &Path, value: &Intent, reserve: &crate::cache_v3::storage_guard::StorageGuard) -> Result<()> {
    reserve.check()?;
    let mut total = 0u64;
    let mut count = 0u8;
    for entry in std::fs::read_dir(root).map_err(|_| invalid("cannot observe private calendar work"))? {
        let entry = entry.map_err(|_| invalid("cannot inspect private calendar work"))?;
        let name = entry.file_name();
        let allowed = match name.to_str() {
            Some("subject.bin") => Some(value.subject_bytes),
            Some("subject.bin.ots" | "candidate.ots" | "candidate.ots.bak") => Some(MAX_PROOF),
            _ => None,
        }.ok_or_else(|| invalid("calendar client produced an unselected work member"))?;
        let metadata = std::fs::symlink_metadata(entry.path()).map_err(|_| invalid("calendar work metadata unavailable"))?;
        count = count.checked_add(1).ok_or_else(|| invalid("calendar work inventory overflow"))?;
        total = total.checked_add(metadata.len()).ok_or_else(|| invalid("calendar work byte count overflow"))?;
        if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > allowed || count > 4
            || total > value.request.maximum_working_bytes
        { return Err(invalid("calendar private work exceeded its fixed regular-file quota")); }
    }
    Ok(())
}
fn write_report(path: &Path, report: &Report, minimum_free: u64) -> Result<()> {
    let bytes = canonical_json_bytes(report)?;
    if bytes.len() as u64 > MAX_REPORT { return Err(invalid("calendar report exceeds 2 MiB")); }
    let parent = path.parent().ok_or_else(|| invalid("calendar report parent missing"))?;
    let guard = crate::cache_v3::storage_guard::StorageGuard::new(parent, minimum_free)?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
    let mut file = options.open(path).map_err(|_| invalid("cannot reserve fresh calendar report"))?;
    for chunk in bytes.chunks(65_536) {
        guard.check_destination(&file, chunk.len() as u64)?;
        file.write_all(chunk).map_err(|_| invalid("cannot write calendar report"))?;
    }
    file.sync_all().map_err(|_| invalid("cannot sync calendar report"))?;
    guard.check()?;
    local::sync(parent)
}
pub fn execute_invocation(request: &ProviderInvocationRequest) -> Result<()> {
    request.validate()?;
    if !cfg!(unix) { return Err(crate::Error::new(crate::ErrorCategory::Dependency,
        "selected calendar execution requires the existing Unix native process owner")); }
    let supplied = serde_json::to_value(&request.configuration.values).map_err(|_| invalid("invalid calendar native values"))?;
    let value: Intent = serde_json::from_value(supplied.clone()).map_err(|_| invalid("invalid closed calendar intent"))?;
    if serde_json::to_value(&value).map_err(|_| invalid("cannot encode calendar intent"))? != supplied
        || value.configuration()? != request.configuration
        || request.inputs.len() != (if value.previous_receipt.is_some() { 2 } else { 1 })
        || request.outputs.len() != 3
    { return Err(invalid("calendar native intent/port set differs from its exact lock")); }
    value.validate()?;
    let token = CancellationToken::default();
    recheck(&value, &token)?;
    let source = port(&request.inputs, "subject", "application/octet-stream", ArtifactRole::Intermediate, StreamRole::Attachment)?;
    let previous = if value.previous_receipt.is_some() {
        Some(port(&request.inputs, "previous", "application/vnd.opentimestamps.ots", ArtifactRole::Intermediate, StreamRole::Attachment)?)
    } else { None };
    let subject_out = port(&request.outputs, "subject", "application/octet-stream", ArtifactRole::Intermediate, StreamRole::Attachment)?;
    let proof_out = port(&request.outputs, "proof", "application/vnd.opentimestamps.ots", ArtifactRole::ValidationEvidence, StreamRole::TimedMetadata)?;
    let evidence = port(&request.outputs, "evidence", "application/vnd.aniflow.ots-calendar-report+json", ArtifactRole::RunEvidence, StreamRole::TimedMetadata)?;
    let parent = proof_out.parent().ok_or_else(|| invalid("calendar outputs require a parent"))?;
    if subject_out.parent() != Some(parent) || evidence.parent() != Some(parent)
        || subject_out == proof_out || subject_out == evidence || proof_out == evidence
        || identity(source, MAX_SUBJECT)? != (value.subject_sha256.clone(), value.subject_bytes)
    { return Err(invalid("calendar output siblings or exact source bytes differ")); }
    let original_root = match &value.request.source {
        Source::Stamp { bundle_directory, .. } => bundle_directory,
        Source::Upgrade { retained_directory, .. } => retained_directory,
    };
    for output in [subject_out, proof_out, evidence] {
        require_absent(output)?;
        for input in [Some(original_root.as_path()), Some(source), previous, Some(value.request.client.executable.as_path()),
            Some(value.request.provider_executable.as_path())].into_iter().flatten() {
            if output.starts_with(input) || input.starts_with(output) { return Err(invalid("calendar output overlaps selected input/tool")); }
        }
    }
    ensure_parent(parent)?;
    let work_parent = crate::frame_io::provider_work_parent(parent)?;
    for input in [original_root.as_path(), source, value.request.client.executable.as_path(), value.request.provider_executable.as_path()] {
        if work_parent.starts_with(input) || input.starts_with(&work_parent) { return Err(invalid("calendar work overlaps retained source/tool")); }
    }
    crate::video_assembly::require_storage(&work_parent, value.working_bytes()?, value.request.minimum_free_bytes)?;
    let scratch = tempfile::Builder::new().prefix(".ots-calendar-").tempdir_in(&work_parent)
        .map_err(|_| invalid("cannot reserve fresh calendar work"))?;
    let root = scratch.path().canonicalize().map_err(|_| invalid("cannot resolve calendar work"))?;
    let _retained = scratch.keep();
    let reserve = crate::cache_v3::storage_guard::StorageGuard::new(&root, value.request.minimum_free_bytes)?;
    let subject_pin = (value.subject_sha256.clone(), value.subject_bytes);
    let private_subject = root.join("subject.bin");
    copy_pinned_with_reserve(source, &private_subject, &subject_pin, MAX_SUBJECT, &token, value.request.minimum_free_bytes)?;
    let private_proof = if let (Some(previous), Some(receipt)) = (previous, &value.previous_receipt) {
        let path = root.join("candidate.ots");
        copy_pinned_with_reserve(previous, &path, &(receipt.proof_sha256.clone(), receipt.proof_bytes),
            MAX_PROOF, &token, value.request.minimum_free_bytes)?;
        path
    } else { root.join("subject.bin.ots") };
    let config = crate::audio_inspection::AudioInspectionConfiguration {
        schema: crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg: value.request.client.clone(), ffprobe: value.request.client.clone(),
        tool_timeout_milliseconds: 120_000, maximum_tool_output_bytes: 1_048_576,
    };
    let capture = crate::audio_inspection::process::run_tool_isolated_observing_normal_exit(
        &value.request.client, "ots-client", &intent::arguments(&value.request), &config, &token, &root,
        value.request.timeout_milliseconds, 1_048_576,
        if previous.is_some() { crate::audio_inspection::process::NormalExitPolicy::SuccessOrOne }
            else { crate::audio_inspection::process::NormalExitPolicy::SuccessOnly },
        &|| quota(&root, &value, &reserve),
    ).map_err(|e| e.map_tool(|_| invalid("selected calendar process unavailable, failed, cancelled or exceeded a bound; partial work remains unaccepted")))?;
    quota(&root, &value, &reserve)?;
    let bytes = intent::proof_bytes(&private_proof, &token)?;
    let (inspection, state) = intent::candidate(&value, &bytes, capture.exit_code, &token)?;
    let proof_pin = (inspection.proof_sha256.clone(), inspection.proof_byte_count);
    if identity(&private_subject, MAX_SUBJECT)? != subject_pin { return Err(invalid("calendar client changed copied subject")); }
    if let (Some(path), Some(receipt)) = (previous, &value.previous_receipt) {
        if identity(path, MAX_PROOF)? != (receipt.proof_sha256.clone(), receipt.proof_bytes)
            || identity(&root.join("candidate.ots.bak"), MAX_PROOF)? != (receipt.proof_sha256.clone(), receipt.proof_bytes)
        { return Err(invalid("upgrade did not preserve exact original proof/backup")); }
    }
    copy_pinned_with_reserve(&private_subject, subject_out, &subject_pin, MAX_SUBJECT, &token, value.request.minimum_free_bytes)?;
    copy_pinned_with_reserve(&private_proof, proof_out, &proof_pin, MAX_PROOF, &token, value.request.minimum_free_bytes)?;
    recheck(&value, &token)?;
    let report = Report { schema: REPORT_SCHEMA.into(), intent: value.clone(), provider_lock_sha256: request.provider_lock_sha256.clone(),
        subject_sha256: subject_pin.0, subject_bytes: subject_pin.1, proof_sha256: proof_pin.0, proof_bytes: proof_pin.1,
        client_exit_code: capture.exit_code, stdout_sha256: local::hash(&capture.capture.stdout), stdout_bytes: capture.capture.stdout.len() as u64,
        stderr_sha256: local::hash(&capture.capture.stderr), stderr_bytes: capture.capture.stderr.len() as u64,
        candidate_state: state, inspection, timestamp_state: "not_verified".into(), ownership: "not_established".into(),
        client_qualification: "selected_executable_pin_only; declared_v0.8.0_source_profile; transitive_runtime_dependencies_and_native_behavior_not_qualified".into() };
    write_report(evidence, &report, value.request.minimum_free_bytes)?;
    Ok(())
}
