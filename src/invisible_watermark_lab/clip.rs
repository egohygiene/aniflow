//! Explicit bounded full-clip experiment, separate from production delivery.
mod evidence;
mod runtime;
pub use runtime::{run,inspect,Inspection};
use super::*;
use crate::final_video::{FinalVideoArtifact,FinalVideoHandoff};
use crate::video_assembly::{AssemblyConfiguration,media::watermark_lab as media};
use crate::destination::video::VideoExportMedia;
use evidence::{Report,Receipt,Detection};
const RECORD_BYTES:u64=8_388_608;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Algorithm{
    pub python:AudioToolPin,pub runtime:RuntimePin,pub payload:Payload,pub payload_id:String,
    pub algorithm_license:PathBuf,pub memory_bytes:u64,
}
/// Private operational selection; deliberately neither Debug nor Serialize.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema:String,pub source_run_directory:PathBuf,pub artifact_id:String,pub tools:AssemblyConfiguration,
    pub algorithm:Algorithm,pub timeout_milliseconds:u64,pub maximum_working_bytes:u64,pub minimum_free_bytes:u64,
}
fn settings(tools:&AssemblyConfiguration,maximum:u64,reserve:u64)->Result<()>{
    tools.validate()?;
    if tools.maximum_source_bytes>1_073_741_824||tools.maximum_output_bytes>1_073_741_824
        ||tools.maximum_frame_bytes>FRAME_BYTES||tools.maximum_pixels>1_048_576
        ||tools.maximum_capture_bytes>16_777_216||tools.timeout_milliseconds>120_000
        ||tools.maximum_working_bytes!=maximum||tools.minimum_free_bytes!=reserve||tools.delivery_metadata.is_none()
        ||[&tools.ffmpeg.executable,&tools.ffprobe.executable].iter().any(|p|!normalized(p)){
        return Err(invalid("clip lab requires explicit metadata and matching finite pinned native resource bounds"));
    }Ok(())
}
impl Request{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("clip lab request exceeds64KiB"));}
        let wire:Value=crate::provider::decode_json(bytes,"private clip lab request")?;
        for p in ["","/tools","/tools/ffmpeg","/tools/ffprobe","/tools/delivery_metadata",
            "/algorithm","/algorithm/python","/algorithm/runtime","/algorithm/payload"]{
            if !wire.pointer(p).is_some_and(Value::is_object){return Err(invalid("clip lab requires closed object records"));}
        }
        let value:Self=crate::provider::decode_json(bytes,"private clip lab request")?;value.validate()?;Ok(value)
    }
    fn frame_request(&self,frames:Vec<Frame>,timeout:u64)->super::Request{
        super::Request{schema:"aniflow.invisible-watermark-frame-request/v1".into(),
            python:self.algorithm.python.clone(),runtime:self.algorithm.runtime.clone(),frames,
            payload:Payload{file:self.algorithm.payload.file.clone(),sha256:self.algorithm.payload.sha256.clone()},
            payload_id:self.algorithm.payload_id.clone(),algorithm_license:self.algorithm.algorithm_license.clone(),
            unmanaged_rgb8_declared:true,memory_bytes:self.algorithm.memory_bytes,timeout_milliseconds:timeout.min(120_000),
            maximum_working_bytes:1_073_741_824,minimum_free_bytes:self.minimum_free_bytes}
    }
    fn validate(&self)->Result<()>{
        settings(&self.tools,self.maximum_working_bytes,self.minimum_free_bytes)?;
        self.frame_request(Vec::new(),self.timeout_milliseconds).validate_common()?;
        if self.schema!="aniflow.invisible-watermark-clip-request/v1"||!normalized(&self.source_run_directory)
            ||!id(&self.artifact_id)||!(1..=600_000).contains(&self.timeout_milliseconds)
            ||!(67_108_864..=34_359_738_368).contains(&self.maximum_working_bytes)
            ||self.minimum_free_bytes>1_099_511_627_776{
            return Err(invalid("clip lab requires explicit bounded private clean-source selection"));
        }Ok(())
    }
    fn verify_algorithm(&self,token:&CancellationToken)->Result<()>{
        let selected=self.frame_request(Vec::new(),self.timeout_milliseconds);
        selected.validate_common()?;private_payload(&selected)?;cancelled(token)?;
        if inspect_runtime(&selected.runtime.root,selected.runtime.site_packages.clone(),token)?!=selected.runtime
            ||identity(&selected.python.executable,134_217_728)?.0!=selected.python.sha256
            ||local::read_bytes_bounded(&selected.algorithm_license,16_384)?!=LICENSE{
            return Err(invalid("clip lab sealed runtime, Python or selected MIT helper notice changed"));
        }Ok(())
    }
    fn private_selection_sha256(&self)->Result<String>{
        canonical_sha256(&json!({"source_run_directory":self.source_run_directory,"artifact_id":self.artifact_id,
            "tools":self.tools,"python":self.algorithm.python,"runtime":self.algorithm.runtime,
            "payload":{"file":self.algorithm.payload.file,"sha256":self.algorithm.payload.sha256},
            "payload_id":self.algorithm.payload_id,"algorithm_license":self.algorithm.algorithm_license,
            "memory_bytes":self.algorithm.memory_bytes,"timeout_milliseconds":self.timeout_milliseconds,
            "maximum_working_bytes":self.maximum_working_bytes,"minimum_free_bytes":self.minimum_free_bytes}))
    }
}
fn bounded_source(a:&FinalVideoArtifact)->Result<()>{
    if a.frame_count==0||a.frame_count>64||a.video_interval.start!=crate::temporal::RationalTime::ZERO
        ||a.video_duration>crate::temporal::RationalTime::new(5,1).map_err(|_|invalid("clip duration bound"))?
        ||a.video_duration!=a.video_interval.duration().map_err(|_|invalid("clip interval invalid"))?
        ||a.video_duration!=a.frame_rate.reciprocal().and_then(|p|p.checked_mul(a.frame_count))
            .map_err(|_|invalid("clip exact CFR extent invalid"))?
        ||!(256..=2048).contains(&a.width)||!(256..=2048).contains(&a.height)
        ||a.width%8!=0||a.height%8!=0||u64::from(a.width)*u64::from(a.height)>1_048_576{
        return Err(invalid("select an accepted complete clean clip:1..64 frames, <=5seconds, <=1M RGB8 pixels/divisible by8"));
    }Ok(())
}
fn allowance(a:&FinalVideoArtifact,tools:&AssemblyConfiguration)->Result<u64>{
    a.frame_count.checked_mul(FRAME_BYTES).and_then(|v|v.checked_mul(18))
        .and_then(|v|v.checked_add(a.byte_count))
        .and_then(|v|v.checked_add(tools.maximum_output_bytes.checked_mul(2)?))
        .and_then(|v|v.checked_add(67_108_864)).ok_or_else(||invalid("clip storage allowance overflow"))
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan{
    pub schema:String,pub plan_sha256:String,pub source_run_directory:PathBuf,pub artifact_id:String,
    pub source:FinalVideoHandoff,pub artifact:FinalVideoArtifact,pub tools:AssemblyConfiguration,
    pub runtime:RuntimePin,pub python:AudioToolPin,pub payload_id:String,pub private_selection_sha256:String,
    pub payload_selection_sha256:String,pub worker_sha256:String,pub detector_sha256:String,
    pub required_working_bytes:u64,pub maximum_working_bytes:u64,pub timeout_milliseconds:u64,
    pub minimum_free_bytes:u64,pub memory_bytes:u64,
    pub production_qualified:bool,pub perceptual_approval:bool,pub authorship_proven:bool,
}
impl Plan{
    fn validate(&self)->Result<()>{
        bounded_source(&self.artifact)?;settings(&self.tools,self.maximum_working_bytes,self.minimum_free_bytes)?;
        crate::master_finishing::check_source_with_tools(&self.artifact,&self.tools)?;
        require_sha256(&self.private_selection_sha256,"clip private selection")?;
        require_sha256(&self.payload_selection_sha256,"clip token selection")?;
        let mut copy=self.clone();copy.plan_sha256.clear();
        let matches=self.source.artifacts.iter().filter(|a|a.artifact_id==self.artifact_id).collect::<Vec<_>>();
        if self.schema!="aniflow.invisible-watermark-clip-plan/v1"||self.plan_sha256!=canonical_sha256(&copy)?
            ||!normalized(&self.source_run_directory)||!id(&self.artifact_id)||matches.len()!=1||matches[0]!=&self.artifact
            ||self.required_working_bytes!=allowance(&self.artifact,&self.tools)?||self.required_working_bytes>self.maximum_working_bytes
            ||!(67_108_864..=34_359_738_368).contains(&self.maximum_working_bytes)
            ||!(1..=600_000).contains(&self.timeout_milliseconds)||self.minimum_free_bytes>1_099_511_627_776
            ||!(536_870_912..=8_589_934_592).contains(&self.memory_bytes)||!id(&self.payload_id)
            ||self.worker_sha256!=local::hash(WORKER)||self.detector_sha256!=local::hash(super::detector::DETECTOR)
            ||self.production_qualified||self.perceptual_approval||self.authorship_proven{
            return Err(invalid("retained clip plan/source/resources/helper/authority differs"));
        }Ok(())
    }
}
pub fn plan(request:&Request,token:&CancellationToken)->Result<Plan>{
    request.validate()?;cancelled(token)?;request.verify_algorithm(token)?;
    let(source,artifact)=crate::master_finishing::observe_clean_parent(&request.source_run_directory,
        &request.artifact_id,&request.tools,token)?;
    bounded_source(&artifact)?;let required_working_bytes=allowance(&artifact,&request.tools)?;
    if required_working_bytes>request.maximum_working_bytes{return Err(invalid("clip conservative storage admission exceeds selected bound"));}
    let mut plan=Plan{schema:"aniflow.invisible-watermark-clip-plan/v1".into(),plan_sha256:String::new(),
        source_run_directory:request.source_run_directory.clone(),artifact_id:request.artifact_id.clone(),source,artifact,
        tools:request.tools.clone(),runtime:request.algorithm.runtime.clone(),python:request.algorithm.python.clone(),
        payload_id:request.algorithm.payload_id.clone(),private_selection_sha256:request.private_selection_sha256()?,
        payload_selection_sha256:canonical_sha256(&json!({"file":request.algorithm.payload.file,"sha256":request.algorithm.payload.sha256}))?,
        worker_sha256:local::hash(WORKER),detector_sha256:local::hash(super::detector::DETECTOR),
        required_working_bytes,maximum_working_bytes:request.maximum_working_bytes,timeout_milliseconds:request.timeout_milliseconds,
        minimum_free_bytes:request.minimum_free_bytes,memory_bytes:request.algorithm.memory_bytes,
        production_qualified:false,perceptual_approval:false,authorship_proven:false};
    plan.plan_sha256=canonical_sha256(&plan)?;plan.validate()?;cancelled(token)?;Ok(plan)
}
#[cfg(test)]
mod tests{
    use super::*;
    fn artifact()->FinalVideoArtifact{
        let mut a=crate::master_finishing::temporal::tests::operation(false).intent.payload.artifact;
        a.width=256;a.height=256;a.frame_count=30;a.frame_rate=crate::temporal::RationalTime::new(30,1).unwrap();
        a.video_interval.start=crate::temporal::RationalTime::ZERO;
        a.video_duration=crate::temporal::RationalTime::new(1,1).unwrap();a.video_interval.end=a.video_duration;a
    }
    #[test]
    fn complete_clip_admission_refuses_long_or_partial_or_oversized_inputs(){
        let mut a=artifact();bounded_source(&a).unwrap();a.frame_count=65;assert!(bounded_source(&a).is_err());
        let mut a=artifact();a.video_duration=crate::temporal::RationalTime::new(6,1).unwrap();
        a.video_interval.end=a.video_duration;assert!(bounded_source(&a).is_err());
        let mut a=artifact();a.video_interval.start=crate::temporal::RationalTime::new(1,30).unwrap();assert!(bounded_source(&a).is_err());
        let mut a=artifact();a.width=2048;a.height=1024;assert!(bounded_source(&a).is_err());
    }
    #[test]
    fn private_request_refuses_inline_token_and_mismatched_resource_envelopes(){
        let bytes=include_bytes!("../../docs/contracts/examples/invisible-watermark-clip-request-v1.example.json");
        Request::from_json_slice(bytes).unwrap();
        let mut v:Value=serde_json::from_slice(bytes).unwrap();v["algorithm"]["payload"]["value"]=json!("private");
        assert!(Request::from_json_slice(&serde_json::to_vec(&v).unwrap()).is_err());
        let mut v:Value=serde_json::from_slice(bytes).unwrap();v["tools"]["maximum_working_bytes"]=json!(1_048_576);
        assert!(Request::from_json_slice(&serde_json::to_vec(&v).unwrap()).is_err());
        let mut v:Value=serde_json::from_slice(bytes).unwrap();v["tools"]["timeout_milliseconds"]=json!(21_600_000);
        assert!(Request::from_json_slice(&serde_json::to_vec(&v).unwrap()).is_err());
    }
}
