//! Inert CPU catalog authoring from a real supplied layout and exact ZIP bytes.
//! Never builds/installs a runtime, downloads, imports Python or publishes.
use super::*;
use crate::read_only_budget::{Budget,Limits,Cost};
use crate::{CancellationToken,Error,ErrorCategory};
use serde::{Serialize,Deserialize};
use std::path::{Path,PathBuf,Component};
use std::io::Read;
use super::catalog::{relative,MAXIMUM_ARCHIVE_MEMBERS,MAXIMUM_INSTALLED_BYTES,MAXIMUM_ARTIFACT_BYTES};
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata{
    pub id:String,pub version:String,pub platform:ManagedPlatform,pub source_revision:String,
    pub model_id:String,pub model_scale:u8,pub executable:String,pub weights:String,
    pub cpu_profile:ManagedCpuLayout,pub licenses:Vec<ManagedLicense>,pub notices:Vec<String>,pub notes:Vec<String>,
    pub artifact_id:String,pub artifact_url:String,pub archive_prefix:Option<String>,pub catalog_revision:String,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema:String,pub layout_root:PathBuf,pub archive_file:PathBuf,pub metadata:Metadata,
    #[serde(default="limits")]pub observation_limits:Limits,
}
fn limits()->Limits{Limits{maximum_read_bytes:12_884_901_888,maximum_files:100_000,maximum_entries:200_000,
    maximum_evidence_bytes:1_048_576,maximum_single_evidence_bytes:1_048_576,
    maximum_file_bytes:MAXIMUM_ARTIFACT_BYTES,maximum_elapsed_milliseconds:600_000}}
pub const REQUEST_SCHEMA:&str="aniflow.managed-cpu-package-draft-request/v1";
pub const REPORT_SCHEMA:&str="aniflow.managed-cpu-package-draft/v1";
fn invalid(message:&str)->Error{Error::new(ErrorCategory::Configuration,message)}
fn absolute(path:&Path)->crate::Result<()>{
    if !path.is_absolute()||path.to_str().is_none()||path.components().any(|c|matches!(c,Component::CurDir|Component::ParentDir))
        ||path.to_string_lossy().chars().any(char::is_control){return Err(invalid("CPU draft requires explicit normalized absolute local inputs"));}
    Ok(())
}
impl Request{
    pub fn from_json_slice(bytes:&[u8])->crate::Result<Self>{
        if bytes.len()>262_144{return Err(invalid("CPU package draft request exceeds256KiB"));}
        let shape:serde_json::Value=crate::provider::decode_json(bytes,"CPU package draft")?;
        if !shape.is_object()||!shape["metadata"].is_object()||!shape["metadata"]["platform"].is_object()
            ||!shape["metadata"]["cpu_profile"].is_object()
            ||!shape["metadata"]["licenses"].as_array().is_some_and(|rows|rows.iter().all(serde_json::Value::is_object))
            ||shape.get("observation_limits").is_some_and(|v|!v.is_object()){
            return Err(invalid("CPU draft needs closed object records"));
        }
        let selected:Self=crate::provider::decode_json(bytes,"CPU package draft")?;
        selected.validate()?;Ok(selected)
    }
    pub fn validate(&self)->crate::Result<()>{
        absolute(&self.layout_root)?;absolute(&self.archive_file)?;self.observation_limits.validate()?;
        let m=&self.metadata;
        for path in [&m.executable,&m.weights,&m.cpu_profile.prefix,&m.cpu_profile.site_packages]{relative(path)?;}
        if let Some(prefix)=&m.archive_prefix{relative(prefix)?;}
        for notice in &m.notices{relative(notice)?;}
        if self.schema!=REQUEST_SCHEMA||m.licenses.is_empty()||m.licenses.len()>64||m.notices.len()>256||m.notes.len()>32
            ||m.notes.iter().any(|s|s.len()>2048||s.chars().any(char::is_control))
            ||m.source_revision.len()>200||m.catalog_revision.is_empty()||m.catalog_revision.len()>200
            ||self.layout_root.starts_with(&self.archive_file)||self.archive_file.starts_with(&self.layout_root){
            return Err(invalid("CPU draft metadata is unbounded or archive/layout inputs overlap"));
        }
        super::catalog::identifier(&m.id)?;super::catalog::identifier(&m.artifact_id)?;
        super::catalog::https_url(&m.artifact_url)?;
        Ok(())
    }
}
#[derive(Debug,Serialize)]
pub struct Report{
    pub schema:String,pub catalog_json:String,pub catalog_sha256:String,pub package_sha256:String,
    pub archive_sha256:String,pub archive_bytes:u64,pub layout_files:u64,pub layout_bytes:u64,
    pub observation_cost:Cost,pub observation_cost_basis:String,pub archive_members_verified:bool,pub layout_files_stable_observed:bool,
    pub publisher_authenticated:bool,pub license_coverage_approved:bool,pub relocation_qualified:bool,
    pub native_qualified:bool,pub installation_performed:bool,pub publication_performed:bool,
}

