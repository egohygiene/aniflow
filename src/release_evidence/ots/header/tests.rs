//! Authored synthetic offline controls; compiler/tests are NOT RUN.
use super::*;
use crate::destination::local;
use crate::release_evidence::{self as evidence, detached};
use std::fs;
fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
}
fn block_hash(bytes: &[u8]) -> String {
    // Independent fixture expression; the fixed genesis vector below also
    // checks byte order and double hashing against a published Bitcoin value.
    let first = Sha256::digest(bytes);
    let second = Sha256::digest(first);
    super::super::hex(&second.iter().rev().copied().collect::<Vec<_>>())
}
fn selected(bytes: &[u8], height: u32, file: PathBuf) -> HeaderSelection {
    HeaderSelection { file, sha256: local::hash(bytes), bitcoin_block_hash: block_hash(bytes), height }
}
struct Fixture {
    _temp: tempfile::TempDir, root: PathBuf, request: Request, header: Vec<u8>,
    original: PathBuf, bundle: PathBuf, supplied_proof: PathBuf,
}
fn fixture(mode: &str) -> Fixture {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let original = root.join("private-canary-subject");
    fs::write(&original, b"synthetic subject; no native media authority").unwrap();
    let subject_hash = local::hash(&fs::read(&original).unwrap());
    let bundle = root.join("bundle");
    let sealed = evidence::seal(&evidence::EvidenceRequest {
        schema: "aniflow.release-evidence-request/v1".into(), release_id: "fixture".into(), version: "v1".into(),
        subjects: vec![evidence::SubjectSelection {
            id: "subject".into(), role: evidence::SubjectRole::FinalDelivery,
            visibility: crate::destination::posting::MemberVisibility::Private, parents: Vec::new(),
            input: evidence::SubjectInput::DeclaredFile { file: original.clone(), expected_sha256: subject_hash.clone(),
                maximum_bytes: 4096, declared_origin: "synthetic declared bytes".into() }
        }], maximum_bundle_bytes: 16_777_216, minimum_free_bytes: 0
    }, &bundle, &CancellationToken::default()).unwrap();
    let digest = unhex(&subject_hash);
    let mut proof = super::super::MAGIC.to_vec();
    proof.extend([if mode == "unsupported" { 2 } else { 1 }, 8]);
    proof.extend(if mode == "mismatch" { vec![0xaa; 32] } else { digest.clone() });
    let commitment = if mode == "hash" {
        proof.push(8);
        Sha256::digest(&digest).to_vec()
    } else { digest };
    if mode == "pending" {
        let uri = b"https://calendar.example";
        proof.push(0); proof.extend(super::super::PENDING);
        proof.push((uri.len() + 1) as u8); proof.push(uri.len() as u8); proof.extend(uri);
    } else if mode == "unknown" {
        proof.push(0); proof.extend(b"unknown!"); proof.extend([1, 0]);
    } else {
        proof.push(0); proof.extend(super::super::BITCOIN); proof.extend([1, 42]);
    }
    let supplied_proof = root.join("private-canary-proof.ots");
    fs::write(&supplied_proof, &proof).unwrap();
    let pair = root.join("pair");
    let receipt = detached::retain(&detached::ProofRetentionRequest {
        schema: "aniflow.detached-proof-retention-request/v1".into(), bundle_directory: bundle.clone(),
        manifest_sha256: sealed.subject_manifest_sha256, subject: detached::ProofSubject::Subject { id: "subject".into() },
        proof_file: supplied_proof.clone(), expected_proof_sha256: local::hash(&proof), previous: None,
        maximum_subject_bytes: 4096, minimum_free_bytes: 0
    }, &pair, &CancellationToken::default()).unwrap();
    let mut header = vec![0; 80];
    header[..4].copy_from_slice(&1_u32.to_le_bytes());
    header[36..68].copy_from_slice(&commitment);
    header[68..72].copy_from_slice(&1_700_000_000_u32.to_le_bytes());
    let file = root.join("private-canary-header.bin"); fs::write(&file, &header).unwrap();
    let request = Request { schema: REQUEST_SCHEMA.into(), retained_directory: pair,
        receipt_sha256: local::hash(&local::bytes(&receipt).unwrap()),
        header: Some(selected(&header, 42, file)) };
    Fixture { _temp: temp, root, request, header, original, bundle, supplied_proof }
}
#[test]
fn known_genesis_header_checks_serialized_merkle_root_time_and_display_hash() {
    let bytes = unhex(concat!("01000000",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "3ba3edfd7a7b12b27ac72c3e67768f617fc81bc3888a51323a9fb8aa4b1e5e4a",
        "29ab5f49ffff001d1dac2b7c"));
    let mut pin = selected(&bytes, 0, PathBuf::from("/synthetic/genesis"));
    pin.bitcoin_block_hash = "000000000019d6689c085ae165831e934ff763ae46a2a6c172b3f1b60a8ce26f".into();
    let header = header_observation(&bytes, &pin).unwrap();
    assert_eq!(header.bitcoin_block_hash, pin.bitcoin_block_hash);
    assert_eq!(header.header_time_unix_seconds, 1_231_006_505);
    assert_eq!(header.merkle_root_hex, "3ba3edfd7a7b12b27ac72c3e67768f617fc81bc3888a51323a9fb8aa4b1e5e4a");
    pin.bitcoin_block_hash = header.bitcoin_block_hash.chars().rev().collect();
    assert!(header_observation(&bytes, &pin).is_err());
}
#[test]
fn actual_retained_subject_operation_path_and_header_join_without_original_sources() {
    let f = fixture("hash");
    let before = fs::read(f.request.retained_directory.join("receipt.json")).unwrap();
    let pair = inspection::inspect(&f.request.retained_directory, &f.request.receipt_sha256, &CancellationToken::default()).unwrap();
    assert_eq!(pair.proof.operation_count, 1);
    fs::remove_file(&f.original).unwrap(); fs::remove_file(&f.supplied_proof).unwrap(); fs::remove_dir_all(&f.bundle).unwrap();
    let report = verify_retained(&f.request, &CancellationToken::default()).unwrap();
    assert_eq!(report.header_binding, HeaderBinding::MatchesSelectedHeader);
    assert_eq!(report.matched_paths.len(), 1);
    assert_eq!(report.matched_paths[0].operation_path_sha256, pair.proof.attestations[0].operation_path_sha256);
    assert_eq!(report.matched_paths[0].commitment_sha256, report.header.as_ref().unwrap().merkle_root_sha256);
    assert_eq!(report.header.as_ref().unwrap().header_time_unix_seconds, 1_700_000_000);
    assert_eq!(report.timestamp_state, "not_verified_against_independently_trusted_chain");
    assert!(report.chain_verification.starts_with("not_performed;"));
    assert_eq!(report.ownership, "not_established");
    assert!(!serde_json::to_string(&report).unwrap().contains("private-canary"));
    assert_eq!(fs::read(f.request.retained_directory.join("receipt.json")).unwrap(), before);
}
#[test]
fn pending_unknown_unsupported_wrong_subject_and_missing_header_remain_distinct() {
    for (mode, expected) in [("pending", HeaderBinding::PendingCalendar),
        ("unknown", HeaderBinding::NoBitcoinAttestation), ("unsupported", HeaderBinding::ProofUnsupported),
        ("mismatch", HeaderBinding::SubjectMismatch)] {
        let f = fixture(mode);
        let report = verify_retained(&f.request, &CancellationToken::default()).unwrap();
        assert_eq!(report.header_binding, expected); assert!(report.matched_paths.is_empty());
    }
    let mut f = fixture("hash"); f.request.header = None;
    assert_eq!(verify_retained(&f.request, &CancellationToken::default()).unwrap().header_binding, HeaderBinding::NoHeaderSelected);
}
#[test]
fn matching_header_hash_alone_cannot_replace_selected_height_merkle_or_commitment() {
    let mut f = fixture("hash");
    f.request.header.as_mut().unwrap().height = 43;
    assert_eq!(verify_retained(&f.request, &CancellationToken::default()).unwrap().header_binding, HeaderBinding::NoAttestationAtSelectedHeight);
    f.header[36] ^= 1;
    let path = f.request.header.as_ref().unwrap().file.clone();
    fs::write(&path, &f.header).unwrap(); f.request.header = Some(selected(&f.header, 42, path));
    assert_eq!(verify_retained(&f.request, &CancellationToken::default()).unwrap().header_binding, HeaderBinding::MerkleRootMismatch);
    let f = fixture("hash");
    let pair = inspection::inspect(&f.request.retained_directory, &f.request.receipt_sha256, &CancellationToken::default()).unwrap();
    let header = header_observation(&f.header, f.request.header.as_ref().unwrap()).unwrap();
    let mut altered = pair.proof; altered.attestations[0].commitment_sha256 = "0".repeat(64);
    assert_eq!(evaluate(&altered, Some(&header), &CancellationToken::default()).unwrap().0, HeaderBinding::MerkleRootMismatch);
}
#[test]
fn exact_header_length_file_and_double_hash_pins_fail_closed_without_writes() {
    for mutation in 0..4 {
        let mut f = fixture("hash");
        let selected = f.request.header.as_mut().unwrap();
        match mutation {
            0 => selected.sha256 = "0".repeat(64),
            1 => selected.bitcoin_block_hash = "0".repeat(64),
            2 => { fs::write(&selected.file, &f.header[..79]).unwrap(); },
            _ => { f.header.push(0); fs::write(&selected.file, &f.header).unwrap(); }
        }
        let receipt = fs::read(f.request.retained_directory.join("receipt.json")).unwrap();
        assert!(verify_retained(&f.request, &CancellationToken::default()).is_err());
        assert_eq!(fs::read(f.request.retained_directory.join("receipt.json")).unwrap(), receipt);
    }
}
#[test]
fn current_subject_proof_receipt_membership_and_nonsymlink_header_are_required() {
    for mutation in 0..4 {
        let f = fixture("hash");
        match mutation {
            0 => fs::write(f.request.retained_directory.join("subject.bin"), b"changed").unwrap(),
            1 => fs::write(f.request.retained_directory.join("proof.ots"), b"changed").unwrap(),
            2 => fs::write(f.request.retained_directory.join("receipt.json"), b"changed").unwrap(),
            _ => fs::write(f.request.retained_directory.join("unexpected"), b"changed").unwrap(),
        }
        assert!(verify_retained(&f.request, &CancellationToken::default()).is_err());
    }
    #[cfg(unix)] {
        let f = fixture("hash"); let path = &f.request.header.as_ref().unwrap().file;
        let target = f.root.join("header-target"); fs::rename(path, &target).unwrap();
        std::os::unix::fs::symlink(target, path).unwrap();
        assert!(verify_retained(&f.request, &CancellationToken::default()).is_err());
    }
}
#[test]
fn restored_pair_reuses_exact_receipt_and_header_check_without_rewriting_history() {
    let f = fixture("hash"); let root = f.root.join("restored");
    let token = CancellationToken::default();
    detached::restoration::restore(&detached::restoration::RestoreRequest {
        schema: "aniflow.detached-proof-restore-request/v1".into(), source_directory: f.request.retained_directory.clone(),
        receipt_sha256: f.request.receipt_sha256.clone(), maximum_total_bytes: 16_777_216, minimum_free_bytes: 0
    }, &root, &token).unwrap();
    let mut request = f.request.clone(); request.retained_directory = root;
    let report = verify_retained(&request, &token).unwrap();
    assert_eq!(report.header_binding, HeaderBinding::MatchesSelectedHeader);
    assert_eq!(report.receipt_sha256, f.request.receipt_sha256);
    assert_eq!(fs::read(request.retained_directory.join("receipt.json")).unwrap(),
        fs::read(f.request.retained_directory.join("receipt.json")).unwrap());
}
#[test]
fn cancellation_and_supplied_trust_flags_never_create_chain_authority() {
    let f = fixture("hash"); let token = CancellationToken::default(); token.cancel();
    assert!(verify_retained(&f.request, &token).is_err());
    let original = serde_json::to_value(&f.request).unwrap();
    for mutation in 0..5 {
        let mut value = original.clone();
        match mutation {
            0 => value["chain_verified"] = serde_json::json!(true),
            1 => value["header"]["trusted"] = serde_json::json!(true),
            2 => { value.as_object_mut().unwrap().remove("header"); },
            3 => value["retained_directory"] = serde_json::json!("/private-canary/../pair"),
            _ => value["schema"] = serde_json::json!("aniflow.ots-selected-header-request/v999"),
        }
        assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    }
}
