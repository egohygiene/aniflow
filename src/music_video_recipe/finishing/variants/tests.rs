// Copyright 2026 Ego Hygiene
// SPDX-License-Identifier: MIT

use super::*;
use crate::final_video::{FinalAudioProperties, FinalVideoHandoff};
use crate::temporal::{RationalTime, TimeRange};
use serde_json::json;

fn digest(character: char) -> String {
    character.to_string().repeat(64)
}

fn configuration() -> AssemblyConfiguration {
    serde_json::from_value(json!({
        "schema": "aniflow.video-assembly-configuration/v1",
        "ffmpeg": {
            "executable": "/synthetic/ffmpeg",
            "version": "8.0.1",
            "sha256": digest('a')
        },
        "ffprobe": {
            "executable": "/synthetic/ffprobe",
            "version": "8.0.1",
            "sha256": digest('b')
        }
    }))
    .unwrap()
}

fn captions() -> FinishingCaptions {
    serde_json::from_value(json!({
        "lyrics_run_directory": "/synthetic/lyrics",
        "lyrics_delivery_directory": "/synthetic/srt",
        "configuration": {
            "schema": "aniflow.caption-configuration/v1",
            "mode": "burn_in",
            "settings": configuration(),
            "font": {
                "file": "/synthetic/font.ttf",
                "sha256": digest('c')
            },
            "style": {
                "font_size": 40,
                "bottom_margin": 32,
                "foreground": "ffffff",
                "box_color": "000000",
                "box_opacity": 180
            },
            "preview_cue_indices": []
        }
    }))
    .unwrap()
}

fn roles() -> [VariantRole; 8] {
    [
        VariantRole::Clean,
        VariantRole::Watermarked,
        VariantRole::Captioned,
        VariantRole::WatermarkedCaptioned,
        VariantRole::CleanShare,
        VariantRole::WatermarkedShare,
        VariantRole::CaptionedShare,
        VariantRole::WatermarkedCaptionedShare,
    ]
}

fn selection(index: usize, role: VariantRole) -> VariantSelection {
    VariantSelection {
        id: format!("variant-{index}"),
        role,
        required: true,
        output_path: format!("variant-{index}.mp4").into(),
        destinations: Vec::new(),
        audio: VariantAudioPolicy::PreserveExact,
    }
}

fn fixture_request(selected: &[VariantRole]) -> VariantProjectRequest {
    VariantProjectRequest {
        schema: REQUEST_SCHEMA.into(),
        video_run_directory: "/synthetic/accepted".into(),
        original_source_id: "source_video".into(),
        master_artifact_id: "lossless_master".into(),
        output_directory: "/synthetic/variants".into(),
        delivery: configuration(),
        captions: Some(captions()),
        watermark_owner_configuration_sha256: Some(digest('d')),
        share: Some(ShareSelection {
            owner_configuration_sha256: digest('e'),
            exclusive_maximum_bytes: 105_000_000,
        }),
        variants: selected
            .iter()
            .enumerate()
            .map(|(index, role)| selection(index, *role))
            .collect(),
    }
}

fn interval() -> TimeRange {
    TimeRange::new(RationalTime::ZERO, RationalTime::new(1, 1).unwrap()).unwrap()
}

