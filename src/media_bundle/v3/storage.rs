use super::*;
use crate::destination::local;
use crate::frame_io::{ensure_canonical_directory, identity};
use crate::cache_v3::storage_guard::StorageGuard;
use std::fs;
use std::io::Read;
use std::path::Path;
use super::super::storage as shared;

impl Request {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let pin = identity(path, MAXIMUM_REQUEST_BYTES as u64)?;
        let mut bytes = Vec::new();
        crate::audio_inspection::process::open_regular(path)
            .map_err(|_| invalid("goal bundle request requires a regular nonsymlink file"))?
            .take(MAXIMUM_REQUEST_BYTES as u64 + 1).read_to_end(&mut bytes)
            .map_err(|_| invalid("cannot read bounded goal bundle request"))?;
        if (local::hash(&bytes), bytes.len() as u64) != pin
            || identity(path, MAXIMUM_REQUEST_BYTES as u64)? != pin {
            return Err(invalid("goal bundle request changed during observation"));
        }
        Self::from_json_slice(&bytes)
    }
}
fn same(expected: &owner::Prepared, current: &owner::Prepared) -> Result<()> {
    if expected.plan != current.plan || expected.files != current.files || expected.protected != current.protected {
        return Err(invalid("bundle member or selected current goal/QC authority changed; staged bytes remain uncompleted"));
    }
    Ok(())
}
fn disjoint(root: &Path, prepared: &owner::Prepared) -> Result<()> {
    if prepared.protected.iter().any(|input| root.starts_with(input) || input.starts_with(root)) {
        return Err(invalid("goal bundle root overlaps current coordinator, parent, recipe, lyrics, member or QC inputs"));
    }
    Ok(())
}
fn members(root: &Path, prepared: &owner::Prepared, complete: bool, writer: bool, token: &CancellationToken) -> Result<()> {
    check(token)?;
    local::entries(root, &[], &["private","public"], writer)?;
    local::entries(&root.join("private"), &["request.json"], &[], false)?;
    local::entries(&root.join("public"), if complete { &["bundle.json"] } else { &[] },
        &["variants","archive","sidecars"], false)?;
    let names: Vec<_> = prepared.plan.source_bundle_plan.variant_ids().into_iter().map(|id| format!("{id}.mp4")).collect();
    let refs: Vec<_> = names.iter().map(String::as_str).collect();
    local::entries(&root.join("public/variants"), &refs, &[], false)?;
    local::entries(&root.join("public/archive"), if prepared.plan.source_bundle_plan.archive() { &["clean-master.mkv"] } else { &[] }, &[], false)?;
    local::entries(&root.join("public/sidecars"), if prepared.plan.source_bundle_plan.srt() { &["lyrics.srt"] } else { &[] }, &[], false)?;
    for (_, relative, pin) in &prepared.files {
        check(token)?;
        if identity(&root.join("public").join(relative), prepared.plan.projected_package_bytes)? != *pin {
            return Err(invalid("goal bundle member differs from its current exact selected bytes"));
        }
    }
    check(token)
}
pub(crate) fn create_prepared<F>(request: &Request, root: &Path, prepared: owner::Prepared,
    token: &CancellationToken, mut current: F) -> Result<Manifest>
