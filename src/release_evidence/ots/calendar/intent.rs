use super::*;
use crate::frame_io::identity;
use crate::release_evidence::{detached, ots};
use std::io::Read;

pub(crate) fn selected(request: &Request, token: &CancellationToken) -> Result<(Intent, PathBuf, Option<PathBuf>)> {
    request.validate()?;
    cancelled(token)?;
    crate::audio_inspection::process::verify_pin(&request.client, "ots-client")
        .map_err(|_| invalid("selected OTS client is unavailable or its exact executable pin changed"))?;
    let (subject, pin, previous, proof) = match &request.source {
        Source::Stamp { bundle_directory, manifest_sha256, subject, .. } => {
            let (path, pin) = detached::selected_subject(bundle_directory, manifest_sha256, subject, MAX_SUBJECT, token)?;
            (path, pin, None, None)
        }
        Source::Upgrade { retained_directory, receipt_sha256 } => {
            let pair = detached::inspection::inspect(retained_directory, receipt_sha256, token)?;
            if !pair.subject_matches() || !pair.proof.attestations.iter().any(|a|
                matches!(a.detail, ots::AttestationDetail::PendingCalendar { .. }))
            { return Err(invalid("upgrade requires a supported bound retained pair with an actual pending calendar attestation")); }
            (retained_directory.join("subject.bin"), (pair.retained.subject_sha256.clone(), pair.retained.subject_bytes),
                Some(pair.retained), Some(retained_directory.join("proof.ots")))
        }
    };
    let value = Intent { schema: INTENT_SCHEMA.into(), request: request.clone(),
        subject_sha256: pin.0, subject_bytes: pin.1, previous_receipt: previous };
    value.validate()?;
    value.working_bytes()?;
    cancelled(token)?;
    Ok((value, subject, proof))
}
/// Reobserve the current selected bytes and tool, without launching a client.
pub fn intent(request: &Request, token: &CancellationToken) -> Result<Intent> {
    Ok(selected(request, token)?.0)
}
pub fn recheck(value: &Intent, token: &CancellationToken) -> Result<()> {
    value.validate()?;
    if intent(&value.request, token)? != *value { return Err(invalid("calendar source/pair/client changed after selection")); }
    Ok(())
}
pub(crate) fn proof_bytes(path: &Path, token: &CancellationToken) -> Result<Vec<u8>> {
    let before = identity(path, MAX_PROOF)?;
    if before.1 == 0 { return Err(invalid("calendar proof is empty")); }
    let mut file = crate::audio_inspection::process::open_regular(path)
        .map_err(|_| invalid("calendar proof requires a regular nonsymlink file"))?;
    let mut bytes = Vec::new();
    let mut chunk = [0u8; 65_536];
    loop {
        cancelled(token)?;
        let count = file.read(&mut chunk).map_err(|_| invalid("cannot read calendar proof"))?;
        if count == 0 { break; }
        if bytes.len().checked_add(count).is_none_or(|n| n > MAX_PROOF as usize) {
            return Err(invalid("calendar proof exceeds 1 MiB"));
        }
        bytes.extend_from_slice(&chunk[..count]);
    }
    if (local::hash(&bytes), bytes.len() as u64) != before || identity(path, MAX_PROOF)? != before {
        return Err(invalid("calendar proof changed during observation"));
    }
    Ok(bytes)
}
pub(crate) fn candidate(value: &Intent, bytes: &[u8], exit_code: i32, token: &CancellationToken) -> Result<(ots::ProofInspection, CandidateState)> {
    let allowed = if value.previous_receipt.is_some() { matches!(exit_code, 0 | 1) } else { exit_code == 0 };
    if !allowed { return Err(invalid("calendar client normal exit is outside its selected finite profile")); }
    let proof = ots::inspect(bytes, &value.subject_sha256, token)?;
    if proof.structure != ots::StructureState::Parsed || proof.subject_binding != ots::SubjectBinding::MatchesExpectedSha256 {
        return Err(invalid("calendar candidate is malformed, unsupported or not bound to the exact copied subject"));
    }
    if let Some(previous) = &value.previous_receipt {
        if previous.proof_sha256 == proof.proof_sha256 {
            return Err(invalid("upgrade did not produce distinct proof bytes; original pending pair remains unchanged"));
        }
        let Source::Upgrade { retained_directory, .. } = &value.request.source else {
            return Err(invalid("upgrade candidate has no exact retained predecessor"));
        };
        let old_bytes = proof_bytes(&retained_directory.join("proof.ots"), token)?;
        if (local::hash(&old_bytes), old_bytes.len() as u64) != (previous.proof_sha256.clone(), previous.proof_bytes) {
            return Err(invalid("upgrade predecessor proof changed during candidate observation"));
        }
        let old = ots::inspect(&old_bytes, &value.subject_sha256, token)?;
        if old.structure != ots::StructureState::Parsed || old.subject_binding != ots::SubjectBinding::MatchesExpectedSha256
            || proof.attestations.len() <= old.attestations.len()
            || !proof.attestations.iter().any(|a| !old.attestations.contains(a))
            || old.attestations.iter().any(|a| !proof.attestations.contains(a))
        { return Err(invalid("upgrade must preserve every evaluated prior attestation path and add an actual new path")); }
    }
    let state = if proof.attestations.iter().any(|a| matches!(a.detail, ots::AttestationDetail::BitcoinBlockHeader { .. })) {
        CandidateState::BitcoinAttestationPresent
    } else if proof.attestations.iter().any(|a| matches!(a.detail, ots::AttestationDetail::PendingCalendar { .. })) {
        CandidateState::PendingCalendar
    } else { CandidateState::NoSupportedAttestation };
    // Upstream's exit-one path indicates incomplete work. A contradictory
    // complete-looking candidate remains unaccepted rather than inferred valid.
    if exit_code == 1 && state == CandidateState::BitcoinAttestationPresent {
        return Err(invalid("exit-one upgrade candidate contradicts the bounded pending profile"));
    }
    Ok((proof, state))
}
pub(crate) fn arguments(request: &Request) -> Vec<std::ffi::OsString> {
    let mut args: Vec<std::ffi::OsString> = ["--no-cache","--no-default-whitelist","--no-bitcoin"]
        .into_iter().map(Into::into).collect();
    // Explicit -c on upgrade overrides proof-embedded URLs in the pinned
    // client. No automatic URI discovery, default calendars or wait loop.
    for uri in &request.calendars { args.push("--whitelist".into()); args.push(uri.into()); }
    args.push(if matches!(request.source, Source::Stamp { .. }) { "stamp" } else { "upgrade" }.into());
    for uri in &request.calendars { args.push("--calendar".into()); args.push(uri.into()); }
    args.push("--timeout".into()); args.push(request.calendar_timeout_seconds.to_string().into());
    if let Source::Stamp { minimum_calendar_replies, .. } = &request.source {
        args.push("-m".into()); args.push(minimum_calendar_replies.to_string().into());
        args.push("subject.bin".into());
    } else { args.push("candidate.ots".into()); }
    args
}