/// Authored values exercise only the private pure projection. No file, native
/// checkpoint, acceptance, review or model execution is established by them.
fn synthetic_handoff_for_private_projection() -> FinalVideoHandoff {
    FinalVideoHandoff {
        schema: final_video::FINAL_VIDEO_HANDOFF_V1.into(),
        completion_id: digest('a'),
        plan_sha256: digest('b'),
        run_manifest_sha256: digest('c'),
        delivery_acceptance_sha256: digest('d'),
        source_lineage: vec![FinalSourceIdentity {
            id: "source_video".into(),
            artifact_type: "video/mp4".into(),
            sha256: digest('e'),
            byte_count: 8192,
            file_count: 1,
        }],
        artifacts: vec![FinalVideoArtifact {
            artifact_id: "lossless_master".into(),
            variant: FinalVideoVariant::CleanArchivalMaster,
            locator: "/synthetic/accepted/master.mp4".into(),
            sha256: digest('f'),
            byte_count: 4096,
            width: 16,
            height: 16,
            frame_count: 24,
            frame_rate: RationalTime::new(24, 1).unwrap(),
            video_interval: interval(),
            video_duration: RationalTime::new(1, 1).unwrap(),
            video_codec: "ffv1".into(),
            pixel_format: "bgr0".into(),
            color_primaries: "bt709".into(),
            color_transfer: "bt709".into(),
            color_matrix: "gbr".into(),
            color_range: "pc".into(),
            sample_aspect_ratio: "1/1".into(),
            orientation_degrees: 0,
            audio: None,
            metadata: None,
            producer_lock_sha256: digest('a'),
            stage_invocation_sha256: digest('b'),
            stage_checkpoint_sha256: digest('c'),
            private_report_sha256: digest('d'),
        }],
        creative_approval: "synthetic_unreviewed".into(),
        publication_authority: "none".into(),
        proof_state: "synthetic_unverified".into(),
    }
}

/// This deterministic supplied binding is a test seam for the private resolver;
/// public planning must obtain current lyrics/font observations itself.
fn synthetic_caption_binding(request: &VariantProjectRequest) -> Option<String> {
    request
        .variants
        .iter()
        .any(|variant| variant.role.captions())
        .then(|| {
            canonical_sha256(&("synthetic_caption_binding_only", &request.captions)).unwrap()
        })
}

fn project(
    request: &VariantProjectRequest,
    completion: &FinalVideoHandoff,
) -> VariantProjectPlan {
    resolve(
        request,
        completion,
        Vec::new(),
        synthetic_caption_binding(request),
    )
    .unwrap()
}

#[test]
fn explicit_subset_never_expands_all_configured_finishes_into_a_cartesian_product() {
    let request = fixture_request(&[VariantRole::WatermarkedShare, VariantRole::Captioned]);
    let completion = synthetic_handoff_for_private_projection();
    let before = completion.clone();
    let result = project(&request, &completion);
    assert_eq!(result.payload.variants.len(), 2);
    assert_eq!(
        result
            .payload
            .variants
            .iter()
            .map(|variant| variant.selection.role)
            .collect::<Vec<_>>(),
        [VariantRole::WatermarkedShare, VariantRole::Captioned]
    );
    assert_eq!(result.payload.request, request);
    assert_eq!(result.payload.original_source, completion.source_lineage[0]);
    assert_eq!(result.payload.archival_master, completion.artifacts[0]);
    assert_eq!(completion, before);
}

#[test]
fn all_eight_roles_can_be_selected_independently_with_explicit_omissions() {
    for role in roles() {
        let request = fixture_request(&[role]);
        let result = project(&request, &synthetic_handoff_for_private_projection());
        let variant = &result.payload.variants[0];
        assert_eq!(result.payload.variants.len(), 1);
        assert_eq!(variant.selection.role, role);
        assert_eq!(variant.pass_count, if role.share() { 2 } else { 1 });
        for (phase, selected) in [
            (VariantPhase::Branding, role.watermark()),
            (VariantPhase::Captions, role.captions()),
        ] {
            let step = variant.steps.iter().find(|step| step.phase == phase).unwrap();
            assert_eq!(
                step.readiness,
                if selected {
                    VariantReadiness::PendingOwnerSupport
                } else {
                    VariantReadiness::Omitted
                }
            );
            assert!(!step.reason.is_empty());
        }
    }
}

