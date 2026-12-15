use super::*;
pub(super) const ROLES:[&str;4]=["unmarked_control","marked_png_before_encoding","marked_ffv1_after_encoding","h264_after_encoding"];
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Detection{pub role:String,pub first_frame:u64,pub evidence:super::super::detector::Evidence}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Report{
    pub schema:String,pub plan:Plan,pub original:media::Frames,pub marked_png:Vec<Frame>,
    pub master:media::Frames,pub delivery:media::Frames,pub master_media:VideoExportMedia,pub delivery_media:VideoExportMedia,
    pub embedding:Vec<Pin>,pub detection:Vec<Detection>,
    pub production_qualified:bool,pub perceptual_approval:bool,pub authorship_proven:bool,pub publication_authority:bool,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt{pub schema:String,pub plan_sha256:String,pub work:crate::ArtifactContentObservation}
impl Report{
    pub(super) fn inspect(&self,work:&Path,token:&CancellationToken)->Result<()>{
        self.plan.validate()?;let a=&self.plan.artifact;
        let count=usize::try_from(a.frame_count).map_err(|_|invalid("clip count exceeds host"))?;
        if self.schema!="aniflow.invisible-watermark-clip-report/v1"||self.production_qualified||self.perceptual_approval
            ||self.authorship_proven||self.publication_authority
            ||self.embedding.len()!=count.div_ceil(8)||self.detection.len()!=4*count.div_ceil(8){
            return Err(invalid("clip report membership or authority differs"));
        }
        for(name,frames)in [("original",&self.original.frames),("marked",&self.marked_png),
            ("master-frames",&self.master.frames),("delivery-frames",&self.delivery.frames)]{
            if frames.len()!=count{return Err(invalid("clip complete retained frame inventory differs"));}
            let mut total=0_u64;
            for(i,f)in frames.iter().enumerate(){
                cancelled(token)?;
                total=total.checked_add(f.byte_count).filter(|n|*n<=self.plan.tools.maximum_total_frame_bytes)
                    .ok_or_else(||invalid("clip retained sequence exceeds selected total-frame bound"))?;
                if f.byte_count>self.plan.tools.maximum_frame_bytes||f.id!=format!("f{i:08}")||f.file!=work.join(name).join(format!("frame-{i:08}.png"))
                    ||f.width!=a.width||f.height!=a.height
                    ||inspect_png(&f.file,f.width,f.height,FRAME_BYTES)?!=(f.sha256.clone(),f.byte_count){
                    return Err(invalid("clip retained frame identity/index/geometry differs"));
                }
            }
        }
        for frames in [&self.original,&self.master,&self.delivery]{
            if frames.decoded_rgb24_sha256.len()!=count||frames.temporal.video_timeline()
                .map_err(|_|invalid("clip retained timeline unavailable"))?.frames.len()!=count{
                return Err(invalid("clip decoded hash or frame clock inventory differs"));
            }
            for hash in &frames.decoded_rgb24_sha256{require_sha256(hash,"clip decoded RGB24")?;}
        }
        for(i,pin)in self.embedding.iter().enumerate(){
            if pin.directory!=work.join(format!("embed-{i:02}")){return Err(invalid("clip embed directory differs"));}
            let evidence=crate::invisible_watermark_lab::inspect(pin,token)?;
            let job:Value=local::read(&pin.directory.join("work/private-job.json"))?;
            if canonical_sha256(&job["payload"])?!=self.plan.payload_selection_sha256{
                return Err(invalid("clip embed token differs from frozen private payload identity"));
            }
            let first=i*8;let end=(first+8).min(count);
            if evidence.plan.frames!=self.original.frames[first..end]
                ||evidence.plan.runtime!=self.plan.runtime||evidence.plan.python!=self.plan.python
                ||evidence.plan.payload_id!=self.plan.payload_id||evidence.plan.memory_bytes!=self.plan.memory_bytes{
                return Err(invalid("clip embed source/runtime/token/memory selection differs"));
            }
            for f in &self.marked_png[first..end]{
                let file=pin.directory.join("work").join(format!("candidate-{}.png",f.id));
                if identity(&file,FRAME_BYTES)?!=(f.sha256.clone(),f.byte_count){
                    return Err(invalid("clip marked sequence differs from actual embed output"));
                }
            }
        }
        let mut marked_pixels=Vec::new();
        for(role_index,(role,frames,hashes))in [
            (ROLES[0],&self.original.frames,Some(&self.original.decoded_rgb24_sha256)),
            (ROLES[1],&self.marked_png,None),
            (ROLES[2],&self.master.frames,Some(&self.master.decoded_rgb24_sha256)),
            (ROLES[3],&self.delivery.frames,Some(&self.delivery.decoded_rgb24_sha256))].into_iter().enumerate(){
            for(batch,chunk)in frames.chunks(8).enumerate(){
                let first=batch*8;let record=&self.detection[role_index*count.div_ceil(8)+batch];
                if record.role!=role||record.first_frame!=first as u64
                    ||record.evidence.directory!=work.join(format!("detect-{role}-{batch:02}"))
                    ||record.evidence.plan.frames!=chunk
                    ||record.evidence.references!=self.original.frames[first..first+chunk.len()]
                    ||record.evidence.plan.runtime!=self.plan.runtime||record.evidence.plan.python!=self.plan.python
                    ||record.evidence.plan.payload_id!=self.plan.payload_id||record.evidence.plan.memory_bytes!=self.plan.memory_bytes{
                    return Err(invalid("clip detector ordering/inputs/references/selection differs"));
                }
                record.evidence.inspect(token)?;
                let job:Value=local::read(&record.evidence.directory.join("private-job.json"))?;
                if canonical_sha256(&job["payload"])?!=self.plan.payload_selection_sha256{
                    return Err(invalid("clip detector token differs from frozen private payload identity"));
                }
                let native=record.evidence.native["frames"].as_array().ok_or_else(||invalid("clip native frames absent"))?;
                for(i,value)in native.iter().enumerate(){
                    let ordinal=first+i;
                    if value["reference_rgb24_sha256"]!=self.original.decoded_rgb24_sha256[ordinal]
                        ||hashes.is_some_and(|h|value["rgb24_sha256"]!=h[ordinal]){
                        return Err(invalid("retained PNG pixels differ from native complete-video decoded hashes"));
                    }
                    if role_index==1{marked_pixels.push(value["rgb24_sha256"].as_str()
                        .ok_or_else(||invalid("marked RGB identity missing"))?.to_owned());}
                }
            }
        }
        if marked_pixels!=self.master.decoded_rgb24_sha256{
            return Err(invalid("FFV1 candidate is not an exact decoded-pixel copy of embedded PNGs"));
        }
        for(name,frames,evidence)in [("candidate-ffv1.mp4",&self.master,&self.master_media),
            ("candidate-h264.mp4",&self.delivery,&self.delivery_media)]{
            if evidence.source!=self.original.temporal||evidence.candidate!=frames.temporal
                ||evidence.native_qualified||!evidence.audio_packets_preserved||!evidence.complete_clock_preserved
                ||!evidence.full_decode_observed||evidence.geometry.width!=a.width||evidence.geometry.height!=a.height
                ||identity(&work.join(name),self.plan.tools.maximum_output_bytes)?
                    !=(frames.temporal.source_sha256.clone(),frames.temporal.source_size_bytes){
                return Err(invalid("clip retained native media/source/clock/audio identity differs"));
            }
        }
        if self.original.temporal.source_sha256!=a.sha256||self.original.temporal.source_size_bytes!=a.byte_count
            ||identity(&work.join("source.mp4"),self.plan.tools.maximum_source_bytes)?!=(a.sha256.clone(),a.byte_count){
            return Err(invalid("clip retained clean source identity differs"));
        }Ok(())
    }
}
