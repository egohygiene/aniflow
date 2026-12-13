//! Read-only local filesystem snapshots for declared storage allowances.
//!
//! These observations do not reserve storage, validate checkpoints or admit work.
//! Public reports exclude paths; prospective paths stay in the bounded call only.
use super::invalid;
use crate::{CancellationToken, Result};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

pub const REPORT_SCHEMA: &str = "aniflow.filesystem-storage-observation/v1";
pub const COMPARISON_SCHEMA: &str = "aniflow.filesystem-storage-comparison/v1";
const MAXIMUM_PLACEMENTS: usize = 8;
const EXTENDED_PLACEMENTS:usize=16;
pub const EXTENDED_REPORT_SCHEMA:&str="aniflow.filesystem-storage-observation/v2";
pub const EXTENDED_COMPARISON_SCHEMA:&str="aniflow.filesystem-storage-comparison/v2";
const MAXIMUM_PATH_BYTES: usize = 4096;
const MAXIMUM_COMPONENTS: usize = 512;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placement {
    pub role: String,
    pub directory: PathBuf,
}

/// Fresh logical allowances, not observed allocation or validated reuse credit.
/// minimum_free_bytes is a remaining-headroom floor, not an additional role cost.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Demand {
    pub role: String,
    pub additional_bytes: u64,
    pub minimum_free_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FilesystemIdentity {
    pub unix_device: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PlacementState {
    Observed,
    Unavailable,
    UnsupportedPlatform,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    SymlinkComponent,
    NonDirectoryComponent,
    NonCanonicalAncestor,
    PathUnavailable,
    FilesystemUnavailable,
    ChangedDuringObservation,
    UnsupportedPlatform,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PlacementObservation {
    pub role: String,
    pub state: PlacementState,
    pub reason: Option<Reason>,
    pub filesystem_id: Option<String>,
    pub target_exists: Option<bool>,
    pub missing_components: Option<u16>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FilesystemObservation {
    pub id: String,
    pub identity: FilesystemIdentity,
    pub roles: Vec<String>,
    /// One conservative availability for all aliases; never sum duplicate free bytes.
    pub minimum_available_bytes: u64,
    pub maximum_available_bytes: u64,
    pub sample_count: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema: String,
    pub identity_scope: String,
    pub placements: Vec<PlacementObservation>,
    pub filesystems: Vec<FilesystemObservation>,
    pub all_placements_observed: bool,
    pub processing_authorized: bool,
    pub checkpoint_validation_performed: bool,
    pub allocated_blocks_measured: bool,
    pub limitations: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FilesystemComparison {
    pub filesystem_id: String,
    pub identity: FilesystemIdentity,
    pub roles: Vec<String>,
    pub additional_bytes: u64,
    pub reserve_bytes: u64,
    pub required_free_bytes: u64,
    pub observed_available_bytes: u64,
    /// Conditional allowance comparison, not admission or a completion guarantee.
    pub planning_fits: bool,
    pub headroom_bytes: u64,
    pub shortfall_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Comparison {
    pub schema: String,
    pub filesystems: Vec<FilesystemComparison>,
    pub unavailable_roles: Vec<String>,
    pub all_placements_observed: bool,
    pub additional_basis: String,
    pub reserve_method: String,
    pub processing_authorized: bool,
}

/// Constructed only by this owner; no deserialization or public snapshot constructor.
/// Reports may be copied for delivery, but cannot be adopted as fresh observations.
#[derive(Debug)]
pub struct Observation {
    report: Report,
}

impl Observation {
    #[must_use]
    pub fn report(&self) -> &Report {
        &self.report
    }

    /// Compare caller-supplied fresh logical allowances with this ephemeral snapshot.
    /// Each selected role appears exactly once. Same-filesystem costs are summed;
    /// the maximum remaining-headroom floor is applied once to that aggregate.
    pub fn compare(&self, demands: &[Demand]) -> Result<Comparison> {
        if demands.len() != self.report.placements.len() {
            return Err(invalid("supply one storage demand for every observed placement role"));
        }
        let selected: BTreeSet<_> = self.report.placements.iter().map(|p| p.role.as_str()).collect();
        let mut by_role = BTreeMap::new();
        for demand in demands {
            if !selected.contains(demand.role.as_str())
                || by_role.insert(demand.role.as_str(), demand).is_some()
            {
                return Err(invalid("storage demands must match each placement role exactly once"));
            }
        }
        let mut filesystems = Vec::new();
        for observed in &self.report.filesystems {
            let mut additional = 0_u64;
            let mut reserve = 0_u64;
            for role in &observed.roles {
                let demand = by_role[role.as_str()];
                additional = additional.checked_add(demand.additional_bytes)
                    .ok_or_else(|| invalid("filesystem additional allowance overflow"))?;
                reserve = reserve.max(demand.minimum_free_bytes);
            }
            let required = additional.checked_add(reserve)
                .ok_or_else(|| invalid("filesystem allowance and reserve overflow"))?;
            let available = observed.minimum_available_bytes;
            filesystems.push(FilesystemComparison {
                filesystem_id: observed.id.clone(),
                identity: observed.identity,
                roles: observed.roles.clone(),
                additional_bytes: additional,
                reserve_bytes: reserve,
                required_free_bytes: required,
                observed_available_bytes: available,
                planning_fits: required <= available,
                headroom_bytes: available.saturating_sub(required),
                shortfall_bytes: required.saturating_sub(available),
            });
        }
        Ok(Comparison {
            schema: (if self.report.schema==EXTENDED_REPORT_SCHEMA{EXTENDED_COMPARISON_SCHEMA}else{COMPARISON_SCHEMA}).into(),
            filesystems,
            unavailable_roles: self.report.placements.iter()
                .filter(|p| p.state != PlacementState::Observed)
                .map(|p| p.role.clone()).collect(),
            all_placements_observed: self.report.all_placements_observed,
            additional_basis: "caller_supplied_fresh_logical_allowances; no physical-allocation measurement or checkpoint credit".into(),
            reserve_method: "sum additional bytes by observed logical filesystem; maximum requested remaining-headroom floor per filesystem".into(),
            processing_authorized: false,
        })
    }
}

fn validate(placements:&[Placement])->Result<()>{validate_with_limit(placements,MAXIMUM_PLACEMENTS)}
fn validate_with_limit(placements:&[Placement],maximum:usize)->Result<()>{
    if placements.is_empty()||placements.len()>maximum{
        return Err(invalid(if maximum==MAXIMUM_PLACEMENTS{"filesystem observation requires one to eight placements"}else{"filesystem observation requires one to sixteen placements"}));
    }
    let mut roles = BTreeSet::new();
    for placement in placements {
        let role = &placement.role;
        if role.is_empty() || role.len() > 64
            || !role.as_bytes()[0].is_ascii_lowercase()
            || !role.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_-".contains(&b))
            || !roles.insert(role)
        {
            return Err(invalid("filesystem placement roles require unique bounded lowercase ASCII identifiers"));
        }
        let text = placement.directory.to_str()
            .ok_or_else(|| invalid("filesystem placement paths require UTF-8"))?;
        if text.is_empty() || text.len() > MAXIMUM_PATH_BYTES
            || text.chars().any(char::is_control)
            || placement.directory.components().count() > MAXIMUM_COMPONENTS
        {
            return Err(invalid("filesystem placement path exceeds its finite UTF-8/component profile"));
        }
        #[cfg(unix)]
        if !placement.directory.is_absolute()
            || text.split('/').any(|part| matches!(part, "." | ".."))
        {
            return Err(invalid("filesystem placement requires an absolute path without raw dot components"));
        }
        #[cfg(not(unix))]
        if !placement.directory.is_absolute()
            || text.split(['/', '\\']).any(|part| matches!(part, "." | ".."))
        {
            return Err(invalid("filesystem placement requires an absolute path without raw dot components"));
        }
    }
    Ok(())
}

fn cancelled(token: &CancellationToken) -> Result<()> {
    if token.is_cancelled() {
        Err(crate::Error::new(
            crate::ErrorCategory::Execution, "filesystem storage observation cancelled",
        ))
    } else {
        Ok(())
    }
}

fn unavailable(role: &str, state: PlacementState, reason: Reason) -> PlacementObservation {
    PlacementObservation {
        role: role.into(), state, reason: Some(reason),
        filesystem_id: None, target_exists: None, missing_components: None,
    }
}

fn report(placements: Vec<PlacementObservation>, filesystems: Vec<FilesystemObservation>) -> Observation {
    let all_placements_observed = placements.iter().all(|p| p.state == PlacementState::Observed);
    Observation {
        report: Report {
            schema: REPORT_SCHEMA.into(),
            identity_scope: "unix_st_dev_within_this_observation; not an underlying shared-pool identity".into(),
            placements, filesystems, all_placements_observed,
            processing_authorized: false, checkpoint_validation_performed: false,
            allocated_blocks_measured: false,
            limitations: vec![
                "Ephemeral available-byte snapshots are not reservations, quotas, processing admission or guarantees of completion.".into(),
                "Distinct device identities may share APFS, btrfs, network or other backing pools; independent capacity is not established.".into(),
                "Per-mount/quota views and concurrent consumers may change availability; aliases use the minimum observed availability.".into(),
                "Logical allowance bytes are not allocated blocks, purgeable space or measured physical peak occupancy.".into(),
                "Bounded metadata/query counts do not impose a hard wall-time bound on kernel or network-filesystem calls.".into(),
                "Observed symlink/path changes are refused; read-only descriptor binding is not an OS sandbox or path reservation.".into(),
            ],
        },
    }
}

#[cfg(unix)]
struct Anchor {
    // Keep the inode alive between passes; no path or descriptor is serialized.
    _directory: std::fs::File,
    ancestor: PathBuf,
    unix_device: u64,
    inode: u64,
    target_exists: bool,
    missing_components: u16,
    available_bytes: u64,
}

#[cfg(unix)]
fn inspect(
    placement: &Placement,
    token: &CancellationToken,
) -> Result<std::result::Result<Anchor, Reason>> {
    use std::fs::OpenOptions;
    use std::io::ErrorKind;
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt};

    let mut current = PathBuf::new();
    let mut last = None;
    let mut missing = 0_u16;
    for component in placement.directory.components() {
        cancelled(token)?;
        current.push(component.as_os_str());
        if missing > 0 {
            missing += 1;
            continue;
        }
        match std::fs::symlink_metadata(&current) {
            Ok(metadata) => {
                if metadata.file_type().is_symlink() {
                    return Ok(Err(Reason::SymlinkComponent));
                }
                if !metadata.is_dir() {
                    return Ok(Err(Reason::NonDirectoryComponent));
                }
                last = Some((current.clone(), metadata));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => missing = 1,
            Err(_) => return Ok(Err(Reason::PathUnavailable)),
        }
    }
    let (ancestor, before) = match last {
        Some(value) => value,
        None => return Ok(Err(Reason::PathUnavailable)),
    };
    let canonical = match std::fs::canonicalize(&ancestor) {
        Ok(path) => path,
        Err(_) => return Ok(Err(Reason::PathUnavailable)),
    };
    if canonical.as_os_str() != ancestor.as_os_str() {
        return Ok(Err(Reason::NonCanonicalAncestor));
    }
    cancelled(token)?;
    let directory = match OpenOptions::new().read(true)
        .custom_flags(nix::libc::O_NOFOLLOW | nix::libc::O_DIRECTORY | nix::libc::O_NONBLOCK)
        .open(&ancestor)
    {
        Ok(file) => file,
        Err(_) => return Ok(Err(Reason::PathUnavailable)),
    };
    let opened = match directory.metadata() {
        Ok(metadata) => metadata,
        Err(_) => return Ok(Err(Reason::PathUnavailable)),
    };
    if !opened.is_dir() || before.dev() != opened.dev() || before.ino() != opened.ino() {
        return Ok(Err(Reason::ChangedDuringObservation));
    }
    let available_bytes = match crate::cache_v3::available_storage_on(&directory) {
        Ok(value) => value,
        Err(_) => return Ok(Err(Reason::FilesystemUnavailable)),
    };
    let after = match std::fs::symlink_metadata(&ancestor) {
        Ok(metadata) => metadata,
        Err(_) => return Ok(Err(Reason::ChangedDuringObservation)),
    };
    let after_canonical = match std::fs::canonicalize(&ancestor) {
        Ok(path) => path,
        Err(_) => return Ok(Err(Reason::ChangedDuringObservation)),
    };
    if after.file_type().is_symlink() || !after.is_dir()
        || opened.dev() != after.dev() || opened.ino() != after.ino()
        || after_canonical.as_os_str() != ancestor.as_os_str()
    {
        return Ok(Err(Reason::ChangedDuringObservation));
    }
    cancelled(token)?;
    Ok(Ok(Anchor {
        _directory: directory, ancestor, unix_device: opened.dev(), inode: opened.ino(),
        target_exists: missing == 0, missing_components: missing, available_bytes,
    }))
}

#[cfg(unix)]
fn same_anchor(first: &Anchor, second: &Anchor) -> bool {
    first.ancestor == second.ancestor && first.unix_device == second.unix_device
        && first.inode == second.inode && first.target_exists == second.target_exists
        && first.missing_components == second.missing_components
}

/// Observe prospective directories with finite metadata queries and no creation.
/// Missing tails use the nearest observed canonical directory. This never scans
/// media, adopts checkpoints, acquires components or creates logs/locks/state.
pub fn observe(placements: &[Placement], token: &CancellationToken) -> Result<Observation> {
    observe_with(placements, token, || {})
}

// A private between-pass seam supports deterministic path/cancellation controls.
// The public owner always supplies an empty closure.
fn observe_with<F:FnOnce()>(placements:&[Placement],token:&CancellationToken,between_passes:F)->Result<Observation>{
    observe_with_limit(placements,token,between_passes,MAXIMUM_PLACEMENTS)
}
/// Explicit v2 bound for two independently selected caches plus media/validator roles.
/// The same descriptor-bound snapshot/comparison owner serves both versions.
pub fn observe_extended(placements:&[Placement],token:&CancellationToken)->Result<Observation>{
    observe_with_limit(placements,token,||{},EXTENDED_PLACEMENTS)
}
fn selected_report(placements:Vec<PlacementObservation>,filesystems:Vec<FilesystemObservation>,maximum:usize)->Observation{
    let mut observed=report(placements,filesystems);
    if maximum==EXTENDED_PLACEMENTS{observed.report.schema=EXTENDED_REPORT_SCHEMA.into();}
    observed
}
fn observe_with_limit<F:FnOnce()>(placements:&[Placement],token:&CancellationToken,between_passes:F,maximum:usize)->Result<Observation>{
    if maximum==MAXIMUM_PLACEMENTS{validate(placements)?;}else{validate_with_limit(placements,maximum)?;}
    cancelled(token)?;
    #[cfg(not(unix))]
    {
        let _ = between_passes;
        let values = placements.iter().map(|p| unavailable(
            &p.role, PlacementState::UnsupportedPlatform, Reason::UnsupportedPlatform,
        )).collect();
        Ok(selected_report(values,Vec::new(),maximum))
    }
    #[cfg(unix)]
    {
        let mut first = Vec::new();
        let mut results = Vec::new();
        for placement in placements {
            match inspect(placement, token)? {
                Ok(anchor) => {
                    first.push(Some(anchor));
                    results.push(None);
                }
                Err(reason) => {
                    first.push(None);
                    results.push(Some(unavailable(&placement.role, PlacementState::Unavailable, reason)));
                }
            }
        }
        between_passes();
        let mut groups = BTreeMap::<u64, FilesystemObservation>::new();
        for (index, placement) in placements.iter().enumerate() {
            cancelled(token)?;
            let Some(before) = first[index].as_ref() else { continue };
            let after = match inspect(placement, token)? {
                Ok(anchor) => anchor,
                Err(reason) => {
                    results[index] = Some(unavailable(&placement.role, PlacementState::Unavailable, reason));
                    continue;
                }
            };
            if !same_anchor(before, &after) {
                results[index] = Some(unavailable(
                    &placement.role, PlacementState::Unavailable, Reason::ChangedDuringObservation,
                ));
                continue;
            }
            let id = format!("unix-device-{}", before.unix_device);
            let minimum = before.available_bytes.min(after.available_bytes);
            let maximum = before.available_bytes.max(after.available_bytes);
            let group = groups.entry(before.unix_device).or_insert_with(|| FilesystemObservation {
                id: id.clone(), identity: FilesystemIdentity { unix_device: before.unix_device },
                roles: Vec::new(), minimum_available_bytes: minimum,
                maximum_available_bytes: maximum, sample_count: 0,
            });
            group.roles.push(placement.role.clone());
            group.minimum_available_bytes = group.minimum_available_bytes.min(minimum);
            group.maximum_available_bytes = group.maximum_available_bytes.max(maximum);
            group.sample_count += 2;
            results[index] = Some(PlacementObservation {
                role: placement.role.clone(), state: PlacementState::Observed, reason: None,
                filesystem_id: Some(id), target_exists: Some(before.target_exists),
                missing_components: Some(before.missing_components),
            });
        }
        cancelled(token)?;
        let results = results.into_iter().collect::<Option<Vec<_>>>()
            .ok_or_else(|| invalid("filesystem observation lost a bounded placement outcome"))?;
        Ok(selected_report(results,groups.into_values().collect(),maximum))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]mod extended_controls{
    use super::*;
    #[test]fn legacy_stays_eight_and_explicit_extension_is_finite_and_cancellable(){
        let paths=(0..10).map(|i|Placement{role:format!("role_{i}"),directory:PathBuf::from(format!("/missing-{i}"))}).collect::<Vec<_>>();
        assert!(validate(&paths).is_err());assert!(validate_with_limit(&paths,EXTENDED_PLACEMENTS).is_ok());
        let token=CancellationToken::default();token.cancel();
        assert_eq!(observe_extended(&paths,&token).unwrap_err().category(),crate::ErrorCategory::Execution);
        let seventeen=(0..17).map(|i|Placement{role:format!("role_{i}"),directory:PathBuf::from("/missing")}).collect::<Vec<_>>();
        assert!(validate_with_limit(&seventeen,EXTENDED_PLACEMENTS).is_err());
    }
    #[test]fn aliases_sum_costs_and_apply_headroom_once_across_ten_roles(){
        let roles=(0..10).map(|i|format!("role_{i}")).collect::<Vec<_>>();
        let placements=roles.iter().map(|role|PlacementObservation{role:role.clone(),state:PlacementState::Observed,
            reason:None,filesystem_id:Some("unix-device-1".into()),target_exists:Some(true),missing_components:Some(0)}).collect();
        let observed=selected_report(placements,vec![FilesystemObservation{id:"unix-device-1".into(),
            identity:FilesystemIdentity{unix_device:1},roles:roles.clone(),minimum_available_bytes:150,
            maximum_available_bytes:200,sample_count:20}],EXTENDED_PLACEMENTS);
        let demands=roles.iter().map(|role|Demand{role:role.clone(),additional_bytes:10,minimum_free_bytes:20}).collect::<Vec<_>>();
        let compared=observed.compare(&demands).unwrap();
        assert_eq!(observed.report().schema,EXTENDED_REPORT_SCHEMA);assert_eq!(compared.schema,EXTENDED_COMPARISON_SCHEMA);
        assert_eq!(compared.filesystems.len(),1);assert_eq!(compared.filesystems[0].required_free_bytes,120);
        assert_eq!(compared.filesystems[0].headroom_bytes,30);assert!(!compared.processing_authorized);
        let mut missing=demands;missing.pop();assert!(observed.compare(&missing).is_err());
    }
}
