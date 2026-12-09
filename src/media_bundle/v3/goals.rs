use super::*;
use crate::delivery_audio::{final_qc,policy_check,presented_window};
use crate::destination::{self,MediaFacts,MediaInput,MediaObservation};
use crate::music_video_recipe::finishing::coordinator::{self,AcceptedVariant};
use crate::provider::canonical_sha256;

fn qc(selection:&QcSelection,view:&AcceptedVariant,token:&CancellationToken)->Result<final_qc::FinalAudioQcReport> {
    let report=final_qc::observe(&selection.directory,&selection.receipt_sha256,token)?;
    let artifact=view.artifact();
    if report.intent.request.source_run_directory.as_path()!=view.child_run_directory()
        ||report.intent.request.artifact_id!=artifact.artifact_id
        ||report.intent.completion!=*view.completion()
        ||!super::super::owner::same_subject(&report.intent.artifact,artifact)
        ||report.signal.source_sha256!=artifact.sha256||report.signal.source_bytes!=artifact.byte_count
        ||report.normalization!="none"||report.runtime_qualified||report.publication_authority!="none"
    {return Err(invalid("goal QC does not bind this complete current native child, final media and configuration"));}
    Ok(report)
}
/// The native owner only admits the entire exact presented interval. A complete
/// decoded meter with a nonpresented AAC tail never substitutes for that view.
pub(super) fn exact_scope(request:Option<presented_window::PresentedWindowSelection>,signal_window:bool,
    decoded_tail:bool,artifact_interval:crate::temporal::TimeRange,signal_interval:crate::temporal::TimeRange,
    window_interval:Option<crate::temporal::TimeRange>)->Result<Option<MetricScope>> {
    if request.is_some()!=signal_window||signal_window!=window_interval.is_some()||signal_interval!=artifact_interval {
        return Err(invalid("goal QC window selection differs from exact native evidence"));
    }
    match request {
        Some(presented_window::PresentedWindowSelection::ExactPresentedAudio)
            if window_interval==Some(artifact_interval)&&signal_interval==artifact_interval
            =>Ok(Some(MetricScope::ExactCompletePresentedAudio)),
        Some(_)=>Err(invalid("goal evidence is not the entire accepted presented audio interval")),
        None if decoded_tail=>Ok(None),
        None=>Ok(Some(MetricScope::CompleteDecodedAudioWithoutTail)),
    }
}
pub(super) fn metric_scope(report:&final_qc::FinalAudioQcReport)->Result<Option<MetricScope>> {
    if report.intent.request.presented_window!=report.intent.signal_request.presented_window {
        return Err(invalid("goal QC request and resolved window selection differ"));
    }
    let audio=report.intent.artifact.audio.as_ref().ok_or_else(||invalid("goal QC subject has no real audio"))?;
    let scope=exact_scope(report.intent.request.presented_window,report.signal.presented_window.is_some(),
        report.signal.decoded_audio_tail.is_some(),audio.interval,report.signal.source_audio_extent,
        report.signal.presented_window.as_ref().map(|window|window.source_audio_extent))?;
    if scope.is_some(){presented_window::policy_meter(report)?;}
    Ok(scope)
}
fn input(view:&AcceptedVariant,qc:Option<&QcSelection>)->MediaInput {
    match qc {
        Some(pin)=>MediaInput::AcceptedVideoWithQc {run_directory:view.child_run_directory().into(),
            artifact_id:view.artifact().artifact_id.clone(),qc_directory:pin.directory.clone(),
            qc_receipt_sha256:pin.receipt_sha256.clone()},
        None=>MediaInput::AcceptedVideo {run_directory:view.child_run_directory().into(),artifact_id:view.artifact().artifact_id.clone()},
    }
}
pub(super) fn subject_matches(observed:&MediaObservation,view_completion:&crate::final_video::FinalVideoHandoff,
    artifact:&crate::final_video::FinalVideoArtifact,expected_qc:Option<&final_qc::FinalAudioQcReport>)->Result<()> {
    if observed.file.sha256!=artifact.sha256||observed.file.byte_count!=artifact.byte_count {
        return Err(invalid("goal subject differs from the current mapped file bytes"));
    }
    let (completion,id)=match &observed.facts {
        MediaFacts::Video{completion,artifact_id} if expected_qc.is_none()=>(completion,artifact_id),
        MediaFacts::VideoWithQc{completion,artifact_id,qc}
            if expected_qc.is_some_and(|expected|qc.as_ref()==expected)=>(completion,artifact_id),
        _=>return Err(invalid("goal observation has different exact native media or QC authority")),
    };
    let selected=completion.artifacts.iter().filter(|a|a.artifact_id==*id).collect::<Vec<_>>();
    if completion!=view_completion||id!=&artifact.artifact_id||selected.len()!=1
        ||observed.file.locator!=selected[0].locator||!super::super::owner::same_subject(selected[0],artifact)
    {return Err(invalid("goal observation differs from the exact native child completion, clock or media profile"));}
    Ok(())
}
fn audio_check(value:&policy_check::Check)->AudioCheck {
    AudioCheck {state:value.state,unit:value.observed.unit,value:value.observed.value.clone(),
        minimum:value.minimum,maximum:value.maximum}
}
pub(super) fn projected_audio(evaluation:&policy_check::Evaluation,assessment_sha256:String,scope:MetricScope)->AudioGoal {
    let checks=[evaluation.integrated_loudness.state,evaluation.true_peak.state];
    let state=if checks.contains(&policy_check::State::OutsideTarget){GoalState::OutsideTarget}
        else if checks.contains(&policy_check::State::MissingEvidence){GoalState::Unavailable}
        else{GoalState::Matches};
    AudioGoal {state,reason:AudioReason::Compared,policy_sha256:Some(evaluation.policy_sha256.clone()),
        assessment_sha256:Some(assessment_sha256),metric_scope:Some(scope),
        integrated_loudness:Some(audio_check(&evaluation.integrated_loudness)),true_peak:Some(audio_check(&evaluation.true_peak))}
}
fn audio(selection:&GoalSelection,view:&AcceptedVariant,report:Option<&final_qc::FinalAudioQcReport>,
    token:&CancellationToken)->Result<AudioGoal> {
    let mut result=AudioGoal {state:GoalState::Pending,reason:AudioReason::NotSelected,policy_sha256:None,
        assessment_sha256:None,metric_scope:None,integrated_loudness:None,true_peak:None};
    let Some(policy)=&selection.audio_policy else{return Ok(result);};
    result.policy_sha256=Some(policy.identity_sha256()?);
    if view.artifact().audio.is_none(){result.state=GoalState::Unavailable;result.reason=AudioReason::SilentSubject;return Ok(result);}
    let Some(report)=report else{result.reason=AudioReason::MissingGoalQc;return Ok(result);};
    let Some(scope)=metric_scope(report)? else {
        result.state=GoalState::Unavailable;result.reason=AudioReason::DecodedTailUnverified;return Ok(result);
    };
    let request=policy_check::Request {schema:"aniflow.audio-policy-check-request/v1".into(),
        input:input(view,selection.final_audio_qc.as_ref()),policy:policy.clone()};
    let assessed=policy_check::assess(&request,token)?;
    subject_matches(&assessed.subject,view.completion(),view.artifact(),Some(report))?;
    if assessed.request!=request||assessed.subject.input!=request.input||assessed.evaluation.policy_sha256!=policy.identity_sha256()?||assessed.evaluation.runtime_qualified
        ||assessed.evaluation.creative_approval!="not_performed"||assessed.evaluation.publication_authority!="none"
    {return Err(invalid("audio policy owner returned a different goal or approval scope"));}
    policy_check::recheck(&assessed,token)?;
    Ok(projected_audio(&assessed.evaluation,assessed.assessment_sha256,scope))
}
fn destination(selection:&GoalSelection,view:&AcceptedVariant,report:Option<&final_qc::FinalAudioQcReport>,
    token:&CancellationToken)->Result<DestinationGoal> {
    let Some(selected)=&selection.destination else {return Ok(DestinationGoal {state:GoalState::Pending,destination:None,
        profile_sha256:None,preflight_sha256:None,evaluated_on:None,disposition:None,checks:Vec::new()});};
    let request=destination::PreflightRequest {schema:"aniflow.destination-preflight-request/v1".into(),
        input:input(view,selection.final_audio_qc.as_ref()),profile:selected.profile.clone(),evaluated_on:selected.evaluated_on};
    let preflight=destination::preflight(&request,token)?;
    subject_matches(&preflight.payload.media,view.completion(),view.artifact(),report)?;
    if preflight.payload.request!=request||preflight.payload.media.input!=request.input||preflight.payload.profile_sha256!=canonical_sha256(&selected.profile)?
        ||preflight.payload.creative_approval!="not_performed"||preflight.payload.publication_authority!="none"
        ||preflight.payload.requirement_authority!="operator_supplied_dated_requirements; not independently verified live platform policy"
    {return Err(invalid("destination owner returned different requirements or approval authority"));}
    destination::recheck(&preflight,token)?;
    Ok(projected_destination(&preflight,selected))
}
pub(super) fn projected_destination(preflight:&destination::PreflightReport,selected:&DestinationSelection)->DestinationGoal {
    DestinationGoal {state:match preflight.payload.disposition {
        destination::PreflightDisposition::MatchesSuppliedProfile=>GoalState::Matches,
        destination::PreflightDisposition::NeedsChanges=>GoalState::OutsideTarget,
        destination::PreflightDisposition::MissingEvidence=>GoalState::Unavailable},
        destination:Some(selected.profile.destination),profile_sha256:Some(preflight.payload.profile_sha256.clone()),
        preflight_sha256:Some(preflight.preflight_sha256.clone()),evaluated_on:Some(selected.evaluated_on),
        disposition:Some(preflight.payload.disposition),checks:preflight.payload.checks.iter()
            .map(|c|DestinationCheck{id:c.id.clone(),state:c.state}).collect()}
}
pub(crate) fn observe(root:&std::path::Path,selection:&GoalSelection,token:&CancellationToken)->Result<VariantGoals> {
    check(token)?;
    let view=coordinator::accepted(root,&selection.variant_id,token)?;
    let report=selection.final_audio_qc.as_ref().map(|pin|qc(pin,&view,token)).transpose()?;
    if let Some(report)=&report {metric_scope(report)?;}
    let evaluated_audio=audio(selection,&view,report.as_ref(),token)?;
    let evaluated_destination=destination(selection,&view,report.as_ref(),token)?;
    view.recheck(token)?;
    if let Some(pin)=&selection.final_audio_qc {
        if Some(qc(pin,&view,token)?)!=report{return Err(invalid("current goal QC changed during evaluation"));}
    }
    check(token)?;
    Ok(VariantGoals {variant_id:selection.variant_id.clone(),variant_binding_sha256:view.binding_sha256().into(),parent_binding_sha256:view.parent_binding_sha256().into(),
        subject_sha256:view.artifact().sha256.clone(),subject_bytes:view.artifact().byte_count,
        native_completion_id:view.completion().completion_id.clone(),native_plan_sha256:view.child_plan_sha256().into(),
        goal_selection_sha256:canonical_sha256(selection)?,qc_receipt_sha256:selection.final_audio_qc.as_ref().map(|q|q.receipt_sha256.clone()),
        qc_configuration_sha256:report.as_ref().map(|q|canonical_sha256(&q.intent.request.configuration)).transpose()?,
        audio:evaluated_audio,destination:evaluated_destination,
        authority:"current exact-subject numeric/supplied-requirement checks only; no meter accuracy, live platform, musical, human or publication approval".into()})
}
