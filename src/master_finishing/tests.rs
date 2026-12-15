//! Authored pure/refusal controls, NOT RUN. Private typed seeds exercise shape,
//! compilation and input predicates; they do not construct an accepted native run.
use super::*;
use serde_json::json;
use std::path::Path;

fn selected_profile() -> profile::Profile {
    profile::Profile {
        schema: profile::SCHEMA.into(),
        processing_precision: profile::PRECISION.into(),
        spatial: None,
        lut3d: None,
        temporal: None,
        color: Some(profile::ColorAdjust {
            brightness_thousandths: -25,
            contrast_thousandths: 1050,
            saturation_thousandths: 1000,
            gamma_thousandths: 1000,
        }),
    }
}

/// Synthetic operation for pure owner and media-argv tests, never native evidence.
pub(crate) fn fixture() -> Operation {
    let prior = crate::destination::video::share::tests::operation().intent.payload;
    let artifact = prior.artifact;
    let geometry = intent::geometry(&artifact).unwrap();
    let request = Request {
        schema: REQUEST_SCHEMA.into(),
        source_run_directory: prior.request.source_run_directory,
        artifact_id: artifact.artifact_id.clone(),
        configuration: Configuration {
            schema: "aniflow.master-finishing-configuration/v1".into(),
            tools: prior.request.configuration.tools,
            profile: selected_profile(),
        },
        provider_executable: prior.request.provider_executable,
    };
    let payload = IntentPayload {
        profile_sha256: request.configuration.profile.identity_sha256().unwrap(),
        filter: request.configuration.profile.filter().unwrap(),
        request,
        source: prior.source,
        artifact,
        geometry,
    };
    let operation = Operation {
        schema: OPERATION_SCHEMA.into(),
        intent: Intent {
            schema: INTENT_SCHEMA.into(),
            intent_sha256: canonical_sha256(&payload).unwrap(),
            payload,
            filter_capability: "not_probed_by_read_only_intent".into(),
            creative_review:
                "awaiting; numeric processing intent is not visual or color approval".into(),
            publication_authority: "none".into(),
        },
    };
    operation.validate().unwrap();
    operation
}

#[test]
fn public_inert_example_and_typed_request_have_the_supported_closed_shape() {
    let request = Request::from_json_slice(include_bytes!(
        "../../docs/contracts/examples/master-finishing-request-v1.example.json"
    ))
    .unwrap();
    assert_eq!(request.configuration.profile.processing_precision, profile::PRECISION);
    assert_eq!(
        request.configuration.profile.color.as_ref().unwrap().brightness_thousandths,
        -25
    );
    let typed = fixture().intent.payload.request;
    let bytes = canonical_json_bytes(&typed).unwrap();
    assert_eq!(Request::from_json_slice(&bytes).unwrap(), typed);
    assert_eq!(canonical_json_bytes(&Request::from_json_slice(&bytes).unwrap()).unwrap(), bytes);
}

#[test]
fn object_records_nulls_and_unsupported_processing_selectors_refuse() {
    let baseline = serde_json::to_value(fixture().intent.payload.request).unwrap();
    for pointer in [
        "/configuration",
        "/configuration/tools",
        "/configuration/tools/ffmpeg",
        "/configuration/tools/ffprobe",
        "/configuration/tools/delivery_metadata",
        "/configuration/tools/delivery_metadata/approved",
        "/configuration/profile",
        "/configuration/profile/color",
    ] {
        let mut bad = baseline.clone();
        *bad.pointer_mut(pointer).unwrap() = json!([]);
        assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err(), "{pointer}");
    }
    for selector in ["lut", "ocio", "auto_balance", "filter", "output_codec", "pixel_format"] {
        let mut bad = baseline.clone();
        bad["configuration"]["profile"][selector] = json!("unsupported");
        assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err(), "{selector}");
    }
    for key in ["spatial", "color"] {
        let mut bad = baseline.clone();
        bad["configuration"]["profile"][key] = serde_json::Value::Null;
        assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
    }
    let mut bad = baseline.clone();
    bad["configuration"]["profile"]["spatial"] =
        json!({"schema": "aniflow.spatial-polish/v1", "denoise": null});
    assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
    let mut bad = baseline;
    bad["configuration"]["tools"]["delivery_metadata"]["mode"] = json!({"preserve": null});
    assert!(Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
}

