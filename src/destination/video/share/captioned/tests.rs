//! Private synthetic operation fixtures; never native media, preview or approval.
use super::*;
use crate::subtitle_delivery::{CaptionConfiguration,CaptionFont,CaptionMode,CaptionStyle,CaptionSource,CaptionCue,PreviewBinding};
use crate::music_video_recipe::manual::{ManualReview,ReviewDecision};
use crate::provider::canonical_sha256;
fn word(data: &mut [u8], at: usize, value: u16) {
    data[at..at + 2].copy_from_slice(&value.to_be_bytes());
}
fn long(data: &mut [u8], at: usize, value: u32) {
    data[at..at + 4].copy_from_slice(&value.to_be_bytes());
}

/// Synthetic cmap/header carrier only; not an engine-renderable or licensed font.
fn sfnt(format: u16) -> Vec<u8> {
    let subtable = if format == 12 {
        let groups = [(32_u32, 126_u32, 1_u32), (233, 233, 100), (0x1f600, 0x1f600, 101)];
        let mut data = vec![0; 16 + groups.len() * 12];
        word(&mut data, 0, 12);
        let length = data.len() as u32;
        long(&mut data, 4, length);
        long(&mut data, 12, groups.len() as u32);
        for (i, (start, end, glyph)) in groups.iter().copied().enumerate() {
            long(&mut data, 16 + i * 12, start);
            long(&mut data, 20 + i * 12, end);
            long(&mut data, 24 + i * 12, glyph);
        }
        data
    } else {
        let values = [4_u16, 32, 0, 4, 4, 1, 0, 126, 0xffff, 0, 32, 0xffff, 0xffe1, 1, 0, 0];
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    };
    let mut cmap = vec![0; 12];
    word(&mut cmap, 2, 1);
    word(&mut cmap, 4, 3);
    word(&mut cmap, 6, if format == 12 { 10 } else { 1 });
    long(&mut cmap, 8, 12);
    cmap.extend(subtable);
    from_cmap(cmap)
}

fn from_cmap(cmap: Vec<u8>) -> Vec<u8> {
    let mut head = vec![0; 54];
    long(&mut head, 12, 0x5f0f3cf5);
    word(&mut head, 18, 1000);
    word(&mut head, 36, 0);
    word(&mut head, 38, (-200_i16) as u16);
    word(&mut head, 40, 1000);
    word(&mut head, 42, 800);
    let mut hhea = vec![0; 36];
    word(&mut hhea, 10, 600);
    let mut maxp = vec![0; 6];
    word(&mut maxp, 4, 128);
    let tables = [(*b"cmap", cmap), (*b"head", head), (*b"hhea", hhea), (*b"maxp", maxp)];
    let mut data = vec![0; 12 + tables.len() * 16];
    data[0..4].copy_from_slice(b"\0\x01\0\0");
    word(&mut data, 4, tables.len() as u16);
    for (i, (tag, table)) in tables.into_iter().enumerate() {
        while data.len() % 4 != 0 { data.push(0); }
        let offset = data.len() as u32;
        data[12 + i * 16..16 + i * 16].copy_from_slice(&tag);
        long(&mut data, 20 + i * 16, offset);
        long(&mut data, 24 + i * 16, table.len() as u32);
        data.extend(table);
    }
    data
}


