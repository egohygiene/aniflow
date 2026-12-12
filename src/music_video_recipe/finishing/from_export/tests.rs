use super::*;
fn request()->Request {
    Request::from_json_slice(include_bytes!("../../../../docs/contracts/examples/finishing-from-export-request-v1.example.json")).unwrap()
}
#[test]
fn unaccepted_export_never_starts_media_or_creates_a_request_packet() {
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    let mut selected=request();selected.exported_run_directory=root.clone();
    std::fs::write(root.join("export.mp4"),b"not a native accepted run").unwrap();
    let packet=root.join("new-packet");
    assert!(plan(&selected,&CancellationToken::default()).is_err());
    assert!(prepare(&selected,&packet,&CancellationToken::default()).is_err());
    assert!(!packet.exists()&&!root.join("writer.lock").exists());
}
#[test]
fn cancellation_happens_before_export_or_asset_reads() {
    let token=CancellationToken::default();token.cancel();
    let error=plan(&request(),&token).unwrap_err();
    assert_eq!(error.category(),crate::ErrorCategory::Execution);
}
#[test]
fn unknown_fields_tuple_records_and_parent_traversal_refuse() {
    let base=serde_json::to_value(request()).unwrap();
    for case in 0..4 {
        let mut changed=base.clone();
        match case {
            0=>changed["unexpected"]=true.into(),
            1=>changed["settings"]=serde_json::json!([]),
            2=>changed["exported_run_directory"]="/synthetic/../outside".into(),
            _=>changed["settings"]["coordinator_schema"]="aniflow.finishing-coordinator-request/v999".into(),
        }
        assert!(Request::from_json_slice(&canonical_json_bytes(&changed).unwrap()).is_err());
    }
}
