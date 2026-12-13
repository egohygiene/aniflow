use super::*;

fn request() -> Request {
    let mut value: serde_json::Value = serde_json::from_str(include_str!(
        "../../../docs/contracts/examples/upscayl-storage-preflight-request-v1.example.json"
    )).unwrap();
    value["source"] = serde_json::json!({
        "width": 32, "height": 16, "frame_count": 4,
        "frame_rate_numerator": 30000, "frame_rate_denominator": 1001
    });
    value["frames_per_checkpoint"] = 2.into();
    serde_json::from_value(value).unwrap()
}
fn item<'a>(report: &'a Report, role: &str) -> &'a Item {
    report.items.iter().find(|i| i.role == role).unwrap()
}

#[test]
fn model_free_geometry_preserves_native_four_and_requested_two_and_exact_clock() {
    let report = estimate(&request()).unwrap();
    assert_eq!((report.geometry.requested_width, report.geometry.requested_height), (64, 32));
    assert_eq!((report.geometry.native_width, report.geometry.native_height), (128, 64));
    assert_eq!((report.geometry.duration_numerator, report.geometry.duration_denominator), (4004, 30000));
    assert_eq!(report.geometry.native_rgb24_bytes_per_image, 128 * 64 * 3);
    assert_eq!(report.geometry.native_float32_rgb_bytes_per_image, 128 * 64 * 3 * 4);
    assert!(!report.geometry.native_intermediate_png_written_by_current_adapter);
    assert!(!report.source_scan_performed);
    assert!(!report.free_space_observed);
    assert!(!report.processing_authorized);
    assert!(!report.native_qualified);
    assert_eq!(report.output_reuse_authority, "none");
    assert!(report.prerequisites.iter().all(|p| p.state == PrerequisiteState::Unverified));
}

#[test]
fn png_allowance_does_not_use_compressed_source_video_length() {
    let r = request();
    let report = estimate(&r).unwrap();
    let scanlines = (32 * 3 + 1) * 16_u64;
    assert_eq!(report.geometry.input_png_allowance_bytes, scanlines + scanlines.div_ceil(100) + 65_536);
    assert_eq!(item(&report, "extracted-pngs").fresh_additional_allowance_bytes,
               12 * report.geometry.input_png_allowance_bytes);
    assert_eq!(item(&report, "upscaled-candidate-and-accepted-pngs").fresh_additional_allowance_bytes,
               12 * report.geometry.output_png_allowance_bytes);
}

#[test]
fn supplied_reuse_claim_changes_only_conditional_scenario_not_free_comparison() {
    let original = estimate(&request()).unwrap();
    let mut changed = request();
    changed.existing_frame_claims = ExistingFrameClaims {
        extracted_frames: 2, extracted_bytes: 1000,
        upscaled_frames: 1, upscaled_bytes: 2000,
    };
    let report = estimate(&changed).unwrap();
    for (before, after) in original.filesystems.iter().zip(&report.filesystems) {
        assert_eq!(before.required_free_before_any_reuse_credit_bytes, after.required_free_before_any_reuse_credit_bytes);
        assert_eq!(before.planning_fits_declared_free_before_credit, after.planning_fits_declared_free_before_credit);
    }
    assert_eq!(item(&report, "extracted-pngs").conditional_remaining_allowance_bytes,
               10 * report.geometry.input_png_allowance_bytes);
    assert_eq!(item(&report, "upscaled-candidate-and-accepted-pngs").conditional_remaining_allowance_bytes,
               11 * report.geometry.output_png_allowance_bytes);
    assert_eq!(report.filesystems[0].declared_already_allocated_bytes, 3000);
    assert!(!report.processing_authorized);
}

#[test]
fn already_allocated_failures_do_not_become_new_free_space_demand() {
    let before = estimate(&request()).unwrap();
    let mut r = request();
    r.filesystems[0].other_existing_bytes = 9_000_000;
    let after = estimate(&r).unwrap();
    assert_eq!(before.filesystems[0].required_free_before_any_reuse_credit_bytes,
               after.filesystems[0].required_free_before_any_reuse_credit_bytes);
    assert_eq!(after.filesystems[0].declared_already_allocated_bytes, 9_000_000);
}

#[test]
fn same_filesystem_roles_aggregate_and_distinct_locations_stay_separate() {
    let mut r = request();
    r.placement.assembly = "workspace".into();
    let report = estimate(&r).unwrap();
    let sum = report.items.iter().filter(|i| i.filesystem_id == "workspace")
        .map(|i| i.fresh_additional_allowance_bytes).sum::<u64>();
    assert_eq!(report.filesystems[0].fresh_additional_allowance_bytes, sum);
    assert_eq!(report.filesystems[1].fresh_additional_allowance_bytes, 0);
    assert_eq!(report.filesystems[1].planning_fits_declared_free_before_credit, None);
}

#[test]
fn insufficient_space_reports_shortfall_and_keeps_reserve() {
    let mut r = request();
    r.filesystems[0].available_bytes = Some(1);
    let report = estimate(&r).unwrap();
    let f = &report.filesystems[0];
    assert_eq!(f.planning_fits_declared_free_before_credit, Some(false));
    assert_eq!(f.planning_headroom_bytes, Some(0));
    assert_eq!(f.planning_shortfall_bytes, Some(f.required_free_before_any_reuse_credit_bytes - 1));
    assert_eq!(f.required_free_before_any_reuse_credit_bytes,
               f.fresh_additional_allowance_bytes + f.reserve_bytes);
}