#[test]
fn empty_or_neutral_only_processing_refuses_and_precision_is_explicit() {
    let mut profile = selected_profile();
    profile.color = None;
    assert!(profile.validate().is_err());
    profile.color = Some(profile::ColorAdjust {
        brightness_thousandths: 0,
        contrast_thousandths: 1000,
        saturation_thousandths: 1000,
        gamma_thousandths: 1000,
    });
    assert!(profile.validate().is_err());
    profile.spatial = Some(crate::spatial_polish::Profile {
        schema: crate::spatial_polish::SCHEMA.into(),
        denoise: None,
        deband: None,
        sharpen: Some(crate::spatial_polish::Sharpen { amount_hundredths: 50, kernel_odd: 3 }),
    });
    profile.validate().unwrap();
    for unsupported in ["rgb48_linear", "hdr10", "automatic", "bt709_rgb8"] {
        let mut changed = profile.clone();
        changed.processing_precision = unsupported.into();
        assert!(changed.validate().is_err());
    }
    let mut absent = serde_json::to_value(profile).unwrap();
    absent.as_object_mut().unwrap().remove("processing_precision");
    assert!(profile::Profile::from_value(&absent).is_err());
}

#[test]
fn signed_color_decimals_and_spatial_then_color_order_are_frozen() {
    let mut profile = selected_profile();
    profile.spatial = Some(crate::spatial_polish::Profile {
        schema: crate::spatial_polish::SCHEMA.into(),
        denoise: Some(crate::spatial_polish::Denoise {
            strength_hundredths: 150, patch_odd: 3, search_odd: 7,
        }),
        deband: Some(crate::spatial_polish::Deband { threshold_thousandths: 25, radius: 4 }),
        sharpen: Some(crate::spatial_polish::Sharpen { amount_hundredths: 50, kernel_odd: 3 }),
    });
    let filter = profile.filter().unwrap();
    assert!(filter.starts_with("scale=in_range=full:out_range=limited:"));
    let positions = ["format=pix_fmts=yuv444p", "nlmeans=", "deband=", "unsharp=", "eq="]
        .map(|selected| filter.find(selected).expect("selected ordered filter"));
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(filter.contains(
        "eq=brightness=-0.025:contrast=1.050:saturation=1.000:gamma=1.000:eval=init"
    ));
    assert!(filter.ends_with("format=pix_fmts=bgr0,setsar=1"));

    for (brightness, expected) in [(-100, "-0.100"), (-1, "-0.001"), (0, "0.000"), (100, "0.100")] {
        profile.color.as_mut().unwrap().brightness_thousandths = brightness;
        assert!(profile.filter().unwrap().contains(&format!("eq=brightness={expected}:")));
    }
}

#[test]
fn each_numeric_color_boundary_and_configuration_identity_is_enforced() {
    let baseline = selected_profile();
    for mutation in 0..8 {
        let mut changed = baseline.clone();
        let color = changed.color.as_mut().unwrap();
        match mutation {
            0 => color.brightness_thousandths = -101,
            1 => color.brightness_thousandths = 101,
            2 => color.contrast_thousandths = 499,
            3 => color.contrast_thousandths = 1501,
            4 => color.saturation_thousandths = 2001,
            5 => color.gamma_thousandths = 499,
            6 => color.gamma_thousandths = 2001,
            _ => changed.schema = "aniflow.master-finishing-profile/v2".into(),
        }
        assert!(changed.validate().is_err());
    }
    for (brightness, contrast, saturation, gamma) in [
        (-100, 500, 0, 500), (100, 1500, 2000, 2000),
    ] {
        let mut edge = baseline.clone();
        edge.color = Some(profile::ColorAdjust {
            brightness_thousandths: brightness,
            contrast_thousandths: contrast,
            saturation_thousandths: saturation,
            gamma_thousandths: gamma,
        });
        edge.validate().unwrap();
    }
    for mutation in 0..4 {
        let mut changed = baseline.clone();
        let color = changed.color.as_mut().unwrap();
        match mutation {
            0 => color.brightness_thousandths += 1,
            1 => color.contrast_thousandths += 1,
            2 => color.saturation_thousandths += 1,
            _ => color.gamma_thousandths += 1,
        }
        assert_ne!(changed.identity_sha256().unwrap(), baseline.identity_sha256().unwrap());
        assert_ne!(changed.filter().unwrap(), baseline.filter().unwrap());
    }
}

