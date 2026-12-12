//! Existing provider ABI, process owner, disk guard and PNG decoder are reused.
use super::*;
use super::planning::{chunk_artifact,frame_id};
use crate::audio_inspection::process::{GroupPolicy,run_tool_isolated_with_limits_guarded};
use crate::destination::local;
use crate::frame_io::{copy_pinned_with_reserve,ensure_parent,inspect_png,inventory,require_absent};
use crate::provider::{canonical_sha256,canonical_json_bytes};
use crate::{ArtifactKind,ArtifactRole,StreamRole,ProviderInvocationArtifactBinding,ProviderInvocationRequest};
use std::ffi::OsString;

fn binding<'a>(items:&'a [ProviderInvocationArtifactBinding],port:&str,id:&str)->Result<&'a ProviderInvocationArtifactBinding> {
    let mut matches=items.iter().filter(|i|i.port==port&&i.artifact_id==id);
    let b=matches.next().ok_or_else(||invalid("CPU native binding missing"))?;
    if matches.next().is_some(){return Err(invalid("duplicate CPU binding"));}
    Ok(b)
}
fn typed(b:&ProviderInvocationArtifactBinding,kind:ArtifactKind,role:ArtifactRole,stream:StreamRole,t:&str)->Result<()> {
    if b.kind!=kind||b.artifact_role!=role||b.stream_role!=Some(stream)||b.artifact_type!=t {
        return Err(invalid("CPU binding differs from its fixed artifact type"));
    }
    Ok(())
}
fn index_for(request:&ProviderInvocationRequest,op:&Operation)->Result<crate::video_interpolation::RifeFrameIndex> {
    let b=binding(&request.inputs,"index","source_index")?;
    typed(b,ArtifactKind::File,ArtifactRole::ValidationEvidence,StreamRole::TimedMetadata,
        "application/vnd.aniflow.rife-frame-index+json")?;
    let (index,raw)=crate::frame_import::read_index(&b.path)?;
    crate::frame_import::admit_geometry(&op.settings.import,&index)?;
    if raw!=(op.source.index_sha256.clone(),op.source.index_bytes)
        || index.width!=op.source.width||index.height!=op.source.height
        || index.frames.len() as u64!=op.source.frame_count
        || index.temporal_inspection.source_sha256!=op.source.source_sha256
        || index.temporal_inspection.source_size_bytes!=op.source.source_bytes {
        return Err(invalid("CPU original index/source identity changed"));
    }
    Ok(index)
}
fn write<T:serde::Serialize>(path:&Path,value:&T)->Result<()> {
    local::write_bounded(path,&canonical_json_bytes(value)?,MAX_DOCUMENT)
}
fn report(request:&ProviderInvocationRequest,op:&Operation,frames:Vec<FrameObservation>)->Report {
    Report{schema:REPORT.into(),operation:op.clone(),stage_id:request.stage_id.clone(),
        provider_lock_sha256:request.provider_lock_sha256.clone(),
        configuration_sha256:request.configuration.effective_configuration_sha256.clone(),
        worker_sha256:format!("{:x}",Sha256::digest(include_bytes!("worker.py"))),
        helper_git_blob:HELPER_BLOB.into(),frames,backend_qualified:false,creative_approved:false}
}
fn validate_report(report:&Report,expected:&Operation)->Result<()> {
    if report.schema!=REPORT||report.operation!=*expected||report.stage_id!=expected.stage_id()
        || report.configuration_sha256!=expected.configuration()?.effective_configuration_sha256
        || report.worker_sha256!=format!("{:x}",Sha256::digest(include_bytes!("worker.py")))
        || report.helper_git_blob!=HELPER_BLOB||report.backend_qualified||report.creative_approved {
        return Err(invalid("CPU chunk report differs from current native operation"));
    }
    require_sha256(&report.provider_lock_sha256,"CPU chunk provider lock")?;
    let Work::Chunk{frames,..}=&expected.work else{return Err(invalid("expected CPU chunk report"));};
    if report.frames.len()!=frames.len(){return Err(invalid("CPU chunk report is incomplete"));}
    for (observation,frame) in report.frames.iter().zip(frames) {
        if observation.ordinal!=frame.ordinal||observation.filename!=frame.filename
            || observation.input_sha256!=frame.sha256
            || !(1..=expected.settings.maximum_output_frame_bytes).contains(&observation.output_bytes) {
            return Err(invalid("CPU chunk report changed original ordinal or PNG identity"));
        }
        for hash in [&observation.input_decoded_rgb24_sha256,&observation.output_sha256,&observation.decoded_rgb24_sha256] {
            require_sha256(hash,"CPU decoded/output image")?;
        }
    }
    Ok(())
}
pub fn execute_invocation(request:&ProviderInvocationRequest)->Result<()> {
    request.validate()?;
    if !cfg!(unix) {return Err(Error::new(ErrorCategory::Dependency,"CPU native execution requires Unix process groups"));}
    let op:Operation=serde_json::from_value(serde_json::to_value(&request.configuration.values)
        .map_err(|e|invalid(e.to_string()))?).map_err(|_|invalid("invalid closed CPU operation"))?;
    op.validate()?;
    if request.configuration!=op.configuration()?||request.stage_id!=op.stage_id() {
        return Err(invalid("CPU invocation differs from its exact native operation"));
    }
    let index=index_for(request,&op)?;
    let (output_id,report_id)=match &op.work {
        Work::Chunk{ordinal,..}=>(chunk_artifact("frames",*ordinal),chunk_artifact("evidence",*ordinal)),
        Work::Collect=>("cpu_frames".into(),"cpu_evidence".into()),
    };
    let output=binding(&request.outputs,"frames",&output_id)?;
    let evidence=binding(&request.outputs,"evidence",&report_id)?;
    typed(output,ArtifactKind::Directory,ArtifactRole::Intermediate,StreamRole::Video,FRAMES_TYPE)?;
    typed(evidence,ArtifactKind::File,ArtifactRole::ValidationEvidence,StreamRole::TimedMetadata,REPORT_TYPE)?;
    let parent=output.path.parent().ok_or_else(||invalid("CPU outputs need a parent"))?;
    let mut outputs=vec![&output.path,&evidence.path];
    if matches!(&op.work,Work::Collect) {
        let b=binding(&request.outputs,"index","cpu_index")?;
        typed(b,ArtifactKind::File,ArtifactRole::ValidationEvidence,StreamRole::TimedMetadata,INDEX_TYPE)?;
        outputs.push(&b.path);
    }
    if request.outputs.len()!=outputs.len(){return Err(invalid("CPU invocation has unexpected output ports"));}
    let mut unique=std::collections::BTreeSet::new();
    for path in &outputs {
        if path.parent()!=Some(parent)||!unique.insert(*path){return Err(invalid("CPU outputs must be distinct siblings"));}
        disjoint(&op.settings,path)?;
        for input in &request.inputs {
            if path.starts_with(&input.path)||input.path.starts_with(path) {return Err(invalid("CPU outputs overlap an input"));}
        }
        require_absent(path)?;
    }
    ensure_parent(parent)?;
    let token=CancellationToken::default();
    let component_bytes=components(&op.settings,&token)?;
    let frames=match &op.work {
        Work::Chunk{ordinal,frames}=>{
            if request.inputs.len()!=frames.len()+1 {return Err(invalid("CPU chunk has extra inputs"));}
            let start=(*ordinal as usize)*usize::from(op.settings.frames_per_chunk);
            if index.frames.get(start..start+frames.len())!=Some(frames.as_slice()) {
                return Err(invalid("CPU chunk differs from exact original indexed range"));
            }
            chunk(request,&op,parent,&output.path,frames,component_bytes,&token)?
        }
        Work::Collect=>collect(request,&op,&index,parent,&output.path,&token)?,
    };
    if index_for(request,&op)?!=index {return Err(invalid("CPU index changed during native work"));}
    components(&op.settings,&token)?;
    write(&evidence.path,&report(request,&op,frames))
}
fn chunk(request:&ProviderInvocationRequest,op:&Operation,parent:&Path,assigned:&Path,
    frames:&[crate::video_interpolation::RifeFrame],component_bytes:u64,token:&CancellationToken)->Result<Vec<FrameObservation>> {
    let c=&op.settings;let (w,h)=c.dimensions(op.source.width,op.source.height)?;
    let required=(frames.len() as u64).checked_mul(c.maximum_output_frame_bytes+c.import.maximum_frame_bytes)
        .and_then(|v|v.checked_add(component_bytes)).and_then(|v|v.checked_add(MAX_DOCUMENT))
        .ok_or_else(||invalid("CPU chunk disk allowance overflow"))?;
    storage(parent,required,c.minimum_free_bytes)?;
    let work_parent=crate::frame_io::provider_work_parent(parent)?;
    disjoint(c,&work_parent)?; storage(&work_parent,required,c.minimum_free_bytes)?;
    let private=tempfile::Builder::new().prefix(".cpu-realesrgan-").tempdir_in(&work_parent)
        .map_err(|_|invalid("cannot reserve owned CPU chunk work"))?;
    let root=private.path().canonicalize().map_err(|_|invalid("cannot resolve CPU chunk work"))?;
    let _retained=private.keep();
    // Failed work is retained privately. Only the fixed complete chunk can be
    // accepted; no scanner adopts leftover PNGs on a future attempt.
    for name in ["input","output","cache"] {local::directory(&root.join(name))?;}
    let weights_identity=identity(&c.weights,1_073_741_824)?;
    let decoder_identity=identity(&c.import.ffmpeg.executable,134_217_728)?;
    let weights=root.join("model.pth");
    let mut decoder=c.import.ffmpeg.clone();decoder.executable=root.join("ffmpeg");
    for (source,target,pin,maximum) in [
        (&c.weights,&weights,&weights_identity,1_073_741_824),
        (&c.import.ffmpeg.executable,&decoder.executable,&decoder_identity,134_217_728),
    ] {copy_pinned_with_reserve(source,target,pin,maximum,token,c.minimum_free_bytes)?;}
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&decoder.executable,std::fs::Permissions::from_mode(0o700))
            .map_err(|_|invalid("cannot make private CPU decoder executable"))?;
    }
    let limits=c.import.tool_limits();
    crate::frame_decode::verify_version(&decoder,&limits,token,&root)?;
    let names:Vec<OsString>=frames.iter().map(|f|f.filename.clone().into()).collect();
    let mut inputs=Vec::with_capacity(frames.len());
    for frame in frames {
        let b=binding(&request.inputs,"frames",&frame_id(frame.ordinal))?;
        typed(b,ArtifactKind::File,ArtifactRole::Intermediate,StreamRole::Video,"image/png")?;
        let observed=inspect_png(&b.path,op.source.width,op.source.height,c.import.maximum_frame_bytes)?;
        if observed.0!=frame.sha256 {return Err(invalid("CPU input PNG digest changed"));}
        let snapshot=root.join("input").join(&frame.filename);
        copy_pinned_with_reserve(&b.path,&snapshot,&observed,c.import.maximum_frame_bytes,token,c.minimum_free_bytes)?;
        let decoded=crate::frame_decode::decode(&decoder,&limits,token,&root,&snapshot,op.source.width,op.source.height)?;
        inputs.push((observed,decoded));
    }
    local::write(&root.join("worker.py"),include_bytes!("worker.py"))?;
    let job=serde_json::json!({"runtime_root":c.runtime.root,"site_packages":c.runtime.site_packages,
        "python_version":c.python.version,"model":c.model,"weights":weights,"weights_sha256":c.weights_sha256,
        "tile_size":c.tile_size,"width":op.source.width,"height":op.source.height,
        "input":root.join("input"),"output":root.join("output"),
        "filenames":frames.iter().map(|f|&f.filename).collect::<Vec<_>>(),
        "maximum_output_frame_bytes":c.maximum_output_frame_bytes});
    local::write(&root.join("job.json"),&canonical_json_bytes(&job)?)?;
    let worker_identity=identity(&root.join("worker.py"),1_048_576)?;
    let job_identity=identity(&root.join("job.json"),262_144)?;
    inventory(&root.join("input"),&names)?;inventory(&root.join("output"),&[])?;
    let arguments:Vec<OsString>=vec!["-I".into(),"-S".into(),"-B".into(),
        root.join("worker.py").into_os_string(),root.join("job.json").into_os_string()];
    let guard=crate::cache_v3::storage_guard::StorageGuard::new(&root,c.minimum_free_bytes)?;
    run_tool_isolated_with_limits_guarded(&c.python,"python",&arguments,&limits,token,
        GroupPolicy::Inherit,Some(&root),c.chunk_timeout_milliseconds,c.maximum_capture_bytes,&||guard.poll())
        .map_err(|e|e.map_tool(|d|Error::new(ErrorCategory::Execution,
            format!("CPU chunk failed ({:?}): {}; no backend fallback; explicitly resume the whole chunk",d.code,d.message))))?;
    guard.check()?;
    inventory(&root.join("output"),&names)?;
    let mut observations=Vec::with_capacity(frames.len());
    for (frame,(input,decoded)) in frames.iter().zip(&inputs) {
        let path=root.join("output").join(&frame.filename);
        let observed=inspect_png(&path,w,h,c.maximum_output_frame_bytes)?;
        let rgb=crate::frame_decode::decode(&decoder,&limits,token,&root,&path,w,h)?;
        if inspect_png(&path,w,h,c.maximum_output_frame_bytes)?!=observed
            || identity(&root.join("input").join(&frame.filename),c.import.maximum_frame_bytes)?!=*input
            || identity(&binding(&request.inputs,"frames",&frame_id(frame.ordinal))?.path,c.import.maximum_frame_bytes)?!=*input {
            return Err(invalid("CPU source or output changed during full frame validation"));
        }
        observations.push(FrameObservation{ordinal:frame.ordinal,filename:frame.filename.clone(),
            input_sha256:frame.sha256.clone(),input_decoded_rgb24_sha256:decoded.clone(),
            output_sha256:observed.0,output_bytes:observed.1,decoded_rgb24_sha256:rgb});
    }
    if identity(&weights,1_073_741_824)?!=weights_identity
        || identity(&decoder.executable,134_217_728)?!=decoder_identity
        || identity(&root.join("worker.py"),1_048_576)?!=worker_identity
        || identity(&root.join("job.json"),262_144)?!=job_identity {
        return Err(invalid("CPU staged code, job, decoder or weights changed"));
    }
    components(c,token)?;
    local::entries(&root,&["ffmpeg","model.pth","worker.py","job.json"],&["input","output","cache"],false)?;
    inventory(&root.join("input"),&names)?;inventory(&root.join("output"),&names)?;
    // Rename within the selected same filesystem: no extra complete chunk copy.
    std::fs::rename(root.join("output"),assigned).map_err(|_|invalid("cannot hand off complete CPU candidate chunk"))?;
    inventory(assigned,&names)?;
    std::fs::remove_dir_all(&root).map_err(|_|invalid("cannot remove successful owned CPU chunk scratch"))?;
    Ok(observations)
}
fn collect(request:&ProviderInvocationRequest,op:&Operation,index:&crate::video_interpolation::RifeFrameIndex,
    parent:&Path,assigned:&Path,token:&CancellationToken)->Result<Vec<FrameObservation>> {
    let c=&op.settings;let size=usize::from(c.frames_per_chunk);let count=index.frames.len().div_ceil(size);
    if request.inputs.len()!=count*2+2 {return Err(invalid("CPU collection requires every exact chunk and report"));}
    let source=binding(&request.inputs,"source","source_video")?;
    typed(source,ArtifactKind::File,ArtifactRole::TemporalSource,StreamRole::Video,"video/*")?;
    let source_identity=identity(&source.path,c.import.maximum_source_bytes)?;
    if source_identity!=(op.source.source_sha256.clone(),op.source.source_bytes) {
        return Err(invalid("CPU collection original video changed"));
    }
    storage(parent,op.source.frame_count.checked_mul(c.maximum_output_frame_bytes)
        .and_then(|v|v.checked_add(2*MAX_DOCUMENT)).ok_or_else(||invalid("CPU collection disk overflow"))?,c.minimum_free_bytes)?;
    let mut observed_reports=Vec::new();let mut observations=Vec::with_capacity(index.frames.len());
    let (w,h)=c.dimensions(index.width,index.height)?;
    local::directory(assigned)?;
    for (ordinal,frames) in index.frames.chunks(size).enumerate() {
        check(token)?;
        let directory=binding(&request.inputs,"frames",&chunk_artifact("frames",ordinal as u64))?;
        let evidence=binding(&request.inputs,"evidence",&chunk_artifact("evidence",ordinal as u64))?;
        typed(directory,ArtifactKind::Directory,ArtifactRole::Intermediate,StreamRole::Video,FRAMES_TYPE)?;
        typed(evidence,ArtifactKind::File,ArtifactRole::ValidationEvidence,StreamRole::TimedMetadata,REPORT_TYPE)?;
        let expected=Operation{schema:OPERATION.into(),settings:c.clone(),source:op.source.clone(),
            work:Work::Chunk{ordinal:ordinal as u64,frames:frames.to_vec()}};
        let report:Report=local::read_bounded(&evidence.path,MAX_DOCUMENT)?;
        validate_report(&report,&expected)?;
        observed_reports.push((&evidence.path,identity(&evidence.path,MAX_DOCUMENT)?));
        let names:Vec<OsString>=frames.iter().map(|f|f.filename.clone().into()).collect();
        inventory(&directory.path,&names)?;
        for row in &report.frames {
            let path=directory.path.join(&row.filename);
            let observed=inspect_png(&path,w,h,c.maximum_output_frame_bytes)?;
            if observed!=(row.output_sha256.clone(),row.output_bytes) {
                return Err(invalid("CPU accepted chunk PNG differs from its native report"));
            }
            copy_pinned_with_reserve(&path,&assigned.join(&row.filename),&observed,c.maximum_output_frame_bytes,token,c.minimum_free_bytes)?;
        }
        observations.extend(report.frames);
    }
    let names:Vec<OsString>=index.frames.iter().map(|f|f.filename.clone().into()).collect();
    inventory(assigned,&names)?;
    let spatial=SpatialIndex{schema:OUTPUT_INDEX.into(),source_index:index.clone(),model:c.model,
        output_width:w,output_height:h,output_profile:index.frame_profile.clone(),
        frames:observations.iter().map(|row|crate::video_interpolation::RifeFrame{
            ordinal:row.ordinal,filename:row.filename.clone(),sha256:row.output_sha256.clone()}).collect()};
    spatial.validate()?;
    for (path,observed) in observed_reports {
        if identity(path,MAX_DOCUMENT)?!=observed {return Err(invalid("CPU same-run report changed during collection"));}
    }
    if identity(&source.path,c.import.maximum_source_bytes)?!=source_identity {
        return Err(invalid("CPU collection source changed"));
    }
    write(&binding(&request.outputs,"index","cpu_index")?.path,&spatial)?;
    Ok(observations)
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn incomplete_or_approved_cpu_report_never_matches_a_native_chunk() {
        let c:Configuration=serde_json::from_value(serde_json::json!({
            "schema":CONFIGURATION,"import":{"schema":"aniflow.frame-import-configuration/v1",
                "ffmpeg":{"executable":"/tools/ffmpeg","version":"8.0.1","sha256":"a".repeat(64)}},
            "python":{"executable":"/runtime/bin/python3","version":"3.11.11","sha256":"b".repeat(64)},
            "runtime":{"root":"/runtime","sha256":"c".repeat(64),"byte_count":1,"file_count":1,"site_packages":"lib/python3.11/site-packages"},
            "model":"realesrgan_x2plus","weights":"/models/official.pth","weights_sha256":"d".repeat(64),
            "tile_size":64,"frames_per_chunk":2,"maximum_output_pixels":1024,"maximum_output_frame_bytes":1048576,
            "maximum_working_bytes":68719476736_u64,"minimum_free_bytes":67108864,
            "chunk_timeout_milliseconds":60000,"maximum_capture_bytes":1048576})).unwrap();
        let op=Operation{schema:OPERATION.into(),settings:c,source:Source{source_sha256:"e".repeat(64),
            source_bytes:1,index_sha256:"f".repeat(64),index_bytes:1,width:1,height:1,frame_count:1},
            work:Work::Chunk{ordinal:0,frames:vec![crate::video_interpolation::RifeFrame{
                ordinal:0,filename:"000000.png".into(),sha256:"1".repeat(64)}]}};
        let good=Report{schema:REPORT.into(),operation:op.clone(),stage_id:op.stage_id(),
            provider_lock_sha256:"2".repeat(64),configuration_sha256:op.configuration().unwrap().effective_configuration_sha256,
            worker_sha256:format!("{:x}",Sha256::digest(include_bytes!("worker.py"))),helper_git_blob:HELPER_BLOB.into(),
            frames:vec![FrameObservation{ordinal:0,filename:"000000.png".into(),input_sha256:"1".repeat(64),
                input_decoded_rgb24_sha256:"3".repeat(64),output_sha256:"4".repeat(64),output_bytes:10,
                decoded_rgb24_sha256:"5".repeat(64)}],backend_qualified:false,creative_approved:false};
        validate_report(&good,&op).unwrap();
        let mut changed=good.clone();changed.frames.clear();assert!(validate_report(&changed,&op).is_err());
        let mut changed=good.clone();changed.frames[0].ordinal=1;assert!(validate_report(&changed,&op).is_err());
        let mut changed=good.clone();changed.creative_approved=true;assert!(validate_report(&changed,&op).is_err());
        let mut changed=good;changed.helper_git_blob="0".repeat(40);assert!(validate_report(&changed,&op).is_err());
    }
}
