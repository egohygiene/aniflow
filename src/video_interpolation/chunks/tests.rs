//! Authored only. Pure mapping/refusal fixtures; no native acceptance fabricated.
use super::*;
fn fixture() -> (tempfile::TempDir, Request, RecoveredInput) {
    let (root, c, carrier) = recovered::tests::fixture();
    let input = RecoveredInput {
        binding: recovered::RecoveredBinding {
            carrier_directory: "/synthetic/carrier".into(),
            carrier_sha256: "a".repeat(64),
        },
        carrier,
    };
    let r = Request {
        schema: "aniflow.chunked-recovered-rife-request/v1".into(),
        base: RecoveredRifeRequest {
            schema: "aniflow.recovered-rife-request/v1".into(),
            source: input.binding.clone(),
            configuration: c,
            provider_executable: "/synthetic/provider".into(),
        },
        output_frames_per_chunk: 2,
    };
    (root, r, input)
}
fn output(r: &Request, input: &RecoveredInput, range: (u64, u64)) -> RifeOutputIndex {
    let plan = recovered::plan(&r.base.configuration, &input.carrier).unwrap();
    let mut frames = super::super::provider::output_frame_template(&plan).unwrap();
    for f in &mut frames {
        f.sha256 = if f.origin == RifeFrameOrigin::InterpolatedMidpoint {
            "9".repeat(64)
        } else {
            input.carrier.selection.frames[f.source_left_ordinal as usize]
                .sha256
                .clone()
        };
    }
    RifeOutputIndex {
        schema: CHUNK_SCHEMA.into(),
        plan,
        frames: frames[range.0 as usize..range.1 as usize].to_vec(),
    }
}
fn op(r: Request, range: (u64, u64)) -> Operation {
    Operation {
        schema: r.operation_schema().into(),
        request: r,
        role: Role::Chunk {
            first_output: range.0,
            end_output: range.1,
        },
    }
}
#[test]
fn bounded_ranges_cover_once_and_large_realistic_clock_has_many_checkpoints() {
    let p = ranges(11204, 128).unwrap();
    assert_eq!(p.len(), 88);
    assert_eq!(p.first(), Some(&(0, 128)));
    assert_eq!(p.last(), Some(&(11136, 11204)));
    assert!(p.windows(2).all(|w| w[0].1 == w[1].0));
    assert!(ranges(32770, 256).is_err());
    for limit in [0, 1, 3, 258] {
        assert!(ranges(12, limit).is_err());
    }
}
#[test]
fn chunks_retain_global_mapping_original_holds_and_full_clock() {
    let (_root, r, input) = fixture();
    let p = recovered::plan(&r.base.configuration, &input.carrier).unwrap();
    for range in ranges(p.output_frame_count, 2).unwrap() {
        let out = output(&r, &input, range);
        chunk_output(&op(r.clone(), range), &input, &out).unwrap();
        assert_eq!(out.plan, p);
        assert_eq!(out.frames[0].ordinal, range.0);
    }
}
#[test]
fn changed_held_hash_duplicate_or_missing_frame_cannot_form_a_chunk() {
    let (_root, r, input) = fixture();
    let op = op(r.clone(), (0, 2));
    let out = output(&r, &input, (0, 2));
    let mut changed = out.clone();
    changed.frames[0].sha256 = "8".repeat(64);
    assert!(chunk_output(&op, &input, &changed).is_err());
    let mut missing = out.clone();
    missing.frames.pop();
    assert!(chunk_output(&op, &input, &missing).is_err());
    let mut duplicate = out.clone();
    duplicate.frames[1] = duplicate.frames[0].clone();
    assert!(chunk_output(&op, &input, &duplicate).is_err());
}
#[test]
fn partial_output_never_pretends_to_be_complete_legacy_evidence() {
    let (_root, r, input) = fixture();
    let out = output(&r, &input, (0, 2));
    assert!(recovered::validate_output(&out, &r.base.configuration, &input.carrier).is_err());
    let mut wrong = out;
    wrong.schema = recovered::OUTPUT_SCHEMA.into();
    assert!(chunk_output(&op(r, (0, 2)), &input, &wrong).is_err());
}
#[test]
fn regrouping_changes_closed_configuration_and_unknown_fields_refuse() {
    let (_root, r, _input) = fixture();
    let a = op(r.clone(), (0, 2)).configuration().unwrap();
    let mut other = r.clone();
    other.output_frames_per_chunk = 4;
    let b = op(other, (0, 4)).configuration().unwrap();
    assert_ne!(a, b);
    let mut v = serde_json::to_value(r).unwrap();
    v["adopt_existing_frames"] = serde_json::json!(true);
    assert!(Request::from_json_slice(&serde_json::to_vec(&v).unwrap()).is_err());
}
#[test]
fn unknown_root_is_preserved_and_never_promoted_to_native_work() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path().canonicalize().unwrap();
    std::fs::write(root.join("old.png"), b"private loose pixels").unwrap();
    assert!(status(&root, &CancellationToken::new()).is_err());
    assert!(resume(&root, &CancellationToken::new(), |_| {}).is_err());
    assert_eq!(
        std::fs::read(root.join("old.png")).unwrap(),
        b"private loose pixels"
    );
    assert!(!root.join("children").exists());
}

