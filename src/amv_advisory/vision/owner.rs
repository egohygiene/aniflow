use super::*;
use crate::provider::{canonical_json_bytes,canonical_sha256};
use crate::music_video_recipe::manual::ReviewDecision;
use crate::frame_extraction::{FrameExtractionRequest,references::{self,ReferenceRequest,AcceptedReferences}};
use crate::final_video::{FinalVideoHandoff,FinalVideoArtifact,FinalVideoVariant};
use std::path::PathBuf;
pub(super) struct Prepared {
    pub public:Preparation,pub files:Vec<(PathBuf,Image)>,pub references:AcceptedReferences,pub reference_request:ReferenceRequest,
    pub completion:FinalVideoHandoff,pub artifact:FinalVideoArtifact,
}
pub(super) fn omissions()->Vec<String>{[
    "only_explicit_reviewed_sparse_png_samples_and_normalized_records",
    "no_separate_audio_lyrics_or_raw_metadata_carriers_shared",
    "no_whole_movie_or_original_frame_mapping_review",
    "no_verified_model_weights_network_sandbox_or_usefulness",
    "no_technical_creative_human_or_publication_approval",
].into_iter().map(str::to_owned).collect()}
pub(super) fn packet_hash(packet:&Packet)->Result<String>{
    let mut copy=packet.clone();copy.packet_sha256.clear();canonical_sha256(&copy)
}
pub(super) fn disabled()->Preparation {Preparation {schema:"aniflow.amv-vision-preparation/v1".into(),enabled:false,
    packet:None,review_context_sha256:None,review_subject_sha256:None,review_ready:false,
    review_authority:"disabled; no media, deployment or model operation".into()}}
