use super::*;
use crate::destination::local;
use crate::frame_io::{ensure_canonical_directory,identity,copy_pinned_with_reserve};
use crate::cache_v3::storage_guard::StorageGuard;
use std::fs;
use std::io::{Read,Write};
use std::path::Path;
impl Request {
    pub fn load(path:impl AsRef<Path>)->Result<Self> {
        let path=path.as_ref();
        let pin=identity(path,MAXIMUM_REQUEST_BYTES as u64)?;
        let mut bytes=Vec::new();
        crate::audio_inspection::process::open_regular(path).map_err(|_|invalid("bundle request requires a regular nonsymlink file"))?
            .take(MAXIMUM_REQUEST_BYTES as u64+1).read_to_end(&mut bytes)
            .map_err(|_|invalid("cannot read bounded bundle request"))?;
        if (local::hash(&bytes),bytes.len() as u64)!=pin || identity(path,MAXIMUM_REQUEST_BYTES as u64)?!=pin {
            return Err(invalid("bundle request changed during observation"));
        }
        Self::from_json_slice(&bytes)
    }
}
fn same(expected:&owner::Prepared,current:&owner::Prepared)->Result<()> {
    if expected.plan!=current.plan || expected.files!=current.files || expected.protected!=current.protected {
        return Err(invalid("current selected variants, QC or accepted bindings changed; partial bundle remains uncompleted"));
    }
    Ok(())
}
fn disjoint(root:&Path,prepared:&owner::Prepared)->Result<()> {
    for input in &prepared.protected {
        // Owner views and new root's existing parent are canonical. No string
        // alias or containment is admitted as an independent destination.
        if root.starts_with(input) || input.starts_with(root) {
            return Err(invalid("new bundle root overlaps a coordinator, clean parent, native child, selected artifact or QC input"));
        }
    }
    Ok(())
}
fn members(root:&Path,prepared:&owner::Prepared,complete:bool,writer:bool,token:&CancellationToken)->Result<()> {
    check(token)?;
    local::entries(root,&[],&["private","public"],writer)?;
    local::entries(&root.join("private"),&["request.json"],&[],false)?;
    local::entries(&root.join("public"),if complete {&["bundle.json"]}else{&[]},&["variants"],false)?;
    let names:Vec<_>=prepared.plan.members.iter().map(|m|format!("{}.mp4",m.variant_id)).collect();
    let refs:Vec<_>=names.iter().map(String::as_str).collect();
    local::entries(&root.join("public/variants"),&refs,&[],false)?;
    for (_,relative,pin) in &prepared.files {
        check(token)?;
        if identity(&root.join("public").join(relative),prepared.plan.projected_package_bytes)?!=*pin {
            return Err(invalid("bundle media member changed or differs from current accepted bytes"));
        }
    }
    check(token)
}
fn write_request(root:&Path,request:&Request,token:&CancellationToken)->Result<()> {
    write_request_bytes(root,&local::bytes(request)?,request.minimum_free_bytes,token)
}
pub(super) fn write_request_bytes(root:&Path,bytes:&[u8],minimum_free_bytes:u64,token:&CancellationToken)->Result<()> {
    let directory=root.join("private");
    let guard=StorageGuard::new(&directory,minimum_free_bytes)?;
    check(token)?;guard.check()?;
    crate::video_assembly::require_storage(&directory,bytes.len() as u64,minimum_free_bytes)?;
    local::write(&directory.join("request.json"),bytes)?;
    check(token)?;guard.check()
}
fn publish_manifest(root:&Path,value:&Manifest,minimum_free_bytes:u64,token:&CancellationToken)->Result<()> {
    publish_manifest_bytes(root,&local::bytes(value)?,minimum_free_bytes,token)
}
pub(super) fn publish_manifest_bytes(root:&Path,bytes:&[u8],minimum_free_bytes:u64,token:&CancellationToken)->Result<()> {
    let directory=root.join("public");
    let guard=StorageGuard::new(&directory,minimum_free_bytes)?;
    check(token)?;guard.check()?;
    let mut temporary=tempfile::Builder::new().prefix(".bundle-manifest-").tempfile_in(&directory)
        .map_err(|_|invalid("cannot reserve private completion manifest"))?;
    guard.check_destination(temporary.as_file(),bytes.len() as u64)?;
    temporary.as_file_mut().write_all(&bytes).and_then(|_|temporary.as_file().sync_all())
        .map_err(|_|invalid("cannot sync completion manifest"))?;
    guard.check_destination(temporary.as_file(),0)?;
    check(token)?;guard.check()?;
    // Same-directory no-clobber publication commits the marker only after all
    // payload bytes/evidence have been checked and the full document is synced.
    let file=temporary.persist_noclobber(directory.join("bundle.json"))
        .map_err(|_|invalid("bundle completion marker exists or cannot be published"))?;
    guard.check_destination(&file,0)?;
    local::sync(&directory)?;
    local::sync(root)
}
pub(super) fn copy_files(root:&Path,files:&[(std::path::PathBuf,String,(String,u64))],
    maximum_bytes:u64,minimum_free_bytes:u64,token:&CancellationToken)->Result<()> {
    let guard=StorageGuard::new(root,minimum_free_bytes)?;
    for (source,relative,pin) in files {
        check(token)?;guard.check()?;
        let copy=root.join("public").join(relative);
        copy_pinned_with_reserve(source,&copy,pin,maximum_bytes,token,minimum_free_bytes)?;
        #[cfg(unix)] {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&copy,fs::Permissions::from_mode(0o600))
                .map_err(|_|invalid("cannot retain private media copy mode"))?;
            crate::audio_inspection::process::open_regular(&copy)
                .and_then(|file|file.sync_all()).map_err(|_|invalid("cannot sync private media copy mode"))?;
        }
        guard.check()?;
    }
    Ok(())
}
pub(crate) fn create_prepared<F>(
    request:&Request,root:&Path,prepared:owner::Prepared,token:&CancellationToken,mut current:F,
)->Result<Manifest> where F:FnMut()->Result<owner::Prepared> {
    request.validate()?;check(token)?;
    let parent=local::parent(root)?;
    disjoint(root,&prepared)?;
    crate::video_assembly::require_storage(parent,prepared.plan.projected_package_bytes,request.minimum_free_bytes)?;
    check(token)?;
    local::directory(root)?;local::sync(parent)?;
    let writer=crate::cache_v3::ExclusiveWriter::acquire(root,"writer.lock")?;
    for relative in ["private","public","public/variants"] {local::directory(&root.join(relative))?;}
    let guard=StorageGuard::new(root,request.minimum_free_bytes)?;
    write_request(root,request,token)?;
    copy_files(root,&prepared.files,request.maximum_bundle_bytes,request.minimum_free_bytes,token)?;
    same(&prepared,&current()?)?;
    if Request::load(root.join("private/request.json"))?!=*request {
        return Err(invalid("private bundle selection changed during creation"));
    }
    members(root,&prepared,false,true,token)?;
    local::sync(&root.join("public/variants"))?;
    local::sync(&root.join("private"))?;
    check(token)?;guard.check()?;
    let manifest=owner::manifest(&prepared.plan)?;
    publish_manifest(root,&manifest,request.minimum_free_bytes,token)?;
    drop(writer);
    Ok(manifest)
}
/// Create only a fresh disjoint private packet. Failed media/request copies are
/// retained; incomplete temporary marker bytes are owned ephemeral metadata.
/// A missing final public marker never grants integrity completion.
pub fn create(request:&Request,root:&Path,token:&CancellationToken)->Result<Manifest> {
    let prepared=owner::prepare(request,token)?;
    let value=create_prepared(request,root,prepared,token,||owner::prepare(request,token))?;
    if observe(root,token)?!=value {return Err(invalid("bundle changed after its final completion marker"));}
    Ok(value)
}
pub(crate) fn verify_prepared(root:&Path,request:&Request,prepared:&owner::Prepared,token:&CancellationToken)->Result<Manifest> {
    check(token)?;disjoint(root,prepared)?;
    members(root,prepared,true,false,token)?;
    let saved:Manifest=local::read(&root.join("public/bundle.json"))?;
    let expected=owner::manifest(&prepared.plan)?;
    let expected_bytes=local::bytes(&expected)?;
    if saved!=expected || Request::load(root.join("private/request.json"))?!=*request
        || identity(&root.join("public/bundle.json"),local::DOCUMENT_BYTES)?
            !=(local::hash(&expected_bytes),expected_bytes.len() as u64) {
        return Err(invalid("bundle completion manifest differs from exact current selection and accepted members"));
    }
    Ok(saved)
}
/// Read current accepted producers as well as exact copied membership. A saved
/// manifest, caller hash or copied file alone cannot replace producer authority.
pub fn observe(root:&Path,token:&CancellationToken)->Result<Manifest> {
    check(token)?;ensure_canonical_directory(root)?;
    let marker=root.join("public/bundle.json");
    let pin=identity(&marker,local::DOCUMENT_BYTES)?;
    let request=Request::load(root.join("private/request.json"))?;
    let prepared=owner::prepare(&request,token)?;
    let value=verify_prepared(root,&request,&prepared,token)?;
    same(&prepared,&owner::prepare(&request,token)?)?;
    if identity(&marker,local::DOCUMENT_BYTES)?!=pin || local::read::<Manifest>(&marker)?!=value {
        return Err(invalid("bundle manifest changed during observation"));
    }
    members(root,&prepared,true,false,token)?;
    check(token)?;
    Ok(value)
}
fn partial(root:&Path,token:&CancellationToken)->Result<Vec<String>> {
    fn scan(root:&Path,files:&[&str],directories:&[&str],token:&CancellationToken)->Result<(Vec<String>,Vec<String>)> {
        check(token)?;ensure_canonical_directory(root)?;
        let mut found_files=Vec::new();let mut found_directories=Vec::new();let mut count=0;
        for entry in fs::read_dir(root).map_err(|_|invalid("cannot inspect partial bundle"))? {
            check(token)?;count+=1;
            if count>files.len()+directories.len(){return Err(invalid("partial bundle has unexpected membership"));}
            let entry=entry.map_err(|_|invalid("cannot read partial bundle member"))?;
            let name=entry.file_name().into_string().map_err(|_|invalid("invalid partial bundle member name"))?;
            let metadata=fs::symlink_metadata(entry.path()).map_err(|_|invalid("cannot inspect partial bundle member"))?;
            if metadata.file_type().is_symlink(){return Err(invalid("partial bundle contains a symbolic link"));}
            if metadata.is_file() && files.contains(&name.as_str()){found_files.push(name);}
            else if metadata.is_dir() && directories.contains(&name.as_str()){found_directories.push(name);}
            else{return Err(invalid("partial bundle has an unselected or special member"));}
        }
        Ok((found_files,found_directories))
    }
    let (_,dirs)=scan(root,&["writer.lock"],&["private","public"],token)?;
    if dirs.iter().any(|d|d=="private") {scan(&root.join("private"),&["request.json"],&[],token)?;}
    let mut ids=Vec::new();
    if dirs.iter().any(|d|d=="public") {
        let (_,children)=scan(&root.join("public"),&[],&["variants"],token)?;
        if children.iter().any(|d|d=="variants") {
            let variants=root.join("public/variants");ensure_canonical_directory(&variants)?;
            let mut bytes=0u64;
            for entry in fs::read_dir(&variants).map_err(|_|invalid("cannot inspect partial variant files"))? {
                check(token)?;
                if ids.len()>=MAXIMUM_VARIANTS{return Err(invalid("partial bundle exceeds its finite member count"));}
                let entry=entry.map_err(|_|invalid("cannot read partial variant file"))?;
                let name=entry.file_name().into_string().map_err(|_|invalid("invalid partial variant filename"))?;
                let id=name.strip_suffix(".mp4").filter(|id|identifier(id))
                    .ok_or_else(||invalid("partial bundle contains an unselected member type"))?;
                let metadata=fs::symlink_metadata(entry.path()).map_err(|_|invalid("partial variant unavailable"))?;
                if !metadata.is_file()||metadata.file_type().is_symlink(){return Err(invalid("partial media requires regular nonsymlink files"));}
                bytes=bytes.checked_add(metadata.len()).filter(|v|*v<=MAXIMUM_BUNDLE_BYTES)
                    .ok_or_else(||invalid("partial bundle exceeds its finite logical byte bound"))?;
                ids.push(id.to_owned());
            }
        }
    }
    ids.sort();Ok(ids)
}
pub fn status(root:&Path,token:&CancellationToken)->Result<Status> {
    check(token)?;ensure_canonical_directory(root)?;
    match fs::symlink_metadata(root.join("public/bundle.json")) {
        Err(error) if error.kind()==std::io::ErrorKind::NotFound=>Ok(Status {schema:STATUS_SCHEMA.into(),
            integrity:IntegrityState::Incomplete,present_variant_ids:partial(root,token)?,manifest_sha256:None,manifest:None,
            publication_ready:false,publication_authority:"none; a partial packet is not accepted".into()}),
        Err(_)=>Err(invalid("cannot inspect bundle completion marker")),
        Ok(metadata) if !metadata.is_file()||metadata.file_type().is_symlink()=>Err(invalid("completion marker must be a regular nonsymlink file")),
        Ok(_)=>{
            let manifest=observe(root,token)?;
            let bytes=local::bytes(&manifest)?;
            let pin=(local::hash(&bytes),bytes.len() as u64);
            if identity(&root.join("public/bundle.json"),local::DOCUMENT_BYTES)?!=pin {
                return Err(invalid("bundle completion marker changed before status projection"));
            }
            let hash=pin.0;
            Ok(Status {schema:STATUS_SCHEMA.into(),integrity:IntegrityState::Complete,
                present_variant_ids:manifest.plan.members.iter().map(|m|m.variant_id.clone()).collect(),
                manifest_sha256:Some(hash),manifest:Some(manifest),publication_ready:false,
                publication_authority:"none; current integrity is not publication approval".into()})
        }
    }
}
