use super::*;

fn role(role: &str, directory: impl Into<PathBuf>) -> Placement {
    Placement { role: role.into(), directory: directory.into() }
}

fn demand(role: &str, additional: u64, reserve: u64) -> Demand {
    Demand { role: role.into(), additional_bytes: additional, minimum_free_bytes: reserve }
}

/// Pure arithmetic fixture only: these are not observed host capacities.
fn synthetic_observation(include_unknown: bool) -> Observation {
    let mut placements = vec![
        PlacementObservation {
            role: "workspace".into(), state: PlacementState::Observed, reason: None,
            filesystem_id: Some("unix-device-7".into()), target_exists: Some(false),
            missing_components: Some(1),
        },
        PlacementObservation {
            role: "output".into(), state: PlacementState::Observed, reason: None,
            filesystem_id: Some("unix-device-7".into()), target_exists: Some(false),
            missing_components: Some(2),
        },
    ];
    if include_unknown {
        placements.push(unavailable(
            "components", PlacementState::Unavailable, Reason::FilesystemUnavailable,
        ));
    }
    report(placements, vec![FilesystemObservation {
        id: "unix-device-7".into(), identity: FilesystemIdentity { unix_device: 7 },
        roles: vec!["workspace".into(), "output".into()],
        minimum_available_bytes: 100, maximum_available_bytes: 180, sample_count: 4,
    }])
}

#[test]
fn aliases_share_one_capacity_and_fresh_demands_are_aggregated() {
    let observed = synthetic_observation(false);
    let comparison = observed.compare(&[
        demand("workspace", 40, 30), demand("output", 40, 20),
    ]).unwrap();
    assert_eq!(comparison.filesystems.len(), 1);
    let group = &comparison.filesystems[0];
    assert_eq!(group.additional_bytes, 80);
    assert_eq!(group.reserve_bytes, 30);
    assert_eq!(group.required_free_bytes, 110);
    assert_eq!(group.observed_available_bytes, 100);
    assert!(!group.planning_fits);
    assert_eq!(group.shortfall_bytes, 10);
    assert_eq!(group.headroom_bytes, 0);
    assert!(!comparison.processing_authorized);
}

#[test]
fn minimum_headroom_is_maximum_not_an_additional_reserve_per_alias() {
    let observed = synthetic_observation(false);
    let comparison = observed.compare(&[
        demand("workspace", 10, 30), demand("output", 15, 20),
    ]).unwrap();
    let group = &comparison.filesystems[0];
    assert_eq!(group.required_free_bytes, 55);
    assert_eq!(group.headroom_bytes, 45);
    assert!(group.planning_fits);
    assert!(!comparison.processing_authorized);
}

#[test]
fn unknown_roles_retain_unknown_capacity_without_a_zero_or_admission_fallback() {
    let observed = synthetic_observation(true);
    let comparison = observed.compare(&[
        demand("workspace", 10, 0), demand("output", 10, 0),
        demand("components", u64::MAX, u64::MAX),
    ]).unwrap();
    assert_eq!(comparison.unavailable_roles, ["components"]);
    assert!(!comparison.all_placements_observed);
    assert_eq!(comparison.filesystems.len(), 1);
    assert_eq!(comparison.filesystems[0].roles, ["workspace", "output"]);
    let encoded = serde_json::to_value(&comparison).unwrap();
    assert!(encoded.get("planning_fits_all").is_none());
    assert_eq!(encoded["processing_authorized"], false);
    let unavailable = &observed.report().placements[2];
    assert!(unavailable.filesystem_id.is_none());
    assert!(unavailable.target_exists.is_none());
}

#[test]
fn demand_roles_require_an_exact_bijection_and_checked_byte_arithmetic() {
    let observed = synthetic_observation(false);
    assert!(observed.compare(&[demand("workspace", 1, 0)]).is_err());
    assert!(observed.compare(&[
        demand("workspace", 1, 0), demand("workspace", 1, 0),
    ]).is_err());
    assert!(observed.compare(&[
        demand("workspace", 1, 0), demand("other", 1, 0),
    ]).is_err());
    assert!(observed.compare(&[
        demand("workspace", u64::MAX, 0), demand("output", 1, 0),
    ]).is_err());
    assert!(observed.compare(&[
        demand("workspace", u64::MAX, 1), demand("output", 0, 0),
    ]).is_err());
}

#[test]
fn the_profile_rejects_unbounded_or_ambiguous_roles_before_observation() {
    let token = CancellationToken::default();
    assert!(observe(&[], &token).is_err());
    let root = std::env::current_dir().unwrap();
    let excessive: Vec<_> = (0..9).map(|i| role(&format!("role-{i}"), &root)).collect();
    assert!(observe(&excessive, &token).is_err());
    assert!(observe(&[role("same", &root), role("same", &root)], &token).is_err());
    for name in ["", "Uppercase", "space role", "role\n", "role\u{85}", "../role"] {
        assert!(observe(&[role(name, &root)], &token).is_err());
    }
    assert!(observe(&[role(&"a".repeat(65), &root)], &token).is_err());
}

