//! Experimental fixed DWT/DCT still-frame lab; never an authorship or video proof.
pub mod clip;
mod detector;
use crate::{CancellationToken,Result};
use crate::destination::{local,invalid,cancelled};
use crate::frame_io::{identity,inspect_png,copy_pinned_with_reserve_guarded};
use crate::cpu_upscale::{RuntimePin,inspect_runtime};
use crate::audio_inspection::{AudioToolPin,AudioInspectionConfiguration,process::{GroupPolicy,run_tool_isolated_with_limits_guarded}};
use crate::provider::{canonical_sha256,require_sha256};
use serde::{Deserialize,Serialize};
use serde_json::{Value,json};
use std::{path::{Path,PathBuf},ffi::OsString,time::Instant,collections::BTreeSet};
const WORKER:&[u8]=include_bytes!("worker.py");
const LICENSE:&[u8]=include_bytes!("../../docs/licenses/invisible-watermark-MIT.txt");
const FRAME_BYTES:u64=16_777_216;
pub const ALGORITHM_REVISION:&str="68d0376d94a4701ed240af0841ec12e00676e325";
pub const ALGORITHM_BLOB:&str="323331d1a14fcab153f274f1d65f8be390ca12ff";
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame{pub id:String,pub file:PathBuf,pub sha256:String,pub byte_count:u64,pub width:u32,pub height:u32}
/// Private operational selection. Token contents are never serialized.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Payload{pub file:PathBuf,pub sha256:String}
/// Intentionally nonserializable/nondebuggable; private payload/deployment input.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema:String,pub python:AudioToolPin,pub runtime:RuntimePin,
    pub frames:Vec<Frame>,pub payload:Payload,pub payload_id:String,
    pub algorithm_license:PathBuf,pub unmanaged_rgb8_declared:bool,
    pub memory_bytes:u64,pub timeout_milliseconds:u64,pub maximum_working_bytes:u64,pub minimum_free_bytes:u64,
}
fn normalized(p:&Path)->bool{p.is_absolute()&&p.to_str().is_some_and(|s|s.len()<=4096&&!s.chars().any(char::is_control))
    &&!p.components().any(|c|matches!(c,std::path::Component::CurDir|std::path::Component::ParentDir))}
