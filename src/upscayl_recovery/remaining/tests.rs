//! Authored synthetic arithmetic controls; not executed in this session.
use super::*;
use serde_json::json;
fn request() -> declared::Request {
    let prerequisites=["ffmpeg","ffprobe","upscayl","model","runtime"]
        .map(|role| json!({"role":role,"state":"unverified"}));
    declared::Request::from_json_slice(&serde_json::to_vec(&json!({
        "schema":declared::REQUEST_SCHEMA,
        "source":{"width":1,"height":1,"frame_count":2,"frame_rate_numerator":25,"frame_rate_denominator":1},
        "native_scale":4,"output_scale":2,"frames_per_checkpoint":1,"selected_component_bytes":0,
        "placement":{"extracted":"work","upscaled":"work","assembly":"work","components":"work"},
        "filesystems":[{"id":"work","available_bytes":null,"reserve_bytes":100,"other_existing_bytes":11}],
        "existing_frame_claims":{"extracted_frames":0,"extracted_bytes":0,"upscaled_frames":0,"upscaled_bytes":0},
        "additional_allowances":{"source_copy_bytes":7,"master_bytes":13,"delivery_bytes":17,"mux_and_faststart_bytes":19,"future_retained_failure_bytes":23},
        "prerequisites":prerequisites
    })).unwrap()).unwrap()
}
fn token(request: &declared::Request, bytes: u64) -> ValidatedCredit {
    ValidatedCredit { profile:Profile::Ncnn,source: request.source.clone(), native_scale: request.native_scale,
        output_scale: request.output_scale, frames_per_checkpoint: request.frames_per_checkpoint,
        units: vec![Unit { frames: 1, bytes }],
        summary: VerifiedSummary { plan_sha256:"a".repeat(64), manifest_sha256:"b".repeat(64),
            current_configuration_sha256:"c".repeat(64), checked_stages:3,uncredited_stages:1,
            verified_checkpoint_units:1,verified_accepted_pngs:1,verified_accepted_png_bytes:bytes },
        limits:Limits::default(),cost:Cost {read_bytes:0,evidence_bytes:0,files:0,entries:0,elapsed_milliseconds:0} }
}
#[test]
fn actual_bytes_reduce_one_copy_only_and_existing_allocation_is_not_subtracted_twice() {
    let mut r = request();
    let fresh = declared::estimate(&r).unwrap();
    let old = fresh.filesystems[0].fresh_additional_allowance_bytes;
    r.filesystems[0].available_bytes = Some(old - 5 + 100);
    let report = token(&r, 5).remaining_estimate(&r).unwrap();
    assert_eq!(report.verified_single_copy_credit_bytes,5);
    assert_eq!(report.filesystems[0].remaining_additional_allowance_bytes,old-5);
    assert_eq!(report.filesystems[0].verified_already_allocated_png_bytes,5);
    assert_eq!(report.filesystems[0].declared_other_existing_bytes,11);
    assert_eq!(report.filesystems[0].required_free_after_verified_credit_bytes,old-5+100);
    assert_eq!(report.filesystems[0].planning_fits_declared_free_after_verified_credit,Some(true));
    for item in &report.items {
        if item.role != "upscaled-candidate-and-accepted-pngs" {
            assert_eq!(item.verified_single_copy_credit_bytes,0);
            assert_eq!(item.fresh_additional_allowance_bytes,item.remaining_additional_allowance_bytes);
        }
    }
    assert!(!report.processing_authorized && !report.free_space_observed && !report.native_qualified);
}
#[test]
fn byte_credit_is_capped_and_two_candidate_failure_copies_remain() {
    let r = request();
    let png = declared::estimate(&r).unwrap().geometry.output_png_allowance_bytes;
    let report = token(&r,png*20).remaining_estimate(&r).unwrap();
    assert_eq!(report.verified_single_copy_credit_bytes,png);
    let output = report.items.iter().find(|i|i.role=="upscaled-candidate-and-accepted-pngs").unwrap();
    assert_eq!(output.fresh_additional_allowance_bytes,6*png);
    assert_eq!(output.remaining_additional_allowance_bytes,5*png);
    assert_eq!(report.filesystems[0].verified_already_allocated_png_bytes,png*20);
}
#[test]
fn caller_claims_clock_geometry_partition_and_scale_cannot_rebind_token() {
    for mutation in 0..7 {
        let original=request();
        let credit=token(&original,5);
        let mut changed=original;
        match mutation {
            0=>changed.source.frame_rate_numerator=24,
            1=>changed.source.width=2,
            2=>changed.source.frame_count=1,
            3=>changed.output_scale=3,
            4=>changed.frames_per_checkpoint=2,
            5=>{changed.existing_frame_claims.extracted_frames=1;changed.existing_frame_claims.extracted_bytes=1;},
            _=>{changed.existing_frame_claims.upscaled_frames=1;changed.existing_frame_claims.upscaled_bytes=1;},
        }
        assert_eq!(credit.remaining_estimate(&changed).unwrap_err().category(),ErrorCategory::Configuration);
    }
}
#[test]
fn zero_owner_accepted_units_provide_no_credit_even_with_full_manifest_history() {
    let r=request();
    let mut credit=token(&r,5);
    credit.units.clear();
    credit.summary.verified_checkpoint_units=0;
    credit.summary.verified_accepted_pngs=0;
    credit.summary.verified_accepted_png_bytes=0;
    let report=credit.remaining_estimate(&r).unwrap();
    assert_eq!(report.verified_single_copy_credit_bytes,0);
    for item in &report.items { assert_eq!(item.fresh_additional_allowance_bytes,item.remaining_additional_allowance_bytes); }
}

