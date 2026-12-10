//! Synthetic SFNT/source controls only. No native render, review or qualification.
use super::*;
use crate::creator_watermark;
use serde_json::json;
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


fn fixture() -> (tempfile::TempDir, CaptionRequest, FinalVideoArtifact, Vec<CaptionCue>) {
    let root=tempfile::tempdir().unwrap();
    let directory=root.path().canonicalize().unwrap();
    let font=sfnt(12);
    let caption=directory.join("caption's %.ttf");
    let creator=directory.join("creator's %.ttf");
    std::fs::write(&caption,&font).unwrap();
    std::fs::write(&creator,&font).unwrap();
    let mut settings=crate::destination::video::share::tests::operation().intent.payload.request.configuration.tools;
    settings.delivery_crf=18; settings.preset="medium".into();
    let mut text=creator_watermark::text::TextSettings::incompris(CaptionFont {file:creator,sha256:local::hash(&font)});
    text.style.position=Position::TopRight;
    let request=CaptionRequest { creator_image:None,
        schema:REQUEST_SCHEMA.into(),video_run_directory:directory.join("accepted"),
        artifact_id:"lossless_master".into(),lyrics_run_directory:directory.join("lyrics"),
        lyrics_delivery_directory:directory.join("delivery"),
        configuration:CaptionConfiguration {schema:MASTER_CONFIGURATION_SCHEMA.into(),mode:CaptionMode::BurnIn,
            settings:settings.clone(),font:CaptionFont {file:caption,sha256:local::hash(&font)},
            style:CaptionStyle {font_size:40,bottom_margin:32,foreground:"ffffff".into(),box_color:"000000".into(),box_opacity:180},
            preview_cue_indices:vec![]},
        creator_text:Some(creator_watermark::Configuration {schema:"aniflow.creator-text-configuration/v1".into(),tools:settings,text}),
    };
    let source:FinalVideoArtifact=serde_json::from_value(json!({
        "artifact_id":"lossless_master","variant":"clean_archival_master","locator":directory.join("master.mkv"),
        "sha256":"a".repeat(64),"byte_count":4096,"width":1920,"height":1080,"frame_count":24,
        "frame_rate":{"numerator":24,"denominator":1},"video_interval":{"start":{"numerator":0,"denominator":1},"end":{"numerator":1,"denominator":1}},
        "video_duration":{"numerator":1,"denominator":1},"video_codec":"ffv1","pixel_format":"bgr0",
        "color_primaries":"bt709","color_transfer":"bt709","color_matrix":"gbr","color_range":"pc",
        "sample_aspect_ratio":"1/1","orientation_degrees":0,"audio":null,"metadata":null,
        "producer_lock_sha256":"b".repeat(64),"stage_invocation_sha256":"c".repeat(64),
        "stage_checkpoint_sha256":"d".repeat(64),"private_report_sha256":"e".repeat(64)
    })).unwrap();
    let cues=vec![CaptionCue {id:"cue".into(),text:"literal : '% é".into(),first_frame:3,end_frame:20}];
    (root,request,source,cues)
}
#[test]
fn combined_profile_is_explicit_and_legacy_wire_excludes_extension_even_null() {
    let (_root,request,_source,_cues)=fixture();
    request.validate().unwrap();
    CaptionRequest::from_json_slice(&canonical_json_bytes(&request).unwrap()).unwrap();
    for version in ["aniflow.caption-request/v1",MASTER_REQUEST_SCHEMA] {
        let mut old=request.clone();old.schema=version.into();old.creator_text=None;
        if version=="aniflow.caption-request/v1" {
            old.configuration.schema="aniflow.caption-configuration/v1".into();
            old.configuration.settings.delivery_metadata=None;
        }
        old.validate().unwrap();
        let mut wire=serde_json::to_value(&old).unwrap();
        assert!(wire.get("creator_text").is_none());
        let decoded=CaptionRequest::from_json_slice(&canonical_json_bytes(&wire).unwrap()).unwrap();
        assert_eq!(canonical_json_bytes(&decoded).unwrap(),canonical_json_bytes(&old).unwrap());
        wire["creator_text"]=json!(null);
        assert!(CaptionRequest::from_json_slice(&canonical_json_bytes(&wire).unwrap()).is_err());
    }
}
#[test]
fn same_fixed_filter_orders_conversion_creator_then_caption_without_private_grammar() {
    let (_root,request,source,cues)=fixture();
    let binding=capture(&request,&source,&cues,&CancellationToken::default()).unwrap().unwrap();
    let program=crate::video_assembly::media::captions::branded_master_filter_parameters(&source,&cues,&request.configuration.style,&binding).unwrap();
    assert!(program.starts_with("scale="));
    assert!(program.find("out_range=limited").unwrap()<program.find("fontfile=watermark-font.ttf").unwrap());
    assert!(program.find("textfile=watermark.txt:expansion=none").unwrap()<program.find("textfile=cue-0000.txt:expansion=none").unwrap());
    assert!(program.contains("gte(n\\,3)*lt(n\\,20)"));
    assert!(!program.contains(&cues[0].text));
    assert!(!program.contains(request.configuration.font.file.to_str().unwrap()));
    assert!(!program.contains(request.creator_text.as_ref().unwrap().text.font.file.to_str().unwrap()));
}
#[test]
fn top_only_single_line_and_conservative_metric_safe_areas_never_silently_reposition() {
    let (_root,request,source,cues)=fixture();
    for position in [Position::BottomLeft,Position::BottomRight] {
        let mut changed=request.clone();changed.creator_text.as_mut().unwrap().text.style.position=position;
        assert!(changed.validate().is_err());
    }
    let mut multiline=cues.clone();multiline[0].text="first\nsecond".into();
    assert!(capture(&request,&source,&multiline,&CancellationToken::default()).is_err());
    let mut long=cues.clone();long[0].text="A".repeat(120);
    assert!(capture(&request,&source,&long,&CancellationToken::default()).is_err());
    let mut tight=source.clone();tight.height=100;
    assert!(capture(&request,&tight,&cues,&CancellationToken::default()).is_err());
    let mut small_margin=request.clone();small_margin.configuration.style.bottom_margin=0;
    assert!(capture(&small_margin,&source,&cues,&CancellationToken::default()).is_err());
}
#[test]
fn current_both_font_bytes_and_caption_glyph_mapping_are_required() {
    for creator_font in [false,true] {
        let (_root,request,source,cues)=fixture();
        let path=if creator_font {&request.creator_text.as_ref().unwrap().text.font.file}else{&request.configuration.font.file};
        capture(&request,&source,&cues,&CancellationToken::default()).unwrap();
        std::fs::write(path,b"changed font").unwrap();
        assert!(capture(&request,&source,&cues,&CancellationToken::default()).is_err());
    }
    let (_root,request,source,mut cues)=fixture();cues[0].text="Ж".into();
    assert!(capture(&request,&source,&cues,&CancellationToken::default()).is_err());
}
#[test]
fn new_creator_and_caption_settings_change_the_frozen_combined_subject() {
    let (_root,request,source,cues)=fixture();
    let binding=capture(&request,&source,&cues,&CancellationToken::default()).unwrap().unwrap();
    let mut changed=request.clone();changed.creator_text.as_mut().unwrap().text.text="Othername".into();
    let next=capture(&changed,&source,&cues,&CancellationToken::default()).unwrap().unwrap();
    assert_ne!(binding.creator.binding_sha256,next.creator.binding_sha256);
    assert_ne!(canonical_sha256(&request).unwrap(),canonical_sha256(&changed).unwrap());
    let mut changed=request.clone();changed.configuration.style.font_size+=1;
    assert_ne!(canonical_sha256(&request).unwrap(),canonical_sha256(&changed).unwrap());
}
#[test]
fn closed_combined_json_rejects_positional_records_object_modes_and_private_echo() {
    let (_root,request,_source,_cues)=fixture();
    let value=serde_json::to_value(request).unwrap();
    for pointer in ["/creator_text","/creator_text/text","/creator_text/text/style","/creator_text/text/font"] {
        let mut bad=value.clone();*bad.pointer_mut(pointer).unwrap()=json!([]);
        assert!(CaptionRequest::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
    }
    let mut bad=value.clone();bad["creator_text"]["text"]["style"]["position"]=json!({"top_right":null});
    assert!(CaptionRequest::from_json_slice(&canonical_json_bytes(&bad).unwrap()).is_err());
    let mut bad=value;bad["creator_text"]["text"]["style"]["opacity_basis_points"]=json!("private-caption-canary");
    let error=CaptionRequest::from_json_slice(&canonical_json_bytes(&bad).unwrap()).unwrap_err();
    assert!(!error.message().contains("private-caption-canary"));
}
#[test]
fn cancellation_precedes_combined_source_and_font_reads_and_loose_report_never_grants_acceptance() {
    let (_temp,request,_source,_cues)=fixture();
    let token=CancellationToken::default();token.cancel();
    let run=CaptionRunRequest {request,provider_executable:"/nonexistent/renderer".into()};
    assert_eq!(preview_plan(&run,&token).unwrap_err().category(),crate::ErrorCategory::Execution);
    let temp=tempfile::tempdir().unwrap();let root=temp.path().canonicalize().unwrap();
    let marker=root.join("private.json");std::fs::write(&marker,br#"{"schema":"aniflow.caption-master-delivery-report/v2"}"#).unwrap();
    assert!(branded_delivery_report(&root,&CancellationToken::default()).is_err());
    assert!(observe_delivery(&root,&CancellationToken::default()).is_err());
    assert_eq!(std::fs::read_dir(&root).unwrap().count(),1);
}
#[test]
fn old_operation_json_rejects_even_null_combined_binding() {
    let old=json!({"schema":"aniflow.caption-operation/v2","request":{"schema":MASTER_REQUEST_SCHEMA},
        "creator_text":null});
    assert!(operation_shape(&old).is_err());
}
