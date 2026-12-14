use super::*;
use operation::Report;
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin{pub schema:String,pub directory:PathBuf,pub receipt_sha256:String}
impl Pin{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        if bytes.len()>16_384{return Err(invalid("automatic color pin exceeds16KiB"));}
        let wire:serde_json::Value=crate::provider::decode_json(bytes,"automatic color pin")?;
        if !wire.is_object(){return Err(invalid("automatic color pin object required"));}
        crate::provider::decode_json(bytes,"automatic color pin")
    }
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Member{name:String,sha256:String,bytes:u64}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt{schema:String,plan_sha256:String,members:Vec<Member>,
    native_qualified:bool,creative_approval:bool,publication_authority:bool}
#[derive(Debug,Serialize)]
pub struct Inspection{
    pub schema:String,pub artifact:Pin,pub plan_sha256:String,
    pub finishing_request:PathBuf,pub look:Look,pub sample_count:u64,
    pub assumption:String,pub current_original_observed:bool,pub current_native_analysis:bool,
    pub candidate_rendered:bool,pub native_qualified:bool,pub creative_approval:bool,
    pub publication_authority:bool,
}
const MEMBERS:[&str;5]=["plan.json","samples.stdout","look.cube","finishing-request.json","report.json"];
const WORK:[&str;5]=["source.mp4","ffmpeg","ffprobe","ffmpeg-version.txt","ffprobe-version.txt"];
fn maximum(name:&str,p:&Plan)->u64{match name{
    "samples.stdout"=>p.maximum_trace_bytes,"look.cube"=>LUT_BYTES,_=>DOCUMENT}}