#[test]
fn rehashing_a_modified_operation_does_not_admit_a_stale_profile_or_foreign_filter() {
    let original = fixture();
    let mut changed = original.clone();
    changed.intent.payload.request.configuration.profile
        .color.as_mut().unwrap().brightness_thousandths += 1;
    changed.intent.intent_sha256 = canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());

    let mut changed = original.clone();
    changed.intent.payload.filter.push_str(",hflip");
    changed.intent.intent_sha256 = canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());

    let mut changed = original;
    changed.intent.payload.profile_sha256 = "0".repeat(64);
    changed.intent.intent_sha256 = canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());
}

#[test]
fn clean_source_domain_has_one_hundred_thousand_frame_ceiling_and_no_hdr_or_lossy_adoption() {
    let operation = fixture();
    let source = &operation.intent.payload.artifact;
    let configuration = &operation.intent.payload.request.configuration;
    intent::check_source(source, configuration).unwrap();
    for count in [1, 50_001, 100_000] {
        let mut changed = source.clone();
        changed.frame_count = count;
        // This tests only the pure cardinality gate. Native parent/timeline
        // acceptance is still required and is not manufactured by this fixture.
        intent::check_source(&changed, configuration).unwrap();
    }
    for count in [0, 100_001] {
        let mut changed = source.clone();
        changed.frame_count = count;
        assert!(intent::check_source(&changed, configuration).is_err());
    }
    for mutation in 0..6 {
        let mut changed = source.clone();
        match mutation {
            0 => changed.variant = crate::final_video::FinalVideoVariant::DestinationCopy,
            1 => changed.video_codec = "h264".into(),
            2 => changed.pixel_format = "gbrp10le".into(),
            3 => changed.color_transfer = "smpte2084".into(),
            4 => changed.color_range = "tv".into(),
            _ => changed.orientation_degrees = 90,
        }
        assert!(intent::check_source(&changed, configuration).is_err());
    }
    let geometry = intent::geometry(source).unwrap();
    assert_eq!((geometry.width, geometry.height), (source.width, source.height));
    assert_eq!((geometry.scaled_width, geometry.scaled_height), (source.width, source.height));
    assert_eq!(
        (geometry.pad_left, geometry.pad_right, geometry.pad_top, geometry.pad_bottom),
        (0, 0, 0, 0)
    );
}

#[test]
fn typed_profile_and_request_failures_do_not_echo_malformed_private_values() {
    let secret = "private-setting-canary";
    let baseline = serde_json::to_value(fixture().intent.payload.request).unwrap();
    for mutation in 0..3 {
        let mut bad = baseline.clone();
        match mutation {
            0 => bad["configuration"]["profile"]["color"]["brightness_thousandths"] = json!(secret),
            1 => bad["configuration"]["profile"][secret] = json!("/private/asset"),
            _ => bad["configuration"]["profile"]["color"]["gamma_thousandths"] = json!(secret),
        }
        let error = Request::from_json_slice(&canonical_json_bytes(&bad).unwrap()).unwrap_err();
        assert!(!error.to_string().contains(secret));
        let error = profile::Profile::from_value(&bad["configuration"]["profile"]).unwrap_err();
        assert!(!error.to_string().contains(secret));
    }
}