fn file_identity(path:&Path,budget:&Budget<'_>)->crate::Result<(String,u64)>{
    budget.check()?;super::store::safe_path(path)?;
    let before=std::fs::symlink_metadata(path).map_err(io)?;
    if before.is_file()&&before.len()==0{
        // Packaging may contain empty runtime files. Processing artifacts retain
        // nonempty admission; this never creates runtime acceptance.
        budget.file()?;let capacity=budget.read_capacity(1)?;
        let mut file=crate::audio_inspection::process::open_regular(path).map_err(io)?;
        let mut byte=[0u8;1];let count=file.read(&mut byte[..capacity]).map_err(io)?;budget.bytes(count as u64)?;
        let after=std::fs::symlink_metadata(path).map_err(io)?;
        if count!=0||!crate::read_only_budget::same_metadata(&before,&after)
            ||!crate::read_only_budget::same_metadata(&before,&file.metadata().map_err(io)?){
            return Err(invalid("Empty CPU runtime file changed during observation"));
        }
        use sha2::{Digest,Sha256};return Ok((format!("{:x}",Sha256::digest(b"")),0));
    }
    let observed=crate::provider_runtime::observe_existing_artifact_budgeted(path,crate::ArtifactKind::File,budget.token(),budget)
        .map_err(|failure|if failure.code==crate::provider_runtime::ProviderExecutionFailureCode::Cancelled{
            Error::new(ErrorCategory::Execution,"CPU package observation cancelled or exhausted its bounded allowance")
        }else{invalid("Selected CPU layout/archive file is unavailable or changed")})?;
    Ok((observed.sha256,observed.byte_count))
}