fn managed_pin() -> crate::toolchain::ManagedRuntimePin {
    crate::toolchain::ManagedRuntimePin {
        package_id: "rife-synthetic-v4.6".into(),
        package_sha256: "a".repeat(64),
        catalog_revision: "synthetic-catalog-v1".into(),
        runtime_files: vec![],
        installation_roots: vec![
            "/synthetic/managed".into(),
            "/synthetic/managed/packages/rife".into(),
        ],
    }
}

#[test]
fn legacy_request_keeps_its_wire_bytes_and_managed_fields_require_explicit_v2() {
    let (_root, legacy, _input) = fixture();
    let bytes = canonical_json_bytes(&legacy).unwrap();
    let decoded = Request::from_json_slice(&bytes).unwrap();
    assert_eq!(decoded, legacy);
    assert_eq!(canonical_json_bytes(&decoded).unwrap(), bytes);
    assert!(!decoded.is_v2());

    let mut selected = legacy.clone();
    selected.base.configuration.settings.managed_runtime = Some(managed_pin());
    assert!(selected.validate().is_err());
    assert!(Request::from_json_slice(&canonical_json_bytes(&selected).unwrap()).is_err());
    selected.schema = REQUEST_SCHEMA_V2.into();
    selected.validate().unwrap();
    assert_eq!(
        Request::from_json_slice(&canonical_json_bytes(&selected).unwrap()).unwrap(),
        selected
    );

    // Even a null field was outside the old closed configuration; Serde's
    // Option normalization must not turn it into valid historical v1 input.
    let mut null_runtime = serde_json::to_value(&legacy).unwrap();
    null_runtime["base"]["configuration"]["settings"]["managed_runtime"] =
        serde_json::Value::Null;
    assert!(Request::from_json_slice(&canonical_json_bytes(&null_runtime).unwrap()).is_err());
    null_runtime["schema"] = serde_json::json!(REQUEST_SCHEMA_V2);
    assert!(Request::from_json_slice(&canonical_json_bytes(&null_runtime).unwrap()).is_err());
}

#[test]
fn v2_operation_has_distinct_exact_contract_and_cross_version_operations_refuse() {
    let (_root, legacy, _input) = fixture();
    let old = op(legacy.clone(), (0, 2));
    let old_reference = old.schema_ref();
    assert_eq!(old_reference.id, "aniflow.rife-chunk-operation/v1");
    assert_eq!(old_reference.version, "1.0.0");
    assert_eq!(
        old_reference.sha256,
        local::hash(include_bytes!(
            "../../../docs/contracts/rife-chunk-operation-v1.schema.json"
        ))
    );

    for managed in [false, true] {
        let mut selected = legacy.clone();
        selected.schema = REQUEST_SCHEMA_V2.into();
        if managed {
            selected.base.configuration.settings.managed_runtime = Some(managed_pin());
        }
        let operation = op(selected, (0, 2));
        operation.validate().unwrap();
        let reference = operation.schema_ref();
        assert_eq!(reference.id, "aniflow.rife-chunk-operation/v2");
        assert_eq!(reference.version, "2.0.0");
        assert_eq!(
            reference.sha256,
            local::hash(include_bytes!(
                "../../../docs/contracts/rife-chunk-operation-v2.schema.json"
            ))
        );
        assert_ne!(operation.configuration().unwrap(), old.configuration().unwrap());
        let mut crossed = operation;
        crossed.schema = old.schema.clone();
        assert!(crossed.validate().is_err());
    }
    let mut crossed = old;
    crossed.schema = "aniflow.rife-chunk-operation/v2".into();
    assert!(crossed.validate().is_err());
}