#[cfg(unix)]
fn root() -> (tempfile::TempDir, PathBuf) {
    let temporary = tempfile::tempdir().unwrap();
    // macOS /var and tempfile roots can contain symlink aliases.
    let canonical = temporary.path().canonicalize().unwrap();
    (temporary, canonical)
}

#[cfg(unix)]
fn names(root: &std::path::Path) -> Vec<std::ffi::OsString> {
    let mut values = std::fs::read_dir(root).unwrap()
        .map(|entry| entry.unwrap().file_name()).collect::<Vec<_>>();
    values.sort();
    values
}

#[cfg(unix)]
#[test]
fn prospective_unicode_and_spaced_directories_use_existing_parent_without_creation() {
    let (_temporary, root) = root();
    let marker = root.join("source.txt");
    std::fs::write(&marker, b"synthetic original; no media").unwrap();
    let before = names(&root);
    let target = root.join("new workspace").join("日本語").join("output");
    let observed = observe(&[role("workspace", &target)], &CancellationToken::default()).unwrap();
    let report = observed.report();
    assert!(report.all_placements_observed);
    assert_eq!(report.placements[0].state, PlacementState::Observed);
    assert_eq!(report.placements[0].target_exists, Some(false));
    assert_eq!(report.placements[0].missing_components, Some(3));
    assert_eq!(report.filesystems.len(), 1);
    assert!(!target.exists());
    assert!(!root.join("new workspace").exists());
    assert_eq!(names(&root), before);
    assert_eq!(std::fs::read(&marker).unwrap(), b"synthetic original; no media");
    assert!(!report.processing_authorized);
    assert!(!report.checkpoint_validation_performed);
    assert!(!report.allocated_blocks_measured);
}

#[cfg(unix)]
#[test]
fn actual_same_filesystem_paths_aggregate_by_device_instead_of_path_strings() {
    use std::os::unix::fs::MetadataExt as _;
    let (_temporary, root) = root();
    let first = root.join("workspace");
    let second = root.join("output");
    std::fs::create_dir(&first).unwrap();
    std::fs::create_dir(&second).unwrap();
    let before = names(&root);
    let observed = observe(&[
        role("workspace", &first), role("output", second.join("future")),
    ], &CancellationToken::default()).unwrap();
    let report = observed.report();
    let device = std::fs::metadata(&first).unwrap().dev();
    assert!(report.all_placements_observed);
    assert_eq!(report.filesystems.len(), 1);
    assert_eq!(report.filesystems[0].identity.unix_device, device);
    assert_eq!(report.filesystems[0].roles, ["workspace", "output"]);
    assert_eq!(report.filesystems[0].sample_count, 4);
    assert!(report.filesystems[0].minimum_available_bytes
        <= report.filesystems[0].maximum_available_bytes);
    assert_eq!(report.placements[0].filesystem_id, report.placements[1].filesystem_id);
    assert_eq!(report.placements[0].target_exists, Some(true));
    assert_eq!(report.placements[1].target_exists, Some(false));
    assert_eq!(names(&root), before);
    assert!(!second.join("future").exists());
}

#[cfg(unix)]
#[test]
fn ancestor_leaf_and_dangling_symlinks_are_not_followed_or_treated_as_missing() {
    use std::os::unix::fs::symlink;
    let (_temporary, root) = root();
    let real = root.join("real");
    std::fs::create_dir(&real).unwrap();
    symlink(&real, root.join("linked")).unwrap();
    symlink(root.join("missing"), root.join("dangling")).unwrap();
    let before = names(&root);
    let observed = observe(&[
        role("ancestor", root.join("linked/new")),
        role("leaf", root.join("linked")),
        role("dangling", root.join("dangling/new")),
    ], &CancellationToken::default()).unwrap();
    assert!(!observed.report().all_placements_observed);
    assert!(observed.report().filesystems.is_empty());
    for placement in &observed.report().placements {
        assert_eq!(placement.reason, Some(Reason::SymlinkComponent));
        assert_eq!(placement.state, PlacementState::Unavailable);
        assert!(placement.filesystem_id.is_none());
    }
    assert_eq!(names(&root), before);
    assert!(!real.join("new").exists());
}

#[cfg(unix)]
#[test]
fn ordinary_files_cannot_supply_directory_placement_or_a_parent_fallback() {
    let (_temporary, root) = root();
    let file = root.join("keep.txt");
    std::fs::write(&file, b"unchanged synthetic source").unwrap();
    let observed = observe(&[
        role("leaf", &file), role("ancestor", file.join("child")),
    ], &CancellationToken::default()).unwrap();
    for placement in &observed.report().placements {
        assert_eq!(placement.reason, Some(Reason::NonDirectoryComponent));
        assert!(placement.filesystem_id.is_none());
    }
    assert!(observed.report().filesystems.is_empty());
    assert_eq!(std::fs::read(file).unwrap(), b"unchanged synthetic source");
    assert_eq!(names(&root).len(), 1);
}

