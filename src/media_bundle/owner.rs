use super::*;
use crate::destination::local;
use crate::final_video::FinalVideoArtifact;
use crate::music_video_recipe::finishing::coordinator::{self,AcceptedVariant};
use crate::provider::canonical_sha256;
use std::path::PathBuf;

#[derive(Debug,Clone)]
pub(crate) struct Prepared {
    pub(crate) plan:Plan,
    pub(crate) files:Vec<(PathBuf,String,(String,u64))>,
    pub(crate) protected:Vec<PathBuf>,
}
pub(super) fn same_subject(observed:&FinalVideoArtifact,expected:&FinalVideoArtifact)->bool {
    let mut projected=observed.clone();
    // Coordinator views move only the accepted artifact's locator. Every media,
    // native acceptance, profile, clock and packet identity stays exact.
    projected.locator=expected.locator.clone();
    projected==*expected
}
fn measured_qc(selection:Option<&AudioQcSelection>,view:&AcceptedVariant,token:&CancellationToken)->Result<AudioQc> {
    let artifact=view.artifact();
    let Some(selected)=selection else {return Ok(AudioQc {
        state:if artifact.audio.is_some(){AudioQcState::Pending}else{AudioQcState::NotApplicableSilent},
        receipt_sha256:None,measurement_intent_sha256:None,measurement_configuration_sha256:None,
        native_signal_report_sha256:None,integrated_loudness:None,true_peak:None,
        observation_scope:"no final-audio observation selected; silence is only an accepted source fact".into(),
        goal_evaluation:"not evaluated; no destination goal or creative approval is inferred".into(),
    });};
    check(token)?;
    let report=crate::delivery_audio::final_qc::observe(&selected.directory,&selected.receipt_sha256,token)?;
    let observed=&report.intent.artifact;
    // The current QC owner reobserves complete accepted final media and its
    // measurement policy. A receipt for a prior master/another encode or a
    // selected subwindow cannot attach to this member.
    if report.intent.request.presented_window.is_some()
        || report.intent.signal_request.presented_window.is_some()
        || report.intent.request.source_run_directory.as_path()!=view.child_run_directory()
        || report.intent.completion!=*view.completion()
        || !same_subject(observed,artifact)
        || report.signal.source_sha256!=artifact.sha256 || report.signal.source_bytes!=artifact.byte_count
        || report.normalization!="none" || report.runtime_qualified || report.publication_authority!="none"
        || report.accepted_pcm.integrated_loudness.unit!=crate::audio_signal::AudioSignalUnit::LoudnessUnitsFullScale
        || report.accepted_pcm.true_peak.unit!=crate::audio_signal::AudioSignalUnit::DecibelsTruePeak
    {
        return Err(invalid("selected final-audio QC does not describe this exact complete accepted member and measurement profile"));
    }
    Ok(AudioQc {state:AudioQcState::Observed,receipt_sha256:Some(selected.receipt_sha256.clone()),
        measurement_intent_sha256:Some(report.intent_sha256),
        measurement_configuration_sha256:Some(canonical_sha256(&report.intent.request.configuration)?),
        native_signal_report_sha256:Some(report.accepted_pcm.report_sha256),
        integrated_loudness:Some(Measurement {unit:report.accepted_pcm.integrated_loudness.unit,value:report.accepted_pcm.integrated_loudness.value}),
        true_peak:Some(Measurement {unit:report.accepted_pcm.true_peak.unit,value:report.accepted_pcm.true_peak.value}),
        observation_scope:"current complete final-file audio; no selected subwindow or new measurement execution".into(),
        goal_evaluation:"not evaluated; measurements are not destination goal matches or musical approval".into()})
}
pub(super) fn media(a:&FinalVideoArtifact)->Media {
    Media {width:a.width,height:a.height,frame_count:a.frame_count,frame_rate:a.frame_rate,
        video_interval:a.video_interval,video_duration:a.video_duration,video_codec:a.video_codec.clone(),
        pixel_format:a.pixel_format.clone(),color_primaries:a.color_primaries.clone(),color_transfer:a.color_transfer.clone(),
        color_matrix:a.color_matrix.clone(),color_range:a.color_range.clone(),sample_aspect_ratio:a.sample_aspect_ratio.clone(),
        orientation_degrees:a.orientation_degrees,audio:a.audio.clone(),metadata:a.metadata.clone()}
}
pub(crate) fn prepare(request:&Request,token:&CancellationToken)->Result<Prepared> {
    request.validate()?;
    check(token)?;
    crate::frame_io::ensure_canonical_directory(&request.coordinator_run_directory)?;
    let mut members=Vec::new();
    let mut files=Vec::new();
    let mut parent=None::<String>;
    let mut protected=vec![request.coordinator_run_directory.clone()];
    let mut media_bytes=0u64;
    let mut views=Vec::new();
    for id in &request.selected_variant_ids {
        check(token)?;
        let view=coordinator::accepted(&request.coordinator_run_directory,id,token)?;
        if view.variant_id()!=id.as_str() {return Err(invalid("coordinator returned a different selected variant"));}
        if parent.as_ref().is_some_and(|p|p.as_str()!=view.parent_binding_sha256()) {
            return Err(invalid("selected bundle members do not share the exact accepted clean parent"));
        }
        parent=Some(view.parent_binding_sha256().to_owned());
        let artifact=view.artifact();
        // This checkpoint copies the coordinator's accepted H264 MP4 variants.
        // Clean archival-master adoption and sidecars require their actual owner.
        if artifact.video_codec!="h264" || artifact.byte_count==0 || artifact.byte_count>request.maximum_bundle_bytes {
            return Err(invalid("bundle supports current accepted H264 MP4 variant members within its byte bound"));
        }
        let relative=format!("variants/{id}.mp4");
        let qc=measured_qc(request.final_audio_qc.iter().find(|q|q.variant_id.as_str()==id.as_str()),&view,token)?;
        let completion=view.completion();
        let member=Member {variant_id:id.clone(),role:view.role(),relative_path:relative.clone(),
            sha256:artifact.sha256.clone(),byte_count:artifact.byte_count,media:media(artifact),
            acceptance:Acceptance {accepted_binding_sha256:view.binding_sha256().into(),
                child_plan_sha256:view.child_plan_sha256().into(),completion_id:completion.completion_id.clone(),
                run_manifest_sha256:completion.run_manifest_sha256.clone(),delivery_acceptance_sha256:completion.delivery_acceptance_sha256.clone(),
                producer_lock_sha256:artifact.producer_lock_sha256.clone(),stage_invocation_sha256:artifact.stage_invocation_sha256.clone(),
                stage_checkpoint_sha256:artifact.stage_checkpoint_sha256.clone(),private_report_sha256:artifact.private_report_sha256.clone(),
                configuration_binding_scope:"accepted/native binding transitively includes the exact owner request and resolved plan; not a standalone configuration hash".into(),
                native_media_scope:"current retained native media acceptance reobserved; no new decode or measurement performed".into()},
            audio_qc:qc,creative_review:"pending separate genuine final creative/audio/visual review; no declaration synthesized".into(),
            proof_state:"not_selected; no signature, certificate, invisible mark or timestamp adopted".into()};
        media_bytes=media_bytes.checked_add(artifact.byte_count).ok_or_else(||invalid("bundle byte sum overflow"))?;
        files.push((artifact.locator.clone(),relative,(artifact.sha256.clone(),artifact.byte_count)));
        protected.extend([view.child_run_directory().to_path_buf(),view.parent_run_directory().to_path_buf(),artifact.locator.clone()]);
        views.push(view);
        members.push(member);
    }
    for q in &request.final_audio_qc {protected.push(q.directory.clone());}
    members.sort_by(|a,b|a.variant_id.cmp(&b.variant_id));
    files.sort_by(|a,b|a.1.cmp(&b.1));
    let projected=media_bytes.checked_add(local::bytes(request)?.len() as u64)
        .and_then(|v|v.checked_add(local::DOCUMENT_BYTES)).ok_or_else(||invalid("bundle document allowance overflow"))?;
    if projected>request.maximum_bundle_bytes {return Err(invalid("selected media and bounded bundle documents exceed maximum_bundle_bytes"));}
    let plan=Plan {schema:PLAN_SCHEMA.into(),request_sha256:canonical_sha256(request)?,
        parent_binding_sha256:parent.ok_or_else(||invalid("bundle selected no accepted parent"))?,
        public_metadata:request.public_metadata.clone(),members,projected_package_bytes:projected,
        package_size_basis:"actual selected member bytes plus actual private request bytes and a 2 MiB manifest allowance; logical bytes, not allocated blocks".into(),
        publication_ready:false,publication_authority:"none; integrity completion is not publishing approval".into(),native_qualified:false,
        publication_gates:"destination goals and metadata requirements, final creative/audio/visual review and explicit manual publication remain separate pending gates".into()};
    local::bytes(&plan)?;
    for view in &views {view.recheck(token)?;}
    check(token)?;
    Ok(Prepared {plan,files,protected})
}
pub fn plan(request:&Request,token:&CancellationToken)->Result<Plan> {Ok(prepare(request,token)?.plan)}
pub(crate) fn manifest(plan:&Plan)->Result<Manifest> {
    Ok(Manifest {schema:MANIFEST_SCHEMA.into(),
        bundle_id:canonical_sha256(&("aniflow.media-bundle-identity/v1",plan))?,
        plan:plan.clone(),integrity_state:"complete_exact_selected_members; not_publication_approval".into()})
}
