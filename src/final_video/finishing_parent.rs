//! Bounded navigation of current accepted native exports to their retained master.
//! This never imports loose media, extracts frames or grants new acceptance.
use super::*;
use crate::CancellationToken;
use std::collections::BTreeSet;
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Witness {
    pub run_directory: PathBuf,
    pub completion_id: String,
    pub plan_sha256: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedParent {
    root: PathBuf,
    completion: FinalVideoHandoff,
    chain: Vec<Witness>,
    observations: Vec<(PathBuf, FinalVideoHandoff)>,
}
impl AcceptedParent {
    pub fn run_directory(&self) -> &Path { &self.root }
    pub fn completion(&self) -> &FinalVideoHandoff { &self.completion }
    pub fn chain(&self) -> &[Witness] { &self.chain }
    pub fn recheck(&self, token: &CancellationToken) -> Result<()> {
        for (root, expected) in &self.observations {
            crate::destination::cancelled(token)?;
            if super::observe(root)? != *expected {
                return Err(invalid("accepted export lineage changed during finishing selection"));
            }
        }
        crate::destination::cancelled(token)
    }
}
fn next_parent(name: &str, values: &serde_json::Value) -> Result<PathBuf> {
    let pointer = match name {
        "selected-destination-video-export" | "complete-size-bounded-share-video"
        | "creator-text-watermark" | "creator-image-watermark" =>
            "/intent/payload/request/source_run_directory",
        "caption_delivery" => "/request/video_run_directory",
        _ => return Err(invalid("this accepted profile has no supported retained clean-parent navigation; select the original accepted master explicitly")),
    };
    let path = values.pointer(pointer).and_then(serde_json::Value::as_str)
        .ok_or_else(|| invalid("accepted native export has no exact supported parent locator"))?;
    let result = PathBuf::from(path);
    canonical(&result)?;
    Ok(result)
}
/// Only existing native completion owners may establish each hop. The saved
/// plan is read only after that owner revalidates its complete accepted run.
pub fn observe(root: &Path, artifact_id: &str, token: &CancellationToken) -> Result<AcceptedParent> {
    crate::destination::cancelled(token)?;
    if artifact_id.is_empty() || artifact_id.len() > 64 {
        return Err(invalid("select one exact accepted export artifact ID"));
    }
    canonical(root)?;
    let mut current = root.to_path_buf();
    let mut seen = BTreeSet::new();
    let mut observations = Vec::new();
    let mut chain = Vec::new();
    for depth in 0..8 {
        crate::destination::cancelled(token)?;
        if !seen.insert(current.clone()) {
            return Err(invalid("accepted export parent navigation contains a cycle"));
        }
        let completion = super::observe(&current)?;
        if depth == 0 && completion.artifacts.iter().filter(|a| a.artifact_id==artifact_id).count()!=1 {
            return Err(invalid("selected exported artifact is missing or ambiguous in current native acceptance"));
        }
        chain.push(Witness {run_directory:current.clone(),completion_id:completion.completion_id.clone(),
            plan_sha256:completion.plan_sha256.clone()});
        observations.push((current.clone(),completion.clone()));
        let masters = completion.artifacts.iter().filter(|a| a.variant==FinalVideoVariant::CleanArchivalMaster).count();
        if masters == 1 {
            let result = AcceptedParent {root:current,completion,chain,observations};
            result.recheck(token)?;
            return Ok(result);
        }
        if masters > 1 { return Err(invalid("retained clean master is ambiguous; choose its accepted source explicitly")); }
        let workspace = crate::PipelineV3Workspace::open_read_only(&current)?;
        let plan = crate::PipelineV3Plan::from_json_slice(&read_document(&workspace.plan(),None)?)
            .map_err(|_| invalid("accepted export plan is malformed"))?;
        if plan.plan_sha256 != completion.plan_sha256 || plan.payload.stages.len()!=1 {
            return Err(invalid("accepted export navigation requires its exact one-stage native owner plan"));
        }
        let artifact = completion.artifacts.first().ok_or_else(||invalid("accepted export artifact missing"))?;
        if completion.artifacts.len()!=1 {
            return Err(invalid("accepted export parent navigation requires one unambiguous native derivative"));
        }
        let manifest=crate::status_v3(&current)?;
        if manifest.payload.plan_sha256!=plan.plan_sha256 {
            return Err(invalid("accepted export run/plan changed during navigation"));
        }
        let reports=manifest.payload.outputs.iter().filter(|output|
            output.sha256==artifact.private_report_sha256).collect::<Vec<_>>();
        if reports.len()!=1 {
            return Err(invalid("accepted export has no unique currently pinned private native report"));
        }
        let document:serde_json::Value=serde_json::from_slice(&read_document(
            &owned(&current,&reports[0].relative_path)?,Some(&artifact.private_report_sha256))?)
            .map_err(|_|invalid("accepted export native report malformed"))?;
        // Its fixed native completion owner above already validates these exact
        // report bytes/operation. Read only that owner's original parent field.
        let operation=document.get("operation").or_else(||document.get("delivery").and_then(|v|v.get("operation")))
            .ok_or_else(||invalid("accepted export native operation missing"))?;
        let next=next_parent(&plan.payload.pipeline_name,operation)?;
        if crate::status_v3(&current)?!=manifest {
            return Err(invalid("accepted export changed while reading its pinned parent report"));
        }
        current=next;
    }
    Err(invalid("accepted export lineage exceeds the finite eight-owner navigation limit"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loose_media_and_cancelled_reads_never_create_or_adopt_a_run() {
        let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
        std::fs::write(root.join("already-exported.mp4"),b"unaccepted").unwrap();
        assert!(observe(&root,"destination_video",&CancellationToken::default()).is_err());
        assert!(!root.join("writer.lock").exists());
        let token=CancellationToken::default();token.cancel();
        assert!(observe(&root,"destination_video",&token).is_err());
        assert_eq!(std::fs::read(root.join("already-exported.mp4")).unwrap(),b"unaccepted");
    }
    #[test]
    fn unsupported_profiles_never_guess_a_parent_from_arbitrary_paths() {
        assert!(next_parent("metadata-only-remux",&serde_json::json!({"source":"/tmp"})).is_err());
        assert!(next_parent("complete-size-bounded-share-video",&serde_json::json!({"parent":"/tmp"})).is_err());
    }
}