pub(crate) fn operation(combined:bool)->(tempfile::TempDir,ShareOperation) {
    let root=tempfile::tempdir().unwrap();let directory=root.path().canonicalize().unwrap();
    let font=sfnt(12);let caption_font=directory.join("caption.ttf");let creator_font=directory.join("creator.ttf");
    std::fs::write(&caption_font,&font).unwrap();std::fs::write(&creator_font,&font).unwrap();
    let mut base=super::super::tests::operation();
    let p=&mut base.intent.payload;
    p.artifact.width=1920;p.artifact.height=1080;p.artifact.frame_count=24;
    p.artifact.frame_rate=crate::temporal::RationalTime::new(24,1).unwrap();
    p.artifact.video_duration=crate::temporal::RationalTime::new(1,1).unwrap();
    p.artifact.video_interval=crate::temporal::TimeRange::new(crate::temporal::RationalTime::ZERO,p.artifact.video_duration).unwrap();
    p.source.artifacts=vec![p.artifact.clone()];
    p.geometry=crate::destination::video::resolve_geometry(1920,1080,&crate::destination::video::GeometryRule::ExactAspect {width:1920,height:1080},false).unwrap();
    p.request.schema=REQUEST_SCHEMA_V2.into();p.request.configuration.tools.delivery_crf=18;
    let settings=p.request.configuration.tools.clone();
    let srt=b"1\n00:00:00,000 --> 00:00:01,000\nliteral : '% e\n";
    let path=directory.join("lyrics.srt");std::fs::write(&path,srt).unwrap();
    let document=crate::timed_text::decode(srt,crate::timed_text::TimedTextFormat::Srt,&crate::timed_text::ImportContext::default()).unwrap().document;
    let audio=crate::audio_analysis::AudioSource {artifact:crate::audio_analysis::AudioArtifactReference {id:"synthetic-audio".into(),sha256:"a".repeat(64),byte_size:96044},
        stream_index:0,sample_rate_hz:48000,channels:1,frame_count:48000,
        origin:crate::audio_analysis::AudioRationalTime {numerator:0,denominator:1},stem:None};
    let delivery=crate::music_video_recipe::lyrics::ManualLyricsDelivery {schema:"aniflow.manual-lyrics-delivery/v1".into(),
        request_sha256:"b".repeat(64),input_sha256:local::hash(srt),audio,timeline_sha256:"c".repeat(64),offset:crate::temporal::RationalTime::ZERO,
        delivery_extent:p.artifact.video_interval,words_review_sha256:"d".repeat(64),timing_review_sha256:"e".repeat(64),
        exports:vec![],render_review:"synthetic; not observed".into(),runtime_qualified:false};
    let lyrics=crate::music_video_recipe::lyrics::ReviewedLyricsRendering {schema:"aniflow.reviewed-lyrics-rendering/v1".into(),
        delivery,document:document.clone(),srt_file:path,srt_sha256:local::hash(srt),srt_byte_count:srt.len() as u64};
    let creator=if combined {
        let mut text=crate::creator_watermark::text::TextSettings::incompris(CaptionFont {file:creator_font,sha256:local::hash(&font)});
        text.style.position=crate::creator_watermark::text::Position::TopRight;
        Some(crate::creator_watermark::Configuration {schema:"aniflow.creator-text-configuration/v1".into(),tools:settings.clone(),text})
    }else{None};
    let request=CaptionRequest { creator_image:None,schema:if combined {caption::BRANDED_REQUEST_SCHEMA}else{caption::MASTER_REQUEST_SCHEMA}.into(),
        video_run_directory:p.request.source_run_directory.clone(),artifact_id:p.request.artifact_id.clone(),
        lyrics_run_directory:directory.join("lyrics-run"),lyrics_delivery_directory:directory.join("lyrics-delivery"),
        configuration:CaptionConfiguration {schema:caption::MASTER_CONFIGURATION_SCHEMA.into(),mode:CaptionMode::BurnIn,settings,
            font:CaptionFont {file:caption_font,sha256:local::hash(&font)},style:CaptionStyle {font_size:40,bottom_margin:32,foreground:"ffffff".into(),box_color:"000000".into(),box_opacity:180},preview_cue_indices:vec![]},
        creator_text:creator};
    let cues=vec![CaptionCue {id:document.cues[0].id.clone(),text:document.cues[0].text.clone(),first_frame:0,end_frame:24}];
    let branding=caption::branded::capture(&request,&p.artifact,&cues,&CancellationToken::default()).unwrap();
    let mut cap=CaptionOperation { creator_image:None,schema:if combined {caption::BRANDED_OPERATION_SCHEMA}else{caption::MASTER_OPERATION_SCHEMA}.into(),work:CaptionWork::Deliver,
        renderer_sha256:"f".repeat(64),request:request.clone(),source:CaptionSource {completion_id:p.source.completion_id.clone(),
            plan_sha256:p.source.plan_sha256.clone(),run_manifest_sha256:p.source.run_manifest_sha256.clone(),artifact:p.artifact.clone()},
        lyrics,font_byte_count:font.len() as u64,cues,preview_ordinals:vec![11],preview:None,declaration:None,creator_text:branding};
    let context=cap.context().unwrap();
    let binding=PreviewBinding {run_directory:directory.join("preview-run"),report_sha256:"a".repeat(64),context_sha256:context.clone(),subject_sha256:"b".repeat(64)};
    let declaration=ManualReview {schema:"aniflow.manual-review/v1".into(),context_sha256:context,subject_sha256:binding.subject_sha256.clone(),decision:ReviewDecision::Approve,reviewer:"synthetic".into(),notes:"fixture only; no native preview observed".into()};
    cap.preview=Some(binding.clone());cap.declaration=Some(declaration.clone());
    p.request.captions=Some(CaptionSelection {request,preview_run_directory:binding.run_directory,declaration});
    p.captions=Some(cap);
    p.budget=allocate(&p.request.configuration.policy,p.artifact.video_duration,None).unwrap();
    p.filter_identity_sha256=intent::filter_identity(p).unwrap();
    base.schema=OPERATION_SCHEMA_V2.into();base.intent.schema=INTENT_SCHEMA_V2.into();base.intent.intent_sha256=canonical_sha256(&base.intent.payload).unwrap();
    (root,base)
}
#[test]
fn explicit_plain_and_combined_share_profiles_keep_one_master_and_fixed_program() {
    for combined in [false,true] {
        let (_root,operation)=operation(combined);operation.validate().unwrap();
        let p=&operation.intent.payload;
        assert_eq!(p.captions.as_ref().unwrap().source.artifact,p.artifact);
        assert_eq!(intent::filter(p).unwrap(),crate::video_assembly::media::captions::selected_filter(p.captions.as_ref().unwrap()).unwrap());
        assert!(p.watermark.is_none()&&p.request.configuration.watermark.is_none());
        assert_eq!(inputs(&operation).len(),if combined {3}else{2});
    }
}
#[test]
fn legacy_request_and_payload_omit_new_fields_and_reject_raw_null() {
    let legacy=super::super::tests::operation();
    let wire=serde_json::to_value(&legacy.intent.payload.request).unwrap();
    assert!(wire.get("captions").is_none());
    assert!(serde_json::to_value(&legacy.intent.payload).unwrap().get("captions").is_none());
    let decoded=ShareRequest::from_json_slice(&canonical_json_bytes(&wire).unwrap()).unwrap();
    assert_eq!(canonical_json_bytes(&decoded).unwrap(),canonical_json_bytes(&legacy.intent.payload.request).unwrap());
    let mut raw=wire;raw["captions"]=serde_json::Value::Null;
    assert!(ShareRequest::from_json_slice(&canonical_json_bytes(&raw).unwrap()).is_err());
    let mut op=serde_json::to_value(legacy).unwrap();op["intent"]["payload"]["captions"]=serde_json::Value::Null;
    assert!(operation_shape(&op).is_err());
}
#[test]
fn cap_review_master_tools_and_duplicate_branding_cannot_be_changed_implicitly() {
    let (_root,operation)=operation(true);
    for case in 0..7 {
        let mut changed=operation.intent.payload.request.clone();
        match case {
            0=>changed.configuration.policy.exclusive_maximum_bytes=SHARE_EXCLUSIVE_BYTES+1,
            1=>changed.captions=None,
            2=>changed.captions.as_mut().unwrap().declaration.decision=ReviewDecision::Reject,
            3=>changed.captions.as_mut().unwrap().request.artifact_id="another-master".into(),
            4=>changed.captions.as_mut().unwrap().request.configuration.settings.delivery_crf=19,
            5=>changed.configuration.watermark=changed.captions.as_ref().unwrap().request.creator_text.as_ref().map(|v|v.text.clone()),
            _=>changed.captions.as_mut().unwrap().request.configuration.mode=CaptionMode::SoftMux,
        }
        assert!(changed.validate().is_err(),"case {case}");
    }
}
#[test]
fn changing_caption_words_or_preview_subject_changes_filter_identity_even_with_same_filenames() {
    let (_root,operation)=operation(false);let p=&operation.intent.payload;
    let original=intent::filter_identity(p).unwrap();
    let mut changed=p.clone();changed.captions.as_mut().unwrap().cues[0].text.push('!');
    assert_ne!(intent::filter_identity(&changed).unwrap(),original);
    let mut changed=p.clone();changed.captions.as_mut().unwrap().preview.as_mut().unwrap().subject_sha256="e".repeat(64);
    assert_ne!(intent::filter_identity(&changed).unwrap(),original);
}
#[test]
fn materialized_caption_assets_are_exact_new_only_and_tamper_refuses() {
    for combined in [false,true] {
        let (_root,operation)=operation(combined);let work=tempfile::tempdir().unwrap();let root=work.path().canonicalize().unwrap();
        materialize(&operation,&root,&CancellationToken::default(),0).unwrap();
        verify_materialized(&operation,&root,&CancellationToken::default()).unwrap();
        assert!(materialize(&operation,&root,&CancellationToken::default(),0).is_err());
        std::fs::write(root.join("cue-0000.txt"),b"changed").unwrap();
        assert!(verify_materialized(&operation,&root,&CancellationToken::default()).is_err());
    }
}
#[test]
fn all_attempt_assets_and_selected_inputs_are_in_the_working_allowance() {
    let (_root,mut operation)=operation(true);
    let asset=asset_bytes(&operation).unwrap();let inputs=retained_input_bytes(&operation).unwrap();
    assert!(asset>0&&inputs>0);
    let before=operation.working_bytes().unwrap();
    operation.intent.payload.request.configuration.policy.maximum_attempts+=1;
    operation.intent.intent_sha256=canonical_sha256(&operation.intent.payload).unwrap();
    let policy=&operation.intent.payload.request.configuration.policy;
    assert_eq!(operation.working_bytes().unwrap()-before,policy.maximum_candidate_bytes*2+policy.maximum_pass_log_bytes+asset);
}
#[test]
fn cancellation_and_loose_declared_review_never_mint_current_caption_share_acceptance() {
    let (root,mut operation)=operation(false);let path=root.path().canonicalize().unwrap();
    operation.intent.payload.request.source_run_directory=path.clone();
    operation.intent.payload.request.captions.as_mut().unwrap().request.video_run_directory=path.clone();
    std::fs::write(path.join("loose.mkv"),b"not accepted native media").unwrap();
    let token=CancellationToken::default();token.cancel();
    assert_eq!(plan(&operation.intent.payload.request,&token).unwrap_err().category(),crate::ErrorCategory::Execution);
    assert!(plan(&operation.intent.payload.request,&CancellationToken::default()).is_err());
    assert_eq!(std::fs::read(path.join("loose.mkv")).unwrap(),b"not accepted native media");
}