#[test]
fn missing_selected_settings_and_unobserved_caption_bindings_refuse_projection() {
    for role in roles() {
        let mut request = fixture_request(&[role]);
        if role.watermark() {
            request.watermark_owner_configuration_sha256 = None;
            assert!(request.validate().is_err());
        }
        let mut request = fixture_request(&[role]);
        if role.captions() {
            request.captions = None;
            assert!(request.validate().is_err());
        }
        let mut request = fixture_request(&[role]);
        if role.share() {
            request.share = None;
            assert!(request.validate().is_err());
        }
    }
    let completion = synthetic_handoff_for_private_projection();
    let captioned = fixture_request(&[VariantRole::Captioned]);
    assert!(resolve(&captioned, &completion, Vec::new(), None).is_err());
    assert!(resolve(&captioned, &completion, Vec::new(), Some("invalid".into())).is_err());
    let clean = fixture_request(&[VariantRole::Clean]);
    assert!(resolve(&clean, &completion, Vec::new(), Some(digest('a'))).is_err());
}

#[test]
fn duplicate_ids_and_portable_case_or_ancestor_output_collisions_are_refused() {
    let mut duplicate = fixture_request(&[VariantRole::Clean, VariantRole::Watermarked]);
    duplicate.variants[1].id = duplicate.variants[0].id.clone();
    assert!(duplicate.validate().is_err());
    for (first, second) in [
        ("Same.mp4", "same.mp4"),
        ("parent.mp4", "parent.mp4/child.mp4"),
        ("parent.mp4/child.mp4", "parent.mp4"),
    ] {
        let mut request = fixture_request(&[VariantRole::Clean, VariantRole::Clean]);
        request.variants[0].output_path = first.into();
        request.variants[1].output_path = second.into();
        assert!(request.validate().is_err(), "{first} conflicts with {second}");
    }
}

#[test]
fn output_paths_refuse_traversal_absolute_names_and_nonportable_members() {
    for path in [
        "../outside.mp4",
        "nested/../outside.mp4",
        "/absolute.mp4",
        "./candidate.mp4",
        "nested/./candidate.mp4",
        "nested//candidate.mp4",
        "back\\slash.mp4",
        "bad?.mp4",
        "trailing. /candidate.mp4",
        "candidate.MP4",
        "candidate.mov",
        "con.mp4",
        "PRN.mp4",
        "folder/AUX.mp4",
        "nul.mp4",
        "COM1.mp4",
        "lpt9.mp4",
    ] {
        let mut request = fixture_request(&[VariantRole::Clean]);
        request.variants[0].output_path = path.into();
        assert!(request.validate().is_err(), "unsafe output {path}");
    }
    for output in [
        "/synthetic/accepted",
        "/synthetic/accepted/variants",
        "/synthetic",
        "relative",
    ] {
        let mut request = fixture_request(&[VariantRole::Clean]);
        request.output_directory = output.into();
        assert!(request.validate().is_err(), "unsafe output root {output}");
    }
}

#[test]
fn requests_are_bounded_closed_and_only_the_explicit_finite_selection_is_allowed() {
    let request = fixture_request(&[VariantRole::Clean]);
    let bytes = serde_json::to_vec(&request).unwrap();
    assert_eq!(
        VariantProjectRequest::from_json_slice(&bytes).unwrap(),
        request
    );
    let oversized = vec![b' '; 262_145];
    assert!(
        VariantProjectRequest::from_json_slice(&oversized)
            .unwrap_err()
            .to_string()
            .contains("256 KiB")
    );
    let mut unknown = serde_json::to_value(&request).unwrap();
    unknown["approve"] = json!(true);
    assert!(
        VariantProjectRequest::from_json_slice(&serde_json::to_vec(&unknown).unwrap()).is_err()
    );
    let mut unknown = serde_json::to_value(&request).unwrap();
    unknown["variants"][0]["run"] = json!(true);
    assert!(
        VariantProjectRequest::from_json_slice(&serde_json::to_vec(&unknown).unwrap()).is_err()
    );
    let mut unknown = serde_json::to_value(&request).unwrap();
    unknown["share"]["actual_final_bytes"] = json!(1024);
    assert!(
        VariantProjectRequest::from_json_slice(&serde_json::to_vec(&unknown).unwrap()).is_err()
    );
    let mut selected = request.clone();
    selected.variants.clear();
    assert!(selected.validate().is_err());
    selected.variants = (0..16)
        .map(|index| selection(index, VariantRole::Clean))
        .collect();
    selected.validate().unwrap();
    selected.variants.push(selection(16, VariantRole::Clean));
    assert!(selected.validate().is_err());
}