#[cfg(unix)]
#[test]
fn raw_dot_controls_and_path_bounds_refuse_without_normalization_or_creation() {
    let (_temporary, root) = root();
    let before = names(&root);
    let invalid = [
        PathBuf::from("relative"),
        PathBuf::from(format!("{}/./future", root.display())),
        PathBuf::from(format!("{}/future/../other", root.display())),
        root.join("line\nbreak"),
        root.join("control\u{85}"),
        PathBuf::from(format!("/{}", "a".repeat(4096))),
        PathBuf::from(format!("/{}", vec!["a"; 513].join("/"))),
    ];
    for path in invalid {
        assert!(observe(&[role("workspace", path)], &CancellationToken::default()).is_err());
    }
    assert_eq!(names(&root), before);
}

#[cfg(unix)]
#[test]
fn changed_directory_identity_between_passes_is_not_capacity_evidence() {
    let (_temporary, root) = root();
    let anchor = root.join("anchor");
    let retained = root.join("retained");
    std::fs::create_dir(&anchor).unwrap();
    std::fs::write(anchor.join("original.txt"), b"retained synthetic source").unwrap();
    let observed = observe_with(
        &[role("workspace", anchor.join("future"))],
        &CancellationToken::default(),
        || {
            std::fs::rename(&anchor, &retained).unwrap();
            std::fs::create_dir(&anchor).unwrap();
        },
    ).unwrap();
    assert_eq!(observed.report().placements[0].reason, Some(Reason::ChangedDuringObservation));
    assert!(observed.report().filesystems.is_empty());
    assert_eq!(std::fs::read(retained.join("original.txt")).unwrap(), b"retained synthetic source");
    assert!(!anchor.join("future").exists());
}

#[cfg(unix)]
#[test]
fn a_new_directory_between_passes_does_not_silently_replace_the_ancestor_binding() {
    let (_temporary, root) = root();
    let target = root.join("new-parent");
    let observed = observe_with(
        &[role("workspace", target.join("future"))],
        &CancellationToken::default(),
        || std::fs::create_dir(&target).unwrap(),
    ).unwrap();
    assert_eq!(observed.report().placements[0].reason, Some(Reason::ChangedDuringObservation));
    assert!(observed.report().filesystems.is_empty());
    assert!(!target.join("future").exists());
}

#[cfg(unix)]
#[test]
fn cancellation_before_or_between_passes_creates_no_state() {
    let (_temporary, root) = root();
    let target = root.join("uncreated");
    let before = names(&root);
    let token = CancellationToken::default();
    token.cancel();
    let error = observe(&[role("workspace", &target)], &token).unwrap_err();
    assert_eq!(error.category(), crate::ErrorCategory::Execution);
    let token = CancellationToken::default();
    let error = observe_with(
        &[role("workspace", &target)], &token, || token.cancel(),
    ).unwrap_err();
    assert_eq!(error.category(), crate::ErrorCategory::Execution);
    assert_eq!(names(&root), before);
    assert!(!target.exists());
}

#[cfg(unix)]
#[test]
fn serialized_observations_and_comparisons_never_disclose_placement_paths() {
    let (_temporary, root) = root();
    let private = root.join("private-project-location");
    let observed = observe(&[role("workspace", &private)], &CancellationToken::default()).unwrap();
    let comparison = observed.compare(&[demand("workspace", 1, 0)]).unwrap();
    for encoded in [
        serde_json::to_string(observed.report()).unwrap(),
        serde_json::to_string(&comparison).unwrap(),
        format!("{observed:?}"),
    ] {
        assert!(!encoded.contains(root.to_str().unwrap()));
        assert!(!encoded.contains("private-project-location"));
        assert!(!encoded.contains("requested_directory"));
        assert!(!encoded.contains("existing_ancestor"));
    }
}

#[cfg(not(unix))]
#[test]
fn non_unix_is_structured_unsupported_without_zero_capacity() {
    let directory = std::env::current_dir().unwrap().join("uncreated-observation-target");
    let observed = observe(&[role("workspace", &directory)], &CancellationToken::default()).unwrap();
    let placement = &observed.report().placements[0];
    assert_eq!(placement.state, PlacementState::UnsupportedPlatform);
    assert_eq!(placement.reason, Some(Reason::UnsupportedPlatform));
    assert!(placement.filesystem_id.is_none());
    assert!(observed.report().filesystems.is_empty());
    let comparison = observed.compare(&[demand("workspace", 1, 0)]).unwrap();
    assert!(comparison.filesystems.is_empty());
    assert_eq!(comparison.unavailable_roles, ["workspace"]);
    assert!(!comparison.processing_authorized);
}
