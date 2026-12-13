//! Generated declarations and private composition seams; no native-media proof.
use super::*;

fn request(root: &Path) -> Request {
    Request {
        schema: REQUEST_SCHEMA.into(),
        source_video: root.join("private-source-canary.mp4"),
        ffprobe: None,
        stream_selection: StreamSelection {
            no_audio: true,
            ..StreamSelection::default()
        },
        source_limits: read_only::Limits::default(),
        maximum_elapsed_milliseconds: 180_000,
        native_scale: 4,
        output_scale: 2,
        frames_per_checkpoint: 2,
        selected_component_bytes: 1_000,
        workspaces: WorkspacePaths {
            extracted: root.join("extracted"),
            upscaled: root.join("upscaled"),
            assembly: root.join("assembly"),
            components: root.join("components"),
        },
        reserves: Reserves { extracted: 100, upscaled: 200, assembly: 300, components: 400 },
        additional_allowances: declared::AdditionalAllowances {
            source_copy_bytes: 10,
            master_bytes: 100,
            delivery_bytes: 20,
            mux_and_faststart_bytes: 30,
            future_retained_failure_bytes: 40,
        },
    }
}

fn source() -> SourceSummary {
    SourceSummary {
        owner_schema: read_only::REPORT_SCHEMA.into(),
        owner_report_sha256: "a".repeat(64),
        source_sha256: "b".repeat(64),
        source_byte_count: 100,
        ffprobe_sha256: "c".repeat(64),
        ffprobe_version: "8.0.1".into(),
        width: 32,
        height: 16,
        frame_count: 4,
        frame_rate_numerator: 30_000,
        frame_rate_denominator: 1001,
        selected_video_stream: Some(0),
        selected_audio_stream: None,
        temporal_policy: crate::temporal::TEMPORAL_POLICY_V1.into(),
        temporal_policy_supported: true,
        input_basis: "volatile_before_after_identity".into(),
        applied_limits: read_only::Limits::default(),
        cost: read_only::Cost {
            source_hash_bytes: 200,
            source_hash_passes: 2,
            tool_invocations: 4,
            media_probe_calls: 3,
            captured_bytes: 1000,
            elapsed_milliseconds: 1,
            probe_io_bytes_measured: false,
        },
        snapshot_created: false,
        processing_compatibility_established: false,
        decoded_pixel_acceptance_performed: false,
        native_qualified: false,
    }
}

fn names(root: &Path) -> Vec<std::ffi::OsString> {
    let mut values = std::fs::read_dir(root).unwrap()
        .map(|entry| entry.unwrap().file_name()).collect::<Vec<_>>();
    values.sort();
    values
}

#[test]
fn explicit_null_probe_reports_unavailable_without_reading_source_or_creating_paths() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let selected = request(&root);
    assert!(!selected.source_video.exists());
    let before = names(&root);
    let report = observe(&selected, &CancellationToken::default()).unwrap();
    assert_eq!(report.observation_status, ObservationStatus::Unavailable);
    assert!(!report.source_observation_attempted);
    assert!(report.source_observation.is_none());
    assert!(report.declared_estimate.is_none());
    assert!(report.observed_comparison.is_none());
    assert_eq!(report.diagnostics.len(), 1);
    assert_eq!(report.diagnostics[0].category, ErrorCategory::Dependency);
    assert_eq!(report.diagnostics[0].reason, UnavailableReason::RequiredProbeNotSelected);
    assert!(!report.processing_authorized);
    assert!(!report.checkpoint_validation_performed);
    assert!(!report.acquisition_performed);
    assert!(!report.application_outputs_created);
    assert_eq!(report.output_reuse_authority, "none");
    assert_eq!(names(&root), before);
    let serialized = serde_json::to_string(&report).unwrap();
    assert!(!serialized.contains("private-source-canary"));
    assert!(!serialized.contains(root.to_str().unwrap()));
}