#[test]
fn original_and_clean_master_identity_cannot_be_missing_duplicated_or_substituted() {
    let request = fixture_request(&[VariantRole::Clean]);
    for case in 0..9 {
        let mut completion = synthetic_handoff_for_private_projection();
        match case {
            0 => completion.source_lineage.clear(),
            1 => completion.source_lineage.push(completion.source_lineage[0].clone()),
            2 => completion.source_lineage[0].artifact_type = "image/png".into(),
            3 => completion.source_lineage[0].file_count = 2,
            4 => completion.source_lineage[0].byte_count = 0,
            5 => completion.artifacts.clear(),
            6 => completion.artifacts.push(completion.artifacts[0].clone()),
            7 => completion.artifacts[0].variant = FinalVideoVariant::DestinationCopy,
            8 => completion.artifacts[0].sha256 = "unobserved".into(),
            _ => unreachable!(),
        }
        assert!(
            resolve(&request, &completion, Vec::new(), None).is_err(),
            "substituted identity case {case}"
        );
    }
    let mut completion = synthetic_handoff_for_private_projection();
    completion.artifacts[0].byte_count = request.delivery.maximum_source_bytes + 1;
    assert!(resolve(&request, &completion, Vec::new(), None).is_err());
}

#[test]
fn watermark_changes_invalidate_only_the_selected_branded_media_identities() {
    let completion = synthetic_handoff_for_private_projection();
    let before = fixture_request(&roles());
    let first = project(&before, &completion);
    let mut after = before.clone();
    after.watermark_owner_configuration_sha256 = Some(digest('f'));
    let changed = project(&after, &completion);
    assert_ne!(first.project_sha256, changed.project_sha256);
    for (old, new) in first.payload.variants.iter().zip(&changed.payload.variants) {
        assert_eq!(
            old.media_binding_sha256 == new.media_binding_sha256,
            !old.selection.role.watermark()
        );
    }
}

#[test]
fn share_owner_or_budget_changes_leave_full_quality_siblings_reusable() {
    let completion = synthetic_handoff_for_private_projection();
    let before = fixture_request(&roles());
    let first = project(&before, &completion);
    for change_owner in [false, true] {
        let mut after = before.clone();
        if change_owner {
            after.share.as_mut().unwrap().owner_configuration_sha256 = digest('f');
        } else {
            after.share.as_mut().unwrap().exclusive_maximum_bytes -= 1;
        }
        let changed = project(&after, &completion);
        for (old, new) in first.payload.variants.iter().zip(&changed.payload.variants) {
            assert_eq!(
                old.media_binding_sha256 == new.media_binding_sha256,
                !old.selection.role.share()
            );
        }
    }
}

#[test]
fn caption_font_or_style_bindings_affect_only_captioned_descendants() {
    let completion = synthetic_handoff_for_private_projection();
    let before = fixture_request(&roles());
    let first = project(&before, &completion);
    for change_font in [false, true] {
        let mut after = before.clone();
        let configuration = &mut after.captions.as_mut().unwrap().configuration;
        if change_font {
            configuration.font.sha256 = digest('f');
        } else {
            configuration.style.font_size += 1;
        }
        let changed = project(&after, &completion);
        for (old, new) in first.payload.variants.iter().zip(&changed.payload.variants) {
            assert_eq!(
                old.media_binding_sha256 == new.media_binding_sha256,
                !old.selection.role.captions()
            );
        }
    }
}

#[test]
fn changed_original_master_or_producer_acceptance_invalidates_every_descendant() {
    let request = fixture_request(&roles());
    let before = synthetic_handoff_for_private_projection();
    let first = project(&request, &before);
    for change in 0..3 {
        let mut completion = before.clone();
        match change {
            0 => completion.source_lineage[0].sha256 = digest('a'),
            1 => completion.artifacts[0].sha256 = digest('b'),
            2 => completion.artifacts[0].stage_checkpoint_sha256 = digest('e'),
            _ => unreachable!(),
        }
        let changed = project(&request, &completion);
        for (old, new) in first.payload.variants.iter().zip(&changed.payload.variants) {
            assert_ne!(old.media_binding_sha256, new.media_binding_sha256);
            assert_ne!(old.encode_group_sha256, new.encode_group_sha256);
        }
    }
}