// Request-wire and redaction controls, authored but not run.
use serde_json::Value;
fn example()->Value {serde_json::from_slice(include_bytes!("../../../docs/contracts/examples/upscayl-storage-remaining-request-v1.example.json")).unwrap()}
#[test]
fn request_requires_objects_string_enums_present_nullables_and_zero_claims() {
    let good=example();
    assert!(request::Request::from_json_slice(&serde_json::to_vec(&good).unwrap()).is_ok());
    for mutation in 0..9 {
        let mut value=good.clone();
        match mutation {
            0=>value["execution_bounds"]=json!([1,2,3,4,5,6]),
            1=>value["checkpoint_observation_limits"]=json!([1,1,1,1,1,1,1]),
            2=>value["estimate"]["source"]=json!([1,1,1,25,1]),
            3=>value["estimate"]["prerequisites"][0]["state"]=json!({"unverified":null}),
            4=>{value["estimate"]["filesystems"][0].as_object_mut().unwrap().remove("available_bytes");},
            5=>value["run_directory"]=json!("/private-canary/../bad"),
            6=>value["source_video"]=json!("private-canary"),
            7=>value["estimate"]["existing_frame_claims"]=json!({"extracted_frames":0,"extracted_bytes":0,"upscaled_frames":1,"upscaled_bytes":1}),
            _=>value["execution_bounds"]["maximum_stdout_bytes"]=json!("/private-canary"),
        }
        let failure=request::Request::from_json_slice(&serde_json::to_vec(&value).unwrap()).unwrap_err();
        assert_eq!(failure.category(),ErrorCategory::Configuration);
        assert!(!failure.message().contains("private-canary"));
    }
}
#[test]
fn duplicate_fields_and_oversize_documents_are_not_normalized_away() {
    let bytes=serde_json::to_string(&example()).unwrap();
    let duplicated=bytes.replacen("\"schema\":","\"schema\":\"aniflow.upscayl-storage-remaining-request/v1\",\"schema\":",1);
    assert!(request::Request::from_json_slice(duplicated.as_bytes()).is_err());
    assert!(request::Request::from_json_slice(&vec![b' ';request::MAXIMUM_REQUEST_BYTES+1]).is_err());
}

#[test]fn cpu_credit_uses_distinct_schema_and_never_rebinds_as_ncnn_with_matching_geometry(){
    let mut selected=request();selected.schema=declared::CPU_REQUEST_SCHEMA.into();
    selected.native_scale=4;selected.output_scale=4;selected.frames_per_checkpoint=2;
    for role in &mut selected.prerequisites{if role.role=="upscayl"{role.role="python".into();}}
    selected.validate().unwrap();
    let mut credit=token(&selected,5);credit.profile=Profile::Cpu;
    let report=credit.remaining_estimate(&selected).unwrap();
    assert_eq!(report.schema,CPU_REPORT_SCHEMA);assert_eq!(report.fresh.schema,declared::CPU_REPORT_SCHEMA);
    assert_eq!(report.verified_single_copy_credit_bytes,5);
    assert!(!report.processing_authorized&&!report.native_qualified&&!report.free_space_observed);
    let mut credit=token(&selected,5);credit.profile=Profile::Cpu;
    selected.schema=declared::REQUEST_SCHEMA.into();
    for role in &mut selected.prerequisites{if role.role=="python"{role.role="upscayl".into();}}
    selected.validate().unwrap();assert!(credit.remaining_estimate(&selected).is_err());
    // Synthetic private arithmetic token only, never a claim of native acceptance.
}
#[test]fn absent_cpu_native_units_cannot_become_credit_from_caller_stage_weights(){
    let accepted=std::collections::BTreeMap::new();let token=CancellationToken::default();
    let budget=Budget::new(Limits::default(),&token).unwrap();
    let(units,frames,bytes)=current_units(&accepted,[("cpu_chunk_000000",2),("collect_cpu_chunks",2)],
        Profile::Cpu,&budget).unwrap();
    assert!(units.is_empty());assert_eq!((frames,bytes),(0,0));
}
