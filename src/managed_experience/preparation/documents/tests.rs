//! Authored local packet controls; only synthetic Unix version-banner shims.
#![cfg(unix)]
use super::*;
fn packet()->(tempfile::TempDir,Prepared,Report) {
    let (temporary,prepared)=super::super::tests::prepared();
    let output=temporary.path().canonicalize().unwrap().join("preparation");
    let report=materialize(&prepared,&output,&CancellationToken::default()).unwrap();
    (temporary,prepared,report)
}
#[test]
fn exact_packet_readback_joins_three_private_files_and_frozen_native_bytes() {
    let (_root,prepared,report)=packet();
    let observed=observe(&report.artifact,&CancellationToken::default()).unwrap();
    assert_eq!(observed.configuration.sha256,prepared.configuration_sha256);
    assert_eq!(observed.request_sha256,prepared.request_sha256);
    assert_eq!(observed.state,"prepared_unqualified");
    assert!(!observed.media_processing_performed&&!observed.native_qualified);
    assert_eq!(std::fs::read_dir(&report.artifact.directory).unwrap().count(),3);
}
#[test]
fn missing_marker_wrong_marker_and_changed_configuration_never_become_ready() {
    let (_root,_prepared,report)=packet();let mut wrong=report.artifact.clone();wrong.receipt_sha256="e".repeat(64);
    assert!(observe(&wrong,&CancellationToken::default()).is_err());
    std::fs::write(&report.configuration.path,b"changed").unwrap();
    assert!(observe(&report.artifact,&CancellationToken::default()).is_err());
    std::fs::remove_file(report.artifact.directory.join("receipt.json")).unwrap();
    assert!(observe(&report.artifact,&CancellationToken::default()).is_err());
}
#[test]
fn extra_members_and_existing_output_refuse_without_overwrite() {
    let (_root,prepared,report)=packet();let old=std::fs::read(&report.configuration.path).unwrap();
    assert!(materialize(&prepared,&report.artifact.directory,&CancellationToken::default()).is_err());
    assert_eq!(std::fs::read(&report.configuration.path).unwrap(),old);
    std::fs::write(report.artifact.directory.join("extra.json"),b"extra").unwrap();
    assert!(observe(&report.artifact,&CancellationToken::default()).is_err());
}
#[test]
fn cancellation_or_source_overlap_never_creates_an_accepted_packet() {
    let (temporary,prepared)=super::super::tests::prepared();
    let output=temporary.path().canonicalize().unwrap().join("cancelled");
    let token=CancellationToken::default();token.cancel();
    assert!(materialize(&prepared,&output,&token).is_err());assert!(!output.exists());
    assert!(materialize(&prepared,&prepared.source.path,&CancellationToken::default()).is_err());
}
#[cfg(unix)]
#[test]
fn linked_or_public_members_cannot_masquerade_as_private_preparation() {
    use std::os::unix::fs::PermissionsExt;
    let (root,_prepared,report)=packet();
    std::fs::hard_link(&report.configuration.path,root.path().join("hardlink")).unwrap();
    assert!(observe(&report.artifact,&CancellationToken::default()).is_err());
    std::fs::remove_file(root.path().join("hardlink")).unwrap();
    std::fs::set_permissions(&report.configuration.path,std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(observe(&report.artifact,&CancellationToken::default()).is_err());
}