#[test]
fn compatible_encode_groups_ignore_ids_destinations_and_output_mapping() {
    let completion = synthetic_handoff_for_private_projection();
    let mut request = fixture_request(&[VariantRole::Clean, VariantRole::Clean]);
    request.variants[1].required = false;
    request.variants[1].destinations = vec![Destination::Tiktok];
    let result = project(&request, &completion);
    let first = &result.payload.variants[0];
    let second = &result.payload.variants[1];
    assert_eq!(first.media_binding_sha256, second.media_binding_sha256);
    assert_eq!(first.encode_group_sha256, second.encode_group_sha256);
    assert_ne!(first.output_binding_sha256, second.output_binding_sha256);
    assert_eq!(result.payload.compatible_encode_groups.len(), 1);
    assert_eq!(
        result.payload.compatible_encode_groups[0].variant_ids,
        vec!["variant-0".to_owned(), "variant-1".to_owned()]
    );
    assert_eq!(result.payload.compatible_encode_groups[0].pass_count, 1);
    assert_eq!(
        result.payload.retained_outputs_upper_bound_bytes,
        request.delivery.maximum_output_bytes * 2
    );
}

#[test]
fn changing_only_output_mapping_preserves_media_identity_and_changes_output_authority() {
    let completion = synthetic_handoff_for_private_projection();
    let before = fixture_request(&[VariantRole::WatermarkedShare]);
    let first = project(&before, &completion);
    let mut after = before.clone();
    after.output_directory = "/synthetic/other-variants".into();
    after.variants[0].id = "explicit-share".into();
    after.variants[0].output_path = "mapped-share.mp4".into();
    after.variants[0].destinations = vec![Destination::Tiktok];
    after.variants[0].required = false;
    let changed = project(&after, &completion);
    let old = &first.payload.variants[0];
    let new = &changed.payload.variants[0];
    assert_eq!(old.media_binding_sha256, new.media_binding_sha256);
    assert_eq!(old.encode_group_sha256, new.encode_group_sha256);
    assert_ne!(old.output_binding_sha256, new.output_binding_sha256);
    assert_ne!(first.project_sha256, changed.project_sha256);
}

#[test]
fn metadata_changes_do_not_demand_another_lossy_encode_group() {
    let completion = synthetic_handoff_for_private_projection();
    let before = fixture_request(&[VariantRole::Clean]);
    let first = project(&before, &completion);
    let mut after = before.clone();
    after.delivery.delivery_metadata = Some(
        serde_json::from_value(json!({
            "schema": "aniflow.delivery-metadata-policy/v1",
            "mode": "minimal",
            "approved": {}
        }))
        .unwrap(),
    );
    let changed = project(&after, &completion);
    let old = &first.payload.variants[0];
    let new = &changed.payload.variants[0];
    assert_eq!(old.encode_group_sha256, new.encode_group_sha256);
    assert_ne!(old.media_binding_sha256, new.media_binding_sha256);
    assert_eq!(
        new.steps
            .iter()
            .find(|step| step.phase == VariantPhase::MetadataMux)
            .unwrap()
            .readiness,
        VariantReadiness::PendingNativePlan
    );
}