#[test]
fn malformed_geometry_partition_alias_and_reuse_claims_refuse() {
    let mut r = request();
    r.source.frame_rate_denominator = 0;
    assert!(estimate(&r).is_err());
    r = request(); r.output_scale = 1;
    assert!(estimate(&r).is_err());
    r = request(); r.source.frame_count = 1025; r.frames_per_checkpoint = 1;
    assert!(estimate(&r).is_err());
    r = request(); r.source.frame_count = 2049; r.frames_per_checkpoint = 2;
    assert!(estimate(&r).is_err());
    r = request(); r.filesystems.push(r.filesystems[0].clone());
    assert!(estimate(&r).is_err());
    r = request(); r.placement.upscaled = "unknown".into();
    assert!(estimate(&r).is_err());
    r = request(); r.existing_frame_claims.extracted_frames = 1;
    assert!(estimate(&r).is_err());
    r = request(); r.existing_frame_claims.upscaled_frames = 5;
    r.existing_frame_claims.upscaled_bytes = 1;
    assert!(estimate(&r).is_err());
}

#[test]
fn missing_prerequisites_remain_explicit_and_unknown_fields_refuse() {
    let mut r = request();
    r.prerequisites.retain(|p| p.role != "model");
    assert!(estimate(&r).is_err());
    let mut value = serde_json::to_value(request()).unwrap();
    value["validated_reuse"] = true.into();
    assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    assert!(Request::from_json_slice(&vec![b' '; MAXIMUM_REQUEST_BYTES + 1]).is_err());
}

#[test]
fn checked_arithmetic_refuses_overflow_in_new_and_existing_allocation() {
    let mut r = request();
    r.additional_allowances.master_bytes = u64::MAX;
    r.additional_allowances.delivery_bytes = 1;
    assert!(estimate(&r).is_err());
    r = request();
    r.selected_component_bytes = u64::MAX;
    assert!(estimate(&r).is_err());
    r = request();
    r.filesystems[0].other_existing_bytes = u64::MAX;
    r.existing_frame_claims.extracted_frames = 1;
    r.existing_frame_claims.extracted_bytes = 1;
    assert!(estimate(&r).is_err());
    assert!(resources::checkpoint_metadata_bound(u64::MAX, 1).is_err());
}

#[test]
fn metadata_allowance_reuses_existing_frame_and_chunk_formula() {
    assert_eq!(resources::checkpoint_metadata_bound(2, 1).unwrap(), 9 * 16_384);
    assert_eq!(resources::checkpoint_metadata_bound(4, 2).unwrap(), 3 * 7 * 16_384);
    let mut r = request();
    r.source.frame_count = 100_000; r.frames_per_checkpoint = 256;
    assert!(estimate(&r).is_ok());
    r.source.frame_count += 1;
    assert!(estimate(&r).is_err());
}

#[test]
fn loading_and_estimating_a_regular_request_creates_no_files() {
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("request.json");
    let bytes = serde_json::to_vec(&request()).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let before = std::fs::read_dir(temp.path()).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>();
    let loaded = Request::load(&path).unwrap();
    let first = estimate(&loaded).unwrap();
    let second = estimate(&loaded).unwrap();
    assert_eq!(first, second);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    let after = std::fs::read_dir(temp.path()).unwrap().map(|e| e.unwrap().file_name()).collect::<Vec<_>>();
    assert_eq!(before, after);
}

#[cfg(unix)]
#[test]
fn request_loader_refuses_final_symlinks() {
    let temp = tempfile::tempdir().unwrap();
    let target = temp.path().join("request.json");
    std::fs::write(&target, serde_json::to_vec(&request()).unwrap()).unwrap();
    let link = temp.path().join("link.json");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert!(Request::load(link).is_err());
}

#[test]
fn json_admission_refuses_positional_records_and_object_enum_states() {
    let original = serde_json::to_value(request()).unwrap();
    let mut value = original.clone();
    value["source"] = serde_json::json!([32, 16, 4, 30000, 1001]);
    assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    value = original.clone();
    value["prerequisites"][0]["state"] = serde_json::json!({"unverified": null});
    assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    value = original;
    value["filesystems"][0] = serde_json::json!(["workspace", null, 0, 0]);
    assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
}

#[test]
fn available_bytes_key_is_explicit_but_null_remains_unknown() {
    let mut value = serde_json::to_value(request()).unwrap();
    value["filesystems"][0]["available_bytes"] = serde_json::Value::Null;
    let parsed = Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(estimate(&parsed).unwrap().filesystems[0].planning_fits_declared_free_before_credit, None);
    value["filesystems"][0].as_object_mut().unwrap().remove("available_bytes");
    assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
}

#[test]
fn explicit_cpu_two_preserves_clock_without_changing_legacy_ncnn_admission() {
    let mut r=request();r.native_scale=2;r.output_scale=2;
    assert!(r.validate().is_err());
    r.schema=CPU_REQUEST_SCHEMA.into();
    for prerequisite in &mut r.prerequisites {if prerequisite.role=="upscayl"{prerequisite.role="python".into();}}
    let report=estimate(&r).unwrap();
    assert_eq!(report.schema,CPU_REPORT_SCHEMA);
    assert_eq!((report.geometry.native_width,report.geometry.native_height),(64,32));
    assert_eq!((report.geometry.duration_numerator,report.geometry.duration_denominator),(4004,30000));
    assert!(!report.processing_authorized&&!report.native_qualified&&!report.free_space_observed);
    assert_eq!(report.output_reuse_authority,"none");
    r.output_scale=4;assert!(r.validate().is_err());
    r.native_scale=4;r.output_scale=4;r.validate().unwrap();
    r.frames_per_checkpoint=1;assert!(r.validate().is_err());
}
