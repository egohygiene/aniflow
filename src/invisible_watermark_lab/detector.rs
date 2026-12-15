//! Private decode-only batches composed by the clip lab, not a detector engine.
use super::*;
pub(super) const DETECTOR:&[u8]=include_bytes!("detect.py");
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Evidence{
    pub schema:String,pub directory:PathBuf,pub plan:Plan,pub references:Vec<Frame>,
    pub detector_sha256:String,pub native:Value,files:Vec<Member>,
}
fn names(count:usize)->Vec<String>{
    let mut names=vec!["worker.py".into(),"detect.py".into(),"private-job.json".into(),"native.json".into()];
    for i in 0..count{names.push(format!("source-{i:02}.png"));names.push(format!("reference-{i:02}.png"));}
    names
}
fn references(request:&Request,values:&[Frame])->Result<()>{
    if values.len()!=request.frames.len(){return Err(invalid("detector reference count differs"));}
    for(f,r)in request.frames.iter().zip(values){
        require_sha256(&r.sha256,"detector reference")?;
        if r.id!=f.id||r.width!=f.width||r.height!=f.height||!normalized(&r.file)
            ||r.byte_count==0||r.byte_count>FRAME_BYTES{
            return Err(invalid("detector requires same-index exact geometry references"));
        }
    }Ok(())
}
fn native(plan:&Plan,refs:&[Frame],value:&Value)->Result<()>{
    keys(value,&["schema","algorithm_git_blob","method","algorithm_key","payload_id","dependencies",
        "frames","embedding_performed","native_qualified","perceptual_approval","authorship_proven","publication_authority"])?;
    if value["schema"]!="aniflow.invisible-watermark-detection-native/v1"||value["algorithm_git_blob"]!=ALGORITHM_BLOB
        ||value["method"]!="decode_only_dwt_dct_u_scale36_block4_payload256_exact"
        ||value["algorithm_key"]!="none_unkeyed_signal"||value["payload_id"]!=plan.payload_id
        ||["embedding_performed","native_qualified","perceptual_approval","authorship_proven","publication_authority"]
            .iter().any(|key|value[*key]!=false){return Err(invalid("decode-only method or authority differs"));}
    keys(&value["dependencies"],&["numpy","opencv","pywavelets"])?;
    if value["dependencies"].as_object().ok_or_else(||invalid("detector dependency versions missing"))?.values()
        .any(|v|v.as_str().is_none_or(|s|s.is_empty()||s.len()>128||s.chars().any(char::is_control))){
        return Err(invalid("detector dependency versions invalid"));
    }
    let frames=value["frames"].as_array().filter(|v|v.len()==plan.frames.len())
        .ok_or_else(||invalid("detector native frame count differs"))?;
    if refs.len()!=frames.len(){return Err(invalid("detector native reference count differs"));}
    for((v,f),r)in frames.iter().zip(&plan.frames).zip(refs){
        keys(v,&["id","input_sha256","reference_sha256","width","height","rgb24_sha256","reference_rgb24_sha256",
            "expected_token","wrong_token","rgb_mse","rgb_psnr_db"])?;
        if v["id"]!=f.id||v["input_sha256"]!=f.sha256||v["reference_sha256"]!=r.sha256
            ||v["width"].as_u64()!=Some(u64::from(f.width))||v["height"].as_u64()!=Some(u64::from(f.height)){
            return Err(invalid("detector source/reference identity differs"));
        }
        for field in ["rgb24_sha256","reference_rgb24_sha256"]{
            require_sha256(v[field].as_str().ok_or_else(||invalid("detector pixel hash missing"))?,"detector decoded RGB24")?;
        }
        detection(&v["expected_token"])?;detection(&v["wrong_token"])?;
        let a=v["expected_token"]["bit_errors"].as_u64().ok_or_else(||invalid("expected score missing"))?;
        let b=v["wrong_token"]["bit_errors"].as_u64().ok_or_else(||invalid("wrong score missing"))?;
        if a.abs_diff(b)!=1{return Err(invalid("one-bit wrong-token control differs"));}
        let mse=v["rgb_mse"].as_f64().filter(|f|f.is_finite()&&(0.0..=65025.0).contains(f))
            .ok_or_else(||invalid("detector finite RGB metric missing"))?;
        if mse==0.0{
            if !v["rgb_psnr_db"].is_null(){return Err(invalid("zero error PSNR must be null"));}
        }else{
            let psnr=v["rgb_psnr_db"].as_f64().filter(|f|f.is_finite()).ok_or_else(||invalid("finite PSNR missing"))?;
            if (psnr-10.0*(65025.0/mse).log10()).abs()>0.000001{return Err(invalid("PSNR disagrees with measured MSE"));}
        }
    }Ok(())
}
pub(super) fn run(request:&Request,refs:&[Frame],root:&Path,token:&CancellationToken)->Result<Evidence>{
    let started=Instant::now();let mut selected=plan(request,token)?;let initial=selected.clone();references(request,refs)?;
    if !normalized(root){return Err(invalid("detector absolute output required"));}
    local::parent(root)?;
    for input in [&request.runtime.root,&request.python.executable,&request.payload.file,&request.algorithm_license]
        .into_iter().chain(request.frames.iter().map(|f|&f.file)).chain(refs.iter().map(|f|&f.file)){
        if root.starts_with(input)||input.starts_with(root){return Err(invalid("detector output overlaps selected input"));}
    }
    for r in refs{
        if inspect_png(&r.file,r.width,r.height,FRAME_BYTES)?!=(r.sha256.clone(),r.byte_count){
            return Err(invalid("detector unmarked reference changed"));
        }
    }
    let mut job=job(request);
    job["references"]=Value::Array(refs.iter().enumerate().map(|(i,f)|
        json!({"id":f.id,"path":format!("reference-{i:02}.png"),"sha256":f.sha256,"width":f.width,"height":f.height})).collect());
    selected.private_job_sha256=local::hash(&local::bytes(&job)?);
    selected.plan_sha256.clear();selected.plan_sha256=canonical_sha256(&selected)?;selected.validate()?;
    crate::video_assembly::require_storage(root.parent().ok_or_else(||invalid("detector parent missing"))?,
        selected.required_working_bytes,request.minimum_free_bytes)?;
    local::directory(root)?;
    let storage=crate::cache_v3::storage_guard::StorageGuard::new(root,request.minimum_free_bytes)?;
    let guard=||{cancelled(token)?;if started.elapsed().as_millis()>=u128::from(request.timeout_milliseconds){
        return Err(invalid("detector shared deadline exhausted; retain partial work"));}storage.check()};
    local::write(&root.join("worker.py"),WORKER)?;local::write(&root.join("detect.py"),DETECTOR)?;
    local::write(&root.join("private-job.json"),&local::bytes(&job)?)?;
    for(prefix,frames)in [("source",request.frames.as_slice()),("reference",refs)]{
        for(i,f)in frames.iter().enumerate(){
            copy_pinned_with_reserve_guarded(&f.file,&root.join(format!("{prefix}-{i:02}.png")),
                &(f.sha256.clone(),f.byte_count),FRAME_BYTES,token,request.minimum_free_bytes,&guard)?;
        }
    }
    guard()?;private_payload(request)?;
    let remaining=request.timeout_milliseconds.checked_sub(u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX))
        .filter(|v|*v>0).ok_or_else(||invalid("detector remaining deadline exhausted"))?;
    let config=AudioInspectionConfiguration{schema:crate::audio_inspection::AUDIO_INSPECTION_CONFIGURATION_SCHEMA_V1.into(),
        ffmpeg:request.python.clone(),ffprobe:request.python.clone(),tool_timeout_milliseconds:request.timeout_milliseconds,maximum_tool_output_bytes:65536};
    let output=run_tool_isolated_with_limits_guarded(&request.python,"watermark-decode-only-lab",
        &["-I".into(),"-S".into(),"-B".into(),OsString::from("detect.py")],&config,token,GroupPolicy::Own,
        Some(root),remaining,65536,&guard)
        .map_err(|e|e.map_tool(|_|invalid("watermark detector failed; retain private partial work")))?;
    if !output.stderr.is_empty(){return Err(invalid("watermark detector diagnostics; result unaccepted"));}
    let value:Value=crate::provider::decode_json(&output.stdout,"watermark decode-only result")?;
    native(&selected,refs,&value)?;guard()?;
    if plan(request,token)?!=initial{return Err(invalid("detector selection changed before retention"));}
    for r in refs{
        guard()?;
        if inspect_png(&r.file,r.width,r.height,FRAME_BYTES)?!=(r.sha256.clone(),r.byte_count){
            return Err(invalid("detector reference changed before retention"));
        }
    }
    private_payload(request)?;local::write(&root.join("native.json"),&output.stdout)?;
    let names=names(request.frames.len());let names_ref=names.iter().map(String::as_str).collect::<Vec<_>>();
    local::entries(root,&names_ref,&[],false)?;
    let mut files=Vec::new();
    for name in names{guard()?;let path=root.join(name);let(sha256,byte_count)=identity(&path,FRAME_BYTES)?;
        files.push(Member{path,sha256,byte_count});}
    let evidence=Evidence{schema:"aniflow.invisible-watermark-detection-evidence/v1".into(),directory:root.into(),
        plan:selected,references:refs.to_vec(),detector_sha256:local::hash(DETECTOR),native:value,files};
    evidence.inspect(token)?;guard()?;Ok(evidence)
}
impl Evidence{
    pub(super) fn inspect(&self,token:&CancellationToken)->Result<()>{
        cancelled(token)?;self.plan.validate()?;
        if self.schema!="aniflow.invisible-watermark-detection-evidence/v1"||!normalized(&self.directory)
            ||self.detector_sha256!=local::hash(DETECTOR)||self.references.len()!=self.plan.frames.len(){
            return Err(invalid("detector retained schema/helper/references differ"));
        }
        let names=names(self.plan.frames.len());let names_ref=names.iter().map(String::as_str).collect::<Vec<_>>();
        local::entries(&self.directory,&names_ref,&[],false)?;
        if self.files.len()!=names.len(){return Err(invalid("detector retained membership differs"));}
        for(file,name)in self.files.iter().zip(names){
            cancelled(token)?;
            if file.path!=self.directory.join(name)||identity(&file.path,FRAME_BYTES)?!=(file.sha256.clone(),file.byte_count){
                return Err(invalid("detector retained member changed"));
            }
        }
        for(i,(f,r))in self.plan.frames.iter().zip(&self.references).enumerate(){
            if f.id!=r.id||f.width!=r.width||f.height!=r.height||!normalized(&r.file)||r.byte_count==0||r.byte_count>FRAME_BYTES{
                return Err(invalid("detector retained paired references differ"));
            }
            for(prefix,f)in [("source",f),("reference",r)]{
                if inspect_png(&self.directory.join(format!("{prefix}-{i:02}.png")),f.width,f.height,FRAME_BYTES)?
                    !=(f.sha256.clone(),f.byte_count){return Err(invalid("detector retained pixel snapshot changed"));}
            }
        }
        let retained:Value=local::read(&self.directory.join("native.json"))?;
        if retained!=self.native
            ||local::hash(&local::read_bytes_bounded(&self.directory.join("private-job.json"),65_536)?)!=self.plan.private_job_sha256
            ||local::read_bytes_bounded(&self.directory.join("worker.py"),65_536)?!=WORKER
            ||local::read_bytes_bounded(&self.directory.join("detect.py"),65_536)?!=DETECTOR{
            return Err(invalid("detector retained helper/private selection/result differs"));
        }
        native(&self.plan,&self.references,&self.native)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    fn evidence()->(Plan,Vec<Frame>,Value){
        let p=super::super::retained_bounds_tests::synthetic_plan();let refs=p.frames.clone();let f=&p.frames[0];
        let v=json!({"schema":"aniflow.invisible-watermark-detection-native/v1","algorithm_git_blob":ALGORITHM_BLOB,
            "method":"decode_only_dwt_dct_u_scale36_block4_payload256_exact","algorithm_key":"none_unkeyed_signal","payload_id":p.payload_id,
            "dependencies":{"numpy":"synthetic","opencv":"synthetic","pywavelets":"synthetic"},
            "frames":[{"id":f.id,"input_sha256":f.sha256,"reference_sha256":refs[0].sha256,"width":f.width,"height":f.height,
                "rgb24_sha256":"e".repeat(64),"reference_rgb24_sha256":"e".repeat(64),
                "expected_token":{"bit_errors":0,"bit_count":256,"exact_match":true},
                "wrong_token":{"bit_errors":1,"bit_count":256,"exact_match":false},"rgb_mse":0.0,"rgb_psnr_db":null}],
            "embedding_performed":false,"native_qualified":false,"perceptual_approval":false,"authorship_proven":false,"publication_authority":false});
        (p,refs,v)
    }
    #[test]
    fn decoded_evidence_refuses_forged_wrong_token_or_authorship(){
        let(p,refs,mut v)=evidence();native(&p,&refs,&v).unwrap();
        v["frames"][0]["wrong_token"]=json!({"bit_errors":0,"bit_count":256,"exact_match":true});assert!(native(&p,&refs,&v).is_err());
        let(_,_,mut v)=evidence();v["authorship_proven"]=json!(true);assert!(native(&p,&refs,&v).is_err());
    }
    #[test]
    fn decoded_evidence_refuses_wrong_reference_and_inconsistent_pixel_metric(){
        let(p,refs,mut v)=evidence();v["frames"][0]["reference_sha256"]=json!("f".repeat(64));assert!(native(&p,&refs,&v).is_err());
        let(_,_,mut v)=evidence();v["frames"][0]["rgb_mse"]=json!(20.0);v["frames"][0]["rgb_psnr_db"]=json!(99.0);
        assert!(native(&p,&refs,&v).is_err());
    }
}