#[test]
fn share_passes_retain_the_same_filter_identity_and_exclusive_upper_bound() {
    let completion = synthetic_handoff_for_private_projection();
    let mut request = fixture_request(&[VariantRole::Watermarked, VariantRole::WatermarkedShare]);
    let result = project(&request, &completion);
    let standalone = &result.payload.variants[0];
    let share = &result.payload.variants[1];
    assert_eq!(standalone.filter_chain_sha256, share.filter_chain_sha256);
    assert_ne!(standalone.encode_group_sha256, share.encode_group_sha256);
    assert_eq!(share.pass_count, 2);
    assert_eq!(
        share.pass_filter_chain_sha256,
        vec![share.filter_chain_sha256.clone(), share.filter_chain_sha256.clone()]
    );
    assert_eq!(share.retained_output_upper_bound_bytes, 104_999_999);
    request.share.as_mut().unwrap().exclusive_maximum_bytes = 1024;
    assert_eq!(
        project(&request, &completion).payload.variants[1].retained_output_upper_bound_bytes,
        1023
    );
    request.share.as_mut().unwrap().exclusive_maximum_bytes = 1023;
    assert!(request.validate().is_err());
    request.share.as_mut().unwrap().exclusive_maximum_bytes =
        request.delivery.maximum_output_bytes + 1;
    assert!(request.validate().is_err());
}

#[test]
fn planned_variants_never_gain_actual_outputs_free_space_or_review_acceptance() {
    let result = project(&fixture_request(&roles()), &synthetic_handoff_for_private_projection());
    assert_eq!(result.schema, PLAN_SCHEMA);
    assert!(!result.payload.execution_available);
    assert!(!result.payload.extraction_or_upscale_requested);
    assert!(!result.payload.free_space_observed);
    assert!(result.payload.peak_working_bytes.is_none());
    assert_eq!(
        result.payload.retained_outputs_upper_bound_bytes,
        result
            .payload
            .variants
            .iter()
            .map(|variant| variant.retained_output_upper_bound_bytes)
            .sum::<u64>()
    );
    for variant in &result.payload.variants {
        assert!(variant.actual_final_bytes.is_none());
        assert!(variant.actual_final_sha256.is_none());
        assert_eq!(
            variant.steps.last().unwrap().readiness,
            VariantReadiness::PendingSuppliedReview
        );
        for phase in [
            VariantPhase::Color,
            VariantPhase::InvisibleMark,
            VariantPhase::Credentials,
        ] {
            let step = variant.steps.iter().find(|step| step.phase == phase).unwrap();
            assert_eq!(step.readiness, VariantReadiness::Omitted);
            assert!(!step.reason.is_empty());
        }
    }
}

#[test]
fn silent_source_policy_refuses_audio_instead_of_dropping_or_reencoding_it() {
    let mut completion = synthetic_handoff_for_private_projection();
    completion.artifacts[0].audio = Some(FinalAudioProperties {
        codec: "aac".into(),
        profile: "LC".into(),
        sample_rate_hz: 48_000,
        channels: 2,
        channel_layout: "stereo".into(),
        interval: interval(),
        packet_configuration_timing_sha256: digest('a'),
    });
    let mut request = fixture_request(&[VariantRole::CleanShare]);
    project(&request, &completion);
    request.variants[0].audio = VariantAudioPolicy::RequireSilentSource;
    assert!(resolve(&request, &completion, Vec::new(), None).is_err());
    completion.artifacts[0].audio = None;
    project(&request, &completion);
}

#[test]
fn duplicate_or_audio_only_destination_profiles_are_not_video_variant_selection() {
    let mut request = fixture_request(&[VariantRole::Clean]);
    request.variants[0].destinations = vec![Destination::Tiktok, Destination::Tiktok];
    assert!(request.validate().is_err());
    request.variants[0].destinations = vec![Destination::Soundcloud];
    assert!(request.validate().is_err());
    request.variants[0].destinations = vec![Destination::Distrokid];
    assert!(request.validate().is_err());
}

#[test]
fn public_planning_refuses_loose_files_without_creating_outputs_or_authority() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let source = root.join("source");
    std::fs::create_dir(&source).unwrap();
    let loose = source.join("loose.mp4");
    let bytes = b"synthetic non-media bytes; no accepted producer";
    std::fs::write(&loose, bytes).unwrap();
    let output = root.join("uncreated-variants");
    let mut request = fixture_request(&[VariantRole::Clean]);
    request.video_run_directory = source.clone();
    request.output_directory = output.clone();
    assert!(plan(&request, &CancellationToken::default()).is_err());
    assert!(!output.exists());
    assert!(!root.join("writer.lock").exists());
    assert!(!source.join("writer.lock").exists());
    assert_eq!(std::fs::read(&loose).unwrap(), bytes);
    assert_eq!(std::fs::read_dir(&source).unwrap().count(), 1);
    assert_eq!(std::fs::read_dir(&root).unwrap().count(), 1);
}