fn survey(request:&Request,budget:&Budget<'_>)->crate::Result<Vec<ManagedFile>>{
    use std::collections::BTreeSet;
    crate::frame_io::ensure_canonical_directory(&request.layout_root)?;
    let m=&request.metadata;let prefix=format!("{}/",m.cpu_profile.prefix);
    let mut pending=vec![PathBuf::new()];let mut files=vec![];let mut total=0u64;let mut entries=0usize;let mut paths=BTreeSet::new();
    while let Some(directory)=pending.pop(){
        budget.check()?;let absolute=request.layout_root.join(&directory);
        crate::frame_io::ensure_canonical_directory(&absolute)?;
        let mut children=vec![];
        for entry in std::fs::read_dir(&absolute).map_err(io)?{
            budget.entry()?;entries+=1;
            if entries>MAXIMUM_ARCHIVE_MEMBERS{return Err(invalid("CPU layout exceeds managed member budget"));}
            children.push(entry.map_err(io)?);
        }
        children.sort_by_key(|entry|entry.file_name());
        for entry in children{
            let path=directory.join(entry.file_name());
            let relative_path=path.to_str().ok_or_else(||invalid("CPU layout needs portable ASCII paths"))?.to_owned();
            relative(&relative_path)?;
            if path.components().count()>32||!paths.insert(relative_path.to_ascii_lowercase()){
                return Err(invalid("CPU layout exceeds depth or has case-colliding paths"));
            }
            let absolute=request.layout_root.join(&path);super::store::safe_path(&absolute)?;
            let metadata=std::fs::symlink_metadata(&absolute).map_err(io)?;
            if metadata.file_type().is_symlink(){return Err(invalid("CPU layout cannot include symlinks"));}
            if metadata.is_dir(){pending.push(path);continue;}
            if !metadata.is_file()||metadata.len()>MAXIMUM_ARTIFACT_BYTES{return Err(invalid("CPU layout file type/size is unsupported"));}
            total=total.checked_add(metadata.len()).ok_or_else(||invalid("CPU layout bytes overflow"))?;
            if total>MAXIMUM_INSTALLED_BYTES{return Err(invalid("CPU layout exceeds managed installed-byte budget"));}
            let (sha256,byte_count)=file_identity(&absolute,budget)?;
            if byte_count!=metadata.len(){return Err(invalid("CPU layout member changed during survey"));}
            let role=if relative_path==m.executable{ManagedFileRole::Executable}else if relative_path==m.weights{ManagedFileRole::ModelWeights}
                else if m.licenses.iter().any(|l|l.path==relative_path){ManagedFileRole::License}
                else if m.notices.contains(&relative_path){ManagedFileRole::Notice}
                else if relative_path.starts_with(&prefix){ManagedFileRole::Runtime}
                else{return Err(invalid("Every outside-prefix CPU member needs an explicit checkpoint/license/notice role"));};
            if relative_path==format!("{}pyvenv.cfg",prefix){return Err(invalid("CPU layout must be a full interpreter prefix, not an ordinary venv"));}
            #[cfg(unix)]
            let executable={use std::os::unix::fs::PermissionsExt;metadata.permissions().mode()&0o111!=0};
            #[cfg(not(unix))]
            let executable=false;
            let member=match &m.archive_prefix{Some(prefix)=>format!("{prefix}/{relative_path}"),None=>relative_path.clone()};
            files.push(ManagedFile{member,path:relative_path,sha256,length:byte_count,role,executable});
        }
    }
    files.sort_by(|a,b|a.path.cmp(&b.path));Ok(files)
}
pub fn observe(request:&Request,token:&CancellationToken)->crate::Result<Report>{
    request.validate()?;let budget=Budget::new(request.observation_limits,token)?;budget.check()?;
    if !cfg!(unix){return Err(invalid("CPU layout authoring requires Unix executable-mode observation"));}
    crate::frame_io::ensure_canonical_directory(&request.layout_root)?;
    super::store::safe_path(&request.archive_file)?;
    let files=survey(request,&budget)?;
    let(archive_sha256,archive_bytes)=file_identity(&request.archive_file,&budget)?;
    let m=&request.metadata;
    if m.notices.iter().any(|notice|!files.iter().any(|file|file.path==*notice&&file.role==ManagedFileRole::Notice)){
        return Err(invalid("A selected CPU notice is absent or conflicts with another file role"));
    }
    let package=ManagedPackage{id:m.id.clone(),provider:ManagedProvider::CpuRealesrgan,version:m.version.clone(),platform:m.platform.clone(),
        backend:"cpu".into(),cpu_profile:Some(m.cpu_profile.clone()),source_revision:m.source_revision.clone(),
        model_id:m.model_id.clone(),model_scale:m.model_scale,executable:m.executable.clone(),
        artifacts:vec![ManagedArtifact{id:m.artifact_id.clone(),url:m.artifact_url.clone(),sha256:archive_sha256.clone(),
            length:archive_bytes,format:ManagedArtifactFormat::Zip,files}],licenses:m.licenses.clone(),notes:m.notes.clone()};
    package.validate()?;
    let control=ManagedControl{offline:true,cancellation:token.clone(),..Default::default()};
    super::extract::verify_archive(&package.artifacts[0],&request.archive_file,&control,&budget)?;
    let final_files=survey(request,&budget)?;
    let(final_sha256,final_bytes)=file_identity(&request.archive_file,&budget)?;
    if final_files!=package.artifacts[0].files||final_sha256!=archive_sha256||final_bytes!=archive_bytes{
        return Err(invalid("CPU layout/archive bytes changed during package authoring"));
    }
    let catalog=ManagedCatalog{schema:MANAGED_CATALOG_SCHEMA.into(),revision:m.catalog_revision.clone(),packages:vec![package.clone()]};
    catalog.validate()?;
    let catalog_bytes=serde_json::to_vec(&catalog).map_err(io)?;
    if catalog_bytes.len()>8_388_608{return Err(invalid("CPU catalog exceeds existing reader budget"));}
    use sha2::{Digest,Sha256};
    let layout_bytes=package.files().try_fold(0u64,|sum,file|sum.checked_add(file.length).ok_or_else(||invalid("CPU layout bytes overflow")))?;
    let report=Report{schema:REPORT_SCHEMA.into(),catalog_json:String::from_utf8(catalog_bytes.clone()).map_err(io)?,
        catalog_sha256:format!("{:x}",Sha256::digest(&catalog_bytes)),package_sha256:super::package_sha256(&package)?,
        archive_sha256,archive_bytes,layout_files:package.files().count() as u64,layout_bytes,
        observation_cost:budget.cost(),observation_cost_basis:"charged file/member streams plus a full compressed ZIP allowance; parser/metadata I/O is not syscall-metered. Cooperative limits and repeated identity checks are not an atomic snapshot or a hard deadline.".into(),
        archive_members_verified:true,layout_files_stable_observed:true,
        publisher_authenticated:false,license_coverage_approved:false,relocation_qualified:false,native_qualified:false,
        installation_performed:false,publication_performed:false};
    if serde_json::to_vec(&report).map_err(io)?.len()>16_777_216{return Err(invalid("CPU draft report exceeds bounded output"));}
    budget.check()?;Ok(report)
}

