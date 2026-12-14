use super::*;
use crate::audio_inspection::process::{GroupPolicy,run_tool_isolated_with_limits_guarded};
use crate::frame_io::{copy_pinned_with_reserve_guarded,identity};
use crate::cache_v3::storage_guard::StorageGuard;
use std::time::Instant;
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Capture{
    pub tool:String,pub argv:Vec<String>,pub stdout_sha256:String,pub stdout_bytes:u64,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Report{
    pub schema:String,pub plan:Plan,pub samples:Vec<samples::Sample>,
    pub adjustment:palette::Adjustment,pub captures:Vec<Capture>,
    pub finishing_request:super::super::Request,
    pub source_current_at_capture:bool,pub candidate_rendered:bool,
    pub native_qualified:bool,pub creative_approval:bool,pub publication_authority:bool,
}
pub(super) fn finishing(p:&Plan,root:&Path,cube:&[u8])->Result<super::super::Request>{
    let lut=super::super::lut::CubeLut{file:root.join("look.cube"),sha256:local::hash(cube),
        byte_count:cube.len() as u64,size:17};
    let profile=super::super::profile::Profile{schema:super::super::profile::SCHEMA_LUT.into(),
        processing_precision:super::super::profile::PRECISION_LUT.into(),
        spatial:None,color:None,lut3d:Some(lut),temporal:None};
    let request=super::super::Request{schema:"aniflow.master-finishing-request/v2".into(),
        source_run_directory:p.request.source_run_directory.clone(),artifact_id:p.request.artifact_id.clone(),
        configuration:super::super::Configuration{schema:"aniflow.master-finishing-configuration/v2".into(),
            tools:p.request.tools.clone(),profile},provider_executable:p.request.provider_executable.clone()};
    request.validate()?;Ok(request)
}
fn overlap(a:&Path,b:&Path)->bool{a.starts_with(b)||b.starts_with(a)}
pub fn analyze(request:&Request,root:&Path,token:&CancellationToken)->Result<Pin>{
    let started=Instant::now();let p=plan(request,token)?;
    local::parent(root)?;
    for source in [&p.request.source_run_directory,&p.artifact.locator,&p.request.provider_executable,
        &p.request.tools.ffmpeg.executable,&p.request.tools.ffprobe.executable]{
        if overlap(root,source){return Err(invalid("automatic color output overlaps source/tools"));}
    }
    crate::video_assembly::require_storage(root.parent().ok_or_else(||invalid("automatic color parent missing"))?,
        p.maximum_working_bytes,p.request.tools.minimum_free_bytes)?;
    local::directory(root)?;local::directory(&root.join("work"))?;
    let work=root.join("work");
    let storage=StorageGuard::new(root,p.request.tools.minimum_free_bytes)?;
    let check=||{cancelled(token)?;
        if started.elapsed().as_millis()>=u128::from(request.tools.timeout_milliseconds){
            return Err(invalid("automatic color shared deadline exhausted; retain partial work"));
        }storage.check()
    };
    let result=(||->Result<Pin>{
        check()?;local::write(&root.join("plan.json"),&local::bytes(&p)?)?;
        copy_pinned_with_reserve_guarded(&p.artifact.locator,&work.join("source.mp4"),
            &(p.artifact.sha256.clone(),p.artifact.byte_count),request.tools.maximum_source_bytes,
            token,request.tools.minimum_free_bytes,&check)?;
        let mut tools=request.tools.clone();
        tools.ffmpeg.executable=work.join("ffmpeg");tools.ffprobe.executable=work.join("ffprobe");
        for (from,to,pin) in [(&request.tools.ffmpeg.executable,&tools.ffmpeg.executable,&p.tools[0]),
            (&request.tools.ffprobe.executable,&tools.ffprobe.executable,&p.tools[1])]{
            check()?;copy_pinned_with_reserve_guarded(from,to,pin,134_217_728,token,request.tools.minimum_free_bytes,&check)?;
            #[cfg(unix)]{
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(to,std::fs::Permissions::from_mode(0o700))
                    .map_err(|_|invalid("automatic color private tool mode unavailable"))?;
            }
        }
        let mut captures=Vec::new();
        let invoke=|id:&str,pin:&crate::audio_inspection::AudioToolPin,argv:Vec<OsString>,maximum:u64|
            ->Result<(Vec<u8>,Capture)>{
            check()?;
            let elapsed=u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
            let remaining=request.tools.timeout_milliseconds.checked_sub(elapsed)
                .filter(|v|*v>0).ok_or_else(||invalid("automatic color remaining deadline exhausted"))?;
            let result=run_tool_isolated_with_limits_guarded(pin,id,&argv,&tools.tool_limits(),token,
                GroupPolicy::Own,Some(&work),remaining,maximum,&check)
                .map_err(|e|e.map_tool(|_|invalid("automatic color native tool refused; retain partial work")))?;
            if !result.stderr.is_empty(){return Err(invalid("automatic color native tool emitted diagnostics"));}
            check()?;
            let c=Capture{tool:id.into(),argv:argv.iter().map(|v|v.to_string_lossy().into_owned()).collect(),
                stdout_sha256:local::hash(&result.stdout),stdout_bytes:result.stdout.len() as u64};
            Ok((result.stdout,c))
        };
        for (id,pin) in [("ffmpeg",&tools.ffmpeg),("ffprobe",&tools.ffprobe)]{
            let (bytes,capture)=invoke(id,pin,vec!["-version".into()],1_048_576)?;
            let text=std::str::from_utf8(&bytes).map_err(|_|invalid("automatic color version capture invalid"))?;
            let words=text.lines().next().unwrap_or("").split_whitespace().collect::<Vec<_>>();
            if words.len()<3||words[0]!=id||words[1]!="version"||words[2]!="8.0.1"{
                return Err(invalid("automatic color needs actual exact FFmpeg/ffprobe8.0.1 banners"));
            }
            local::write(&work.join(format!("{id}-version.txt")),&bytes)?;captures.push(capture);
        }
        let(raw,capture)=invoke("ffmpeg",&tools.ffmpeg,arguments(&p),p.maximum_trace_bytes)?;
        captures.push(capture);
        local::write_bounded(&root.join("samples.stdout"),&raw,p.maximum_trace_bytes)?;
        let samples=samples::parse(&raw,&p)?;let adjustment=palette::derive(&samples,request)?;
        let cube=palette::cube(&adjustment)?;
        local::write(&root.join("look.cube"),&cube)?;
        let finishing_request=finishing(&p,root,&cube)?;
        finishing_request.configuration.profile.observe_assets(token)?;
        local::write(&root.join("finishing-request.json"),&local::bytes(&finishing_request)?)?;
        let report=Report{schema:"aniflow.automatic-color-report/v1".into(),plan:p.clone(),
            samples,adjustment,captures,finishing_request,source_current_at_capture:true,
            candidate_rendered:false,native_qualified:false,creative_approval:false,publication_authority:false};
        local::write(&root.join("report.json"),&local::bytes(&report)?)?;
        check()?;p.current(token)?;
        if identity(&work.join("source.mp4"),request.tools.maximum_source_bytes)?
            !=(p.artifact.sha256.clone(),p.artifact.byte_count)
            ||identity(&tools.ffmpeg.executable,134_217_728)?!=p.tools[0]
            ||identity(&tools.ffprobe.executable,134_217_728)?!=p.tools[1]{
            return Err(invalid("automatic color private source/tool bytes changed"));
        }
        retained::publish(&p,root,&report,&check)
    })();
    result
}