#[test]
fn cancelled_intent_and_unaccepted_loose_roots_preserve_original_bytes() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path().canonicalize().unwrap();
    let source = root.join("source");
    std::fs::create_dir(&source).unwrap();
    let original = source.join("original.mp4");
    std::fs::write(&original, b"synthetic unaccepted original bytes").unwrap();
    let mut request = fixture().intent.payload.request;
    request.source_run_directory = source.clone();

    let token = crate::CancellationToken::default();
    token.cancel();
    assert_eq!(
        intent(&request, &token).unwrap_err().category(),
        crate::ErrorCategory::Execution
    );
    assert!(intent(&request, &crate::CancellationToken::default()).is_err());

    let unknown = root.join("unknown-output");
    std::fs::create_dir(&unknown).unwrap();
    std::fs::write(unknown.join("loose.mp4"), b"unaccepted loose candidate").unwrap();
    assert!(observe(&unknown, &crate::CancellationToken::default()).is_err());
    assert!(
        resume(request, &unknown, &crate::CancellationToken::default(), |_| {}).is_err()
    );
    assert_eq!(std::fs::read(original).unwrap(), b"synthetic unaccepted original bytes");
    assert_eq!(
        std::fs::read(unknown.join("loose.mp4")).unwrap(),
        b"unaccepted loose candidate"
    );
    assert_eq!(std::fs::read_dir(&source).unwrap().count(), 1);
    assert_eq!(std::fs::read_dir(&unknown).unwrap().count(), 1);
    assert!(!unknown.join("plan.json").exists());
}

#[test]
fn native_attempt_locations_do_not_become_the_published_candidate_locator() {
    let root = Path::new("/synthetic/native-run");
    let attempt = root.join("attempts/stage-0001/candidate/output.mp4");
    let published = runtime::published_candidate(root, OUTPUT_ARTIFACT_ID, OUTPUT_RELATIVE_PATH).unwrap();
    assert_eq!(published, root.join("artifacts/master-finishing/candidate.mp4"));
    assert_ne!(attempt, published);
    for (id, path) in [
        ("other-output", OUTPUT_RELATIVE_PATH),
        (OUTPUT_ARTIFACT_ID, attempt.to_str().unwrap()),
        (OUTPUT_ARTIFACT_ID, "../old-clean-master.mp4"),
    ] {
        assert!(runtime::published_candidate(root, id, path).is_err());
    }
}

#[test]
fn selected_lut_requires_v2_and_uses_only_a_fixed_private_filter_locator() {
    let mut p=selected_profile();
    p.schema=profile::SCHEMA_LUT.into();p.processing_precision=profile::PRECISION_LUT.into();
    p.lut3d=Some(lut::CubeLut {file:"/private/look name;literal.cube".into(),sha256:"a".repeat(64),byte_count:512,size:2});
    let filter=p.filter().unwrap();
    assert!(filter.contains("format=pix_fmts=gbrp16le,lut3d=file=look.cube:interp=tetrahedral"));
    assert!(!filter.contains("/private/")&&!filter.contains("literal"));
    assert_eq!(p.precision_scope(),profile::LUT_PRECISION_SCOPE);
    let mut legacy=serde_json::to_value(selected_profile()).unwrap();
    legacy["lut3d"]=serde_json::Value::Null;
    assert!(profile::Profile::from_value(&legacy).is_err());
    p.schema=profile::SCHEMA.into();
    assert!(p.validate().is_err());
}

#[test]
fn lut_request_and_native_lock_have_their_own_versions() {
    let mut operation=fixture();
    let p=&mut operation.intent.payload;
    let profile=&mut p.request.configuration.profile;
    profile.schema=profile::SCHEMA_LUT.into();
    profile.processing_precision=profile::PRECISION_LUT.into();
    profile.lut3d=Some(lut::CubeLut {file:"/synthetic/look.cube".into(),sha256:"a".repeat(64),byte_count:512,size:2});
    assert!(p.request.validate().is_err());
    p.request.schema="aniflow.master-finishing-request/v2".into();
    p.request.configuration.schema="aniflow.master-finishing-configuration/v2".into();
    p.profile_sha256=p.request.configuration.profile.identity_sha256().unwrap();
    p.filter=p.request.configuration.profile.filter().unwrap();
    operation.intent.schema="aniflow.master-finishing-intent/v2".into();
    operation.intent.intent_sha256=canonical_sha256(&operation.intent.payload).unwrap();
    operation.schema="aniflow.master-finishing-operation/v2".into();
    operation.validate().unwrap();
    assert_eq!(operation.reference().id,"aniflow.master-finishing-operation/v2");
    let effective=operation.configuration().unwrap();
    assert_ne!(effective.effective_configuration_sha256,fixture().configuration().unwrap().effective_configuration_sha256);
    operation.schema=OPERATION_SCHEMA.into();
    assert!(operation.validate().is_err());
}
