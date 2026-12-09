//! Opaque current clean-parent view for explicit archival consumers.
use super::{current_plan, storage, stopped, invalid};
use crate::final_video::{FinalSourceIdentity, FinalVideoArtifact, FinalVideoHandoff, FinalVideoVariant};
use crate::provider::canonical_sha256;
use crate::{CancellationToken, Result};
use std::path::{Path, PathBuf};

/// Constructed only by the coordinator's current native-parent observation.
/// Serialization and public constructors intentionally do not grant authority.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedParent {
    coordinator: PathBuf,
    run_directory: PathBuf,
    binding: String,
    original: FinalSourceIdentity,
    artifact: FinalVideoArtifact,
    completion: FinalVideoHandoff,
}
impl AcceptedParent {
    pub fn run_directory(&self) -> &Path { &self.run_directory }
    pub fn binding_sha256(&self) -> &str { &self.binding }
    pub fn original_source(&self) -> &FinalSourceIdentity { &self.original }
    pub fn artifact(&self) -> &FinalVideoArtifact { &self.artifact }
    pub fn completion(&self) -> &FinalVideoHandoff { &self.completion }
    pub fn recheck(&self, token: &CancellationToken) -> Result<()> {
        if accepted_parent(&self.coordinator, token)? != *self {
            return Err(invalid("accepted clean parent changed during use"));
        }
        Ok(())
    }
}
/// No derivative must have run. The active coordinator and original native
/// parent must still be current, and the selected master is never caller media.
pub fn accepted_parent(root: &Path, token: &CancellationToken) -> Result<AcceptedParent> {
    stopped(token)?;
    let plan = storage::active(root)?;
    if current_plan(&plan.payload.request, token)? != plan {
        return Err(invalid("clean parent requires the exact current active coordinator plan"));
    }
    let declared = &plan.payload.declared.payload;
    let run_directory = &plan.payload.request.project.video_run_directory;
    let completion = crate::final_video::observe(run_directory)?;
    let masters = completion.artifacts.iter().filter(|a|
        a.artifact_id == plan.payload.request.project.master_artifact_id).collect::<Vec<_>>();
    let originals = completion.source_lineage.iter().filter(|a|
        a.id == plan.payload.request.project.original_source_id).collect::<Vec<_>>();
    if masters.len() != 1 || originals.len() != 1
        || masters[0].variant != FinalVideoVariant::CleanArchivalMaster
        || masters[0] != &declared.archival_master || originals[0] != &declared.original_source
        || completion.completion_id != declared.accepted_completion_id
        || canonical_sha256(&("aniflow.finishing-parent/v1", &completion.completion_id,
            originals[0], masters[0]))? != plan.payload.parent_binding_sha256
    { return Err(invalid("clean parent differs from the declared original/master native acceptance")); }
    let result = AcceptedParent {
        coordinator: root.to_path_buf(), run_directory: run_directory.clone(),
        binding: plan.payload.parent_binding_sha256.clone(), original: originals[0].clone(),
        artifact: masters[0].clone(), completion: completion.clone(),
    };
    if current_plan(&plan.payload.request, token)? != plan || storage::active(root)? != plan {
        return Err(invalid("active clean-parent authority changed during observation"));
    }
    crate::final_video::recheck(&completion, run_directory)?;
    stopped(token)?;
    Ok(result)
}
