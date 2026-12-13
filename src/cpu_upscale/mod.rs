//! Explicit CPU/FP32 spatial processing. The existing v3 runtime alone owns
//! immutable chunk acceptance/resume; supplied PNG history remains declared.
mod types;
pub mod target;
pub mod remaining;
pub mod resources;
mod planning;
mod provider;
pub use types::*;
pub use provider::execute_invocation;
use crate::audio_inspection::process::{open_regular, verify_pin};
use crate::frame_io::{identity, ensure_canonical_directory};
use crate::provider::{canonical_json_bytes, require_sha256};
use crate::{CancellationToken, Error, ErrorCategory, Result};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
pub(crate) use planning::preflight_plan;

fn invalid(message: impl Into<String>) -> Error { Error::new(ErrorCategory::Input,message) }
fn check(token:&CancellationToken)->Result<()> {
    if token.is_cancelled() { Err(Error::new(ErrorCategory::Execution,"CPU upscale cancelled")) } else { Ok(()) }
}
fn absolute(path:&Path)->Result<()> {
    if !path.is_absolute() || path.to_str().is_none()
        || path.components().any(|c|matches!(c,Component::ParentDir|Component::CurDir))
        || path.to_string_lossy().chars().any(char::is_control) {
        return Err(invalid("CPU inputs require explicit normalized absolute UTF-8 paths"));
    }
    Ok(())
}
pub(crate) fn validate_runtime_declaration(python:&crate::audio_inspection::AudioToolPin,
    runtime:&RuntimePin,weights:&Path,weights_sha256:&str)->Result<()> {
    for path in [&python.executable,&runtime.root,weights] {absolute(path)?;}
    require_sha256(&python.sha256,"CPU Python executable")?;
    require_sha256(&runtime.sha256,"complete CPU Python prefix")?;
    require_sha256(weights_sha256,"CPU checkpoint")?;
    let v=semver::Version::parse(&python.version).map_err(|_|invalid("Python needs an exact version"))?;
    let site=Path::new(&runtime.site_packages);
    if v.major!=3||!(10..=12).contains(&v.minor)||!v.pre.is_empty()||!v.build.is_empty()
        ||!python.executable.starts_with(&runtime.root)||weights.starts_with(&runtime.root)
        ||site.as_os_str().is_empty()||site.is_absolute()
        ||site.components().any(|c|!matches!(c,Component::Normal(_)))
        ||!runtime.site_packages.ends_with("/site-packages")
        ||!(1..=200_000).contains(&runtime.file_count)||!(1..=68_719_476_736).contains(&runtime.byte_count) {
        return Err(invalid("unsupported exact CPU prefix/interpreter/checkpoint declaration"));
    }
    Ok(())
}
impl Configuration {
    pub fn validate(&self)->Result<()> {
        self.import.validate()?;
        validate_runtime_declaration(&self.python,&self.runtime,&self.weights,&self.weights_sha256)?;
        if self.schema!=CONFIGURATION||self.import.ffmpeg.version!="8.0.1"
            ||self.python.executable==self.import.ffmpeg.executable
            ||self.import.ffmpeg.executable.starts_with(&self.runtime.root)
            || !(32..=512).contains(&self.tile_size)
            || !(2..=256).contains(&self.frames_per_chunk)
            || !(1..=134_217_728).contains(&self.maximum_output_pixels)
            || !(1024..=268_435_456).contains(&self.maximum_output_frame_bytes)
            || !(1_073_741_824..=4_398_046_511_104).contains(&self.maximum_working_bytes)
            || !(67_108_864..=1_099_511_627_776).contains(&self.minimum_free_bytes)
            || !(1000..=21_600_000).contains(&self.chunk_timeout_milliseconds)
            || !(1024..=67_108_864).contains(&self.maximum_capture_bytes) {
            return Err(invalid("unsupported explicit CPU runtime, model, tile, partition or finite resource policy"));
        }
        Ok(())
    }
    pub fn dimensions(&self,w:u32,h:u32)->Result<(u32,u32)> {
        self.validate()?;
        let w=w.checked_mul(self.model.scale()).ok_or_else(||invalid("CPU width overflow"))?;
        let h=h.checked_mul(self.model.scale()).ok_or_else(||invalid("CPU height overflow"))?;
        if w<2 || h<2 || u64::from(w)*u64::from(h)>self.maximum_output_pixels {
            return Err(invalid("CPU native model geometry exceeds selected pixel bound"));
        }
        Ok((w,h))
    }
}
impl Request {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        if bytes.len()>262_144 {return Err(invalid("CPU request exceeds 256 KiB"));}
        let v:Self=crate::provider::decode_json(bytes,"CPU upscale request")?;
        v.validate()?; Ok(v)
    }
    pub fn validate(&self)->Result<()> {
        self.settings.validate()?;
        if self.schema!=REQUEST {return Err(invalid("unsupported CPU request"));}
        for p in [&self.source_video,&self.frames_directory,&self.frame_index,&self.provider_executable] {absolute(p)?;}
        Ok(())
    }
    fn import_request(&self)->crate::frame_import::FrameImportRequest {
        crate::frame_import::FrameImportRequest::new(&self.source_video,&self.frames_directory,
            &self.frame_index,self.settings.import.clone(),&self.provider_executable)
    }
    fn limits(&self)->crate::ProviderExecutionLimits {
        crate::ProviderExecutionLimits{
            timeout:std::time::Duration::from_millis(self.settings.chunk_timeout_milliseconds+600_000),
            termination_grace_period:std::time::Duration::from_millis(2000),
            maximum_stdout_bytes:65_536,maximum_stderr_bytes:65_536,
            maximum_artifact_files:200_100,
            maximum_artifact_bytes:self.settings.maximum_working_bytes,
        }
    }
}
impl SpatialIndex {
    pub fn validate(&self)->Result<()> {
        self.source_index.validate()?;
        let source=&self.source_index;
        let w=source.width.checked_mul(self.model.scale()).ok_or_else(||invalid("CPU index width overflow"))?;
        let h=source.height.checked_mul(self.model.scale()).ok_or_else(||invalid("CPU index height overflow"))?;
        if self.schema!=OUTPUT_INDEX || self.output_width!=w || self.output_height!=h
            || self.output_profile!=source.frame_profile || self.frames.len()!=source.frames.len()
            || self.frames.is_empty() || self.frames.len()>100_000 {
            return Err(invalid("CPU spatial index must preserve the complete original clock and native model scale"));
        }
        for (out,input) in self.frames.iter().zip(&source.frames) {
            require_sha256(&out.sha256,"CPU output PNG")?;
            if out.ordinal!=input.ordinal || out.filename!=input.filename {
                return Err(invalid("CPU index reordered, dropped, duplicated or renamed an original ordinal"));
            }
        }
        Ok(())
    }
}
impl Operation {
    fn validate(&self)->Result<()> {
        self.settings.dimensions(self.source.width,self.source.height)?;
        require_sha256(&self.source.source_sha256,"CPU source")?;
        require_sha256(&self.source.index_sha256,"CPU original raw frame index")?;
        let size=u64::from(self.settings.frames_per_chunk);
        if self.schema!=OPERATION || self.source.source_bytes==0
            || self.source.source_bytes>self.settings.import.maximum_source_bytes
            || !(1..=MAX_DOCUMENT).contains(&self.source.index_bytes)
            || !(1..=100_000).contains(&self.source.frame_count)
            || self.source.frame_count.div_ceil(size)>1024 {
            return Err(invalid("CPU operation exceeds its complete source/partition bounds"));
        }
        if let Work::Chunk{ordinal,frames}=&self.work {
            let start=ordinal.checked_mul(size).ok_or_else(||invalid("CPU chunk range overflow"))?;
            if start>=self.source.frame_count || frames.len() as u64!=(self.source.frame_count-start).min(size) {
                return Err(invalid("CPU chunk is not the exact contiguous partition"));
            }
            let mut names=std::collections::BTreeSet::new();
            for (offset,f) in frames.iter().enumerate() {
                require_sha256(&f.sha256,"CPU input PNG")?;
                let p=Path::new(&f.filename);
                if f.ordinal!=start+offset as u64 || p.components().count()!=1
                    || !matches!(p.components().next(),Some(Component::Normal(_)))
                    || !f.filename.ends_with(".png") || f.filename.chars().any(char::is_control)
                    || !names.insert(&f.filename) {
                    return Err(invalid("CPU frame names/ordinals must be unique bounded plain PNG basenames"));
                }
            }
        }
        Ok(())
    }
    fn stage_id(&self)->String {match &self.work {
        Work::Chunk{ordinal,..}=>format!("cpu_chunk_{ordinal:06}"),Work::Collect=>"collect_cpu_chunks".into()
    }}
    fn capability(&self)->&'static str {match &self.work {Work::Chunk{..}=>CHUNK,Work::Collect=>COLLECT}}
}
/// Metadata-only prefix fingerprint. No Python import, package install or
/// platform compatibility claim. Existing artifact observation rejects symlinks.
pub fn inspect_runtime(root:&Path,site_packages:String,token:&CancellationToken)->Result<RuntimePin> {
    absolute(root)?; ensure_canonical_directory(root)?;
    let limits=crate::read_only_budget::Limits{maximum_read_bytes:68_719_476_736,
        maximum_files:200_000,maximum_entries:400_000,maximum_file_bytes:4_294_967_296,
        ..Default::default()};
    let budget=crate::read_only_budget::Budget::new(limits,token)?;
    let observed=crate::provider_runtime::observe_existing_artifact_budgeted(
        root,crate::ArtifactKind::Directory,token,&budget)
        .map_err(|e|invalid(e.detail))?;
    let relative=Path::new(&site_packages);
    if relative.is_absolute() || relative.components().any(|c|!matches!(c,Component::Normal(_)))
        || !site_packages.ends_with("/site-packages") {
        return Err(invalid("runtime requires an explicit prefix-relative site-packages directory"));
    }
    ensure_canonical_directory(&root.join(relative))?;
    Ok(RuntimePin{root:root.to_path_buf(),sha256:observed.sha256,
        byte_count:observed.byte_count,file_count:observed.file_count,site_packages})
}
pub(crate) fn components(c:&Configuration,token:&CancellationToken)->Result<u64> {
    c.validate()?; check(token)?;
    let observed=inspect_runtime(&c.runtime.root,c.runtime.site_packages.clone(),token)?;
    if observed!=c.runtime {return Err(invalid("CPU runtime prefix content or membership changed"));}
    for (pin,id) in [(&c.python,"python"),(&c.import.ffmpeg,"ffmpeg")] {
        verify_pin(pin,id).map_err(|_|invalid("CPU interpreter or decoder exact identity changed"))?;
    }
    let weights=identity(&c.weights,1_073_741_824)?;
    if weights.0!=c.weights_sha256 || weights.1==0 {return Err(invalid("CPU weights changed or are empty"));}
    check(token)?;
    identity(&c.import.ffmpeg.executable,134_217_728)?.1.checked_add(weights.1)
        .and_then(|n|n.checked_add(1_048_576)).ok_or_else(||invalid("CPU component byte overflow"))
}
pub(crate) fn disjoint(c:&Configuration,root:&Path)->Result<()> {
    for input in [&c.runtime.root,&c.python.executable,&c.import.ffmpeg.executable,&c.weights] {
        if root.starts_with(input)||input.starts_with(root) {
            return Err(invalid("CPU output overlaps a pinned runtime, tool or model"));
        }
    }
    Ok(())
}
fn storage(root:&Path,required:u64,reserve:u64)->Result<()> {
    if required.checked_add(reserve).is_none_or(|n|crate::cache_v3::available_storage(root).map_or(true,|a|n>a)) {
        return Err(Error::new(ErrorCategory::State,"insufficient current free space for selected CPU work plus reserve"));
    }
    Ok(())
}
pub fn plan(request:&Request,token:&CancellationToken)->Result<crate::PipelineV3Plan> {
    Ok(planning::prepare(request,token)?.0)
}
pub fn run<F>(request:Request,output_directory:Option<PathBuf>,token:&CancellationToken,
    progress:F)->Result<crate::PipelineV3RunOutcome>