fn captures(p:&Plan,root:&Path,r:&Report,raw:&[u8])->Result<()>{
    if r.captures.len()!=3{return Err(invalid("automatic color fixed capture membership differs"));}
    for (index,(name,tool)) in [("ffmpeg-version.txt","ffmpeg"),("ffprobe-version.txt","ffprobe")].into_iter().enumerate(){
        let bytes=local::read_bytes_bounded(&root.join("work").join(name),1_048_576)?;
        let c=&r.captures[index];
        if c.tool!=tool||c.argv!=["-version"]||c.stdout_bytes!=bytes.len() as u64||c.stdout_sha256!=local::hash(&bytes){
            return Err(invalid("automatic color version capture join differs"));
        }
        let text=std::str::from_utf8(&bytes).map_err(|_|invalid("automatic color retained version is not UTF8"))?;
        let words=text.lines().next().unwrap_or("").split_whitespace().collect::<Vec<_>>();
        if words.len()<3||words[0]!=tool||words[1]!="version"||words[2]!="8.0.1"{
            return Err(invalid("automatic color retained actual version differs"));
        }
    }
    let argv=arguments(p).iter().map(|v|v.to_string_lossy().into_owned()).collect::<Vec<_>>();
    let c=&r.captures[2];
    if c.tool!="ffmpeg"||c.argv!=argv||c.stdout_sha256!=local::hash(raw)||c.stdout_bytes!=raw.len() as u64{
        return Err(invalid("automatic color metadata capture join differs"));
    }
    Ok(())
}
fn validate(p:&Plan,root:&Path,r:&Report,raw:&[u8])->Result<()>{
    p.validate()?;
    if r.schema!="aniflow.automatic-color-report/v1"||r.plan!=*p||!r.source_current_at_capture
        ||r.candidate_rendered||r.native_qualified||r.creative_approval||r.publication_authority{
        return Err(invalid("automatic color retained scope or plan differs"));
    }
    let samples=samples::parse(raw,p)?;
    let adjustment=palette::derive(&samples,&p.request)?;
    let cube=palette::cube(&adjustment)?;
    if samples!=r.samples||adjustment!=r.adjustment
        ||local::read_bytes_bounded(&root.join("look.cube"),LUT_BYTES)?!=cube
        ||operation::finishing(p,root,&cube)?!=r.finishing_request{
        return Err(invalid("automatic color samples, derived palette, LUT or finishing request changed"));
    }
    let selected=local::read_bounded::<super::super::Request>(&root.join("finishing-request.json"),65_536)?;
    if selected!=r.finishing_request{return Err(invalid("automatic color current finishing request differs"));}
    selected.configuration.profile.observe_assets(&CancellationToken::default())?;
    captures(p,root,r,raw)
}
pub(super) fn publish(p:&Plan,root:&Path,report:&Report,check:&dyn Fn()->Result<()>)->Result<Pin>{
    check()?;
    let raw=local::read_bytes_bounded(&root.join("samples.stdout"),p.maximum_trace_bytes)?;
    validate(p,root,report,&raw)?;
    let mut members=Vec::new();
    for name in MEMBERS{
        check()?;
        let body=local::read_bytes_bounded(&root.join(name),maximum(name,p))?;
        if name=="plan.json"&&body!=local::bytes(p)?||name=="report.json"&&body!=local::bytes(report)?{
            return Err(invalid("automatic color plan/report changed before receipt"));
        }
        members.push(Member{name:name.into(),sha256:local::hash(&body),bytes:body.len() as u64});
    }
    local::entries(root,&MEMBERS,&["work"],false)?;
    local::entries(&root.join("work"),&WORK,&[],false)?;
    let receipt=Receipt{schema:"aniflow.automatic-color-receipt/v1".into(),plan_sha256:p.plan_sha256.clone(),
        members,native_qualified:false,creative_approval:false,publication_authority:false};
    let bytes=local::bytes(&receipt)?;check()?;
    local::write(&root.join("automatic-color.json"),&bytes)?;
    Ok(Pin{schema:"aniflow.automatic-color-pin/v1".into(),directory:root.into(),receipt_sha256:local::hash(&bytes)})
}
/// Current retained private bytes only. No original reopen, process or approval.
pub fn inspect(pin:&Pin,token:&CancellationToken)->Result<Inspection>{
    cancelled(token)?;normalized(&pin.directory)?;
    crate::frame_io::ensure_canonical_directory(&pin.directory)?;
    crate::provider::require_sha256(&pin.receipt_sha256,"automatic color receipt")?;
    if pin.schema!="aniflow.automatic-color-pin/v1"{return Err(invalid("automatic color pin schema differs"));}
    let root=&pin.directory;
    let receipt_bytes=local::read_bytes_bounded(&root.join("automatic-color.json"),16_384)?;
    if local::hash(&receipt_bytes)!=pin.receipt_sha256{return Err(invalid("automatic color selected receipt changed"));}
    let receipt:Receipt=crate::provider::decode_json(&receipt_bytes,"automatic color receipt")?;
    let p:Plan=local::read(&root.join("plan.json"))?;p.validate()?;
    if receipt.schema!="aniflow.automatic-color-receipt/v1"||receipt.plan_sha256!=p.plan_sha256
        ||receipt.native_qualified||receipt.creative_approval||receipt.publication_authority
        ||receipt.members.len()!=MEMBERS.len(){
        return Err(invalid("automatic color receipt membership/scope changed"));
    }
    for (m,name) in receipt.members.iter().zip(MEMBERS){
        cancelled(token)?;
        let raw=local::read_bytes_bounded(&root.join(name),maximum(name,&p))?;
        if m.name!=name||m.sha256!=local::hash(&raw)||m.bytes!=raw.len() as u64{
            return Err(invalid("automatic color retained member changed"));
        }
    }
    let report:Report=local::read(&root.join("report.json"))?;
    let raw=local::read_bytes_bounded(&root.join("samples.stdout"),p.maximum_trace_bytes)?;
    validate(&p,root,&report,&raw)?;
    let work=root.join("work");
    for (file,expected,cap) in [("source.mp4",(p.artifact.sha256.clone(),p.artifact.byte_count),p.request.tools.maximum_source_bytes),
        ("ffmpeg",p.tools[0].clone(),134_217_728),("ffprobe",p.tools[1].clone(),134_217_728)]{
        cancelled(token)?;
        if crate::frame_io::identity(&work.join(file),cap)?!=expected{
            return Err(invalid("automatic color retained private source/tool changed"));
        }
    }
    local::entries(root,&["plan.json","samples.stdout","look.cube","finishing-request.json","report.json","automatic-color.json"],&["work"],false)?;
    local::entries(&work,&WORK,&[],false)?;
    cancelled(token)?;
    if local::read_bytes_bounded(&root.join("automatic-color.json"),16_384)?!=receipt_bytes{
        return Err(invalid("automatic color receipt changed during inspection"));
    }
    Ok(Inspection{schema:"aniflow.automatic-color-inspection/v1".into(),artifact:pin.clone(),
        plan_sha256:p.plan_sha256,finishing_request:root.join("finishing-request.json"),
        look:p.request.look,sample_count:p.sample_count,assumption:ASSUMPTION.into(),
        current_original_observed:false,current_native_analysis:false,candidate_rendered:false,
        native_qualified:false,creative_approval:false,publication_authority:false})
}
