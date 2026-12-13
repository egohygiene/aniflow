//! Explicit managed preparation freezes ordinary source recipes, never media.
//! Declarations and exact local bytes remain separate from native qualification.
pub mod documents;
pub mod lifecycle;
pub mod target;
use super::*;
use crate::provider::{canonical_json_bytes, canonical_sha256, require_sha256};
use crate::toolchain::managed::{ManagedCatalog, ManagedControl, ManagedDownloader, ManagedProvider};
use crate::{CancellationToken, Error, ErrorCategory, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const REQUEST_SCHEMA:&str="aniflow.managed-source-preparation-request/v1";
pub const PLAN_SCHEMA:&str="aniflow.managed-source-preparation-plan/v1";
pub const PREPARED_SCHEMA:&str="aniflow.managed-source-prepared/v1";
pub const DOCUMENT_BYTES:u64=2_097_152;
fn invalid(message:&str)->Error {Error::new(ErrorCategory::Input,message)}
fn stopped(token:&CancellationToken)->Result<()> {
    if token.is_cancelled(){Err(Error::new(ErrorCategory::Execution,"managed preparation cancelled"))}else{Ok(())}
}
fn absolute(path:&Path)->Result<()> {
    if !path.is_absolute()||!path.to_str().is_some_and(|s|s.len()<=4096&&!s.chars().any(char::is_control)
        &&!s.split(['/', '\\']).any(|v|matches!(v,"."|".."))) {
        return Err(invalid("preparation requires normalized absolute local paths"));
    }Ok(())
}
fn option_paths(options:&ManagedOptions)->Vec<&Path> {
    options.cache_directory.iter().map(PathBuf::as_path).chain(
        [&options.upscayl,&options.rife].into_iter().flat_map(|tool|
            [&tool.executable,&tool.model_directory,&tool.model_param,&tool.model_weights]
                .into_iter().flatten().map(PathBuf::as_path))).collect()
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema:String,
    pub source_video:PathBuf,
    pub configuration:ManagedMusicVideoConfiguration,
    /// Allows selected managed transport only during explicit preparation.
    #[serde(default)]
    pub allow_download:bool,
}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        if bytes.len()>262_144{return Err(invalid("managed preparation request exceeds256KiB"));}
        let value:Self=crate::provider::decode_json(bytes,"managed preparation request")?;
        value.validate()?;Ok(value)
    }
    pub fn validate(&self)->Result<()> {
        self.configuration.validate()?;
        if self.schema!=REQUEST_SCHEMA{return Err(invalid("unsupported managed preparation request version"));}
        absolute(&self.source_video)?;
        let mut paths=option_paths(&self.configuration.tools);
        paths.extend(super::cpu::paths(&self.configuration));
        paths.extend(self.configuration.ffmpeg.iter().map(PathBuf::as_path));
        paths.extend(self.configuration.ffprobe.iter().map(PathBuf::as_path));
        if let Some(rife)=&self.configuration.interpolation {paths.extend(option_paths(&rife.tools));}
        for path in paths {absolute(path)?;}
        if canonical_json_bytes(self)?.len()>262_144{return Err(invalid("managed preparation request exceeds256KiB"));}
        Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceSubject {pub path:PathBuf,pub sha256:String,pub byte_count:u64}
fn source(request:&Request,token:&CancellationToken)->Result<SourceSubject> {
    stopped(token)?;
    crate::frame_io::ensure_canonical_directory(request.source_video.parent().ok_or_else(||invalid("source parent missing"))?)?;
    let (sha256,byte_count)=crate::frame_io::identity(&request.source_video,request.configuration.maximum_source_bytes)?;
    if byte_count==0{return Err(invalid("source video is empty"));}
    stopped(token)?;Ok(SourceSubject {path:request.source_video.clone(),sha256,byte_count})
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema:String,pub request_sha256:String,pub source:SourceSubject,
    pub dependencies:super::resolve::ManagedExperiencePlan,
    pub download_selected:bool,pub media_probe_performed:bool,pub media_processing_performed:bool,
    pub native_qualified:bool,
}
/// Read/hash only. Missing managed assets stay pending; no store or media run is created.
pub fn plan(request:&Request,catalog:&ManagedCatalog,token:&CancellationToken)->Result<Plan> {
    request.validate()?;
    let before=source(request,token)?;
    guard_cache_separation(&request.configuration.tools,&[request.source_video.clone()])?;
    if let Some(rife)=&request.configuration.interpolation {guard_cache_separation(&rife.tools,&[request.source_video.clone()])?;}
    let dependencies=if super::cpu::selected(&request.configuration).is_some(){super::cpu::plan(&request.configuration,token)?}
        else{plan_unobserved_source_dependencies(catalog,&request.configuration)?};
    if source(request,token)?!=before{return Err(invalid("source changed during preparation planning"));}
    Ok(Plan {schema:PLAN_SCHEMA.into(),request_sha256:canonical_sha256(request)?,source:before,
        dependencies,download_selected:request.allow_download,media_probe_performed:false,
        media_processing_performed:false,native_qualified:false})
}
fn freeze_options(options:&ManagedOptions)->Result<ManagedOptions> {
    let mut value=options.clone();
    value.cache_directory=Some(match &options.cache_directory {Some(path)=>path.clone(),None=>default_cache_directory()?});
    absolute(value.cache_directory.as_ref().ok_or_else(||invalid("managed cache selection missing"))?)?;Ok(value)
}
fn freeze(configuration:&ManagedMusicVideoConfiguration)->Result<ManagedMusicVideoConfiguration> {
    let mut value=configuration.clone();
    value.ffmpeg=Some(local_ffmpeg_pin(configuration.ffmpeg.as_deref(),"ffmpeg")?.executable);
    value.ffprobe=Some(local_ffmpeg_pin(configuration.ffprobe.as_deref(),"ffprobe")?.executable);
    value.tools=freeze_options(&configuration.tools)?;
    if let Some(rife)=&mut value.interpolation {rife.tools=freeze_options(&rife.tools)?;}
    Ok(value)
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prepared {
    pub schema:String,pub request:Request,pub request_sha256:String,pub source:SourceSubject,
    /// Defaults are frozen to absolute paths; readback never selects today's PATH/cache.
    pub effective:ManagedMusicVideoConfiguration,
    pub native_configuration:crate::music_video_recipe::SourceMusicVideoConfiguration,
    pub configuration_sha256:String,
    pub upscayl:Option<ResolvedManagedTool>,pub rife:Option<ResolvedManagedTool>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub cpu:Option<super::cpu::Resolved>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub target_bypass:Option<target::BypassBinding>,
    pub retention_references:Vec<String>,
    pub media_processing_performed:bool,pub native_qualified:bool,
}
fn current_tool(tool:&ResolvedManagedTool,token:&CancellationToken)->Result<()> {
    if tool.runtime_files.len()>256||tool.installation_roots.len()>16{return Err(invalid("managed runtime closure exceeds bounds"));}
    for (path,sha,bytes,executable) in [
        (&tool.executable,&tool.executable_sha256,None,true),
        (&tool.param_path,&tool.param_sha256,Some(tool.param_bytes),false),
        (&tool.weights_path,&tool.weights_sha256,Some(tool.weights_bytes),false),
    ] {
        stopped(token)?;absolute(path)?;require_sha256(sha,"prepared dependency")?;
        let observed=super::resolve::hash_file(path,executable)?;
        if observed.0!=*sha||bytes.is_some_and(|n|observed.1!=n){return Err(invalid("prepared tool/model bytes changed"));}
    }
    for file in &tool.runtime_files {
        stopped(token)?;absolute(&file.path)?;
        if super::resolve::hash_file(&file.path,false)?!=(file.sha256.clone(),file.byte_count) {
            return Err(invalid("prepared runtime library changed"));
        }
    }
    Ok(())
}
fn selected_tool(options:&ManagedToolOptions,tool:&ResolvedManagedTool)->Result<()> {
    for (selected,actual) in [(&options.executable,&tool.executable),
        (&options.model_param,&tool.param_path),(&options.model_weights,&tool.weights_path)] {
        if selected.as_ref().is_some_and(|path|path!=actual){return Err(invalid("prepared explicit tool/model path changed"));}
    }
    if options.version.as_ref().is_some_and(|v|v!=&tool.version)
        ||options.model.as_ref().is_some_and(|v|v!=&tool.model_id)
        ||(options.model_param.is_none()&&options.model_weights.is_none()
            &&options.model_directory.as_ref().is_some_and(|p|p!=&tool.model_directory))
    {return Err(invalid("prepared selected model/version/directory changed"));}
    Ok(())
}
fn effective_matches(request:&Request,effective:&ManagedMusicVideoConfiguration)->Result<()> {
    effective.validate()?;
    let mut expected=request.configuration.clone();
    for (original,frozen) in [(&mut expected.ffmpeg,&effective.ffmpeg),(&mut expected.ffprobe,&effective.ffprobe),
        (&mut expected.tools.cache_directory,&effective.tools.cache_directory)] {
        let value=frozen.as_ref().ok_or_else(||invalid("prepared path default is not frozen"))?;
        absolute(value)?;
        if original.as_ref().is_some_and(|p|p!=value){return Err(invalid("prepared explicit path selection changed"));}
        *original=Some(value.clone());
    }
    if let Some(rife)=&mut expected.interpolation {
        let selected=effective.interpolation.as_ref().ok_or_else(||invalid("prepared RIFE selection changed"))?;
        let frozen=selected.tools.cache_directory.as_ref().ok_or_else(||invalid("prepared RIFE cache is not frozen"))?;
        absolute(frozen)?;
        if rife.tools.cache_directory.as_ref().is_some_and(|p|p!=frozen){return Err(invalid("prepared explicit RIFE cache changed"));}
        rife.tools.cache_directory=Some(frozen.clone());
    }
    if expected!=*effective{return Err(invalid("prepared effective settings differ from the explicit request/default binding"));}
    Ok(())
}
impl Prepared {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        if bytes.len() as u64>DOCUMENT_BYTES{return Err(invalid("prepared source document exceeds2MiB"));}
        let result:Self=crate::provider::decode_json(bytes,"prepared source")?;
        result.validate()?;Ok(result)
    }
    /// Structural identity only. Current file/store observations belong to recheck.
    pub fn validate(&self)->Result<()> {
        self.request.validate()?;effective_matches(&self.request,&self.effective)?;
        require_sha256(&self.source.sha256,"prepared source")?;
        if self.schema!=PREPARED_SCHEMA||self.request_sha256!=canonical_sha256(&self.request)?
            ||self.source.path!=self.request.source_video||self.source.byte_count==0
            ||self.source.byte_count>self.request.configuration.maximum_source_bytes
            ||self.configuration_sha256!=canonical_sha256(&self.native_configuration)?
            ||self.native_configuration.schema!="aniflow.source-music-video-recipe/v1"
            ||canonical_json_bytes(&self.native_configuration)?.len()>131_072
            ||self.rife.is_some()!=self.effective.interpolation.is_some()
            ||self.media_processing_performed||self.native_qualified||self.retention_references.len()>2
            ||canonical_json_bytes(self)?.len() as u64>DOCUMENT_BYTES
        {return Err(invalid("prepared source identity, fields or authority differ"));}
        self.native_configuration.validate()?;
        if (super::cpu::selected(&self.effective).is_some()&&self.target_bypass.is_none())!=self.cpu.is_some(){
            return Err(invalid("prepared CPU/backend ownership differs from the selected request"));
        }
        match (&self.upscayl,&self.target_bypass,&self.cpu){
            (Some(tool),None,None)=>selected_tool(&self.effective.tools.upscayl,tool)?,
            (None,Some(binding),None)=>{
                binding.validate(&self.request,&self.effective,&self.source)?;
                if !matches!(&self.native_configuration.recipe.upscale,crate::music_video_recipe::MusicVideoUpscale::TargetBypass{policy}
                        if Some(policy)==self.effective.upscale_target.as_ref())
                    ||self.native_configuration.extraction.ffprobe!=binding.ffprobe{
                    return Err(invalid("target bypass must retain its exact source probe and policy-only neural bypass"));
                }
            }
            (None,None,Some(cpu))=>{
                super::cpu::validate_frozen(&self.effective,cpu)?;
                let configuration=match &self.native_configuration.recipe.upscale{
                    crate::music_video_recipe::MusicVideoUpscale::CpuRealesrgan{configuration} if self.effective.upscale_target.is_none()=>configuration,
                    crate::music_video_recipe::MusicVideoUpscale::CpuTargetResolution{policy,configuration}
                        if Some(policy)==self.effective.upscale_target.as_ref()=>configuration,
                    _=>return Err(invalid("CPU preparation lost its exact native backend/target policy")),
                };
                if *configuration!=super::cpu::native_configuration(&self.effective,cpu,&self.native_configuration.extraction.ffmpeg)? {
                    return Err(invalid("CPU native settings differ from the frozen request"));
                }
            }
            _=>return Err(invalid("prepared source must select exactly one CPU/NCNN dependency set or observed bypass")),
        }
        if let (Some(options),Some(tool))=(&self.effective.interpolation,&self.rife){selected_tool(&options.tools.rife,tool)?;}
        let count=usize::from(self.upscayl.as_ref().is_some_and(|tool|tool.package_id.is_some()))+usize::from(self.rife.as_ref().is_some_and(|t|t.package_id.is_some()))
            +usize::from(self.cpu.as_ref().is_some_and(|c|c.managed.is_some()));
        let reference=format!("configuration-{}",self.configuration_sha256);
        if self.retention_references.len()!=count||self.retention_references.iter().any(|r|r!=&reference){return Err(invalid("prepared retention identity differs from exact native configuration"));}
        Ok(())
    }
    /// Reobserve the original and every frozen dependency, without transport,
    /// default/model reselection, native probes, media processing or state writes.
    pub fn recheck(&self,token:&CancellationToken)->Result<()> {
        self.validate()?;
        if source(&self.request,token)?!=self.source{return Err(invalid("prepared source bytes changed"));}
        if let Some(tool)=&self.upscayl{current_tool(tool,token)?;}
        if let Some(tool)=&self.rife {current_tool(tool,token)?;}
        if let Some(cpu)=&self.cpu{super::cpu::recheck(&self.effective,cpu,token)?;}
        let native=match (&self.upscayl,&self.target_bypass,&self.cpu){
            (Some(tool),None,None)=>build_source(&self.effective,tool,self.rife.as_ref())?,
            (None,Some(binding),None)=>build_source_bypass(&self.effective,&binding.decision,self.rife.as_ref())?,
            (None,None,Some(cpu))=>build_source_cpu(&self.effective,cpu)?,
            _=>return Err(invalid("prepared spatial selection differs")),
        };
        if canonical_sha256(&native)?!=self.configuration_sha256{return Err(invalid("prepared native recipe or FFmpeg bytes changed"));}
        lifecycle::check(self,token)?;
        if source(&self.request,token)?!=self.source{return Err(invalid("source changed during prepared readback"));}
        stopped(token)
    }
}
/// Explicit acquisition/preparation only. No extraction, inference or encoding.
pub fn prepare(request:&Request,catalog:&ManagedCatalog,downloader:&dyn ManagedDownloader,
    control:&ManagedControl)->Result<Prepared>
{
    control.check()?;
    request.validate()?;
    let prerequisites=super::prerequisites::require_compatible(&request.configuration,&control.cancellation)?;
    let source_before=source(request,&control.cancellation)?;
    guard_cache_separation(&request.configuration.tools,&[request.source_video.clone()])?;
    if let Some(rife)=&request.configuration.interpolation{guard_cache_separation(&rife.tools,&[request.source_video.clone()])?;}
    // Observe exact versions before any selected network request, then keep
    // the frozen recipe bound to those same executable paths and bytes.
    let effective=freeze(&request.configuration)?;
    super::prerequisites::require_same_tools(&prerequisites,
        &local_ffmpeg_pin(effective.ffmpeg.as_deref(),"ffmpeg")?,
        &local_ffmpeg_pin(effective.ffprobe.as_deref(),"ffprobe")?)?;
    let mut selected=control.clone();selected.offline|=!request.allow_download;
    let target_bypass=target::observe(request,&effective,&source_before,&selected.cancellation)?;
    let cpu=if target_bypass.is_none()&&super::cpu::selected(&effective).is_some(){Some(super::cpu::resolve(&effective,downloader,&selected)?)}else{None};
    let upscayl=if target_bypass.is_some()||cpu.is_some(){None}else{
        Some(resolve_tool(catalog,&effective.tools,ManagedProvider::Upscayl,downloader,&selected)?)
    };
    let rife=effective.interpolation.as_ref().map(|r|
        resolve_tool(catalog,&r.tools,ManagedProvider::Rife,downloader,&selected)).transpose()?;
    let native_configuration=match (&upscayl,&target_bypass,&cpu){
        (Some(tool),None,None)=>build_source(&effective,tool,rife.as_ref())?,
        (None,Some(binding),None)=>build_source_bypass(&effective,&binding.decision,rife.as_ref())?,
        (None,None,Some(cpu))=>build_source_cpu(&effective,cpu)?,
        _=>return Err(invalid("ambiguous managed spatial selection")),
    };
    super::prerequisites::require_same_tools(&prerequisites,
        &native_configuration.extraction.ffmpeg,&native_configuration.extraction.ffprobe)?;
    let bytes=canonical_json_bytes(&native_configuration)?;
    let mut retention_references=Vec::new();
    if let Some(tool)=&upscayl{
        if let Some(value)=retain_native_configuration(&effective.tools,tool,&bytes)? {retention_references.push(value);}
    }
    if let (Some(config),Some(tool))=(&effective.interpolation,&rife) {
        if let Some(value)=retain_native_configuration(&config.tools,tool,&bytes)? {retention_references.push(value);}
    }
    if let Some(cpu)=&cpu{if let Some(value)=super::cpu::retain(cpu,&canonical_sha256(&native_configuration)?)?{retention_references.push(value);}}
    let prepared=Prepared {schema:PREPARED_SCHEMA.into(),request:request.clone(),
        request_sha256:canonical_sha256(request)?,source:source_before,effective,
        configuration_sha256:canonical_sha256(&native_configuration)?,native_configuration,
        upscayl,rife,cpu,target_bypass,retention_references,media_processing_performed:false,native_qualified:false};
    prepared.recheck(&selected.cancellation)?;Ok(prepared)
}
#[cfg(test)]
pub(crate) mod tests;