#[test]
fn v2_reuses_the_exact_clock_mapping_while_managed_identity_remains_bound() {
    let (_root, legacy, input) = fixture();
    let old_plan = recovered::plan(&legacy.base.configuration, &input.carrier).unwrap();
    let mut selected = legacy.clone();
    selected.schema = REQUEST_SCHEMA_V2.into();
    let manual_plan = recovered::plan(&selected.base.configuration, &input.carrier).unwrap();
    assert_eq!(old_plan, manual_plan);
    for range in ranges(old_plan.output_frame_count, selected.output_frames_per_chunk).unwrap() {
        let legacy_output = output(&legacy, &input, range);
        let modern_output = output(&selected, &input, range);
        assert_eq!(legacy_output, modern_output);
        chunk_output(&op(selected.clone(), range), &input, &modern_output).unwrap();
    }

    selected.base.configuration.settings.managed_runtime = Some(managed_pin());
    let managed_plan = recovered::plan(&selected.base.configuration, &input.carrier).unwrap();
    assert_eq!(managed_plan.duration, old_plan.duration);
    assert_eq!(managed_plan.source_frame_rate, old_plan.source_frame_rate);
    assert_eq!(managed_plan.output_frame_rate, old_plan.output_frame_rate);
    assert_eq!(managed_plan.source_frame_count, old_plan.source_frame_count);
    assert_eq!(managed_plan.output_frame_count, old_plan.output_frame_count);
    assert_eq!(managed_plan.cut_before_ordinals, old_plan.cut_before_ordinals);
    assert_eq!(managed_plan.audio_policy, old_plan.audio_policy);
    assert_ne!(managed_plan.configuration_sha256, old_plan.configuration_sha256);
    assert!(!managed_plan.native_qualified);
}

#[test]
fn collector_report_gate_refuses_version_range_and_held_pixel_substitution() {
    let (_root, mut selected, input) = fixture();
    selected.schema = REQUEST_SCHEMA_V2.into();
    selected.base.configuration.settings.managed_runtime = Some(managed_pin());
    let expected = op(selected.clone(), (0, 2));
    let report = ChunkReport {
        schema: selected.report_schema().into(),
        operation: expected.clone(),
        provider_lock_sha256: "b".repeat(64),
        output: output(&selected, &input, (0, 2)),
    };
    report.validate_for(&expected, &input).unwrap();

    for mutation in 0..5 {
        let mut changed = report.clone();
        match mutation {
            0 => changed.schema = "aniflow.rife-chunk-report/v1".into(),
            1 => changed.operation.schema = "aniflow.rife-chunk-operation/v1".into(),
            2 => changed.operation.role = Role::Chunk { first_output: 2, end_output: 4 },
            3 => changed.output.frames[0].sha256 = "8".repeat(64),
            _ => changed.provider_lock_sha256 = "not-a-digest".into(),
        }
        assert!(changed.validate_for(&expected, &input).is_err());
    }
    assert!(
        recovered::validate_output(&report.output, &selected.base.configuration, &input.carrier)
            .is_err()
    );
}

#[test]
fn managed_full_store_namespace_is_protected_beyond_the_selected_tool_and_model() {
    let (_root, mut selected, input) = fixture();
    selected.schema = REQUEST_SCHEMA_V2.into();
    selected.base.configuration.settings.managed_runtime = Some(managed_pin());
    for destination in [
        "/synthetic/managed",
        "/synthetic/managed/unrelated-output",
        "/synthetic/managed/packages/another-package/new-run",
    ] {
        assert!(runtime::disjoint(Path::new(destination), &selected, &input).is_err());
    }
    runtime::disjoint(Path::new("/synthetic/new-run"), &selected, &input).unwrap();

    // The unmanaged route does not reserve a directory merely by its name.
    selected.base.configuration.settings.managed_runtime = None;
    selected.schema = REQUEST_SCHEMA_V1.into();
    runtime::disjoint(
        Path::new("/synthetic/managed/unrelated-output"),
        &selected,
        &input,
    )
    .unwrap();
}

#[test]
fn v2_request_is_closed_bounded_and_keeps_all_versioned_result_families_paired() {
    let (_root, mut selected, _input) = fixture();
    selected.schema = REQUEST_SCHEMA_V2.into();
    assert_eq!(selected.intent_schema(), "aniflow.chunked-recovered-rife-intent/v2");
    assert_eq!(selected.status_schema(), "aniflow.chunked-recovered-rife-status/v2");
    assert_eq!(selected.report_schema(), "aniflow.rife-chunk-report/v2");
    for mutation in 0..5 {
        let mut value = serde_json::to_value(&selected).unwrap();
        match mutation {
            0 => value["schema"] = serde_json::json!("aniflow.chunked-recovered-rife-request/v3"),
            1 => value["adopt_existing_frames"] = serde_json::json!(true),
            2 => value["base"]["configuration"]["settings"]["remote_fallback"] =
                serde_json::json!(true),
            3 => value["base"]["configuration"]["settings"] = serde_json::json!([]),
            _ => value["output_frames_per_chunk"] = serde_json::json!(3),
        }
        assert!(Request::from_json_slice(&canonical_json_bytes(&value).unwrap()).is_err());
    }
    selected.base.provider_executable =
        PathBuf::from(format!("/synthetic/{}", "x".repeat(65_536)));
    assert!(selected.validate().is_err());

    let (_root, legacy, _input) = fixture();
    assert_eq!(legacy.intent_schema(), "aniflow.chunked-recovered-rife-intent/v1");
    assert_eq!(legacy.status_schema(), "aniflow.chunked-recovered-rife-status/v1");
    assert_eq!(legacy.report_schema(), "aniflow.rife-chunk-report/v1");
}