#[test]
fn malformed_pin_declaration_stays_an_error_instead_of_unavailable() {
    let temp = tempfile::tempdir().unwrap();
    let mut selected = request(&temp.path().canonicalize().unwrap());
    selected.ffprobe = Some(AudioToolPin {
        executable: temp.path().canonicalize().unwrap().join("not-read-ffprobe"),
        version: "9.0".into(),
        sha256: "a".repeat(64),
    });
    let error = observe(&selected, &CancellationToken::default()).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Configuration);
    selected.ffprobe.as_mut().unwrap().version = "8.0.1".into();
    selected.ffprobe.as_mut().unwrap().sha256 = "not-a-digest".into();
    assert!(observe(&selected, &CancellationToken::default()).is_err());
}

#[test]
fn absent_pinned_probe_is_structured_unavailable_without_acquisition() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let mut selected = request(&root);
    selected.ffprobe = Some(AudioToolPin {
        executable: root.join("missing-ffprobe"),
        version: "8.0.1".into(),
        sha256: "a".repeat(64),
    });
    let before = names(&root);
    let report = observe(&selected, &CancellationToken::default()).unwrap();
    assert_eq!(report.observation_status, ObservationStatus::Unavailable);
    assert!(report.source_observation_attempted);
    assert_eq!(report.diagnostics[0].reason, UnavailableReason::RequiredProbeUnavailable);
    assert!(report.source_observation.is_none());
    assert_eq!(names(&root), before);
}

#[test]
fn source_geometry_and_native_four_requested_two_stay_distinct_from_declared_basis() {
    let temp = tempfile::tempdir().unwrap();
    let selected = request(&temp.path().canonicalize().unwrap());
    let nested = declared::estimate(&declared_request(&selected, &source())).unwrap();
    assert_eq!((nested.geometry.input_width, nested.geometry.input_height), (32, 16));
    assert_eq!((nested.geometry.native_width, nested.geometry.native_height), (128, 64));
    assert_eq!((nested.geometry.requested_width, nested.geometry.requested_height), (64, 32));
    assert_eq!((nested.geometry.duration_numerator, nested.geometry.duration_denominator), (4004, 30000));
    assert_eq!(nested.input_basis, "declared_not_inspected");
    assert!(!nested.source_scan_performed);
    assert!(!nested.free_space_observed);
    assert!(!nested.processing_authorized);
    assert!(!nested.native_qualified);
    assert!(nested.filesystems.iter().all(|f| f.declared_available_bytes.is_none()
        && f.planning_fits_declared_free_before_credit.is_none()
        && f.declared_already_allocated_bytes == 0));
    assert_eq!(
        declared_request(&selected, &source()).existing_frame_claims,
        declared::ExistingFrameClaims {
            extracted_frames: 0, extracted_bytes: 0, upscaled_frames: 0, upscaled_bytes: 0,
        }
    );
}

#[test]
fn physical_demands_use_fresh_allowance_and_keep_reserve_separate() {
    let temp = tempfile::tempdir().unwrap();
    let selected = request(&temp.path().canonicalize().unwrap());
    let nested = declared::estimate(&declared_request(&selected, &source())).unwrap();
    let requests = demands(&nested).unwrap();
    assert_eq!(requests.len(), 4);
    for demand in requests {
        let role = nested.filesystems.iter().find(|f| f.id == demand.role).unwrap();
        assert_eq!(demand.additional_bytes, role.fresh_additional_allowance_bytes);
        assert_eq!(demand.minimum_free_bytes, role.reserve_bytes);
        assert_ne!(demand.additional_bytes, role.required_free_before_any_reuse_credit_bytes);
    }
}

#[cfg(unix)]
#[test]
fn synthetic_composition_uses_opaque_device_grouping_without_inventing_nested_free() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let selected = request(&root);
    let before = names(&root);
    let storage = filesystem::observe(&selected.workspaces.placements(), &CancellationToken::default()).unwrap();
    let report = finish_report(
        &selected, Some(source()), storage, Vec::new(), true,
        &Deadline::new(selected.maximum_elapsed_milliseconds), &CancellationToken::default(),
    ).unwrap();
    assert_eq!(report.observation_status, ObservationStatus::Observed);
    let comparison = report.observed_comparison.as_ref().unwrap();
    assert_eq!(comparison.filesystems.len(), 1);
    let nested = report.declared_estimate.as_ref().unwrap();
    let fresh = nested.filesystems.iter()
        .map(|f| f.fresh_additional_allowance_bytes).sum::<u64>();
    assert_eq!(comparison.filesystems[0].additional_bytes, fresh);
    assert_eq!(comparison.filesystems[0].reserve_bytes, 400);
    assert_eq!(comparison.filesystems[0].required_free_bytes, fresh + 400);
    assert!(nested.filesystems.iter().all(|f| f.declared_available_bytes.is_none()));
    assert!(!report.processing_authorized);
    assert!(!report.existing_allocation_observed);
    assert!(!report.checkpoint_validation_performed);
    assert!(!report.source_snapshot_created);
    assert_eq!(names(&root), before);
}