#[test]
fn new_share_and_finishing_contracts_are_closed_with_complete_local_references() {
    let docs=[
        include_str!("../../../../../docs/contracts/share-video-request-v2.schema.json"),
        include_str!("../../../../../docs/contracts/share-video-operation-v2.schema.json"),
        include_str!("../../../../../docs/contracts/share-video-intent-v2.schema.json"),
        include_str!("../../../../../docs/contracts/share-video-report-v2.schema.json"),
        include_str!("../../../../../docs/contracts/share-video-status-v2.schema.json"),
        include_str!("../../../../../docs/contracts/finishing-variants-request-v4.schema.json"),
        include_str!("../../../../../docs/contracts/finishing-variants-plan-v4.schema.json"),
        include_str!("../../../../../docs/contracts/finishing-coordinator-request-v5.schema.json"),
        include_str!("../../../../../docs/contracts/finishing-coordinator-plan-v5.schema.json"),
        include_str!("../../../../../docs/contracts/finishing-coordinator-status-v5.schema.json"),
    ];
    fn walk(root:&serde_json::Value,node:&serde_json::Value) {
        if let Some(reference)=node.get("$ref") {
            let path=reference.as_str().unwrap();assert!(path.starts_with("#/"));
            assert!(root.pointer(&path[1..]).is_some(),"unresolved {path}");
        }
        match node {
            serde_json::Value::Object(values)=>for value in values.values(){walk(root,value);},
            serde_json::Value::Array(values)=>for value in values{walk(root,value);},
            _=>{},
        }
    }
    for text in docs {
        let value:serde_json::Value=serde_json::from_str(text).unwrap();
        assert!(value["$id"].as_str().unwrap().starts_with("https://github.com/egohygiene/aniflow/docs/contracts/"));
        assert_eq!(value["additionalProperties"],false);
        assert!(value["properties"]["schema"]["const"].is_string());
        assert!(!text.contains("__capshare_raw_"));
        walk(&value,&value);
    }
}
