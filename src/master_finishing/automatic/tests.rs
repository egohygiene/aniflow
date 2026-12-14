//! Authored synthetic controls, NOT RUN; no native/host/creative evidence.
use super::*;
use crate::temporal::RationalTime;
fn fixture()->Plan{
    let old=super::super::tests::fixture().intent.payload;
    let mut tools=old.request.configuration.tools.clone();
    tools.timeout_milliseconds=120_000;tools.maximum_capture_bytes=4_194_304;
    let request=Request{schema:REQUEST_SCHEMA.into(),source_run_directory:old.request.source_run_directory,
        artifact_id:old.artifact.artifact_id.clone(),tools,
        provider_executable:old.request.provider_executable,maximum_samples:16,
        look:Look::Neutral,gray_world_balance:true};
    let mut artifact=old.artifact;artifact.frame_count=64;
    artifact.frame_rate=RationalTime::new(30,1).unwrap();
    let mut source=old.source;source.artifacts=vec![artifact.clone()];
    let bound=16*4096+65_536;
    let pins=[(request.tools.ffmpeg.sha256.clone(),4096),(request.tools.ffprobe.sha256.clone(),4096)];
    let working=working(&artifact,&pins,bound).unwrap();
    let mut p=Plan{schema:PLAN_SCHEMA.into(),plan_sha256:String::new(),request,source,artifact,
        tools:pins,provider:("c".repeat(64),4096),stride:4,sample_count:16,
        maximum_trace_bytes:bound,maximum_working_bytes:working,source_mutation:false,creative_approval:false};
    p.plan_sha256=canonical_sha256(&p).unwrap();p.validate().unwrap();p
}
fn trace(p:&Plan)->String{
    let mut s=String::new();for n in 0..p.sample_count{
        let original=n*p.stride;
        s.push_str(&format!("frame:{n} pts:{} pts_time:{:.6}\nlavfi.signalstats.YAVG=126\nlavfi.signalstats.UAVG=128\nlavfi.signalstats.VAVG=128\nlavfi.signalstats.HUEAVG=nan\n",original*1000,original as f64/30.0));
    }s
}
#[test]
fn sampled_source_clock_and_complete_membership_are_required(){
    let p=fixture();let raw=trace(&p);let samples=samples::parse(raw.as_bytes(),&p).unwrap();
    assert_eq!(samples.len(),16);assert_eq!(samples[15].original_frame,60);
    assert!(samples::parse(raw.replace("pts_time:2.000000","pts_time:2.500000").as_bytes(),&p).is_err());
    let truncated=raw.rfind("frame:").unwrap();
    assert!(samples::parse(&raw.as_bytes()[..truncated],&p).is_err());
}
#[test]
fn missing_duplicate_or_nonfinite_selected_channels_refuse(){
    let p=fixture();let raw=trace(&p);
    for bad in [raw.replace("YAVG=126","YAVG=NaN"),
        raw.replace("UAVG=128\n",""),raw.replace("VAVG=128","VAVG=128\nlavfi.signalstats.VAVG=128")]{
        assert!(samples::parse(bad.as_bytes(),&p).is_err());
    }
    assert!(samples::parse(b"arbitrary tool diagnostic",&p).is_err());
}
#[test]
fn global_gray_world_is_bounded_and_is_never_quality_approval(){
    let p=fixture();let mut samples=samples::parse(trace(&p).as_bytes(),&p).unwrap();
    let neutral=palette::derive(&samples,&p.request).unwrap();
    assert!(neutral.gains.iter().all(|g|(*g-1.0).abs()<1e-9));
    samples[0].u_average=255.0;samples[0].v_average=0.0;
    let a=palette::derive(&samples,&p.request).unwrap();
    assert!(a.gains.iter().all(|g|(0.8..=1.25).contains(g)));
    assert_eq!(a.assumption,ASSUMPTION);assert!(!p.creative_approval);
}
#[test]
fn selected_look_produces_a_deterministic_compatible_cube_and_ordinary_request(){
    let p=fixture();let samples=samples::parse(trace(&p).as_bytes(),&p).unwrap();
    let mut warm=p.request.clone();warm.look=Look::Warm;
    let a=palette::derive(&samples,&warm).unwrap();assert!(a.gains[0]>a.gains[2]);
    let first=palette::cube(&a).unwrap();assert_eq!(first,palette::cube(&a).unwrap());
    assert_eq!(super::super::lut::parse(&first).unwrap(),17);
    let root=std::path::Path::new("/synthetic/automatic-look");
    let request=operation::finishing(&p,root,&first).unwrap();
    assert_eq!(request.schema,"aniflow.master-finishing-request/v2");
    assert_eq!(request.configuration.profile.lut3d.unwrap().file,root.join("look.cube"));
}
#[test]
fn rehashed_underdeclared_work_or_unbounded_capture_cannot_change_plan_semantics(){
    let p=fixture();for which in 0..3{let mut bad=p.clone();
        match which{0=>bad.maximum_working_bytes=1,1=>bad.stride=1,_=>bad.creative_approval=true}
        bad.plan_sha256.clear();bad.plan_sha256=canonical_sha256(&bad).unwrap();
        assert!(bad.validate().is_err());
    }
    let mut r=p.request.clone();r.tools.maximum_capture_bytes=1024;
    let token=CancellationToken::default();token.cancel();
    assert!(plan(&r,&token).is_err());
}
#[test]
fn fixed_native_arguments_cannot_retime_audio_or_select_an_external_filter(){
    let p=fixture();let args=arguments(&p).iter().map(|v|v.to_string_lossy().into_owned()).collect::<Vec<_>>();
    assert!(args.windows(2).any(|a|a==["-frames:v","16"]));
    assert!(args.iter().any(|s|s.contains("select=not(mod(n\\,4))")));
    for forbidden in ["-c:a","-ar","-ac","-r","-ss","-shortest"]{assert!(!args.iter().any(|v|v==forbidden));}
    let mut value=serde_json::to_value(&p.request).unwrap();value["filter"]=serde_json::json!("arbitrary");
    assert!(Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
}
#[test]
fn incomplete_private_preparation_is_not_adopted_or_rendered(){
    let root=tempfile::tempdir().unwrap();
    let pin=Pin{schema:"aniflow.automatic-color-pin/v1".into(),directory:root.path().canonicalize().unwrap(),receipt_sha256:"a".repeat(64)};
    std::fs::write(root.path().join("look.cube"),b"partial").unwrap();
    assert!(inspect(&pin,&CancellationToken::default()).is_err());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),1);
}