#[test]
fn absolute_roots_refuse_raw_controls_and_dot_components_before_path_normalization() {
    for path in [
        "/synthetic/out\nname",
        "/synthetic/./variants",
        "/synthetic/variants/../other",
        "/synthetic/out\u{85}name",
    ] {
        let mut request = fixture_request(&[VariantRole::Clean]);
        request.output_directory = path.into();
        assert!(request.validate().is_err());
        let mut request = fixture_request(&[VariantRole::Clean]);
        request.video_run_directory = path.into();
        assert!(request.validate().is_err());
        let mut request = fixture_request(&[VariantRole::Clean]);
        request.delivery.ffmpeg.executable = path.into();
        assert!(request.validate().is_err());
        let mut request = fixture_request(&[VariantRole::Clean]);
        request.delivery.ffprobe.executable = path.into();
        assert!(request.validate().is_err());
    }
}

#[test]
fn unselected_caption_presets_get_static_checks_without_opening_their_files() {
    let request = fixture_request(&[VariantRole::Clean]);
    request.validate().unwrap();
    for field in 0..6 {
        let mut request = request.clone();
        let captions = request.captions.as_mut().unwrap();
        match field {
            0 => captions.lyrics_run_directory = "relative-lyrics".into(),
            1 => captions.lyrics_delivery_directory = PathBuf::new(),
            2 => captions.configuration.font.file = PathBuf::new(),
            3 => captions.configuration.preview_cue_indices = vec![64],
            4 => captions.configuration.settings.ffmpeg.executable = "relative-ffmpeg".into(),
            5 => captions.configuration.settings.ffprobe.executable = "relative-ffprobe".into(),
            _ => unreachable!(),
        }
        assert!(request.validate().is_err());
    }
}

#[test]
fn empty_executable_files_cannot_be_emitted_as_positive_component_evidence() {
    use sha2::{Digest, Sha256};

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().canonicalize().unwrap();
    let mut request = fixture_request(&[VariantRole::Clean]);
    for pin in [&mut request.delivery.ffmpeg, &mut request.delivery.ffprobe] {
        pin.executable = root.join(format!("{}.empty", pin.executable.file_name().unwrap().to_string_lossy()));
        std::fs::write(&pin.executable, b"").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&pin.executable, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        pin.sha256 = format!("{:x}", Sha256::digest(b""));
    }
    let error = observed_components(&request).unwrap_err();
    assert!(error.to_string().contains("nonempty executable"));
    assert_eq!(std::fs::read_dir(root).unwrap().count(), 2);
}

#[test]
fn explicit_master_caption_project_v2_does_not_widen_legacy_project_schema() {
    let mut selected = fixture_request(&[VariantRole::Captioned]);
    let captions = selected.captions.as_mut().unwrap();
    captions.configuration.schema = crate::subtitle_delivery::MASTER_CONFIGURATION_SCHEMA.into();
    captions.configuration.settings.delivery_metadata = Some(crate::delivery_metadata::DeliveryMetadataPolicy {
        schema: crate::delivery_metadata::DELIVERY_METADATA_POLICY_V1.into(),
        mode: crate::delivery_metadata::MetadataMode::Preserve, approved: Default::default(),
    });
    captions.configuration.validate().unwrap();
    assert!(selected.validate().is_err());
    selected.schema = REQUEST_SCHEMA_V2.into();
    selected.validate().unwrap();
    let planned = project(&selected, &synthetic_handoff_for_private_projection());
    assert_eq!(planned.schema, PLAN_SCHEMA_V2);
    assert!(!planned.payload.execution_available);
    for role in [VariantRole::CaptionedShare, VariantRole::WatermarkedCaptioned, VariantRole::WatermarkedCaptionedShare] {
        let mut changed = selected.clone(); changed.variants[0].role = role;
        assert!(changed.validate().is_err());
    }
}