#[cfg(unix)]
#[test]
fn unavailable_filesystem_stays_partial_without_zero_free_fallback() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let mut selected = request(&root);
    let target = root.join("real");
    std::fs::create_dir(&target).unwrap();
    let link = root.join("link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    selected.workspaces.upscaled = link.join("future");
    let storage = filesystem::observe(&selected.workspaces.placements(), &CancellationToken::default()).unwrap();
    let report = finish_report(
        &selected, Some(source()), storage, Vec::new(), true,
        &Deadline::new(selected.maximum_elapsed_milliseconds), &CancellationToken::default(),
    ).unwrap();
    assert_eq!(report.observation_status, ObservationStatus::Partial);
    let comparison = report.observed_comparison.unwrap();
    assert!(comparison.unavailable_roles.iter().any(|role| role == "upscaled"));
    assert!(report.filesystem_observation.placements.iter().any(|role|
        role.role == "upscaled" && role.filesystem_id.is_none()));
    assert!(!report.processing_authorized);
}

#[test]
fn strict_wire_requires_explicit_nullable_probe_and_closed_object_records() {
    let temp = tempfile::tempdir().unwrap();
    let selected = request(&temp.path().canonicalize().unwrap());
    let original = serde_json::to_value(&selected).unwrap();
    Request::from_json_slice(&serde_json::to_vec(&original).unwrap()).unwrap();
    let mut omitted_selectors = original.clone();
    for key in ["video_stream", "audio_stream", "audio_extent"] {
        omitted_selectors["stream_selection"].as_object_mut().unwrap().remove(key);
    }
    Request::from_json_slice(&serde_json::to_vec(&omitted_selectors).unwrap())
        .expect("this request contract explicitly permits omitted nullable stream selectors");
    for mutation in ["missing_probe", "pin_sequence", "limits_sequence", "extent_object", "unknown"] {
        let mut value = original.clone();
        match mutation {
            "missing_probe" => { value.as_object_mut().unwrap().remove("ffprobe"); }
            "pin_sequence" => value["ffprobe"] = serde_json::json!(["probe", "8.0.1", "hash"]),
            "limits_sequence" => value["source_limits"] = serde_json::json!([1, 1, 8192, 1, 1, 1]),
            "extent_object" => value["stream_selection"]["audio_extent"] = serde_json::json!({"preserve_exact": null}),
            _ => value["apply"] = true.into(),
        }
        assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err(), "{mutation}");
    }
    let text = serde_json::to_string(&selected).unwrap()
        .replacen("\"ffprobe\":null", "\"ffprobe\":null,\"ffprobe\":null", 1);
    assert!(Request::from_json_slice(text.as_bytes()).is_err());
    assert!(Request::from_json_slice(&vec![b' '; MAXIMUM_REQUEST_BYTES + 1]).is_err());
}

#[test]
fn malformed_declarations_and_selection_refuse_before_observation() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    for mutation in ["relative", "scale", "partition", "deadline", "capture", "selection", "overflow"] {
        let mut selected = request(&root);
        match mutation {
            "relative" => selected.source_video = PathBuf::from("relative.mp4"),
            "scale" => selected.output_scale = 1,
            "partition" => selected.frames_per_checkpoint = 0,
            "deadline" => selected.maximum_elapsed_milliseconds = 1,
            "capture" => selected.source_limits.maximum_capture_bytes = 0,
            "selection" => selected.stream_selection.audio_stream = Some(0),
            _ => selected.selected_component_bytes = u64::MAX,
        }
        assert!(observe(&selected, &CancellationToken::default()).is_err(), "{mutation}");
        assert!(names(&root).is_empty());
    }
}

