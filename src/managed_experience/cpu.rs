//! Explicit CPU dependencies over the existing managed store and native owner.
use super::*;
use crate::audio_inspection::{AudioToolPin,process::verify_pin};
use crate::cpu_upscale::{Model,RuntimePin};
use crate::frame_io::identity;
use crate::provider::{canonical_sha256,require_sha256};
use crate::toolchain::managed::{self,ManagedCatalog,ManagedControl,ManagedDownloader,ManagedFileRole,
    ManagedIdentity,ManagedPackage,ManagedPlanState,ManagedPlatform,ManagedProvider,ManagedStore};
use crate::{CancellationToken,Error,ErrorCategory,Result};
use serde::{Serialize,Deserialize};
use std::path::{Component,Path,PathBuf};
fn invalid(message:&str)->Error{Error::new(ErrorCategory::Configuration,message)}
fn check(token:&CancellationToken)->Result<()> {
    if token.is_cancelled(){Err(Error::new(ErrorCategory::Execution,"CPU dependency observation cancelled"))}else{Ok(())}
}
fn path(path:&Path)->Result<()> {
    if !path.is_absolute()||path.to_str().is_none()||path.components().any(|c|matches!(c,Component::CurDir|Component::ParentDir))
        ||path.to_string_lossy().chars().any(char::is_control){return Err(invalid("CPU selection needs explicit normalized absolute paths"));}
    Ok(())
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="backend",rename_all="snake_case",deny_unknown_fields)]
pub enum Backend {
    UpscaylVulkan {},
    CpuRealesrgan {
        selection:Selection,
        #[serde(default="tile")] tile_size:u32,
    },
}
fn tile()->u32{64}
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
#[serde(tag="source",rename_all="snake_case",deny_unknown_fields)]
pub enum Selection {
    Local {python:AudioToolPin,runtime:RuntimePin,model:Model,weights:PathBuf,weights_sha256:String},
    Managed {catalog:PathBuf,catalog_sha256:String,package_id:String,package_sha256:String,model:Model},
}
impl<'de> Deserialize<'de> for Selection {
    fn deserialize<D:serde::Deserializer<'de>>(decoder:D)->std::result::Result<Self,D::Error>{
        let value=serde_json::Value::deserialize(decoder)?;
        if !value.is_object()||!value.get("model").is_some_and(serde_json::Value::is_string)
            ||(value["source"]=="local"&&["python","runtime"].iter().any(|field|
                !value.get(*field).is_some_and(serde_json::Value::is_object))){
            return Err(serde::de::Error::custom("CPU selection needs object records and a string model enum"));
        }
        #[derive(Deserialize)]
        #[serde(tag="source",rename_all="snake_case",deny_unknown_fields)]
        enum Wire {
            Local{python:AudioToolPin,runtime:RuntimePin,model:Model,weights:PathBuf,weights_sha256:String},
            Managed{catalog:PathBuf,catalog_sha256:String,package_id:String,package_sha256:String,model:Model},
        }
        let wire:Wire=serde_json::from_value(value).map_err(serde::de::Error::custom)?;
        Ok(match wire {
            Wire::Local{python,runtime,model,weights,weights_sha256}=>Self::Local{python,runtime,model,weights,weights_sha256},
            Wire::Managed{catalog,catalog_sha256,package_id,package_sha256,model}=>Self::Managed{catalog,catalog_sha256,package_id,package_sha256,model},
        })
    }
}
impl Selection {
    pub fn model(&self)->Model {match self{Self::Local{model,..}|Self::Managed{model,..}=>*model}}
}
pub fn selected(cfg:&ManagedMusicVideoConfiguration)->Option<(&Selection,u32)> {
    match &cfg.spatial_backend{Some(Backend::CpuRealesrgan{selection,tile_size})=>Some((selection,*tile_size)),_=>None}
}
pub(crate) fn validate_selection(cfg:&ManagedMusicVideoConfiguration)->Result<()> {
    let Some((selection,tile))=selected(cfg)else{return Ok(());};
    if !(32..=512).contains(&tile)||u32::from(cfg.output_scale)!=selection.model().scale()
        ||cfg.interpolation.is_some()
        ||cfg.upscayl_gpu_id!=0||cfg.upscayl_tile_size!=32
        ||cfg.tools.upscayl!=ManagedToolOptions::default()||cfg.tools.rife!=ManagedToolOptions::default()
        ||cfg.maximum_working_bytes<1_073_741_824||cfg.maximum_working_bytes>4_398_046_511_104
        ||cfg.minimum_free_bytes<67_108_864 {
        return Err(invalid("CPU needs its native model scale, finite CPU resources and no conflicting NCNN/GPU/RIFE selection"));
    }
    match selection {
        Selection::Local{python,runtime,weights,weights_sha256,..}=>
            crate::cpu_upscale::validate_runtime_declaration(python,runtime,weights,weights_sha256)?,
        Selection::Managed{catalog,catalog_sha256,package_id,package_sha256,..}=>{
            path(catalog)?;require_sha256(catalog_sha256,"CPU catalog")?;require_sha256(package_sha256,"CPU package")?;
            if package_id.is_empty()||package_id.len()>180||!package_id.bytes().all(|b|b.is_ascii_alphanumeric()||b"-_.".contains(&b)) {
                return Err(invalid("CPU needs an exact bounded package id"));
            }
        }
    }
    Ok(())
}
pub(crate) fn paths(cfg:&ManagedMusicVideoConfiguration)->Vec<&Path> {
    match selected(cfg) {
        Some((Selection::Local{python,runtime,weights,..},_))=>vec![&python.executable,&runtime.root,weights],
        Some((Selection::Managed{catalog,..},_))=>vec![catalog],
        _=>vec![],
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageBinding {
    pub catalog:PathBuf,pub catalog_sha256:String,pub identity:ManagedIdentity,
    pub cache_root:PathBuf,pub installation_root:PathBuf,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Resolved {
    pub python:AudioToolPin,pub runtime:RuntimePin,pub model:Model,
    pub weights:PathBuf,pub weights_sha256:String,
    #[serde(default,skip_serializing_if="Option::is_none")]pub managed:Option<PackageBinding>,
}
fn model_id(model:Model)->&'static str {match model{Model::RealesrganX2plus=>"realesrgan_x2plus",Model::RealesrganX4plusAnime6b=>"realesrgan_x4plus_anime6b"}}
pub(crate) fn cache_root(cfg:&ManagedMusicVideoConfiguration)->Result<PathBuf> {
    match &cfg.tools.cache_directory{Some(path)=>super::resolve::absolute(path.clone()),None=>default_cache_directory()}
}
pub(crate) fn catalog(cfg:&ManagedMusicVideoConfiguration,token:&CancellationToken)->Result<Option<ManagedCatalog>> {
    match selected(cfg) {
        Some((Selection::Managed{catalog,catalog_sha256,..},_))=>Ok(Some(managed::read_catalog(catalog,catalog_sha256,token)?)),
        _=>Ok(None),
    }
}
fn package<'a>(catalog:&'a ManagedCatalog,selection:&Selection)->Result<&'a ManagedPackage> {
    let Selection::Managed{package_id,package_sha256,model,..}=selection else{return Err(invalid("managed CPU package is not selected"));};
    let package=catalog.package(package_id)?;
    package.validate()?;
    if managed::package_sha256(package)?!=*package_sha256||package.provider!=ManagedProvider::CpuRealesrgan
        ||package.platform!=ManagedPlatform::current()||package.model_id!=model_id(*model)
        ||u32::from(package.model_scale)!=model.scale() {
        return Err(invalid("CPU package identity/provider/model/host differs from the explicit selection"));
    }
    Ok(package)
}
fn local(python:&AudioToolPin,runtime:&RuntimePin,model:Model,weights:&Path,sha:&str,token:&CancellationToken)->Result<Resolved> {
    check(token)?;crate::cpu_upscale::validate_runtime_declaration(python,runtime,weights,sha)?;
    if crate::cpu_upscale::inspect_runtime(&runtime.root,runtime.site_packages.clone(),token)?!=*runtime {
        return Err(invalid("CPU prefix membership/content differs from its exact pin"));
    }
    verify_pin(python,"python").map_err(|_|invalid("CPU interpreter differs from its executable pin"))?;
    let observed=identity(weights,1_073_741_824)?;
    if observed.0!=sha||observed.1==0{return Err(invalid("CPU checkpoint differs from its exact pin"));}
    check(token)?;
    Ok(Resolved{python:python.clone(),runtime:runtime.clone(),model,weights:weights.into(),weights_sha256:sha.into(),managed:None})
}
fn installed(cfg:&ManagedMusicVideoConfiguration,selection:&Selection,catalog:&ManagedCatalog,
    value:managed::InstalledManagedPackage,token:&CancellationToken)->Result<Resolved> {
    let package=package(catalog,selection)?;
    if value.receipt.package!=*package{return Err(invalid("CPU installed receipt differs from selected package"));}
    let layout=package.cpu_profile.as_ref().ok_or_else(||invalid("CPU package layout missing"))?;
    let weights=package.files().find(|f|f.role==ManagedFileRole::ModelWeights).ok_or_else(||invalid("CPU package weights missing"))?;
    let python=package.files().find(|f|f.path==package.executable).ok_or_else(||invalid("CPU package interpreter missing"))?;
    let runtime=crate::cpu_upscale::inspect_runtime(&value.root.join(&layout.prefix),layout.site_packages.clone(),token)?;
    let interpreter=AudioToolPin{executable:value.executable(),version:layout.python_version.clone(),sha256:python.sha256.clone()};
    let mut resolved=local(&interpreter,&runtime,selection.model(),&value.root.join(&weights.path),&weights.sha256,token)?;
    let Selection::Managed{catalog:catalog_path,catalog_sha256,..}=selection else{return Err(invalid("CPU managed source changed"));};
    resolved.managed=Some(PackageBinding{catalog:catalog_path.clone(),catalog_sha256:catalog_sha256.clone(),
        identity:value.receipt.identity(),cache_root:cache_root(cfg)?,installation_root:value.root});
    Ok(resolved)
}
fn host(package:&ManagedPackage)->Result<()> {
    if package.platform.os=="macos" {
        let minimum=package.cpu_profile.as_ref().and_then(|p|p.minimum_macos_major).ok_or_else(||invalid("CPU macOS objective missing"))?;
        let observed=super::macos_product_version()?;
        let major=observed.split('.').next().and_then(|v|v.parse::<u32>().ok()).ok_or_else(||invalid("CPU host version unavailable"))?;
        if major<minimum{return Err(invalid("CPU package requires a newer declared macOS deployment target"));}
    }
    Ok(())
}
/// Read-only dependency byte readiness; never imports Python or selects a fallback.
pub fn plan(cfg:&ManagedMusicVideoConfiguration,token:&CancellationToken)->Result<ManagedExperiencePlan> {
    plan_selected(cfg,token,false)
}
pub(crate) fn plan_execution(cfg:&ManagedMusicVideoConfiguration,token:&CancellationToken)->Result<ManagedExperiencePlan>{
    plan_selected(cfg,token,true)
}
pub(crate) fn require_target_scale(cfg:&ManagedMusicVideoConfiguration,decision:&crate::upscale_target::GeometryDecision)->Result<()>{
    if let (Some((selection,_)),Some(scale))=(selected(cfg),decision.output_scale){
        if u32::from(scale)!=selection.model().scale(){
            return Err(invalid("CPU target execute must equal the explicitly selected native model factor; no model substitution"));
        }
    }Ok(())
}
fn plan_selected(cfg:&ManagedMusicVideoConfiguration,token:&CancellationToken,observe_neural:bool)->Result<ManagedExperiencePlan>{
    cfg.validate()?;check(token)?;
    let (selection,_)=selected(cfg).ok_or_else(||invalid("CPU is not selected"))?;
    let cache=cache_root(cfg)?;
    let mut acquisition=None;let mut notes=vec!["Byte readiness only; ABI, native CPU inference, complete licensing and quality remain unqualified".into()];
    let conditional=cfg.upscale_target.is_some()&&!observe_neural;
    let (ready,package_id,roles)=if conditional{
        notes.push("Target geometry is unobserved; no CPU runtime/catalog/checkpoint bytes looked up. Explicit preparation observes the source before neural acquisition.".into());
        let (id,roles)=match selection{
            Selection::Local{runtime,weights,..}=>(String::new(),vec![
                ManagedRolePlan{role:"python_prefix".into(),path:runtime.root.clone(),origin:"conditional_local_pin".into(),ready:false},
                ManagedRolePlan{role:"pytorch_checkpoint".into(),path:weights.clone(),origin:"conditional_local_pin".into(),ready:false}]),
            Selection::Managed{catalog,package_id,..}=>(package_id.clone(),vec![
                ManagedRolePlan{role:"cpu_catalog".into(),path:catalog.clone(),origin:"conditional_catalog_pin".into(),ready:false}]),
        };(false,id,roles)
    }else{match selection {
        Selection::Local{python,runtime,model,weights,weights_sha256}=>{
            let observed=local(python,runtime,*model,weights,weights_sha256,token);
            let ready=observed.is_ok();
            if let Err(error)=observed {notes.push(error.message().to_owned());}
            check(token)?;
            (ready,String::new(),vec![
                ManagedRolePlan{role:"python_prefix".into(),path:runtime.root.clone(),origin:"explicit_local_pin".into(),ready},
                ManagedRolePlan{role:"pytorch_checkpoint".into(),path:weights.clone(),origin:"explicit_local_pin".into(),ready}])
        }
        Selection::Managed{package_id,..}=>{
            let catalog=catalog(cfg,token)?.ok_or_else(||invalid("CPU pinned catalog missing"))?;
            let package=package(&catalog,selection)?;
            let store=ManagedStore::new(&cache)?;
            let planned=store.plan(&catalog,package_id,cfg.tools.offline||cfg.tools.no_download)?;
            let ready=matches!(planned.state,ManagedPlanState::Ready);
            notes.push("Complete package bytes/receipt are verified by the existing store; host deployment and native runtime checks remain separate".into());
            let layout=package.cpu_profile.as_ref().ok_or_else(||invalid("CPU prefix layout missing"))?;
            let root=store.package_root(package_id)?;
            let roles=vec![ManagedRolePlan{role:"python_prefix".into(),path:root.join(&layout.prefix),origin:"managed_exact_inventory".into(),ready},
                ManagedRolePlan{role:"pytorch_checkpoint".into(),path:root.join(package.files().find(|f|f.role==ManagedFileRole::ModelWeights)
                    .ok_or_else(||invalid("CPU checkpoint missing"))?.path.clone()),origin:"managed_exact_inventory".into(),ready}];
            acquisition=Some(planned);(ready,package_id.clone(),roles)
        }
    }};
    Ok(ManagedExperiencePlan{schema:MANAGED_EXPERIENCE_PLAN_SCHEMA.into(),cache_directory:cache,
        offline:cfg.tools.offline,no_download:cfg.tools.no_download,ready,
        tools:vec![ManagedToolPlan{provider:ManagedProvider::CpuRealesrgan,platform:ManagedPlatform::current(),
            package_id,model:model_id(selection.model()).into(),backend:"cpu".into(),ready,acquisition,roles,notes}],
        next_action:"Explicit CPU preparation may install only selected verified package bytes; no Python/model/media process or approval occurs in this plan".into(),
        native_qualification:"unestablished; exact bytes do not qualify ABI/offline/host/performance/quality".into()})
}
pub fn resolve(cfg:&ManagedMusicVideoConfiguration,downloader:&dyn ManagedDownloader,control:&ManagedControl)->Result<Resolved> {
    cfg.validate()?;control.check()?;
    let (selection,_)=selected(cfg).ok_or_else(||invalid("CPU is not selected"))?;
    match selection {
        Selection::Local{python,runtime,model,weights,weights_sha256}=>local(python,runtime,*model,weights,weights_sha256,&control.cancellation),
        Selection::Managed{package_id,..}=>{
            let catalog=catalog(cfg,&control.cancellation)?.ok_or_else(||invalid("CPU catalog missing"))?;
            let selected=package(&catalog,selection)?;
            host(selected)?;
            let mut control=control.clone();control.offline|=cfg.tools.offline||cfg.tools.no_download;
            let store=ManagedStore::new(cache_root(cfg)?)?;
            let value=store.acquire(&catalog,package_id,downloader,&control)?;
            installed(cfg,selection,&catalog,value,&control.cancellation)
        }
    }
}
/// Existing installed/manual byte observation only; never takes a store writer
/// or performs acquisition/native execution.
pub fn current(cfg:&ManagedMusicVideoConfiguration,token:&CancellationToken)->Result<Resolved> {
    cfg.validate()?;check(token)?;
    let (selection,_)=selected(cfg).ok_or_else(||invalid("CPU is not selected"))?;
    match selection {
        Selection::Local{python,runtime,model,weights,weights_sha256}=>local(python,runtime,*model,weights,weights_sha256,token),
        Selection::Managed{package_id,..}=>{
            let catalog=catalog(cfg,token)?.ok_or_else(||invalid("CPU catalog missing"))?;
            host(package(&catalog,selection)?)?;
            let store=ManagedStore::new(cache_root(cfg)?)?;
            installed(cfg,selection,&catalog,store.inspect(&catalog,package_id)?,token)
        }
    }
}
pub fn recheck(cfg:&ManagedMusicVideoConfiguration,resolved:&Resolved,token:&CancellationToken)->Result<()> {
    if current(cfg,token)?!=*resolved{return Err(invalid("frozen CPU selection/runtime/checkpoint/package changed"));}
    Ok(())
}
pub(crate) fn retain(resolved:&Resolved,configuration_sha256:&str)->Result<Option<String>> {
    if let Some(binding)=&resolved.managed {
        let reference=format!("configuration-{configuration_sha256}");
        ManagedStore::new(&binding.cache_root)?.retain(&binding.identity.package_id,&reference)?;
        Ok(Some(reference))
    }else{Ok(None)}
}
pub(crate) fn validate_frozen(cfg:&ManagedMusicVideoConfiguration,resolved:&Resolved)->Result<()> {
    validate_selection(cfg)?;
    let (selection,_)=selected(cfg).ok_or_else(||invalid("CPU selection missing"))?;
    crate::cpu_upscale::validate_runtime_declaration(&resolved.python,&resolved.runtime,&resolved.weights,&resolved.weights_sha256)?;
    if resolved.model!=selection.model(){return Err(invalid("CPU frozen model changed"));}
    match (selection,&resolved.managed) {
        (Selection::Local{python,runtime,weights,weights_sha256,..},None)=>{
            if python!=&resolved.python||runtime!=&resolved.runtime||weights!=&resolved.weights||weights_sha256!=&resolved.weights_sha256 {
                return Err(invalid("CPU explicit local pins changed"));
            }
        }
        (Selection::Managed{catalog,catalog_sha256,package_id,package_sha256,..},Some(binding))=>{
            path(&binding.cache_root)?;path(&binding.installation_root)?;
            if &binding.catalog!=catalog||&binding.catalog_sha256!=catalog_sha256
                ||binding.identity.package_id!=*package_id||binding.identity.package_sha256!=*package_sha256
                ||binding.identity.catalog_revision.is_empty()||binding.cache_root!=cache_root(cfg)?
                ||binding.installation_root!=ManagedStore::new(&binding.cache_root)?.package_root(package_id)?
                ||!resolved.runtime.root.starts_with(&binding.installation_root)
                ||!resolved.weights.starts_with(&binding.installation_root) {
                return Err(invalid("CPU managed binding differs from the exact frozen selection"));
            }
        }
        _=>return Err(invalid("CPU manual/managed ownership changed")),
    }
    Ok(())
}
/// Pure lowering after explicit defaults are frozen; no package/model discovery.
pub(crate) fn native_configuration(cfg:&ManagedMusicVideoConfiguration,resolved:&Resolved,ffmpeg:&AudioToolPin)->Result<crate::cpu_upscale::Configuration> {
    validate_frozen(cfg,resolved)?;
    let (_,tile_size)=selected(cfg).ok_or_else(||invalid("CPU backend missing"))?;
    let import=crate::frame_import::FrameImportConfiguration{
        schema:crate::frame_import::FRAME_IMPORT_CONFIGURATION_SCHEMA_V1.into(),ffmpeg:ffmpeg.clone(),
        tool_timeout_milliseconds:120_000,maximum_source_bytes:cfg.maximum_source_bytes,
        maximum_frame_bytes:cfg.maximum_input_frame_bytes,maximum_total_frame_bytes:cfg.maximum_total_frame_bytes,
        maximum_pixels:cfg.maximum_source_pixels};
    let selected=crate::cpu_upscale::Configuration{schema:crate::cpu_upscale::CONFIGURATION.into(),import,
        python:resolved.python.clone(),runtime:resolved.runtime.clone(),model:resolved.model,
        weights:resolved.weights.clone(),weights_sha256:resolved.weights_sha256.clone(),tile_size,
        frames_per_chunk:u16::try_from(cfg.frames_per_chunk).map_err(|_|invalid("CPU chunk bound overflow"))?,
        maximum_output_pixels:cfg.maximum_output_pixels,maximum_output_frame_bytes:cfg.maximum_output_frame_bytes,
        maximum_working_bytes:cfg.maximum_working_bytes,minimum_free_bytes:cfg.minimum_free_bytes,
        chunk_timeout_milliseconds:cfg.chunk_timeout_milliseconds,
        maximum_capture_bytes:cfg.maximum_capture_bytes as u64};
    selected.validate()?;Ok(selected)
}
#[cfg(test)]mod tests;