fn id(s:&str)->bool{!s.is_empty()&&s.len()<=32&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"_-".contains(&b))}
impl Request{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("watermark lab request exceeds64KiB"));}
        let wire:Value=crate::provider::decode_json(bytes,"private watermark lab request")?;
        for p in ["","/python","/runtime","/payload"]{
            if !wire.pointer(p).is_some_and(Value::is_object){return Err(invalid("watermark lab closed objects required"));}
        }
        let value:Self=crate::provider::decode_json(bytes,"private watermark lab request")?;
        value.validate()?;Ok(value)
    }
    fn validate_common(&self)->Result<()>{
        let v=semver::Version::parse(&self.python.version).map_err(|_|invalid("watermark lab exact Python version"))?;
        require_sha256(&self.python.sha256,"watermark Python")?;require_sha256(&self.runtime.sha256,"watermark sealed prefix")?;
        require_sha256(&self.payload.sha256,"private watermark token")?;
        if !cfg!(unix)
            ||!self.unmanaged_rgb8_declared||!id(&self.payload_id)
            ||v.major!=3||!(10..=12).contains(&v.minor)||!v.pre.is_empty()||!v.build.is_empty()
            ||!self.python.executable.starts_with(&self.runtime.root)
            ||self.runtime.file_count==0||self.runtime.file_count>200_000
            ||self.runtime.byte_count==0||self.runtime.byte_count>68_719_476_736
            ||!(536_870_912..=8_589_934_592).contains(&self.memory_bytes)
            ||!(1..=120_000).contains(&self.timeout_milliseconds)
            ||self.maximum_working_bytes==0||self.maximum_working_bytes>1_073_741_824
            ||self.minimum_free_bytes>1_099_511_627_776
            ||[&self.python.executable,&self.runtime.root,&self.payload.file,&self.algorithm_license].iter().any(|p|!normalized(p)){
            return Err(invalid("watermark lab requires explicit bounded sealed CPython/RGB8 frames/token and finite resources"));
        }
        Ok(())
    }
    fn validate(&self)->Result<()>{
        self.validate_common()?;
        if self.schema!="aniflow.invisible-watermark-frame-request/v1"||!(1..=8).contains(&self.frames.len()){
            return Err(invalid("watermark frame schema or count differs"));
        }
        let mut names=BTreeSet::new();
        for f in &self.frames{
            require_sha256(&f.sha256,"watermark frame")?;
            if !id(&f.id)||f.id.starts_with("source-")||!names.insert(&f.id)||!normalized(&f.file)||f.byte_count==0||f.byte_count>FRAME_BYTES
                ||!(256..=2048).contains(&f.width)||!(256..=2048).contains(&f.height)
                ||f.width%8!=0||f.height%8!=0||u64::from(f.width)*u64::from(f.height)>1_048_576{
                return Err(invalid("watermark lab supports1..8 distinct RGB8 frames up to1M pixels, dimensions divisible by8"));
            }
        }
        Ok(())
    }
}
fn private_payload(request:&Request)->Result<()>{
    #[cfg(unix)]{
        use std::os::unix::fs::MetadataExt;
        let m=std::fs::symlink_metadata(&request.payload.file).map_err(|_|invalid("watermark private token unavailable"))?;
        let parent=request.payload.file.parent().ok_or_else(||invalid("watermark token parent missing"))?;
        crate::frame_io::ensure_canonical_directory(parent)?;
        let d=std::fs::symlink_metadata(parent).map_err(|_|invalid("watermark token parent unavailable"))?;
        let uid=nix::unistd::geteuid().as_raw();
        if !m.is_file()||m.file_type().is_symlink()||m.nlink()!=1||m.uid()!=uid||m.mode()&0o077!=0
            ||d.uid()!=uid||d.mode()&0o077!=0{return Err(invalid("watermark token needs owner-only current-user file/private directory"));}
    }
    if identity(&request.payload.file,32)?!=(request.payload.sha256.clone(),32){
        return Err(invalid("watermark token must be exactly32 pinned bytes"));
    }Ok(())
}
fn job(request:&Request)->Value{
    json!({"runtime":request.runtime,"python_version":request.python.version,
        "payload":{"file":request.payload.file,"sha256":request.payload.sha256},"payload_id":request.payload_id,
        "memory_bytes":request.memory_bytes,"frames":request.frames.iter().enumerate().map(|(i,f)|
            json!({"id":f.id,"path":format!("source-{i:02}.png"),"sha256":f.sha256,"width":f.width,"height":f.height})).collect::<Vec<_>>()})
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan{
    pub schema:String,pub plan_sha256:String,pub frames:Vec<Frame>,pub runtime:RuntimePin,
    pub python:AudioToolPin,pub payload_id:String,pub private_job_sha256:String,
    pub worker_sha256:String,pub algorithm_git_blob:String,pub algorithm_reference_revision:String,
    pub memory_bytes:u64,pub timeout_milliseconds:u64,pub required_working_bytes:u64,
    pub source_mutation:bool,pub video_audio_timing_examined:bool,pub production_qualified:bool,
}
impl Plan{
    fn validate(&self)->Result<()>{
        let mut copy=self.clone();copy.plan_sha256.clear();
        let mut names=BTreeSet::new();let mut source_bytes=0_u64;
        for f in &self.frames{
            require_sha256(&f.sha256,"watermark retained source")?;
            if !id(&f.id)||f.id.starts_with("source-")||!names.insert(&f.id)||!normalized(&f.file)
                ||f.byte_count==0||f.byte_count>FRAME_BYTES||!(256..=2048).contains(&f.width)
                ||!(256..=2048).contains(&f.height)||f.width%8!=0||f.height%8!=0
                ||u64::from(f.width)*u64::from(f.height)>1_048_576{
                return Err(invalid("watermark retained frame bounds differ"));
            }
            source_bytes=source_bytes.checked_add(f.byte_count).ok_or_else(||invalid("watermark retained source overflow"))?;
        }
        let expected=source_bytes.checked_add(self.frames.len()as u64*FRAME_BYTES*4+16_777_216)
            .ok_or_else(||invalid("watermark retained allowance overflow"))?;
        require_sha256(&self.python.sha256,"watermark retained Python")?;
        require_sha256(&self.runtime.sha256,"watermark retained runtime")?;
        require_sha256(&self.private_job_sha256,"watermark retained job")?;
        let site=Path::new(&self.runtime.site_packages);
        let version=semver::Version::parse(&self.python.version).map_err(|_|invalid("retained Python version"))?;
        if self.schema!="aniflow.invisible-watermark-frame-plan/v1"||self.plan_sha256!=canonical_sha256(&copy)?
            ||!(1..=8).contains(&self.frames.len())||!id(&self.payload_id)
            ||self.worker_sha256!=local::hash(WORKER)||self.algorithm_git_blob!=ALGORITHM_BLOB
            ||self.algorithm_reference_revision!=ALGORITHM_REVISION||self.required_working_bytes!=expected
            ||expected>1_073_741_824||!(536_870_912..=8_589_934_592).contains(&self.memory_bytes)
            ||!(1..=120_000).contains(&self.timeout_milliseconds)
            ||version.major!=3||!(10..=12).contains(&version.minor)||!version.pre.is_empty()||!version.build.is_empty()
            ||!normalized(&self.python.executable)||!normalized(&self.runtime.root)
            ||!self.python.executable.starts_with(&self.runtime.root)
            ||self.runtime.file_count==0||self.runtime.file_count>200_000
            ||self.runtime.byte_count==0||self.runtime.byte_count>68_719_476_736
            ||site.is_absolute()||site.components().any(|c|!matches!(c,std::path::Component::Normal(_)))
            ||!self.runtime.site_packages.ends_with("/site-packages")
            ||self.source_mutation||self.video_audio_timing_examined||self.production_qualified{
            return Err(invalid("watermark retained plan identity/resource/method differs"));
        }Ok(())
    }
}
pub fn read_request_bytes(path:&Path)->Result<Vec<u8>>{local::read_bytes_bounded(path,65_536)}
pub fn plan(request:&Request,token:&CancellationToken)->Result<Plan>{
    request.validate()?;cancelled(token)?;private_payload(request)?;
    let observed=inspect_runtime(&request.runtime.root,request.runtime.site_packages.clone(),token)?;
    if observed!=request.runtime{return Err(invalid("watermark selected sealed Python prefix changed"));}
    if identity(&request.python.executable,134_217_728)?.0!=request.python.sha256{
        return Err(invalid("watermark Python executable changed"));
    }
    if local::read_bytes_bounded(&request.algorithm_license,16_384)?!=LICENSE{
        return Err(invalid("selected algorithm license differs from the reviewed MIT notice"));
    }
    let mut total=0_u64;
    for f in &request.frames{
        cancelled(token)?;
        if inspect_png(&f.file,f.width,f.height,FRAME_BYTES)?!=(f.sha256.clone(),f.byte_count){
            return Err(invalid("watermark exact original frame changed"));
        }
        total=total.checked_add(f.byte_count).ok_or_else(||invalid("watermark input allowance overflow"))?;
    }
    let required=total.checked_add(request.frames.len()as u64*FRAME_BYTES*4+16_777_216)
        .ok_or_else(||invalid("watermark working allowance overflow"))?;
    if required>request.maximum_working_bytes{return Err(invalid("watermark source/candidate/capture allowance exceeds selected work bound"));}
    let mut value=Plan{schema:"aniflow.invisible-watermark-frame-plan/v1".into(),plan_sha256:String::new(),
        frames:request.frames.clone(),runtime:request.runtime.clone(),python:request.python.clone(),payload_id:request.payload_id.clone(),
        private_job_sha256:local::hash(&local::bytes(&job(request))?),worker_sha256:local::hash(WORKER),
        algorithm_git_blob:ALGORITHM_BLOB.into(),algorithm_reference_revision:ALGORITHM_REVISION.into(),
        memory_bytes:request.memory_bytes,timeout_milliseconds:request.timeout_milliseconds,required_working_bytes:required,
        source_mutation:false,video_audio_timing_examined:false,production_qualified:false};
    value.plan_sha256=canonical_sha256(&value)?;value.validate()?;cancelled(token)?;Ok(value)
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin{pub directory:PathBuf,pub receipt_sha256:String}
impl Pin{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("watermark lab pin limit"));}
        let wire:Value=crate::provider::decode_json(bytes,"watermark lab pin")?;
        if !wire.is_object(){return Err(invalid("watermark lab pin object required"));}
        let v:Self=crate::provider::decode_json(bytes,"watermark lab pin")?;
        if !normalized(&v.directory){return Err(invalid("watermark lab absolute root required"));}
        require_sha256(&v.receipt_sha256,"watermark lab receipt")?;Ok(v)
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Member{path:PathBuf,sha256:String,byte_count:u64}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt{schema:String,plan_sha256:String,files:Vec<Member>}
fn keys(v:&Value,expected:&[&str])->Result<()>{
    let map=v.as_object().ok_or_else(||invalid("watermark native result object required"))?;
    if map.keys().map(String::as_str).collect::<BTreeSet<_>>()!=expected.iter().copied().collect(){
        return Err(invalid("watermark native result membership differs"));
    }Ok(())
}
fn detection(v:&Value)->Result<()>{
    keys(v,&["bit_errors","bit_count","exact_match"])?;
    let errors=v["bit_errors"].as_u64().filter(|v|*v<=256).ok_or_else(||invalid("watermark detector bit limit"))?;
    if v["bit_count"]!=256||v["exact_match"].as_bool()!=Some(errors==0){return Err(invalid("watermark exact-match detector contract"));}
    Ok(())
}
fn validate_native(p:&Plan,root:&Path,v:&Value)->Result<()>{
    keys(v,&["schema","algorithm_git_blob","method","algorithm_key","payload_id","model","dependencies",
        "frames","geometry_preserved","video_audio_timing_examined","perceptual_approval","native_qualified","authorship_proven","publication_authority"])?;
    if v["schema"]!="aniflow.invisible-watermark-frame-native/v1"||v["algorithm_git_blob"]!=ALGORITHM_BLOB
        ||v["method"]!="dwt_dct_u_scale36_block4_payload256_exact"||v["algorithm_key"]!="none_unkeyed_signal"
        ||v["payload_id"]!=p.payload_id||v["model"]!="none"||v["geometry_preserved"]!=true
        ||["video_audio_timing_examined","perceptual_approval","native_qualified","authorship_proven","publication_authority"].iter().any(|k|v[*k]!=false){
        return Err(invalid("watermark native method/authority differs"));
    }
    keys(&v["dependencies"],&["numpy","opencv","pywavelets"])?;
    if v["dependencies"].as_object().ok_or_else(||invalid("watermark dependency versions missing"))?.values()
        .any(|v|v.as_str().is_none_or(|s|s.is_empty()||s.len()>128||s.chars().any(char::is_control))){
        return Err(invalid("watermark dependency identities invalid"));
    }
    let frames=v["frames"].as_array().filter(|a|a.len()==p.frames.len()).ok_or_else(||invalid("watermark native frame membership differs"))?;
    for (actual,expected) in frames.iter().zip(&p.frames){
        keys(actual,&["id","input_sha256","output","width","height","unmarked_control","candidate","wrong_token",
            "jpeg_quality_85","crop_8_pixels_each_edge","resize_three_quarters","rgb_mse","rgb_psnr_db"])?;
        keys(&actual["output"],&["path","sha256","byte_count"])?;
        let name=format!("candidate-{}.png",expected.id);
        if actual["id"]!=expected.id||actual["input_sha256"]!=expected.sha256
            ||actual["width"].as_u64()!=Some(u64::from(expected.width))||actual["height"].as_u64()!=Some(u64::from(expected.height))
            ||actual["output"]["path"]!=name{return Err(invalid("watermark native source/geometry/output differs"));}
        let observed=inspect_png(&root.join("work").join(&name),expected.width,expected.height,FRAME_BYTES)?;
        if actual["output"]["sha256"]!=observed.0||actual["output"]["byte_count"].as_u64()!=Some(observed.1){
            return Err(invalid("watermark output current bytes differ"));
        }
        for field in ["unmarked_control","candidate","wrong_token"]{detection(&actual[field])?;}
        for(field,name,width,height,png)in [
            ("jpeg_quality_85",format!("jpeg85-{}.jpg",expected.id),expected.width,expected.height,false),
            ("crop_8_pixels_each_edge",format!("crop8-{}.png",expected.id),expected.width-16,expected.height-16,true),
            ("resize_three_quarters",format!("resize75-{}.png",expected.id),expected.width*3/4,expected.height*3/4,true)]{
            let control=&actual[field];keys(control,&["detection","file"])?;detection(&control["detection"])?;
            keys(&control["file"],&["path","sha256","byte_count"])?;
            let path=root.join("work").join(&name);
            let observed=if png{inspect_png(&path,width,height,FRAME_BYTES)?}else{identity(&path,FRAME_BYTES)?};
            if control["file"]["path"]!=name||control["file"]["sha256"]!=observed.0
                ||control["file"]["byte_count"].as_u64()!=Some(observed.1){return Err(invalid("watermark retained transform artifact differs"));}
        }
        if actual["rgb_mse"].as_f64().is_none_or(|f|!f.is_finite()||!(0.0..=65025.0).contains(&f))
            ||(!actual["rgb_psnr_db"].is_null()&&actual["rgb_psnr_db"].as_f64().is_none_or(|f|!f.is_finite()||f<0.0)){
            return Err(invalid("watermark finite pixel metric required"));
        }
    }
    Ok(())
}
fn membership(p:&Plan)->Vec<String>{
    let mut names=vec!["worker.py".into(),"private-job.json".into()];
    for (i,f) in p.frames.iter().enumerate(){names.push(format!("source-{i:02}.png"));
        for name in [format!("candidate-{}.png",f.id),format!("jpeg85-{}.jpg",f.id),format!("crop8-{}.png",f.id),format!("resize75-{}.png",f.id)]{names.push(name);}}
    names
}
pub fn run(request:&Request,root:&Path,token:&CancellationToken)->Result<Pin>{
    let started=Instant::now();let selected=plan(request,token)?;
    if !normalized(root){return Err(invalid("watermark normalized absolute output required"));}
    local::parent(root)?;
    for input in [&request.runtime.root,&request.python.executable,&request.payload.file,&request.algorithm_license]
        .into_iter().chain(request.frames.iter().map(|f|&f.file)){
        if root.starts_with(input)||input.starts_with(root){return Err(invalid("watermark output overlaps selected original/runtime/token"));}
    }
    crate::video_assembly::require_storage(root.parent().ok_or_else(||invalid("watermark output parent"))?,
        selected.required_working_bytes,request.minimum_free_bytes)?;
    local::directory(root)?;local::directory(&root.join("work"))?;
    let work=root.join("work");
    let storage=crate::cache_v3::storage_guard::StorageGuard::new(root,request.minimum_free_bytes)?;
    let guard=||{cancelled(token)?;if started.elapsed().as_millis()>=u128::from(request.timeout_milliseconds){
        return Err(invalid("watermark lab shared deadline exhausted; retain partial output"));}storage.check()};
    local::write(&root.join("plan.json"),&local::bytes(&selected)?)?;
    local::write(&work.join("worker.py"),WORKER)?;
    local::write(&work.join("private-job.json"),&local::bytes(&job(request))?)?;
    for (i,f) in request.frames.iter().enumerate(){
        copy_pinned_with_reserve_guarded(&f.file,&work.join(format!("source-{i:02}.png")),
            &(f.sha256.clone(),f.byte_count),FRAME_BYTES,token,request.minimum_free_bytes,&guard)?;
    }
    guard()?;private_payload(request)?;
    let remaining=request.timeout_milliseconds.checked_sub(u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX))
        .filter(|v|*v>0).ok_or_else(||invalid("watermark remaining deadline exhausted"))?;
    let config=AudioInspectionConfiguration{schema:crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg:request.python.clone(),ffprobe:request.python.clone(),tool_timeout_milliseconds:request.timeout_milliseconds,maximum_tool_output_bytes:65536};
    let output=run_tool_isolated_with_limits_guarded(&request.python,"watermark-frame-lab",
        &["-I".into(),"-S".into(),"-B".into(),OsString::from("worker.py")],&config,token,GroupPolicy::Own,Some(&work),remaining,65536,&guard)
        .map_err(|e|e.map_tool(|_|invalid("watermark lab failed; retain partial work; private diagnostics withheld")))?;
    if !output.stderr.is_empty(){return Err(invalid("watermark lab native diagnostics; result unaccepted"));}
    let native:Value=crate::provider::decode_json(&output.stdout,"watermark native frame result")?;
    validate_native(&selected,root,&native)?;
    guard()?;
    if plan(request,token)?!=selected{return Err(invalid("watermark original/runtime/payload selection changed before receipt"));}
    guard()?;
    local::write(&root.join("native.json"),&output.stdout)?;
    let names=membership(&selected);let refs=names.iter().map(String::as_str).collect::<Vec<_>>();
    local::entries(&work,&refs,&[],false)?;
    let mut paths=vec![root.join("plan.json"),root.join("native.json")];
    paths.extend(names.iter().map(|name|work.join(name)));
    let mut files=Vec::new();
    for path in paths{guard()?;let(sha256,byte_count)=identity(&path,FRAME_BYTES)?;files.push(Member{path,sha256,byte_count});}
    let receipt=Receipt{schema:"aniflow.invisible-watermark-frame-receipt/v1".into(),plan_sha256:selected.plan_sha256,files};
    let bytes=local::bytes(&receipt)?;guard()?;local::write(&root.join("receipt.json"),&bytes)?;
    Ok(Pin{directory:root.into(),receipt_sha256:local::hash(&bytes)})
}
#[derive(Debug,Clone,Serialize)]
pub struct Inspection{pub schema:String,pub plan:Plan,pub native:Value,pub scope:String,
    pub production_qualified:bool,pub publication_authority:bool}