#[test]
fn cancellation_and_cooperative_deadline_refuse_without_writes() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let selected = request(&root);
    let token = CancellationToken::default();
    token.cancel();
    let error = observe(&selected, &token).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Execution);
    let deadline = Deadline {
        started: Instant::now().checked_sub(Duration::from_secs(1)).unwrap(),
        maximum_milliseconds: 1,
    };
    assert_eq!(deadline.check(&CancellationToken::default()).unwrap_err().category(), ErrorCategory::Execution);
    assert!(names(&root).is_empty());
}

#[test]
fn bounded_request_loading_preserves_bytes_and_directory_inventory() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let path = root.join("request words Ω.json");
    let bytes = serde_json::to_vec(&request(&root)).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let before = names(&root);
    let loaded = Request::load(&path).unwrap();
    assert_eq!(loaded, request(&root));
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(names(&root), before);
}

#[cfg(unix)]
#[test]
fn bounded_request_loader_refuses_final_symlink() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let target = root.join("request.json");
    std::fs::write(&target, serde_json::to_vec(&request(&root)).unwrap()).unwrap();
    let link = root.join("request-link.json");
    std::os::unix::fs::symlink(target, &link).unwrap();
    assert!(Request::load(&link).is_err());
}

#[test]
fn malformed_scalar_and_unknown_field_diagnostics_do_not_echo_private_values() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let mut value = serde_json::to_value(request(&root)).unwrap();
    value["source_limits"]["maximum_source_bytes"] = "/private/operator-scalar-canary".into();
    let error = Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap_err();
    assert_eq!(error.category(), ErrorCategory::Configuration);
    assert!(!error.to_string().contains("operator-scalar-canary"));
    let mut value = serde_json::to_value(request(&root)).unwrap();
    value["private-field-name-canary"] = true.into();
    let error = Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap_err();
    assert!(!error.to_string().contains("private-field-name-canary"));
}

#[test]
fn explicit_cpu_operator_keeps_native_two_and_python_roles_separate_from_ncnn() {
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    let mut selected=request(&root);selected.schema=CPU_REQUEST_SCHEMA.into();
    selected.native_scale=2;selected.output_scale=2;selected.validate().unwrap();
    let declaration=declared_request(&selected,&source());
    assert_eq!(declaration.schema,declared::CPU_REQUEST_SCHEMA);
    assert!(declaration.prerequisites.iter().any(|p|p.role=="python"));
    assert!(!declaration.prerequisites.iter().any(|p|p.role=="upscayl"));
    let estimate=declared::estimate(&declaration).unwrap();
    assert_eq!((estimate.geometry.native_width,estimate.geometry.native_height),(64,32));
    let report=observe(&selected,&CancellationToken::default()).unwrap();
    assert_eq!(report.schema,CPU_REPORT_SCHEMA);
    assert!(!report.source_observation_attempted&&!report.application_outputs_created&&!report.native_qualified);
    selected.schema=REQUEST_SCHEMA.into();assert!(selected.validate().is_err());
}

#[test]fn cpu_target_without_selected_probe_stays_pending_without_writes_or_neural_lookup(){
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    let mut selected=request(&root);selected.schema=CPU_REQUEST_SCHEMA.into();selected.native_scale=2;selected.output_scale=2;
    let policy=crate::upscale_target::UpscaleTargetPolicy{schema:crate::upscale_target::UPSCALE_TARGET_POLICY_SCHEMA_V1.into(),
        width:64,height:32,mode:crate::upscale_target::UpscaleTargetMode::Exact,force_reprocess:false};
    let before=names(&root);let(report,target)=observe_target(&selected,&policy,&CancellationToken::default()).unwrap();
    assert_eq!(report.schema,CPU_REPORT_SCHEMA);assert!(target.is_none());assert!(report.source_observation.is_none());
    assert!(!report.processing_authorized&&!report.native_qualified);assert_eq!(names(&root),before);
}