where F:FnMut(&crate::PipelineV3RunProgress) {
    run_selected(request,output_directory,None,None,token,progress)
}
/// Fixed recipe seam; generic Pipeline v3 still owns new-child creation.
pub(crate) fn run_at<F>(request:Request,root:&Path,expected:&crate::PipelineV3Plan,
    token:&CancellationToken,progress:F)->Result<crate::PipelineV3RunOutcome>
where F:FnMut(&crate::PipelineV3RunProgress) {
    let parent=crate::run_v3::exact_run_parent(root)?;
    run_selected(request,Some(parent),Some(root),Some(expected),token,progress)
}
fn run_selected<F>(request:Request,output_directory:Option<PathBuf>,exact:Option<&Path>,
    expected:Option<&crate::PipelineV3Plan>,token:&CancellationToken,progress:F)->Result<crate::PipelineV3RunOutcome>
where F:FnMut(&crate::PipelineV3RunProgress) {
    let parent=crate::frame_import::output_parent(&request.import_request(),output_directory)?;
    disjoint(&request.settings,&parent)?;
    let (plan,registry,bindings,required)=planning::prepare(&request,token)?;
    if expected.is_some_and(|expected|expected!=&plan) {
        return Err(Error::new(ErrorCategory::State,"CPU child plan changed after accepted recipe handoff; no run created"));
    }
    let mut existing=parent.as_path();
    while !existing.exists() {existing=existing.parent().ok_or_else(||invalid("CPU output has no ancestor"))?;}
    storage(existing,required,request.settings.minimum_free_bytes)?;
    let mut execution=crate::PipelineV3RunRequest::new(plan,bindings,registry).with_execution_limits(request.limits());
    execution.output_directory=Some(parent);
    match exact {
        Some(root)=>crate::run_v3::run_v3_at_with_progress_and_cancellation(execution,root,token,progress),
        None=>crate::run_v3_with_progress_and_cancellation(execution,token,progress),
    }
}
fn exact_retained(root:&Path,expected:&crate::PipelineV3Plan)->Result<()> {
    let workspace=crate::PipelineV3Workspace::open_read_only(root)?;
    let observed=identity(&workspace.plan(),MAX_DOCUMENT)?;
    let mut bytes=Vec::new();
    open_regular(&workspace.plan()).map_err(|_|invalid("CPU retained plan unavailable"))?
        .take(MAX_DOCUMENT+1).read_to_end(&mut bytes).map_err(|_|invalid("CPU retained plan unreadable"))?;
    if (format!("{:x}",Sha256::digest(&bytes)),bytes.len() as u64)!=observed {
        return Err(invalid("CPU retained plan changed during observation"));
    }
    let retained=crate::PipelineV3Plan::from_json_slice(&bytes).map_err(|e|Error::new(e.category(),e.message))?;
    if retained!=*expected {return Err(invalid("CPU exact inputs, runtime, weights, settings or provider changed; start a fresh run"));}
    Ok(())
}
pub fn resume<F>(request:Request,root:&Path,token:&CancellationToken,progress:F)->Result<crate::PipelineV3RunOutcome>
where F:FnMut(&crate::PipelineV3RunProgress) {
    let (plan,registry,bindings,_)=planning::prepare(&request,token)?;
    absolute(root)?; ensure_canonical_directory(root)?; disjoint(&request.settings,root)?;
    exact_retained(root,&plan)?;
    storage(root,(plan.payload.stages.len() as u64+1)*65_536,request.settings.minimum_free_bytes)?;
    let execution=crate::PipelineV3ResumeRequest::new(root,bindings,registry).with_execution_limits(request.limits());
    crate::resume_v3_with_progress_and_cancellation(execution,token,progress)
}
/// Exact current plan + existing native checkpoint observer. No decoder,
/// interpreter, model or source-video process is launched by status.
pub fn status(request:&Request,root:&Path,token:&CancellationToken)->Result<crate::PipelineV3RunManifest> {
    let expected=plan(request,token)?; absolute(root)?; ensure_canonical_directory(root)?;
    disjoint(&request.settings,root)?; exact_retained(root,&expected)?; check(token)?;
    crate::status_v3(root)
}
#[cfg(test)] mod tests;

/// Same current native planner/bindings; no run/writer/cache session is created.
pub(crate) fn remaining_inputs(request:&Request,token:&CancellationToken)
    ->Result<(crate::PipelineV3Plan,Vec<crate::PipelineInputBinding>,crate::ProviderExecutionLimits)>{
    let(plan,_registry,bindings,_required)=planning::prepare(request,token)?;
    Ok((plan,bindings,request.limits()))
}