/// Exact catalog bytes written to a fresh private packet; no package installation.
#[derive(Debug,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prepared {
    pub schema:String,pub directory:PathBuf,pub catalog_file:PathBuf,pub catalog_sha256:String,
    pub package_id:String,pub package_sha256:String,pub archive_sha256:String,pub archive_bytes:u64,
    pub request_sha256:String,pub native_qualified:bool,pub installation_performed:bool,
}
pub fn prepare(request:&Request,directory:&Path,token:&CancellationToken)->crate::Result<Prepared>{
    request.validate()?;absolute(directory)?;
    for input in [&request.layout_root,&request.archive_file] {
        if directory.starts_with(input)||input.starts_with(directory) {
            return Err(invalid("CPU catalog packet must be disjoint from layout/archive inputs"));
        }
    }
    crate::destination::local::parent(directory)?;
    let observed=observe(request,token)?;
    let catalog_file=directory.join("catalog.json");
    let prepared=Prepared {schema:"aniflow.managed-cpu-package-prepared/v1".into(),
        directory:directory.into(),catalog_file:catalog_file.clone(),catalog_sha256:observed.catalog_sha256.clone(),
        package_id:request.metadata.id.clone(),package_sha256:observed.package_sha256.clone(),
        archive_sha256:observed.archive_sha256.clone(),archive_bytes:observed.archive_bytes,
        request_sha256:crate::provider::canonical_sha256(request)?,native_qualified:false,installation_performed:false};
    if token.is_cancelled(){return Err(invalid("CPU catalog preparation cancelled before writing"));}
    crate::destination::local::directory(directory)?;
    crate::destination::local::write_bounded(&catalog_file,observed.catalog_json.as_bytes(),8_388_608)?;
    // Exact bytes, with no added newline, match the existing pinned local-catalog reader.
    super::read_catalog(&catalog_file,&prepared.catalog_sha256,token)?;
    crate::destination::local::write_bounded(&directory.join("observation.json"),
        &crate::provider::canonical_json_bytes(&observed)?,16_777_216)?;
    if token.is_cancelled(){return Err(invalid("CPU catalog preparation cancelled; retain partial packet"));}
    crate::destination::local::write(&directory.join("receipt.json"),
        &crate::provider::canonical_json_bytes(&prepared)?)?;
    Ok(prepared)
}
struct NoTransport;
impl ManagedDownloader for NoTransport {
    fn download(&self,_:&ManagedArtifact,_:&Path,_:&ManagedControl)->crate::Result<()> {
        Err(invalid("local CPU install has no network transport"))
    }
}
/// Install actual supplied bytes through the existing managed archive/store owner.
/// This never imports Python, executes a model, activates a package or repairs it.
pub fn install_local(request:&Request,store:&ManagedStore,control:&ManagedControl)->crate::Result<InstalledManagedPackage>{
    request.validate()?;control.check()?;
    for input in [&request.layout_root,&request.archive_file] {
        if store.root().starts_with(input)||input.starts_with(store.root()) {
            return Err(invalid("local CPU install store must be disjoint from layout/archive inputs"));
        }
    }
    let observed=observe(request,&control.cancellation)?;
    let catalog:ManagedCatalog=crate::provider::decode_json(observed.catalog_json.as_bytes(),"observed CPU catalog")?;
    catalog.validate()?;
    let package=catalog.package(&request.metadata.id)?;
    if package.provider!=ManagedProvider::CpuRealesrgan||package.platform!=ManagedPlatform::current()
        ||package.artifacts.len()!=1||package.artifacts[0].format!=ManagedArtifactFormat::Zip
        ||super::package_sha256(package)?!=observed.package_sha256 {
        return Err(invalid("local CPU install requires a matching current-host single-ZIP CPU package"));
    }
    store.seed_local_archive(&package.artifacts[0],&request.archive_file,control)?;
    let offline=ManagedControl { offline:true,cancellation:control.cancellation.clone(),
        timeout_seconds:control.timeout_seconds,observer:control.observer.clone() };
    store.acquire(&catalog,&package.id,&NoTransport,&offline)
}
#[cfg(test)]mod tests;
