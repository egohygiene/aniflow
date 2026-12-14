//! Explicit sampled SDR gray-world/look preparation, never automatic approval.
mod samples;
mod palette;
mod operation;
mod retained;
pub use operation::analyze;
pub use retained::{inspect,Pin,Inspection};
use super::{invalid,cancelled};
use crate::{CancellationToken,Result};
use crate::destination::local;
use crate::final_video::{FinalVideoHandoff,FinalVideoArtifact};
use crate::provider::canonical_sha256;
use crate::video_assembly::AssemblyConfiguration;
use serde::{Serialize,Deserialize};
use std::path::{Path,PathBuf};
use std::ffi::OsString;
#[cfg(test)]
mod tests;
/// Bounded local CLI delivery; no native process or model invocation.
pub fn read_request_bytes(path:&Path)->Result<Vec<u8>> {
    local::read_bytes_bounded(path,65_536)
}
pub const REQUEST_SCHEMA:&str="aniflow.automatic-color-request/v1";
pub const PLAN_SCHEMA:&str="aniflow.automatic-color-plan/v1";
const DOCUMENT:u64=2_097_152;
const LUT_BYTES:u64=1_048_576;
pub const ASSUMPTION:&str="Global encoded-SDR gray-world candidate; average scene color is assumed neutral. Colored lighting, animation palettes, cuts and intentional grading can invalidate this assumption. No white-reference, perceptual or creative approval is inferred.";
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum Look{Neutral,Warm,Cool,SoftContrast}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema:String,pub source_run_directory:PathBuf,pub artifact_id:String,
    pub tools:AssemblyConfiguration,pub provider_executable:PathBuf,
    pub maximum_samples:u16,pub look:Look,pub gray_world_balance:bool,
}
impl Request{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("automatic color request exceeds64KiB"));}
        let wire:serde_json::Value=crate::provider::decode_json(bytes,"automatic color request")?;
        for pointer in ["","/tools","/tools/ffmpeg","/tools/ffprobe","/tools/delivery_metadata"]{
            if !wire.pointer(pointer).is_some_and(serde_json::Value::is_object){
                return Err(invalid("automatic color request requires closed object records"));
            }
        }
        let value:Self=crate::provider::decode_json(bytes,"automatic color request")?;
        value.validate()?;Ok(value)
    }
    fn validate(&self)->Result<()>{
        self.tools.validate()?;
        if self.schema!=REQUEST_SCHEMA||!(16..=1024).contains(&self.maximum_samples)
            ||self.artifact_id.is_empty()||self.artifact_id.len()>64
            ||self.tools.delivery_metadata.is_none()
            ||self.tools.timeout_milliseconds>120_000 {
            return Err(invalid("automatic color requires an explicit bounded accepted SDR master, metadata and at most120seconds"));
        }
        for p in [&self.source_run_directory,&self.provider_executable,
            &self.tools.ffmpeg.executable,&self.tools.ffprobe.executable]{
            normalized(p)?;
        }Ok(())
    }
}
fn normalized(p:&Path)->Result<()>{
    if !p.is_absolute()||p.components().any(|c|matches!(c,std::path::Component::CurDir|std::path::Component::ParentDir))
        ||p.to_str().is_none_or(|s|s.chars().any(char::is_control)){
        return Err(invalid("normalized absolute UTF8 automatic color path required"));
    }Ok(())
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan{
    pub schema:String,pub plan_sha256:String,pub request:Request,
    pub source:FinalVideoHandoff,pub artifact:FinalVideoArtifact,
    pub tools:[(String,u64);2],pub provider:(String,u64),
    pub stride:u64,pub sample_count:u64,pub maximum_trace_bytes:u64,
    pub maximum_working_bytes:u64,pub source_mutation:bool,pub creative_approval:bool,
}
impl Plan{
    fn validate(&self)->Result<()>{
        self.request.validate()?;
        crate::provider::require_sha256(&self.provider.0,"automatic color provider")?;
        if self.provider.1>134_217_728||self.tools.iter().any(|v|v.1>134_217_728){
            return Err(invalid("automatic color executable byte bound differs"));
        }
        let mut copy=self.clone();copy.plan_sha256.clear();
        let stride=self.artifact.frame_count.div_ceil(u64::from(self.request.maximum_samples));
        if self.schema!=PLAN_SCHEMA||self.plan_sha256!=canonical_sha256(&copy)?
            ||stride==0||self.stride!=stride||self.sample_count!=self.artifact.frame_count.div_ceil(stride)
            ||self.maximum_trace_bytes!=self.sample_count*4096+65_536
            ||self.maximum_working_bytes!=working(&self.artifact,&self.tools,self.maximum_trace_bytes)?
            ||self.source.artifacts.iter().filter(|v|v.artifact_id==self.request.artifact_id).count()!=1
            ||!self.source.artifacts.iter().any(|v|v==&self.artifact&&v.artifact_id==self.request.artifact_id)
            ||self.tools.iter().any(|v|v.1==0)||self.provider.1==0
            ||self.tools[0].0!=self.request.tools.ffmpeg.sha256||self.tools[1].0!=self.request.tools.ffprobe.sha256
            ||self.artifact.frame_rate.numerator()<=0||self.artifact.frame_rate.denominator()==0
            ||self.source.schema!="aniflow.final-video-handoff/v1"
            ||self.source_mutation||self.creative_approval{
            return Err(invalid("automatic color plan identity or fixed sample membership differs"));
        }
        super::intent::check_source_with_tools(&self.artifact,&self.request.tools)?;
        if self.maximum_trace_bytes>self.request.tools.maximum_capture_bytes as u64
            ||self.maximum_working_bytes>self.request.tools.maximum_working_bytes{
            return Err(invalid("automatic color selected capture/working limits are insufficient"));
        }Ok(())
    }
    fn current(&self,token:&CancellationToken)->Result<()>{
        self.validate()?;cancelled(token)?;
        let actual=super::intent::observe_clean_parent(&self.request.source_run_directory,
            &self.request.artifact_id,&self.request.tools,token)?;
        if actual!=(self.source.clone(),self.artifact.clone())
            ||crate::video_assembly::observe_components(&self.request.tools)?!=self.tools
            ||crate::frame_io::identity(&self.request.provider_executable,134_217_728)?!=self.provider{
            return Err(invalid("automatic color accepted source or tool/provider identity changed"));
        }Ok(())
    }
}
fn working(a:&FinalVideoArtifact,tools:&[(String,u64);2],trace:u64)->Result<u64>{
    a.byte_count.checked_add(tools[0].1).and_then(|v|v.checked_add(tools[1].1))
        .and_then(|v|v.checked_add(trace.checked_mul(2)?))
        .and_then(|v|v.checked_add(LUT_BYTES+DOCUMENT*4+2_097_152))
        .ok_or_else(||invalid("automatic color working allowance overflow"))
}
/// Read-only current accepted-parent and file-byte observations; no provider.
pub fn plan(request:&Request,token:&CancellationToken)->Result<Plan>{
    cancelled(token)?;request.validate()?;
    let(source,artifact)=super::intent::observe_clean_parent(&request.source_run_directory,
        &request.artifact_id,&request.tools,token)?;
    let tools=crate::video_assembly::observe_components(&request.tools)?;
    let provider=crate::frame_io::identity(&request.provider_executable,134_217_728)?;
    let stride=artifact.frame_count.div_ceil(u64::from(request.maximum_samples));
    let sample_count=artifact.frame_count.div_ceil(stride);
    let maximum_trace_bytes=sample_count*4096+65_536;
    let maximum_working_bytes=working(&artifact,&tools,maximum_trace_bytes)?;
    let mut value=Plan{schema:PLAN_SCHEMA.into(),plan_sha256:String::new(),request:request.clone(),
        source,artifact,tools,provider,stride,sample_count,maximum_trace_bytes,maximum_working_bytes,
        source_mutation:false,creative_approval:false};
    value.plan_sha256=canonical_sha256(&value)?;value.current(token)?;Ok(value)
}
/// Fixed sampled global analysis. Temporal/audio behavior of a later render
/// stays with ordinary master finishing, never the sampling output.
fn arguments(p:&Plan)->Vec<OsString>{
    let filter=format!("scale=in_range=full:out_range=limited:out_color_matrix=bt709,format=pix_fmts=yuv444p,select=not(mod(n\\,{})),signalstats,metadata=mode=print:file=-",p.stride);
    ["-hide_banner","-nostdin","-loglevel","error","-xerror","-err_detect","explode",
        "-threads","1","-filter_threads","1","-noautorotate","-i","source.mp4",
        "-map","0:v:0","-an","-sn","-dn","-vf",&filter,"-frames:v",&p.sample_count.to_string(),
        "-fps_mode:v","passthrough","-f","null","-"].into_iter().map(OsString::from).collect()
}
