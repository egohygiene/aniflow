//! Pure/synthetic refusal and projection controls; no native/model acceptance fixture.
use super::*;
use crate::temporal::{RationalTime as R,TimeRange};
use crate::provider::canonical_sha256;
fn configuration()->Configuration{
    Configuration::from_json_slice(br#"{
        "schema":"aniflow.amv-vision-runtime/v1",
        "deployment":{"schema":"aniflow.amv-local-runtime/v1","enabled":true,"python_executable":"/missing/python",
            "endpoint":"127.0.0.1:11434","runtime_version":"0.12.0","model_name":"vision-test:local",
            "model_sha256":"eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            "service_egress_disabled_declared":true,"context_tokens":4096,"output_tokens":512,"timeout_milliseconds":30000},
        "modality":"reviewed_png_frames","maximum_images":8,"maximum_image_bytes":8388608,
        "maximum_total_image_bytes":16777216,"maximum_pixels":16777216,"maximum_request_bytes":33554432,
        "maximum_working_bytes":33554432,"minimum_free_bytes":0
    }"#).unwrap()
}
fn packet()->Packet{
    let mut record=super::super::Packet{schema:"aniflow.amv-evidence-packet/v1".into(),packet_sha256:String::new(),
        context_sha256:"a".repeat(64),artifact_sha256:"b".repeat(64),checkpoint_sha256:"c".repeat(64),frame_count:30,
        frame_rate:R::new(30,1).unwrap(),selected_final_video_interval:TimeRange::new(R::ZERO,R::new(1,1).unwrap()).unwrap(),
        facts:vec![super::super::Fact{fact_id:"video_geometry".into(),record_sha256:"d".repeat(64),
            value:super::super::Value::Geometry{width:2,height:2}}],
        omissions:super::super::omissions(),media_samples:0,full_movie_reviewed:false};
    record.packet_sha256=super::super::packet_hash(&record).unwrap();
    let mut packet=Packet{schema:PACKET_SCHEMA.into(),packet_sha256:String::new(),record_packet:record,
        reference_manifest_sha256:"1".repeat(64),reference_plan_sha256:"2".repeat(64),
        reference_run_manifest_sha256:"3".repeat(64),reference_checkpoint_sha256:"4".repeat(64),
        images:vec![Image{image_id:"sample-00000000".into(),sha256:"5".repeat(64),byte_count:80,width:2,height:2,
            final_frame_ordinal:0,final_pts:R::ZERO,source_interval:TimeRange::new(R::ZERO,R::new(1,30).unwrap()).unwrap(),
            decoded_rgb24_sha256:"6".repeat(64)}],full_movie_reviewed:false,omissions:owner::omissions()};
    packet.packet_sha256=owner::packet_hash(&packet).unwrap();packet
}
fn candidate(p:&Packet,c:&Configuration)->Candidate{
    Candidate{schema:CANDIDATE_SCHEMA.into(),packet_sha256:p.packet_sha256.clone(),declared_identity:c.identity().unwrap(),
        observed_fact_ids:vec!["video_geometry".into()],observed_image_ids:vec!["sample-00000000".into()],
        suggestions:vec![Note{text:"Review this selected composition locally.".into(),citations:vec![Citation{
            fact_id:None,image_id:Some("sample-00000000".into()),final_frame_ordinal:Some(0),final_pts:Some(R::ZERO)}]}],questions:vec![]}
}
#[test]
fn disabled_operation_never_reads_sources_model_host_or_creates_workspace(){
    let request=Request{schema:REQUEST_SCHEMA.into(),enabled:false,source:None,review:None};
    let mut config=configuration();config.schema="deliberately-invalid-disabled".into();
    assert!(!prepare(&request,&config,&CancellationToken::default()).unwrap().enabled);
    let root=tempfile::tempdir().unwrap();let absent=root.path().join("must-remain-absent");
    let result=run(&request,&config,&absent,crate::HostResources{cpu_threads:0,memory_mib:0,storage_mib:0,
        gpu_available:false,network_available:false},&CancellationToken::default()).unwrap();
    assert_eq!(result.telemetry.state,State::Disabled);assert!(!absent.exists());
}
#[test]
fn changed_samples_clock_hash_or_coverage_cannot_pass_even_self_consistent_projection(){
    let p=packet();p.validate().unwrap();
    for change in 0..6 {
        let mut changed=p.clone();
        match change{0=>changed.images[0].sha256="7".repeat(64),1=>changed.images[0].final_pts=R::new(1,30).unwrap(),
            2=>changed.images.push(changed.images[0].clone()),3=>changed.full_movie_reviewed=true,
            4=>changed.images[0].byte_count=8_388_609,_=>changed.images[0].width=16_777_217}
        if change!=0{changed.packet_sha256=owner::packet_hash(&changed).unwrap();}
        assert!(changed.validate().is_err());
    }
}
#[test]
fn exact_selected_frame_and_record_citations_are_required(){
    let p=packet();let config=configuration();let good=candidate(&p,&config);
    assert!(owner::validate(&p,&config,&good).is_ok());
    for change in 0..5{
        let mut bad=good.clone();let cite=&mut bad.suggestions[0].citations[0];
        match change{0=>cite.image_id=Some("unseen".into()),1=>cite.final_frame_ordinal=Some(1),
            2=>cite.final_pts=Some(R::new(1,30).unwrap()),3=>{cite.image_id=None;cite.fact_id=Some("video_geometry".into());},
            _=>bad.observed_image_ids.push("unselected".into())}
        assert!(owner::validate(&p,&config,&bad).is_err());
    }
}
#[test]
fn sample_selection_and_complete_deployment_are_in_sharing_review_context(){
    let p=packet();let c=configuration();let original=owner::review_bindings(&p,&c).unwrap();
    let mut moved=c.clone();moved.deployment.endpoint="127.0.0.2:11434".parse().unwrap();
    assert_eq!(moved.identity().unwrap(),c.identity().unwrap());
    assert_ne!(owner::review_bindings(&p,&moved).unwrap().0,original.0);
    let mut changed=p.clone();changed.images[0].sha256="9".repeat(64);
    changed.packet_sha256=owner::packet_hash(&changed).unwrap();
    let next=owner::review_bindings(&changed,&c).unwrap();
    assert_ne!(next.0,original.0);assert_ne!(next.1,original.1);
}
#[test]
fn finite_modality_raw_pixel_and_request_budgets_change_identity_or_refuse(){
    let c=configuration();let pin=c.identity().unwrap();
    for change in 0..6{
        let mut bad=c.clone();
        match change{0=>bad.maximum_images=9,1=>bad.maximum_image_bytes=8388609,2=>bad.maximum_total_image_bytes=16777217,
            3=>bad.maximum_pixels=16777217,4=>bad.maximum_request_bytes=33554433,_=>bad.maximum_working_bytes=268435457}
        assert!(bad.validate().is_err());
    }
    let mut changed=c;changed.maximum_request_bytes-=1;assert_ne!(changed.identity().unwrap(),pin);
}
#[test]
fn supplied_notes_are_only_path_free_citation_projection_without_runtime_or_approval(){
    let p=packet();let c=configuration();let a=owner::validate(&p,&c,&candidate(&p,&c)).unwrap();
    let json=String::from_utf8(serde_json::to_vec(&a).unwrap()).unwrap();
    assert!(!json.contains("/missing"));assert!(!json.contains("127.0.0.1"));assert!(!json.contains("reviewer"));
    assert_eq!(a.observed_images,p.images);assert!(!a.provider_execution_observed);
    assert!(!a.full_movie_reviewed);assert!(!a.technical_acceptance_authority);
    assert_eq!(a.creative_approval,"not_performed");assert_eq!(a.publication_authority,"none");
}
fn native(p:&Packet,c:&Configuration)->serde_json::Value{
    serde_json::json!({"schema":"aniflow.amv-ollama-vision-result/v1","candidate":candidate(p,c),
        "runtime_version_reported":c.deployment.runtime_version,"model_name_reported":c.deployment.model_name,
        "model_sha256_reported":c.deployment.model_sha256,"vision_capability_reported":true,
        "images_sent":[{"image_id":p.images[0].image_id,"sha256":p.images[0].sha256,"byte_count":80}],
        "request_bytes":10000,"image_bytes":80,"model_calls":1,"input_tokens":100,"output_tokens":30})
}
#[test]
fn native_declarations_cannot_substitute_other_images_model_or_text_only_capabilities(){
    let p=packet();let c=configuration();
    assert!(runtime::accept(&p,&c,serde_json::from_value(native(&p,&c)).unwrap()).is_ok());
    for change in 0..7{
        let mut bad=native(&p,&c);
        match change{0=>bad["vision_capability_reported"]=false.into(),1=>bad["images_sent"][0]["sha256"]="f".repeat(64).into(),
            2=>bad["model_sha256_reported"]="f".repeat(64).into(),3=>bad["image_bytes"]=81.into(),
            4=>bad["request_bytes"]=33554433_u64.into(),5=>bad["model_calls"]=2.into(),_=>bad["input_tokens"]=4097.into()}
        assert!(runtime::accept(&p,&c,serde_json::from_value(bad).unwrap()).is_err());
    }
}
#[test]
fn closed_object_shapes_refuse_positional_notes_and_clock_records(){
    let p=packet();let c=configuration();
    let mut value=serde_json::to_value(candidate(&p,&c)).unwrap();value["suggestions"][0]["citations"][0]["final_pts"]=serde_json::json!([0,1]);
    assert!(Candidate::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    for key in ["fact_id","image_id","final_frame_ordinal","final_pts"] {
        let mut value=serde_json::to_value(candidate(&p,&c)).unwrap();
        let cite=&mut value["suggestions"][0]["citations"][0];
        cite["fact_id"]="video_geometry".into();cite["image_id"]=serde_json::Value::Null;
        cite["final_frame_ordinal"]=serde_json::Value::Null;cite["final_pts"]=serde_json::Value::Null;
        cite.as_object_mut().unwrap().remove(key);
        assert!(Candidate::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    }
    let mut value=serde_json::to_value(&p).unwrap();value["images"][0]["source_interval"]["start"]=serde_json::json!([0,1]);
    assert!(Packet::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
    assert!(Request::from_json_slice(br#"["aniflow.amv-vision-request/v1",false,null,null]"#).is_err());
}
#[test]
fn saved_self_consistent_packet_never_mints_current_native_or_review_authority(){
    let p=packet();let c=configuration();
    let request=Request{schema:REQUEST_SCHEMA.into(),enabled:false,source:None,review:None};
    assert!(validate_candidate(&request,&c,&p,&candidate(&p,&c),&CancellationToken::default()).is_err());
    let mut hashable=p.clone();hashable.packet_sha256.clear();
    assert_eq!(canonical_sha256(&hashable).unwrap(),p.packet_sha256);
}
