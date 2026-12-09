use super::*;
use crate::destination::local;
use crate::frame_io::{ensure_canonical_directory, identity};
use std::fs;
use std::io::Write;
pub(super) const MAXIMUM_REVISIONS: usize = 64;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Owner {
    schema: String,
    parent_binding_sha256: String,
    output_directory: PathBuf,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Active { schema: String, coordination_sha256: String }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Export {
    pub binding_sha256: String,
    pub output_path: PathBuf,
    pub artifact_sha256: String,
    pub artifact_bytes: u64,
}
fn marker(plan: &Plan) -> Owner {
    Owner { schema: "aniflow.finishing-coordinator-owner/v1".into(),
        parent_binding_sha256: plan.payload.parent_binding_sha256.clone(),
        output_directory: plan.payload.request.project.output_directory.clone() }
}
pub(super) fn normalized(path: &Path) -> Result<()> {
    let text = path.to_str().ok_or_else(|| invalid("coordinator path requires UTF-8"))?;
    if !cfg!(unix) || !path.is_absolute() || text.chars().any(char::is_control)
        || text.split('/').any(|v| matches!(v, "." | "..")) {
        return Err(invalid("coordinator writer requires normalized absolute Unix paths"));
    }
    Ok(())
}
pub(super) fn disjoint(root: &Path, request: &Request) -> Result<()> {
    normalized(root)?;
    let mut paths = vec![request.project.video_run_directory.as_path(),
        request.project.output_directory.as_path(), request.provider_executable.as_path(),
        request.project.delivery.ffmpeg.executable.as_path(), request.project.delivery.ffprobe.executable.as_path()];
    if let Some(c) = &request.creator_text { paths.push(c.text.font.file.as_path()); }
    paths.extend(image::protected(request));
    paths.extend(captions::protected(request));
    for p in paths {
        if root.starts_with(p) || p.starts_with(root) {
            return Err(invalid("coordinator root must be separate from outputs, accepted source, font and tools"));
        }
    }
    Ok(())
}
pub(super) fn create(root: &Path, plan: &Plan) -> Result<()> {
    disjoint(root, &plan.payload.request)?;
    local::parent(root)?;
    local::directory(root)?;
    // Never discard a partially initialized domain workspace.
    for name in ["plans", "children", "states"] { local::directory(&root.join(name))?; }
    local::write(&root.join("owner.json"), &local::bytes(&marker(plan))?)?;
    save_plan(root, plan)
}
pub(super) fn verify(root: &Path, plan: &Plan) -> Result<()> {
    disjoint(root, &plan.payload.request)?;
    ensure_canonical_directory(root)?;
    for name in ["plans", "children", "states"] { ensure_canonical_directory(&root.join(name))?; }
    let owner: Owner = local::read(&root.join("owner.json"))?;
    if owner != marker(plan) { return Err(invalid("coordinator original/master/output root changed; use a new coordination root")); }
    for (index, entry) in fs::read_dir(root).map_err(|_| invalid("cannot inspect coordinator layout"))?.take(65).enumerate() {
        if index >= 64 { return Err(invalid("coordinator root exceeds its 64-member observation limit; retained state needs explicit reconciliation")); }
        let entry = entry.map_err(|_| invalid("cannot read coordinator entry"))?;
        let name = entry.file_name();
        let name = name.to_str().ok_or_else(|| invalid("coordinator entry name is not UTF-8"))?;
        let kind = entry.file_type().map_err(|_| invalid("cannot inspect coordinator member"))?;
        if !(matches!(name, "plans" | "children" | "states") && kind.is_dir()
            || matches!(name, "owner.json" | "active.json" | "writer.lock") && kind.is_file()
            || name.starts_with(".state-") && kind.is_file()) {
            return Err(invalid("coordinator layout has an unexpected or symbolic-link member"));
        }
    }
    Ok(())
}
pub(super) fn save_plan(root: &Path, plan: &Plan) -> Result<()> {
    let path = root.join("plans").join(format!("{}.json", plan.coordination_sha256));
    match fs::symlink_metadata(&path) {
        Ok(_) => {
            let old: Plan = local::read(&path)?;
            if old != *plan { return Err(invalid("immutable coordination plan changed")); }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let count = fs::read_dir(root.join("plans")).map_err(|_| invalid("cannot enumerate coordination revisions"))?
                .take(MAXIMUM_REVISIONS + 1).count();
            if count >= MAXIMUM_REVISIONS { return Err(invalid("coordinator retains at most 64 explicit plan revisions")); }
            local::write(&path, &local::bytes(plan)?)?;
        }
        Err(_) => return Err(invalid("cannot inspect coordination plan")),
    }
    replace(root, "active.json", &Active { schema:"aniflow.finishing-coordinator-active/v1".into(),
        coordination_sha256: plan.coordination_sha256.clone() })
}
pub(super) fn active(root: &Path) -> Result<Plan> {
    ensure_canonical_directory(root)?;
    let active: Active = local::read(&root.join("active.json"))?;
    crate::provider::require_sha256(&active.coordination_sha256, "active coordination plan")?;
    if active.schema != "aniflow.finishing-coordinator-active/v1" { return Err(invalid("unknown coordinator active pointer")); }
    let plan: Plan = local::read(&root.join("plans").join(format!("{}.json", active.coordination_sha256)))?;
    if plan.schema != captions::plan_schema(&plan.payload.request) || plan.coordination_sha256 != active.coordination_sha256
        || canonical_sha256(&(plan.schema.as_str(), &plan.payload))? != plan.coordination_sha256 {
        return Err(invalid("coordinator snapshot hash differs from its exact canonical plan"));
    }
    verify(root, &plan)?;
    Ok(plan)
}
pub(super) fn replace<T: Serialize>(parent: &Path, name: &str, value: &T) -> Result<()> {
    ensure_canonical_directory(parent)?;
    let target = parent.join(name);
    match fs::symlink_metadata(&target) {
        Ok(_) => { identity(&target, DOCUMENT_BYTES)?; }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
        Err(_) => return Err(invalid("cannot inspect owned state destination")),
    }
    let mut tmp = tempfile::Builder::new().prefix(".state-").tempfile_in(parent)
        .map_err(|_| invalid("cannot allocate atomic coordinator state"))?;
    // Keep incomplete owned metadata on errors instead of deleting evidence.
    let bytes = local::bytes(value)?;
    if tmp.write_all(&bytes).and_then(|_| tmp.as_file().sync_all()).is_err() {
        let _ = tmp.keep();
        return Err(invalid("cannot synchronize coordinator state"));
    }
    if let Err(error) = tmp.persist(&target) { let _ = error.file.keep(); return Err(invalid("cannot publish atomic coordinator state")); }
    local::sync(parent)
}
pub(super) fn generation(root: &Path, selected: &VariantPlan) -> PathBuf {
    root.join("children").join(&selected.binding_sha256)
}
pub(super) fn child(root: &Path, selected: &VariantPlan) -> PathBuf { generation(root, selected).join("run") }
pub(super) fn exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => { crate::music_video_recipe::workspace::require_existing_canonical(path)?; Ok(true) },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err(invalid("cannot inspect coordinator child/output")),
    }
}
pub(super) fn prepare_generation(root: &Path, selected: &VariantPlan) -> Result<()> {
    let dir = generation(root, selected);
    let expected = (&selected.owner, &selected.native_plan, &selected.binding_sha256);
    if exists(&dir)? {
        ensure_canonical_directory(&dir)?;
        let saved: (OwnerRequest, PipelineV3Plan, String) = local::read(&dir.join("selection.json"))?;
        if saved != (selected.owner.clone(), selected.native_plan.clone(), selected.binding_sha256.clone()) {
            return Err(invalid("finishing generation differs from its immutable native selection"));
        }
    } else {
        local::directory(&dir)?;
        local::write(&dir.join("selection.json"), &local::bytes(&expected)?)?;
    }
    Ok(())
}
pub(super) fn output(plan: &Plan, selected: &VariantPlan) -> PathBuf {
    plan.payload.request.project.output_directory.join(&selected.selection.output_path)
}
fn output_parent(plan: &Plan, selected: &VariantPlan) -> Result<PathBuf> {
    let base = &plan.payload.request.project.output_directory;
    ensure_canonical_directory(base)?;
    let relative = selected.selection.output_path.parent().unwrap_or_else(|| Path::new(""));
    let mut parent = base.clone();
    for part in relative.components() {
        let std::path::Component::Normal(name) = part else { return Err(invalid("unexpected output component")); };
        parent.push(name);
        if exists(&parent)? { ensure_canonical_directory(&parent)?; } else { local::directory(&parent)?; }
    }
    Ok(parent)
}
pub(super) fn export(root: &Path, plan: &Plan, selected: &VariantPlan,
    artifact: &crate::final_video::FinalVideoArtifact, token: &CancellationToken) -> Result<()> {
    let generation = generation(root, selected);
    let key = canonical_sha256(&("aniflow.finishing-export/v1", &selected.selection))?;
    let pending = generation.join(format!("export-{key}-pending.json"));
    let receipt = generation.join(format!("export-{key}.json"));
    let target = output(plan, selected);
    let expected = Export { binding_sha256:selected.binding_sha256.clone(), output_path:target.clone(),
        artifact_sha256:artifact.sha256.clone(), artifact_bytes:artifact.byte_count };
    let pin = (artifact.sha256.clone(), artifact.byte_count);
    if exists(&receipt)? {
        if local::read::<Export>(&receipt)? != expected || identity(&target, artifact.byte_count)? != pin {
            return Err(invalid("published variant receipt or exact bytes changed"));
        }
        return Ok(());
    }
    if exists(&pending)? {
        if local::read::<Export>(&pending)? != expected { return Err(invalid("pending variant publication changed")); }
    } else {
        crate::frame_io::require_absent(&target)?;
        local::write(&pending, &local::bytes(&expected)?)?;
    }
    if exists(&target)? {
        // Recover only the exact planned pending copy from current native accepted bytes.
        if identity(&target, artifact.byte_count)? != pin { return Err(invalid("occupied mapped output differs; it is retained and never overwritten")); }
    } else {
        let parent = output_parent(plan, selected)?;
        crate::video_assembly::require_storage(&parent, artifact.byte_count.checked_mul(2)
            .ok_or_else(|| invalid("variant copy allowance overflow"))?, selected.owner.minimum_free_bytes())?;
        let staging = tempfile::Builder::new().prefix(".finishing-copy-").tempdir_in(&parent)
            .map_err(|_| invalid("cannot allocate retained variant-copy staging"))?.keep();
        let copy = staging.join("media.mp4");
        crate::frame_io::copy_pinned_with_reserve(&artifact.locator, &copy, &pin, artifact.byte_count,
            token, selected.owner.minimum_free_bytes())?;
        stopped(token)?;
        // Same-filesystem no-replace publication; a racing occupied destination refuses.
        fs::hard_link(&copy, &target).map_err(|_| invalid("cannot publish variant without replacing an existing output"))?;
        fs::File::open(&target).and_then(|f| f.sync_all()).map_err(|_| invalid("cannot sync mapped variant"))?;
        local::sync(&parent)?;
    }
    if identity(&artifact.locator, artifact.byte_count)? != pin || identity(&target, artifact.byte_count)? != pin {
        return Err(invalid("accepted source or published copy changed"));
    }
    local::write(&receipt, &local::bytes(&expected)?)
}
pub(super) fn check_export(root: &Path, plan: &Plan, selected: &VariantPlan,
    artifact: &crate::final_video::FinalVideoArtifact) -> Result<Option<crate::final_video::FinalVideoArtifact>> {
    let key = canonical_sha256(&("aniflow.finishing-export/v1", &selected.selection))?;
    let receipt = generation(root, selected).join(format!("export-{key}.json"));
    if !exists(&receipt)? { return Ok(None); }
    let target = output(plan, selected);
    let expected = Export { binding_sha256:selected.binding_sha256.clone(), output_path:target.clone(),
        artifact_sha256:artifact.sha256.clone(), artifact_bytes:artifact.byte_count };
    if local::read::<Export>(&receipt)? != expected
        || identity(&target, artifact.byte_count)? != (artifact.sha256.clone(), artifact.byte_count) {
        return Err(invalid("mapped variant is not its exact current accepted output copy"));
    }
    let mut mapped = artifact.clone();
    mapped.locator = target;
    Ok(Some(mapped))
}

pub(super) fn check_generation(root: &Path, selected: &VariantPlan) -> Result<()> {
    let directory = generation(root, selected);
    ensure_canonical_directory(&directory)?;
    let saved: (OwnerRequest, PipelineV3Plan, String) = local::read(&directory.join("selection.json"))?;
    if saved != (selected.owner.clone(), selected.native_plan.clone(), selected.binding_sha256.clone()) {
        return Err(invalid("retained native finishing generation differs from its selected binding"));
    }
    Ok(())
}
pub(super) fn check_pending(root: &Path, plan: &Plan, selected: &VariantPlan,
    artifact: &crate::final_video::FinalVideoArtifact) -> Result<()> {
    let key = canonical_sha256(&("aniflow.finishing-export/v1", &selected.selection))?;
    let pending = generation(root, selected).join(format!("export-{key}-pending.json"));
    let expected = Export { binding_sha256:selected.binding_sha256.clone(), output_path:output(plan, selected),
        artifact_sha256:artifact.sha256.clone(), artifact_bytes:artifact.byte_count };
    if local::read::<Export>(&pending)? != expected {
        return Err(invalid("occupied output has no exact retained pending publication"));
    }
    Ok(())
}
