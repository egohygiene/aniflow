use super::*;
use super::evidence::ROLES;
fn observation(work:&Path,maximum:u64,token:&CancellationToken)->Result<crate::ArtifactContentObservation>{
    let limits=crate::read_only_budget::Limits{maximum_read_bytes:maximum,maximum_files:4096,maximum_entries:8192,
        maximum_evidence_bytes:RECORD_BYTES,maximum_single_evidence_bytes:RECORD_BYTES,
        maximum_file_bytes:1_073_741_824,maximum_elapsed_milliseconds:600_000};
    let budget=crate::read_only_budget::Budget::new(limits,token)?;
    crate::provider_runtime::observe_existing_artifact_budgeted(work,crate::ArtifactKind::Directory,token,&budget)
        .map_err(|_|invalid("clip retained tree changed, unavailable or beyond finite read bounds"))
}
fn remaining(started:Instant,maximum:u64)->Result<u64>{
    maximum.checked_sub(u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX))
        .filter(|v|*v>0).ok_or_else(||invalid("clip cooperative acceptance deadline exhausted; retain private partial work"))
}
pub fn run(request:&Request,root:&Path,token:&CancellationToken)->Result<Pin>{
    let started=Instant::now();let selected=plan(request,token)?;
    if !normalized(root){return Err(invalid("clip fresh normalized absolute output required"));}
    local::parent(root)?;
    for input in [&request.source_run_directory,&selected.artifact.locator,&request.algorithm.runtime.root,
        &request.algorithm.python.executable,&request.algorithm.payload.file,&request.algorithm.algorithm_license,
        &request.tools.ffmpeg.executable,&request.tools.ffprobe.executable]{
        if root.starts_with(input)||input.starts_with(root){return Err(invalid("clip output overlaps source/runtime/tool/private token"));}
    }
    crate::video_assembly::require_storage(root.parent().ok_or_else(||invalid("clip output parent missing"))?,
        selected.required_working_bytes,request.minimum_free_bytes)?;
    local::directory(root)?;let work=root.join("work");local::directory(&work)?;
    let scratch=work.join("native");local::directory(&scratch)?;
    let storage=crate::cache_v3::storage_guard::StorageGuard::new(root,request.minimum_free_bytes)?;
    let guard=||{cancelled(token)?;remaining(started,request.timeout_milliseconds)?;storage.check()};
    local::write(&work.join("plan.json"),&local::bytes(&selected)?)?;let source=work.join("source.mp4");
    copy_pinned_with_reserve_guarded(&selected.artifact.locator,&source,
        &(selected.artifact.sha256.clone(),selected.artifact.byte_count),request.tools.maximum_source_bytes,
        token,request.minimum_free_bytes,&guard)?;
    guard()?;
    let original=media::extract(&request.tools,&selected.artifact,&source,None,false,&work.join("original"),&scratch,token)?;
    guard()?;local::directory(&work.join("marked"))?;let mut embedding=Vec::new();let mut marked_png=Vec::new();
    for(batch,frames)in original.frames.chunks(8).enumerate(){
        guard()?;let frame_request=request.frame_request(frames.to_vec(),remaining(started,request.timeout_milliseconds)?);
        let pin=crate::invisible_watermark_lab::run(&frame_request,&work.join(format!("embed-{batch:02}")),token)?;
        crate::invisible_watermark_lab::inspect(&pin,token)?;
        for f in frames{
            let from=pin.directory.join("work").join(format!("candidate-{}.png",f.id));
            let(sha256,byte_count)=inspect_png(&from,f.width,f.height,FRAME_BYTES)?;
            let file=work.join("marked").join(format!("frame-{:08}.png",marked_png.len()));
            copy_pinned_with_reserve_guarded(&from,&file,&(sha256.clone(),byte_count),FRAME_BYTES,
                token,request.minimum_free_bytes,&guard)?;
            marked_png.push(Frame{id:f.id.clone(),file,sha256,byte_count,width:f.width,height:f.height});
        }embedding.push(pin);
    }
    guard()?;
    let(master_media,delivery_media)=media::encode(&request.tools,&selected.artifact,&source,&work.join("marked"),
        &work.join("candidate-ffv1.mp4"),&work.join("candidate-h264.mp4"),&scratch,token)?;
    guard()?;
    let master=media::extract(&request.tools,&selected.artifact,&work.join("candidate-ffv1.mp4"),
        Some(&master_media.candidate),false,&work.join("master-frames"),&scratch,token)?;
    guard()?;
    let delivery=media::extract(&request.tools,&selected.artifact,&work.join("candidate-h264.mp4"),
        Some(&delivery_media.candidate),true,&work.join("delivery-frames"),&scratch,token)?;
    let mut detection=Vec::new();
    for(role,frames)in [(ROLES[0],&original.frames),(ROLES[1],&marked_png),
        (ROLES[2],&master.frames),(ROLES[3],&delivery.frames)]{
        for(batch,frames)in frames.chunks(8).enumerate(){
            guard()?;let first=batch*8;
            let selected_frames=request.frame_request(frames.to_vec(),remaining(started,request.timeout_milliseconds)?);
            let evidence=super::super::detector::run(&selected_frames,&original.frames[first..first+frames.len()],
                &work.join(format!("detect-{role}-{batch:02}")),token)?;
            detection.push(Detection{role:role.into(),first_frame:first as u64,evidence});
        }
    }
    guard()?;
    if plan(request,token)?!=selected{return Err(invalid("clip parent/payload/runtime/configuration changed before receipt"));}
    let report=Report{schema:"aniflow.invisible-watermark-clip-report/v1".into(),plan:selected.clone(),original,marked_png,
        master,delivery,master_media,delivery_media,embedding,detection,
        production_qualified:false,perceptual_approval:false,authorship_proven:false,publication_authority:false};
    report.inspect(&work,token)?;guard()?;
    let bytes=local::bytes(&report)?;if bytes.len()as u64>RECORD_BYTES{return Err(invalid("clip report exceeds8MiB"));}
    local::write(&work.join("report.json"),&bytes)?;
    let observed=observation(&work,request.maximum_working_bytes,token)?;
    if observed.byte_count>selected.required_working_bytes{return Err(invalid("clip retained bytes exceed conservative admission"));}
    guard()?;let receipt=Receipt{schema:"aniflow.invisible-watermark-clip-receipt/v1".into(),
        plan_sha256:selected.plan_sha256,work:observed};
    let bytes=local::bytes(&receipt)?;local::write(&root.join("receipt.json"),&bytes)?;
    Ok(Pin{directory:root.into(),receipt_sha256:local::hash(&bytes)})
}
#[derive(Debug,Clone,Serialize)]
pub struct Inspection{
    pub schema:String,pub plan_sha256:String,pub source_sha256:String,pub frame_count:u64,pub retained_measurements:Value,
    pub scope:String,pub production_qualified:bool,pub publication_authority:bool,
}
pub fn inspect(pin:&Pin,token:&CancellationToken)->Result<Inspection>{
    if !normalized(&pin.directory){return Err(invalid("clip retained root must be normalized absolute"));}
    require_sha256(&pin.receipt_sha256,"clip receipt")?;cancelled(token)?;
    let root=&pin.directory;local::entries(root,&["receipt.json"],&["work"],false)?;
    let raw=local::read_bytes_bounded(&root.join("receipt.json"),65_536)?;
    if local::hash(&raw)!=pin.receipt_sha256{return Err(invalid("clip receipt changed"));}
    let receipt:Receipt=crate::provider::decode_json(&raw,"clip receipt")?;let work=root.join("work");
    let report:Report=local::read_bounded(&work.join("report.json"),RECORD_BYTES)?;
    let plan:Plan=local::read_bounded(&work.join("plan.json"),RECORD_BYTES)?;plan.validate()?;
    if receipt.schema!="aniflow.invisible-watermark-clip-receipt/v1"||receipt.plan_sha256!=plan.plan_sha256||report.plan!=plan
        ||receipt.work.kind!=crate::ArtifactKind::Directory||receipt.work.byte_count>plan.required_working_bytes
        ||observation(&work,plan.maximum_working_bytes,token)?!=receipt.work{
        return Err(invalid("clip retained plan/report/exact tree differs"));
    }
    report.inspect(&work,token)?;
    if observation(&work,plan.maximum_working_bytes,token)?!=receipt.work
        ||local::read_bytes_bounded(&root.join("receipt.json"),65_536)?!=raw{
        return Err(invalid("clip retained work changed during inspection"));
    }
    let retained_measurements=Value::Array(report.detection.iter().map(|r|json!({
        "role":r.role,"first_frame":r.first_frame,"measurements":r.evidence.native["frames"]})).collect());
    Ok(Inspection{schema:"aniflow.invisible-watermark-clip-inspection/v1".into(),plan_sha256:plan.plan_sha256,
        source_sha256:plan.artifact.sha256,frame_count:plan.artifact.frame_count,retained_measurements,
        scope:"private retained short-clip bytes/measurements; no fresh detector, actual native qualification, perceptual review, identity or publishing authority".into(),
        production_qualified:false,publication_authority:false})
}