pub(super) fn review_bindings(packet:&Packet,configuration:&Configuration)->Result<(String,String)>{
    Ok((canonical_sha256(&("aniflow.amv-vision-review-context/v1",&packet.packet_sha256,configuration))?,
        canonical_sha256(&("aniflow.amv-vision-review-subject/v1",&packet.images))?))
}
pub(super) fn current(request:&Request,configuration:&Configuration,token:&CancellationToken)->Result<Prepared>{
    request.validate()?;configuration.validate()?;cancelled(token)?;
    let source=request.source.as_ref().ok_or_else(||invalid("enabled vision source is missing"))?;
    let completion=crate::final_video::observe(&source.video_run_directory)?;
    let artifacts=completion.artifacts.iter().filter(|a|a.artifact_id==source.artifact_id).collect::<Vec<_>>();
    if artifacts.len()!=1{return Err(invalid("vision requires one exact current final-video artifact"));}
    let artifact=artifacts[0].clone();
    if artifact.variant!=FinalVideoVariant::DestinationCopy||artifact.video_codec!="h264"
        ||artifact.video_interval.start!=crate::temporal::RationalTime::ZERO
        ||!matches!(artifact.sample_aspect_ratio.as_str(),"1/1"|"1:1")||artifact.orientation_degrees!=0
    {return Err(invalid("vision references require the supported accepted zero-origin H264 final subject"));}
    let native=ReferenceRequest::new(FrameExtractionRequest::new(&artifact.locator,source.extraction_configuration.clone(),
        &source.provider_executable),source.sampling_policy.clone());
    let references=references::observe(&native,&source.reference_run_directory,token)?;
    let manifest=references.manifest();
    let pixels=u64::from(manifest.width).checked_mul(u64::from(manifest.height)).ok_or_else(||invalid("vision pixel bound overflow"))?;
    if manifest.source_sha256!=artifact.sha256||manifest.source_byte_count!=artifact.byte_count
        ||manifest.source_frames!=artifact.frame_count||manifest.width!=artifact.width||manifest.height!=artifact.height
        ||manifest.source_period!=artifact.frame_rate.reciprocal().map_err(|_|invalid("vision final clock unsupported"))?
        ||pixels>configuration.maximum_pixels||source.selected_sample_ordinals.len()>usize::from(configuration.maximum_images)
    {return Err(invalid("native references differ from selected final file, clock, geometry or image budget"));}
    let record=super::super::prepare(&super::super::Request{schema:"aniflow.amv-advisory-request/v1".into(),
        mode:super::super::Mode::EvidenceOnly,video_run_directory:source.video_run_directory.clone(),artifact_id:source.artifact_id.clone()},token)?
        .packet.ok_or_else(||invalid("current record context unavailable"))?;
    let mut images=Vec::new();let mut files=Vec::new();let mut total=0_u64;let mut encoded=0_u64;
    for ordinal in &source.selected_sample_ordinals {
        cancelled(token)?;
        let image=manifest.images.iter().find(|i|i.sample_ordinal==*ordinal).ok_or_else(||invalid("selected native sample is absent"))?;
        if image.byte_count>configuration.maximum_image_bytes{return Err(invalid("selected vision PNG exceeds per-image bound"));}
        total=total.checked_add(image.byte_count).filter(|n|*n<=configuration.maximum_total_image_bytes)
            .ok_or_else(||invalid("selected vision PNG aggregate exceeds explicit bound"))?;
        encoded=encoded.checked_add(image.byte_count.checked_add(2).and_then(|n|n.checked_div(3)).and_then(|n|n.checked_mul(4))
            .ok_or_else(||invalid("vision encoding bound overflow"))?).ok_or_else(||invalid("vision encoding aggregate overflow"))?;
        let member=Image{image_id:format!("sample-{:08}",image.sample_ordinal),sha256:image.sha256.clone(),byte_count:image.byte_count,
            width:manifest.width,height:manifest.height,final_frame_ordinal:image.source_ordinal,final_pts:image.source_time.start,
            source_interval:image.source_time,decoded_rgb24_sha256:image.decoded_rgb24_sha256.clone()};
        files.push((references.frames().join(&image.filename),member.clone()));images.push(member);
    }
    let mut packet=Packet{schema:PACKET_SCHEMA.into(),packet_sha256:String::new(),record_packet:record,
        reference_manifest_sha256:references.manifest_sha256().into(),reference_plan_sha256:references.plan_sha256().into(),
        reference_run_manifest_sha256:references.run_manifest_sha256().into(),reference_checkpoint_sha256:references.checkpoint_sha256().into(),
        images,full_movie_reviewed:false,omissions:omissions()};
    packet.packet_sha256=packet_hash(&packet)?;packet.validate()?;
    let bytes=canonical_json_bytes(&packet)?;
    if bytes.len()>131_072||encoded.checked_add(bytes.len()as u64).and_then(|n|n.checked_add(262_144))
        .is_none_or(|n|n>configuration.maximum_request_bytes)
    {return Err(invalid("raw/base64 packet exceeds the selected complete request bound"));}
    let (context,subject)=review_bindings(&packet,configuration)?;
    let ready=request.review.as_ref().is_some_and(|r|r.decision==ReviewDecision::Approve
        &&r.context_sha256==context&&r.subject_sha256==subject);
    if request.review.is_some()&&!ready{return Err(invalid("supplied vision sharing review is rejected or stale for exact images/deployment"));}
    references.recheck(&native,token)?;crate::final_video::recheck(&completion,&source.video_run_directory)?;
    cancelled(token)?;
    Ok(Prepared{public:Preparation {schema:"aniflow.amv-vision-preparation/v1".into(),enabled:true,packet:Some(packet),
        review_context_sha256:Some(context),review_subject_sha256:Some(subject),review_ready:ready,
        review_authority:"supplied exact-image/deployment sharing declaration; reviewer identity not independently authenticated".into()},
        files,references,reference_request:native,completion,artifact})
}
pub fn prepare(request:&Request,configuration:&Configuration,token:&CancellationToken)->Result<Preparation>{
    request.validate()?;
    if !request.enabled||!configuration.deployment.enabled{return Ok(disabled());}
    Ok(current(request,configuration,token)?.public)
}
fn note(packet:&Packet,value:&Note)->Result<()> {
    if value.text.is_empty()||value.text.len()>1024||value.text.chars().any(char::is_control)
        ||value.citations.is_empty()||value.citations.len()>8
    {return Err(invalid("vision advice requires bounded plain text and selected evidence citations"));}
    let mut seen=std::collections::BTreeSet::new();
    for c in &value.citations {
        if !seen.insert((c.fact_id.clone(),c.image_id.clone()))||c.fact_id.is_none()&&c.image_id.is_none()
            ||c.fact_id.as_ref().is_some_and(|id|!packet.record_packet.facts.iter().any(|f|&f.fact_id==id))
        {return Err(invalid("vision advice cites missing or duplicate selected evidence"));}
        match &c.image_id {
            Some(id)=>{let image=packet.images.iter().find(|i|&i.image_id==id).ok_or_else(||invalid("vision advice cites unselected pixels"))?;
                if c.final_frame_ordinal!=Some(image.final_frame_ordinal)||c.final_pts!=Some(image.final_pts){
                    return Err(invalid("vision citation changed selected final frame/PTS"));}},
            None if c.final_frame_ordinal.is_some()||c.final_pts.is_some()=>return Err(invalid("vision frame/time citation needs an actual selected image")),
            None=>{},
        }
    }
    Ok(())
}
pub(super) fn validate(packet:&Packet,configuration:&Configuration,candidate:&Candidate)->Result<Advisory>{
    packet.validate()?;
    if candidate.schema!=CANDIDATE_SCHEMA||candidate.packet_sha256!=packet.packet_sha256
        ||candidate.declared_identity!=configuration.identity()?||candidate.observed_fact_ids.len()>16
        ||candidate.observed_image_ids.len()>8||candidate.suggestions.len()>16||candidate.questions.len()>16
    {return Err(invalid("vision candidate identity, selected modality or item bounds differ"));}
    let mut facts=Vec::new();let mut ids=std::collections::BTreeSet::new();
    for id in &candidate.observed_fact_ids {if !ids.insert(id){return Err(invalid("duplicate vision record citation"));}
        facts.push(packet.record_packet.facts.iter().find(|f|&f.fact_id==id).ok_or_else(||invalid("vision candidate cites unknown record"))?.clone());}
    let mut images=Vec::new();let mut ids=std::collections::BTreeSet::new();
    for id in &candidate.observed_image_ids {if !ids.insert(id){return Err(invalid("duplicate vision image observation"));}
        images.push(packet.images.iter().find(|i|&i.image_id==id).ok_or_else(||invalid("vision candidate cites unselected image"))?.clone());}
    for value in candidate.suggestions.iter().chain(&candidate.questions){note(packet,value)?;}
    let mut result=Advisory{schema:ADVISORY_SCHEMA.into(),advisory_sha256:String::new(),packet_sha256:packet.packet_sha256.clone(),
        candidate_sha256:canonical_sha256(candidate)?,declared_identity:candidate.declared_identity.clone(),observed_record_facts:facts,
        observed_images:images,suggestions:candidate.suggestions.clone(),questions:candidate.questions.clone(),omissions:omissions(),
        semantic_grounding:"selected citation membership/exact fact projection only; model meaning, pixel interpretation and usefulness unverified".into(),
        media_samples:packet.images.len()as u64,full_movie_reviewed:false,technical_acceptance_authority:false,
        creative_approval:"not_performed".into(),publication_authority:"none".into(),
        input_kind:"supplied untrusted sampled-vision candidate; native execution telemetry is separate".into(),provider_execution_observed:false};
    result.advisory_sha256=canonical_sha256(&result)?;local::bytes(&result)?;Ok(result)
}
pub fn validate_candidate(request:&Request,configuration:&Configuration,packet:&Packet,candidate:&Candidate,token:&CancellationToken)->Result<Advisory>{
    let before=prepare(request,configuration,token)?;
    if !before.enabled||!before.review_ready||before.packet.as_ref()!=Some(packet){return Err(invalid("vision source/review/packet is unavailable or stale"));}
    let value=validate(packet,configuration,candidate)?;
    if prepare(request,configuration,token)?!=before{return Err(invalid("vision sharing source/review changed during candidate validation"));}
    Ok(value)
}
