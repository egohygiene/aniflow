//! Authored synthetic predicates/identity controls; no native accepted run.
use super::*;
pub(crate) fn operation(sixteen:bool)->Operation{
    let mut op=crate::master_finishing::tests::fixture();
    let p=&mut op.intent.payload;
    p.artifact.frame_count=30;
    p.artifact.frame_rate=RationalTime::new(30,1).unwrap();
    p.artifact.video_interval.start=RationalTime::ZERO;
    p.artifact.video_interval.end=RationalTime::new(1,1).unwrap();
    p.source.artifacts=vec![p.artifact.clone()];
    p.request.schema="aniflow.master-finishing-request/v3".into();
    p.request.configuration.schema="aniflow.master-finishing-configuration/v3".into();
    p.request.configuration.profile=profile::Profile{
        schema:profile::SCHEMA_TEMPORAL.into(),
        processing_precision:if sixteen{profile::TEMPORAL_PRECISION16}else{profile::TEMPORAL_PRECISION8}.into(),
        spatial:None,color:None,lut3d:None,
        temporal:Some(Profile{schema:SCHEMA.into(),cuts:vec![15],
            deflicker:Some(Deflicker{window:5,mode:crate::deflicker_preview::Mode::Median}),
            denoise:Some(AdaptiveDenoise{window:5,threshold_a_thousandths:20,threshold_b_thousandths:40}),
            maximum_segment_bytes:134_217_728,buffer_admission_bytes:1_073_741_824})};
    p.profile_sha256=p.request.configuration.profile.identity_sha256().unwrap();
    p.filter=p.request.configuration.profile.filter().unwrap();
    op.intent.schema="aniflow.master-finishing-intent/v3".into();
    op.intent.intent_sha256=canonical_sha256(&op.intent.payload).unwrap();
    op.schema="aniflow.master-finishing-operation/v3".into();
    op.validate().unwrap();op
}
#[test]
fn cuts_partition_the_entire_original_without_state_crossing_or_frame_loss(){
    let op=operation(false);let t=op.intent.payload.request.configuration.profile.temporal.as_ref().unwrap();
    assert_eq!(t.segments(30).unwrap(),vec![(0,15),(15,30)]);
    for cuts in [vec![0],vec![15,15],vec![20,10],vec![30],vec![1],vec![29]]{
        let mut bad=t.clone();bad.cuts=cuts;assert!(bad.segments(30).is_err());
    }
}
#[test]
fn temporal_windows_thresholds_and_buffer_admission_do_not_silently_expand(){
    let op=operation(false);let t=op.intent.payload.request.configuration.profile.temporal.as_ref().unwrap();
    for mutation in 0..6{
        let mut bad=t.clone();
        match mutation{0=>bad.deflicker.as_mut().unwrap().window=4,
            1=>bad.denoise.as_mut().unwrap().window=3,
            2=>bad.denoise.as_mut().unwrap().threshold_a_thousandths=0,
            3=>bad.denoise.as_mut().unwrap().threshold_b_thousandths=19,
            4=>bad.maximum_segment_bytes=0,_=>bad.cuts=(1..=32).collect()}
        assert!(bad.validate().is_err());
    }
    let mut bad=t.clone();bad.buffer_admission_bytes=1;
    assert!(bad.buffer_bytes(&op.intent.payload.artifact,false).is_err());
}
#[test]
fn new_temporal_wire_is_explicit_and_legacy_none_encoding_stays_unchanged(){
    let op=operation(false);
    let request=&op.intent.payload.request;
    assert_eq!(Request::from_json_slice(&canonical_json_bytes(request).unwrap()).unwrap(),*request);
    assert_eq!(op.reference().version,"3.0.0");
    let mut raw=serde_json::to_value(crate::master_finishing::tests::fixture().intent.payload.request).unwrap();
    assert!(raw["configuration"]["profile"].get("temporal").is_none());
    raw["configuration"]["profile"]["temporal"]=serde_json::Value::Null;
    assert!(Request::from_json_slice(&canonical_json_bytes(&raw).unwrap()).is_err());
}
#[test]
fn sixteen_bit_intermediate_refuses_eight_bit_effects_and_keeps_rgb8_output(){
    let op=operation(true);let p=&op.intent.payload.request.configuration.profile;
    let filter=p.filter().unwrap();
    assert!(filter.contains("format=pix_fmts=yuv444p16le"));
    assert!(filter.ends_with("format=pix_fmts=bgr0,setsar=1"));
    assert!(filter.find("deflicker=").unwrap()<filter.find("atadenoise=").unwrap());
    let mut bad=p.clone();bad.color=crate::master_finishing::tests::fixture().intent.payload.request.configuration.profile.color;
    assert!(bad.validate().is_err());
    assert!(p.precision_scope().contains("RGB8 output"));
}
#[test]
fn exact_fractional_join_clock_has_no_decimal_rate_or_interpolation(){
    let mut a=operation(false).intent.payload.artifact;
    a.frame_rate=RationalTime::new(30_000,1001).unwrap();
    assert_eq!(join_filter(&a).unwrap(),"settb=expr=1001/30000,setpts=N,format=pix_fmts=bgr0,setsar=1");
}
#[test]
fn changing_a_cut_or_filter_invalidates_identity_even_if_filter_text_is_reused(){
    let op=operation(false);let mut changed=op.clone();
    changed.intent.payload.request.configuration.profile.temporal.as_mut().unwrap().cuts=vec![10,20];
    assert_eq!(changed.intent.payload.request.configuration.profile.filter().unwrap(),op.intent.payload.filter);
    assert_ne!(changed.intent.payload.request.configuration.profile.identity_sha256().unwrap(),op.intent.payload.profile_sha256);
    changed.intent.intent_sha256=canonical_sha256(&changed.intent.payload).unwrap();
    assert!(changed.validate().is_err());
}
#[test]
fn forged_segment_ranges_totals_and_qualification_are_not_current_evidence(){
    let op=operation(false);let p=&op.intent.payload;
    let mut e=Evidence{schema:"aniflow.master-temporal-evidence/v1".into(),
        source_sha256:p.artifact.sha256.clone(),profile_sha256:p.profile_sha256.clone(),
        segments:vec![SegmentEvidence{first_frame:0,frame_count:15,relative_path:"segment-00.mp4".into(),sha256:"a".repeat(64),byte_count:100,frame_period:RationalTime::new(1,30).unwrap()},
            SegmentEvidence{first_frame:15,frame_count:15,relative_path:"segment-01.mp4".into(),sha256:"b".repeat(64),byte_count:100,frame_period:RationalTime::new(1,30).unwrap()}],
        segment_bytes:200,declared_filter_buffer_bytes:p.request.configuration.profile.temporal.as_ref().unwrap().buffer_bytes(&p.artifact,false).unwrap(),
        exact_join_filter:join_filter(&p.artifact).unwrap(),
        scope:"recorded isolated-shot native observations plus independently checked final media; no fresh segment execution or creative qualification".into(),
        native_qualified:false,creative_approval:false};
    e.validate(&op).unwrap();e.segments[1].first_frame=14;assert!(e.validate(&op).is_err());
    e.segments[1].first_frame=15;e.segment_bytes=199;assert!(e.validate(&op).is_err());
    e.segment_bytes=200;e.creative_approval=true;assert!(e.validate(&op).is_err());
}
