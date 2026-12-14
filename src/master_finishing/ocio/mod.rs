//! Explicit native OCIO2.3.2 -> ordinary pinned SDR CUBE preparation.
//! No rendering, automatic defaults, external resources or creative authority.
mod admission;
use super::{invalid,cancelled,lut};
use crate::{CancellationToken,Result};
use crate::destination::local;
use crate::frame_io::{identity,copy_pinned_with_reserve_guarded};
use crate::audio_inspection::{AudioToolPin,AudioInspectionConfiguration,process::{GroupPolicy,run_tool_isolated_with_limits_guarded}};
use crate::provider::{canonical_sha256,require_sha256};
use serde::{Serialize,Deserialize};
use std::{path::{Path,PathBuf},ffi::OsString,time::Instant};

const CONFIG_BYTES:u64=65_536;
const TOOL_BYTES:u64=134_217_728;
const CUBE_BYTES:u64=1_048_576;
pub const UPSTREAM_REVISION:&str="fa521922c96644c375e82ef76a9712229761999c";
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilePin{pub file:PathBuf,pub sha256:String,pub byte_count:u64}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema:String,pub ociobakelut:AudioToolPin,pub configuration:FilePin,
    pub input_space:String,pub output_space:String,pub unit_sdr_boundary_declared:bool,
    pub timeout_milliseconds:u64,pub maximum_working_bytes:u64,pub minimum_free_bytes:u64,
}
fn normalized(p:&Path)->Result<()>{
    if !p.is_absolute()||p.to_str().is_none_or(|s|s.len()>4096||s.chars().any(char::is_control))
        ||p.components().any(|c|matches!(c,std::path::Component::CurDir|std::path::Component::ParentDir)){
        return Err(invalid("OCIO normalized absolute UTF8 path required"));
    }Ok(())
}
fn name(s:&str)->bool{s.as_bytes().first().is_some_and(|b|b.is_ascii_alphanumeric()||*b==b'_')&&s.len()<=128&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b"._- ".contains(&b))}
impl Request{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("OCIO bake request exceeds64KiB"));}
        let wire:serde_json::Value=crate::provider::decode_json(bytes,"OCIO bake request")?;
        for p in ["","/ociobakelut","/configuration"]{
            if !wire.pointer(p).is_some_and(serde_json::Value::is_object){return Err(invalid("OCIO closed object records required"));}
        }
        let value:Self=crate::provider::decode_json(bytes,"OCIO bake request")?;
        value.validate()?;Ok(value)
    }
    fn validate(&self)->Result<()>{
        normalized(&self.ociobakelut.executable)?;normalized(&self.configuration.file)?;
        require_sha256(&self.ociobakelut.sha256,"OCIO tool")?;
        require_sha256(&self.configuration.sha256,"OCIO config")?;
        if self.schema!="aniflow.ocio-bake-request/v1"||self.ociobakelut.version!="2.3.2"
            ||!self.unit_sdr_boundary_declared||!name(&self.input_space)||!name(&self.output_space)
            ||self.configuration.byte_count==0||self.configuration.byte_count>CONFIG_BYTES
            ||!(1..=120_000).contains(&self.timeout_milliseconds)
            ||self.maximum_working_bytes==0||self.maximum_working_bytes>1_073_741_824
            ||self.minimum_free_bytes>1_099_511_627_776 {
            return Err(invalid("OCIO bake requires exact2.3.2 tool/config, explicit unit-SDR spaces and finite bounds"));
        }Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan{
    pub schema:String,pub plan_sha256:String,pub request:Request,pub upstream_revision:String,
    pub tool_byte_count:u64,pub required_working_bytes:u64,pub argv:Vec<String>,
    pub source_mutation:bool,pub native_version_verified:bool,pub candidate_rendered:bool,
}
fn argv(r:&Request)->Vec<String>{vec!["--iconfig".into(),"input.ocio".into(),
    "--inputspace".into(),r.input_space.clone(),"--outputspace".into(),r.output_space.clone(),
    "--format".into(),"iridas_cube".into(),"--cubesize".into(),"17".into(),"--stdout".into()]}
impl Plan{
    fn validate(&self)->Result<()>{
        self.request.validate()?;let mut copy=self.clone();copy.plan_sha256.clear();
        let expected=self.tool_byte_count.checked_mul(2).and_then(|v|v.checked_add(CUBE_BYTES*3+CONFIG_BYTES*2+1_048_576))
            .ok_or_else(||invalid("OCIO working budget overflow"))?;
        if self.schema!="aniflow.ocio-bake-plan/v1"||self.upstream_revision!=UPSTREAM_REVISION||self.plan_sha256!=canonical_sha256(&copy)?
            ||self.tool_byte_count==0||self.tool_byte_count>TOOL_BYTES
            ||self.required_working_bytes!=expected||expected>self.request.maximum_working_bytes
            ||self.argv!=argv(&self.request)||self.source_mutation||self.native_version_verified||self.candidate_rendered{
            return Err(invalid("OCIO bake plan identity/budget differs"));
        }Ok(())
    }
    fn current(&self,token:&CancellationToken)->Result<()>{
        self.validate()?;cancelled(token)?;
        if identity(&self.request.ociobakelut.executable,TOOL_BYTES)?
            !=(self.request.ociobakelut.sha256.clone(),self.tool_byte_count)
            ||identity(&self.request.configuration.file,CONFIG_BYTES)?
            !=(self.request.configuration.sha256.clone(),self.request.configuration.byte_count){
            return Err(invalid("OCIO selected original tool/config changed"));
        }cancelled(token)
    }
}
pub fn read_request_bytes(path:&Path)->Result<Vec<u8>>{local::read_bytes_bounded(path,65_536)}
pub fn plan(request:&Request,token:&CancellationToken)->Result<Plan>{
    request.validate()?;cancelled(token)?;
    let tool=identity(&request.ociobakelut.executable,TOOL_BYTES)?;
    let config=local::read_bytes_bounded(&request.configuration.file,CONFIG_BYTES)?;
    if tool.0!=request.ociobakelut.sha256||local::hash(&config)!=request.configuration.sha256
        ||config.len()as u64!=request.configuration.byte_count{return Err(invalid("OCIO exact source pins differ"));}
    admission::configuration(&config)?;
    let required=tool.1.checked_mul(2).and_then(|v|v.checked_add(CUBE_BYTES*3+CONFIG_BYTES*2+1_048_576))
        .ok_or_else(||invalid("OCIO working budget overflow"))?;
    let mut value=Plan{schema:"aniflow.ocio-bake-plan/v1".into(),plan_sha256:String::new(),
        request:request.clone(),upstream_revision:UPSTREAM_REVISION.into(),tool_byte_count:tool.1,required_working_bytes:required,argv:argv(request),
        source_mutation:false,native_version_verified:false,candidate_rendered:false};
    value.plan_sha256=canonical_sha256(&value)?;value.current(token)?;Ok(value)
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Report{
    schema:String,plan:Plan,lut:lut::CubeLut,stdout_sha256:String,
    native_command_completed:bool,native_version_verified:bool,native_qualified:bool,
    creative_approval:bool,publication_authority:bool,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt{schema:String,plan_sha256:String,files:Vec<FilePin>}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin{pub directory:PathBuf,pub receipt_sha256:String}
impl Pin{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>65_536{return Err(invalid("OCIO pin bound"));}
        let wire:serde_json::Value=crate::provider::decode_json(bytes,"OCIO pin")?;
        if !wire.is_object(){return Err(invalid("OCIO pin object required"));}
        let value:Self=crate::provider::decode_json(bytes,"OCIO pin")?;
        normalized(&value.directory)?;require_sha256(&value.receipt_sha256,"OCIO receipt")?;Ok(value)
    }
}
#[derive(Debug,Clone,Serialize)]
pub struct Inspection{pub schema:String,pub plan_sha256:String,pub lut:lut::CubeLut,
    pub scope:String,pub native_version_verified:bool,pub native_qualified:bool,pub candidate_rendered:bool,
    pub creative_approval:bool,pub publication_authority:bool}
pub fn bake(request:&Request,root:&Path,token:&CancellationToken)->Result<Pin>{
    let started=Instant::now();let selected=plan(request,token)?;local::parent(root)?;
    for input in [&request.ociobakelut.executable,&request.configuration.file]{
        if root.starts_with(input)||input.starts_with(root){return Err(invalid("OCIO output overlaps selected source"));}
    }
    crate::video_assembly::require_storage(root.parent().ok_or_else(||invalid("OCIO output parent"))?,
        selected.required_working_bytes,request.minimum_free_bytes)?;
    local::directory(root)?;local::directory(&root.join("work"))?;
    let work=root.join("work");
    let storage=crate::cache_v3::storage_guard::StorageGuard::new(root,request.minimum_free_bytes)?;
    let guard=||{cancelled(token)?;if started.elapsed().as_millis()>=u128::from(request.timeout_milliseconds){
        return Err(invalid("OCIO shared deadline exhausted; preserve partial output"));}storage.check()};
    local::write(&root.join("plan.json"),&local::bytes(&selected)?)?;
    copy_pinned_with_reserve_guarded(&request.configuration.file,&work.join("input.ocio"),
        &(request.configuration.sha256.clone(),request.configuration.byte_count),CONFIG_BYTES,token,request.minimum_free_bytes,&guard)?;
    copy_pinned_with_reserve_guarded(&request.ociobakelut.executable,&work.join("ociobakelut"),
        &(request.ociobakelut.sha256.clone(),selected.tool_byte_count),TOOL_BYTES,token,request.minimum_free_bytes,&guard)?;
    #[cfg(unix)]{
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(work.join("ociobakelut"),std::fs::Permissions::from_mode(0o700))
            .map_err(|_|invalid("OCIO private tool mode unavailable"))?;
    }
    guard()?;
    let mut tool=request.ociobakelut.clone();tool.executable=work.join("ociobakelut");
    let capture_config=AudioInspectionConfiguration{schema:crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg:tool.clone(),ffprobe:tool.clone(),tool_timeout_milliseconds:request.timeout_milliseconds,
        maximum_tool_output_bytes:CUBE_BYTES};
    let remaining=request.timeout_milliseconds.checked_sub(u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX))
        .filter(|v|*v>0).ok_or_else(||invalid("OCIO remaining deadline exhausted"))?;
    let arguments=selected.argv.iter().map(OsString::from).collect::<Vec<_>>();
    let captured=run_tool_isolated_with_limits_guarded(&tool,"ociobakelut",&arguments,&capture_config,token,
        GroupPolicy::Own,Some(&work),remaining,CUBE_BYTES,&guard)
        .map_err(|e|e.map_tool(|_|invalid("OCIO bake failed; retain partial output")))?;
    local::write(&work.join("stderr.txt"),&captured.stderr)?;
    if !captured.stderr.is_empty()||lut::parse(&captured.stdout)?!=17{
        return Err(invalid("OCIO diagnostics or incompatible non-unit SDR CUBE; no clamping or fallback"));
    }
    guard()?;selected.current(token)?;
    local::write(&root.join("look.cube"),&captured.stdout)?;
    let lut=lut::CubeLut{file:root.join("look.cube"),sha256:local::hash(&captured.stdout),
        byte_count:captured.stdout.len()as u64,size:17};
    lut.observe(token)?;
    let report=Report{schema:"aniflow.ocio-bake-report/v1".into(),plan:selected.clone(),lut,
        stdout_sha256:local::hash(&captured.stdout),native_command_completed:true,native_version_verified:false,
        native_qualified:false,creative_approval:false,publication_authority:false};
    local::write(&root.join("report.json"),&local::bytes(&report)?)?;
    let mut files=Vec::new();
    for member in ["plan.json","look.cube","report.json"]{
        let file=root.join(member);let(sha256,byte_count)=identity(&file,2_097_152)?;
        files.push(FilePin{file,sha256,byte_count});
    }
    if identity(&work.join("ociobakelut"),TOOL_BYTES)?!=(request.ociobakelut.sha256.clone(),selected.tool_byte_count)
        ||identity(&work.join("input.ocio"),CONFIG_BYTES)?!=(request.configuration.sha256.clone(),request.configuration.byte_count){
        return Err(invalid("OCIO private snapshot changed"));
    }
    guard()?;selected.current(token)?;
    let receipt=Receipt{schema:"aniflow.ocio-bake-receipt/v1".into(),plan_sha256:selected.plan_sha256,files};
    let bytes=local::bytes(&receipt)?;local::write(&root.join("receipt.json"),&bytes)?;
    Ok(Pin{directory:root.into(),receipt_sha256:local::hash(&bytes)})
}
pub fn inspect(pin:&Pin,token:&CancellationToken)->Result<Inspection>{
    normalized(&pin.directory)?;require_sha256(&pin.receipt_sha256,"OCIO receipt")?;cancelled(token)?;
    let root=&pin.directory;
    local::entries(root,&["plan.json","look.cube","report.json","receipt.json"],&["work"],false)?;
    local::entries(&root.join("work"),&["input.ocio","ociobakelut","stderr.txt"],&[],false)?;
    let raw=local::read_bytes_bounded(&root.join("receipt.json"),65_536)?;
    if local::hash(&raw)!=pin.receipt_sha256{return Err(invalid("OCIO retained receipt changed"));}
    let receipt:Receipt=crate::provider::decode_json(&raw,"OCIO receipt")?;
    if receipt.schema!="aniflow.ocio-bake-receipt/v1"||receipt.files.len()!=3{return Err(invalid("OCIO receipt membership differs"));}
    for(file,name)in receipt.files.iter().zip(["plan.json","look.cube","report.json"]){
        if file.file!=root.join(name)||identity(&file.file,2_097_152)?!=(file.sha256.clone(),file.byte_count){
            return Err(invalid("OCIO retained payload differs"));
        }
    }
    let plan:Plan=local::read(&root.join("plan.json"))?;plan.validate()?;
    let report:Report=local::read(&root.join("report.json"))?;
    let cfg=local::read_bytes_bounded(&root.join("work/input.ocio"),CONFIG_BYTES)?;admission::configuration(&cfg)?;
    if receipt.plan_sha256!=plan.plan_sha256||report.plan!=plan||report.schema!="aniflow.ocio-bake-report/v1"
        ||report.lut.file!=root.join("look.cube")||report.lut.size!=17
        ||report.stdout_sha256!=report.lut.sha256||!report.native_command_completed
        ||report.native_version_verified||report.native_qualified||report.creative_approval||report.publication_authority
        ||local::hash(&cfg)!=plan.request.configuration.sha256||cfg.len()as u64!=plan.request.configuration.byte_count
        ||identity(&root.join("work/ociobakelut"),TOOL_BYTES)?!=(plan.request.ociobakelut.sha256.clone(),plan.tool_byte_count)
        ||!local::read_bytes_bounded(&root.join("work/stderr.txt"),CUBE_BYTES)?.is_empty(){
        return Err(invalid("OCIO retained native/configuration joins differ"));
    }
    report.lut.observe(token)?;cancelled(token)?;
    if local::read_bytes_bounded(&root.join("receipt.json"),65_536)?!=raw{return Err(invalid("OCIO receipt changed during inspection"));}
    Ok(Inspection{schema:"aniflow.ocio-bake-inspection/v1".into(),plan_sha256:plan.plan_sha256,lut:report.lut,
        scope:"retained config/tool/CUBE relationships only; no fresh bake, linked-library/version attestation, render or creative approval".into(),
        native_version_verified:false,native_qualified:false,candidate_rendered:false,creative_approval:false,publication_authority:false})
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn fixed_bake_arguments_preserve_spaces_and_refuse_flag_like_space_names(){
        let r=Request{schema:"aniflow.ocio-bake-request/v1".into(),
            ociobakelut:AudioToolPin{executable:"/private/ocio tool".into(),version:"2.3.2".into(),sha256:"a".repeat(64)},
            configuration:FilePin{file:"/private/input.ocio".into(),sha256:"b".repeat(64),byte_count:64},
            input_space:"Input SDR".into(),output_space:"Output SDR".into(),unit_sdr_boundary_declared:true,
            timeout_milliseconds:60000,maximum_working_bytes:1_073_741_824,minimum_free_bytes:0};
        r.validate().unwrap();
        assert_eq!(argv(&r),vec!["--iconfig","input.ocio","--inputspace","Input SDR",
            "--outputspace","Output SDR","--format","iridas_cube","--cubesize","17","--stdout"]);
        let mut bad=r;bad.input_space="--lut".into();assert!(bad.validate().is_err());
    }
    #[test]
    fn declared_cube_budget_and_boundary_cannot_be_silently_upgraded(){
        assert!(Request::from_json_slice(br#"[]"#).is_err());
        assert!(Pin::from_json_slice(br#"["/private","aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"]"#).is_err());
        assert!(!name(""));assert!(!name("  "));assert!(!name("../outside"));
    }
}