#[test]
fn explicit_combined_project_v3_preserves_legacy_refusals_and_requires_one_caption_family() {
    let mut selected=fixture_request(&[VariantRole::Clean,VariantRole::WatermarkedCaptioned]);
    let metadata=crate::delivery_metadata::DeliveryMetadataPolicy {
        schema:crate::delivery_metadata::DELIVERY_METADATA_POLICY_V1.into(),
        mode:crate::delivery_metadata::MetadataMode::Preserve,approved:Default::default(),
    };
    selected.delivery.delivery_metadata=Some(metadata.clone());
    let captions=selected.captions.as_mut().unwrap();
    captions.configuration.schema=crate::subtitle_delivery::MASTER_CONFIGURATION_SCHEMA.into();
    captions.configuration.settings.delivery_metadata=Some(metadata);
    selected.schema=REQUEST_SCHEMA_V3.into();
    selected.validate().unwrap();
    let wire=crate::provider::canonical_json_bytes(&selected).unwrap();
    assert_eq!(VariantProjectRequest::from_json_slice(&wire).unwrap(),selected);
    let planned=project(&selected,&synthetic_handoff_for_private_projection());
    assert_eq!(planned.schema,PLAN_SCHEMA_V3);
    assert!(!planned.payload.execution_available);
    for version in [REQUEST_SCHEMA,REQUEST_SCHEMA_V2] {
        let mut legacy=selected.clone();legacy.schema=version.into();
        assert!(legacy.validate().is_err());
    }
    for role in [VariantRole::Captioned,VariantRole::CaptionedShare,VariantRole::WatermarkedCaptionedShare] {
        let mut changed=selected.clone();changed.variants[1].role=role;
        assert!(changed.validate().is_err());
    }
    let mut missing=selected;missing.watermark_owner_configuration_sha256=None;
    assert!(missing.validate().is_err());
}

#[test]
fn caption_share_project_v4_preserves_older_families_and_declares_two_passes() {
    for role in [VariantRole::CaptionedShare,VariantRole::WatermarkedCaptionedShare] {
        let mut selected=fixture_request(&[VariantRole::Clean,role]);
        selected.schema=REQUEST_SCHEMA_V4.into();
        let c=selected.captions.as_mut().unwrap();c.configuration.schema=crate::subtitle_delivery::MASTER_CONFIGURATION_SCHEMA.into();
        c.configuration.settings.delivery_metadata=Some(crate::delivery_metadata::DeliveryMetadataPolicy {
            schema:crate::delivery_metadata::DELIVERY_METADATA_POLICY_V1.into(),mode:crate::delivery_metadata::MetadataMode::Preserve,approved:Default::default()});
        selected.validate().unwrap();
        let result=project(&selected,&synthetic_handoff_for_private_projection());
        assert_eq!(result.schema,PLAN_SCHEMA_V4);
        assert_eq!(result.payload.variants[1].pass_count,2);
        assert_eq!(result.payload.variants[1].pass_filter_chain_sha256.len(),2);
        assert_eq!(result.payload.variants[1].pass_filter_chain_sha256[0],result.payload.variants[1].pass_filter_chain_sha256[1]);
        for version in [REQUEST_SCHEMA,REQUEST_SCHEMA_V2,REQUEST_SCHEMA_V3] {
            let mut legacy=selected.clone();legacy.schema=version.into();assert!(legacy.validate().is_err());
        }
        let mut mixed=selected;let mut variant=mixed.variants[1].clone();
        variant.id="other-family".into();variant.output_path="other-family.mp4".into();
        variant.role=if role==VariantRole::CaptionedShare {VariantRole::WatermarkedCaptioned}else{VariantRole::Captioned};
        mixed.variants.push(variant);assert!(mixed.validate().is_err());
    }
}