pub fn inspect(pin:&Pin,token:&CancellationToken)->Result<Inspection>{
    if !normalized(&pin.directory){return Err(invalid("watermark lab absolute retained root required"));}
    require_sha256(&pin.receipt_sha256,"watermark receipt")?;cancelled(token)?;
    let root=&pin.directory;
    local::entries(root,&["plan.json","native.json","receipt.json"],&["work"],false)?;
    let raw=local::read_bytes_bounded(&root.join("receipt.json"),2_097_152)?;
    if local::hash(&raw)!=pin.receipt_sha256{return Err(invalid("watermark retained receipt changed"));}
    let receipt:Receipt=crate::provider::decode_json(&raw,"watermark receipt")?;
    let plan:Plan=local::read(&root.join("plan.json"))?;
    plan.validate()?;
    if receipt.schema!="aniflow.invisible-watermark-frame-receipt/v1"||receipt.plan_sha256!=plan.plan_sha256{
        return Err(invalid("watermark retained receipt/plan differs"));
    }
    let names=membership(&plan);let refs=names.iter().map(String::as_str).collect::<Vec<_>>();
    local::entries(&root.join("work"),&refs,&[],false)?;
    let mut expected=vec![root.join("plan.json"),root.join("native.json")];
    expected.extend(names.iter().map(|n|root.join("work").join(n)));
    if receipt.files.len()!=expected.len(){return Err(invalid("watermark retained exact inventory differs"));}
    for(file,expected)in receipt.files.iter().zip(expected){
        cancelled(token)?;
        if file.path!=expected||identity(&file.path,FRAME_BYTES)?!=(file.sha256.clone(),file.byte_count){
            return Err(invalid("watermark retained dependency changed"));
        }
    }
    if local::hash(&local::read_bytes_bounded(&root.join("work/private-job.json"),65_536)?)!=plan.private_job_sha256
        ||local::read_bytes_bounded(&root.join("work/worker.py"),65_536)?!=WORKER{
        return Err(invalid("watermark private selection or helper changed"));
    }
    let native:Value=local::read(&root.join("native.json"))?;validate_native(&plan,root,&native)?;
    for(i,f)in plan.frames.iter().enumerate(){
        if inspect_png(&root.join("work").join(format!("source-{i:02}.png")),f.width,f.height,FRAME_BYTES)?!=(f.sha256.clone(),f.byte_count){
            return Err(invalid("watermark unmarked control snapshot changed"));
        }
    }
    cancelled(token)?;
    if local::read_bytes_bounded(&root.join("receipt.json"),2_097_152)?!=raw{return Err(invalid("watermark receipt changed during inspection"));}
    Ok(Inspection{schema:"aniflow.invisible-watermark-frame-inspection/v1".into(),plan,native,
        scope:"private experimental retained frame relationships and declared native metrics only; no fresh detection, whole-video/audio/timing, identity, quality or production approval".into(),
        production_qualified:false,publication_authority:false})
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn detector_exact_match_cannot_hide_bit_errors_or_claim_authorship(){
        detection(&json!({"bit_errors":0,"bit_count":256,"exact_match":true})).unwrap();
        assert!(detection(&json!({"bit_errors":1,"bit_count":256,"exact_match":true})).is_err());
        assert!(detection(&json!({"bit_errors":257,"bit_count":256,"exact_match":false})).is_err());
        assert!(detection(&json!({"bit_errors":0,"bit_count":256,"exact_match":true,"authorship":true})).is_err());
    }
    #[test]
    fn source_and_candidate_ids_cannot_escape_the_private_workspace(){
        for value in ["../outside","name.png","/absolute","control/path",""]{assert!(!id(value));}
        assert!(id("synthetic_frame_01"));
        assert!(Request::from_json_slice(br#"[]"#).is_err());
        assert!(Pin::from_json_slice(br#"[]"#).is_err());
    }
}

#[cfg(test)]
mod retained_bounds_tests{
    use super::*;
    pub(super) fn synthetic_plan()->Plan{
        let mut p=Plan{schema:"aniflow.invisible-watermark-frame-plan/v1".into(),plan_sha256:String::new(),
            frames:vec![Frame{id:"synthetic".into(),file:"/private/synthetic.png".into(),sha256:"a".repeat(64),
                byte_count:1,width:256,height:256}],
            runtime:RuntimePin{root:"/runtime".into(),sha256:"b".repeat(64),byte_count:1,file_count:1,site_packages:"lib/python3.12/site-packages".into()},
            python:AudioToolPin{executable:"/runtime/bin/python3".into(),version:"3.12.0".into(),sha256:"c".repeat(64)},
            payload_id:"synthetic".into(),private_job_sha256:"d".repeat(64),worker_sha256:local::hash(WORKER),
            algorithm_git_blob:ALGORITHM_BLOB.into(),algorithm_reference_revision:ALGORITHM_REVISION.into(),
            memory_bytes:1_073_741_824,timeout_milliseconds:60000,required_working_bytes:1+FRAME_BYTES*4+16_777_216,
            source_mutation:false,video_audio_timing_examined:false,production_qualified:false};
        p.plan_sha256=canonical_sha256(&p).unwrap();p
    }
    fn resign(p:&mut Plan){p.plan_sha256.clear();p.plan_sha256=canonical_sha256(p).unwrap();}
    #[test]
    fn self_consistent_retained_plan_still_cannot_underflow_geometry_or_escape_roles(){
        let mut p=synthetic_plan();p.validate().unwrap();
        p.frames[0].width=0;resign(&mut p);assert!(p.validate().is_err());
        let mut p=synthetic_plan();p.frames[0].id="../outside".into();resign(&mut p);assert!(p.validate().is_err());
        let mut p=synthetic_plan();p.required_working_bytes=1;resign(&mut p);assert!(p.validate().is_err());
    }
}