where F: FnMut() -> Result<owner::Prepared> {
    request.validate()?; check(token)?;
    let parent = local::parent(root)?;
    disjoint(root, &prepared)?;
    crate::video_assembly::require_storage(parent, prepared.plan.projected_package_bytes, request.bundle.reserve())?;
    check(token)?;
    local::directory(root)?; local::sync(parent)?;
    let writer = crate::cache_v3::ExclusiveWriter::acquire(root, "writer.lock")?;
    for relative in ["private","public","public/variants","public/archive","public/sidecars"] {
        local::directory(&root.join(relative))?;
    }
    let guard = StorageGuard::new(root, request.bundle.reserve())?;
    shared::write_request_bytes(root, &local::bytes(request)?, request.bundle.reserve(), token)?;
    shared::copy_files(root, &prepared.files, request.bundle.maximum(), request.bundle.reserve(), token)?;
    same(&prepared, &current()?)?;
    if Request::load(root.join("private/request.json"))? != *request {
        return Err(invalid("archive private request changed during creation"));
    }
    members(root, &prepared, false, true, token)?;
    for relative in ["public/variants","public/archive","public/sidecars","private"] {
        local::sync(&root.join(relative))?;
    }
    check(token)?; guard.check()?;
    let manifest = owner::manifest(&prepared.plan)?;
    shared::publish_manifest_bytes(root, &local::bytes(&manifest)?, request.bundle.reserve(), token)?;
    drop(writer);
    Ok(manifest)
}
pub fn create(request: &Request, root: &Path, token: &CancellationToken) -> Result<Manifest> {
    let prepared = owner::prepare(request, token)?;
    let value = create_prepared(request, root, prepared, token, || owner::prepare(request, token))?;
    if observe(root, token)? != value { return Err(invalid("goal bundle changed after completion commit")); }
    Ok(value)
}
pub(crate) fn verify_prepared(root: &Path, request: &Request, prepared: &owner::Prepared,
    token: &CancellationToken) -> Result<Manifest> {
    check(token)?; disjoint(root, prepared)?;
    members(root, prepared, true, false, token)?;
    let saved: Manifest = local::read(&root.join("public/bundle.json"))?;
    let expected = owner::manifest(&prepared.plan)?;
    let bytes = local::bytes(&expected)?;
    if saved != expected || Request::load(root.join("private/request.json"))? != *request
        || identity(&root.join("public/bundle.json"), local::DOCUMENT_BYTES)? != (local::hash(&bytes),bytes.len() as u64) {
        return Err(invalid("archive manifest differs from current exact selection and owner authority"));
    }
    Ok(saved)
}
pub fn observe(root: &Path, token: &CancellationToken) -> Result<Manifest> {
    check(token)?; ensure_canonical_directory(root)?;
    let marker = root.join("public/bundle.json");
    let pin = identity(&marker, local::DOCUMENT_BYTES)?;
    let request = Request::load(root.join("private/request.json"))?;
    let prepared = owner::prepare(&request, token)?;
    let result = verify_prepared(root, &request, &prepared, token)?;
    same(&prepared, &owner::prepare(&request, token)?)?;
    if identity(&marker, local::DOCUMENT_BYTES)? != pin || local::read::<Manifest>(&marker)? != result {
        return Err(invalid("goal bundle completion marker changed during observation"));
    }
    members(root, &prepared, true, false, token)?;
    check(token)?;
    Ok(result)
}
fn scan(root: &Path, files: &[&str], directories: &[&str], token: &CancellationToken) -> Result<(Vec<String>,Vec<String>)> {
    check(token)?; ensure_canonical_directory(root)?;
    let mut found_files = Vec::new(); let mut found_dirs = Vec::new(); let mut count = 0;
    for entry in fs::read_dir(root).map_err(|_| invalid("cannot inspect partial goal bundle"))? {
        check(token)?; count += 1;
        if count > files.len() + directories.len() { return Err(invalid("partial goal bundle has unexpected membership")); }
        let entry = entry.map_err(|_| invalid("cannot read partial goal bundle member"))?;
        let name = entry.file_name().into_string().map_err(|_| invalid("invalid partial goal bundle name"))?;
        let m = fs::symlink_metadata(entry.path()).map_err(|_| invalid("cannot inspect partial goal bundle entry"))?;
        if m.file_type().is_symlink() { return Err(invalid("partial goal bundle contains a symbolic link")); }
        if m.is_file() && files.contains(&name.as_str()) { found_files.push(name); }
        else if m.is_dir() && directories.contains(&name.as_str()) { found_dirs.push(name); }
        else { return Err(invalid("partial goal bundle has an unselected or special member")); }
    }
    Ok((found_files,found_dirs))
}
fn partial(root: &Path, token: &CancellationToken) -> Result<(Vec<String>,bool,bool)> {
    let (_, dirs) = scan(root, &["writer.lock"], &["private","public"], token)?;
    if dirs.iter().any(|d|d=="private") { scan(&root.join("private"), &["request.json"], &[], token)?; }
    let mut ids = Vec::new(); let mut archive = false; let mut srt = false; let mut bytes = 0_u64;
    if dirs.iter().any(|d|d=="public") {
        let (_, public_dirs) = scan(&root.join("public"), &[], &["variants","archive","sidecars"], token)?;
        if public_dirs.iter().any(|d|d=="variants") {
            let directory = root.join("public/variants"); ensure_canonical_directory(&directory)?;
            for entry in fs::read_dir(&directory).map_err(|_| invalid("cannot inspect partial goal variants"))? {
                check(token)?;
                if ids.len() >= MAXIMUM_VARIANTS { return Err(invalid("partial goal bundle exceeds sixteen variants")); }
                let entry = entry.map_err(|_| invalid("cannot read partial variant"))?;
                let name = entry.file_name().into_string().map_err(|_| invalid("invalid partial variant name"))?;
                let id = name.strip_suffix(".mp4").filter(|v|identifier(v))
                    .ok_or_else(|| invalid("partial goal bundle has an unselected variant type"))?;
                let m = fs::symlink_metadata(entry.path()).map_err(|_| invalid("partial variant unavailable"))?;
                if !m.is_file() || m.file_type().is_symlink() { return Err(invalid("partial variant must be regular and nonsymlink")); }
                bytes = bytes.checked_add(m.len()).filter(|n|*n<=super::super::MAXIMUM_BUNDLE_BYTES)
                    .ok_or_else(|| invalid("partial goal bundle exceeds its logical byte bound"))?;
                ids.push(id.to_owned());
            }
        }
        for (directory, name, present) in [("archive","clean-master.mkv",&mut archive),("sidecars","lyrics.srt",&mut srt)] {
            if public_dirs.iter().any(|d|d==directory) {
                let path = root.join("public").join(directory);
                let (found, _) = scan(&path, &[name], &[], token)?;
                *present = !found.is_empty();
                if *present {
                    let m = fs::symlink_metadata(path.join(name)).map_err(|_| invalid("partial goal bundle member unavailable"))?;
                    bytes = bytes.checked_add(m.len()).filter(|n|*n<=MAXIMUM_BUNDLE_BYTES)
                        .ok_or_else(|| invalid("partial goal bundle exceeds its logical byte bound"))?;
                }
            }
        }
    }
    ids.sort(); Ok((ids,archive,srt))
}
pub fn status(root: &Path, token: &CancellationToken) -> Result<Status> {
    check(token)?; ensure_canonical_directory(root)?;
    match fs::symlink_metadata(root.join("public/bundle.json")) {
        Err(error) if error.kind()==std::io::ErrorKind::NotFound => {
            let (ids,archive,srt) = partial(root,token)?;
            Ok(Status {schema:STATUS_SCHEMA.into(),integrity:super::super::IntegrityState::Incomplete,
                present_variant_ids:ids,archival_master_present:archive,reviewed_srt_present:srt,
                manifest_sha256:None,manifest:None,publication_ready:false,
                publication_authority:"none; partial file presence grants no acceptance".into()})
        }
        Err(_) => Err(invalid("cannot inspect goal bundle completion marker")),
        Ok(m) if !m.is_file() || m.file_type().is_symlink() => Err(invalid("goal bundle completion marker must be regular and nonsymlink")),
        Ok(_) => {
            let manifest = observe(root,token)?;
            let bytes = local::bytes(&manifest)?;
            let pin = (local::hash(&bytes),bytes.len() as u64);
            if identity(&root.join("public/bundle.json"),local::DOCUMENT_BYTES)? != pin {
                return Err(invalid("goal bundle completion marker changed before status"));
            }
            Ok(Status {schema:STATUS_SCHEMA.into(),integrity:super::super::IntegrityState::Complete,
                present_variant_ids:manifest.plan.source_bundle_plan.variant_ids(),
                archival_master_present:manifest.plan.source_bundle_plan.archive(),reviewed_srt_present:manifest.plan.source_bundle_plan.srt(),
                manifest_sha256:Some(pin.0),manifest:Some(manifest),publication_ready:false,
                publication_authority:"none; current selected-member integrity is not publication approval".into()})
        }
    }
}
