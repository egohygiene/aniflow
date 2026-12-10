//! Authored synthetic controls. No FFmpeg/font renderer, review or native pass.
use super::*;
fn request() -> CaptionRequest {
    CaptionRequest::from_json_slice(include_bytes!("../../../docs/contracts/examples/caption-request-v4.example.json")).unwrap()
}
fn fixture() -> (tempfile::TempDir, CaptionRequest, crate::final_video::FinalVideoArtifact, Vec<CaptionCue>, PngCaptionBinding) {
    let (root, mut selected) = logo::tests::selected();
    selected.style.position=Position::TopRight;
    let mut request=request();
    request.creator_image.as_mut().unwrap().image=selected.clone();
    let mut source=crate::destination::video::share::tests::operation().intent.payload.artifact;
    source.width=1920;source.height=1080;
    let cues=vec![CaptionCue {id:"cue".into(),text:"literal : '% é".into(),first_frame:0,end_frame:24}];
    let logo=logo::bind(&selected,source.width,source.height,&CancellationToken::default()).unwrap();
    let binding=PngCaptionBinding {filter_program_sha256:local::hash(program(&logo,&cues,&request.configuration.style).unwrap().as_bytes()),
        logo,caption_font_facts:FontFacts {units_per_em:1000,maximum_advance_units:600,
            bounding_width_units:1000,bounding_height_units:1000,
            mapped_characters:branded::selected_characters(&cues).unwrap().chars().count() as u16,cmap_format:12},
        layout_policy:LAYOUT_POLICY.into()};
    (root,request,source,cues,binding)
}
#[test]
fn explicit_v4_wire_excludes_text_null_and_legacy_png_injection() {
    let selected=request();selected.validate().unwrap();
    let original=serde_json::to_value(&selected).unwrap();
    assert!(original.get("creator_text").is_none());
    for version in ["aniflow.caption-request/v1",MASTER_REQUEST_SCHEMA,BRANDED_REQUEST_SCHEMA] {
        let mut bad=original.clone();bad["schema"]=version.into();
        assert!(CaptionRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    for value in [serde_json::Value::Null,serde_json::json!([])] {
        let mut bad=original.clone();bad["creator_image"]=value;
        assert!(CaptionRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let mut bad=original;bad["creator_text"]=serde_json::Value::Null;
    assert!(CaptionRequest::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
}
#[test]
fn tools_top_placement_and_native_metadata_are_selected_explicitly() {
    for case in 0..4 {
        let mut bad=request();
        match case {
            0=>bad.creator_image.as_mut().unwrap().image.style.position=Position::BottomRight,
            1=>bad.creator_image.as_mut().unwrap().tools.ffmpeg.sha256="e".repeat(64),
            2=>bad.configuration.mode=CaptionMode::SoftMux,
            _=>bad.configuration.settings.delivery_metadata=None,
        }
        assert!(bad.validate().is_err());
    }
}
#[test]
fn static_gap_and_width_refuse_clipping_instead_of_silently_reflowing() {
    let (_root,request,source,cues,binding)=fixture();
    layout(&binding,&request,&source,&cues).unwrap();
    let mut cramped=source.clone();cramped.height=240;
    assert!(layout(&binding,&request,&cramped,&cues).is_err());
    let mut wide=cues.clone();wide[0].text="x".repeat(512);
    assert!(layout(&binding,&request,&source,&wide).is_err());
    let mut multi=cues;multi[0].text="first\nsecond".into();
    assert!(branded::selected_characters(&multi).is_err());
}
#[test]
fn graph_contains_only_fixed_assets_and_same_caption_program() {
    let (_root,request,_source,cues,binding)=fixture();
    let graph=program(&binding.logo,&cues,&request.configuration.style).unwrap();
    assert!(graph.contains("[2:v:0]")&&graph.contains("[creator_image]drawtext="));
    assert!(graph.ends_with("[caption_image]"));
    assert!(graph.contains("textfile=cue-0000.txt:expansion=none"));
    assert!(graph.contains("transferin=iec61966-2-1")&&graph.contains("alpha=straight"));
    assert!(!graph.contains("literal")&&!graph.contains(binding.logo.payload.settings.file.to_str().unwrap()));
}
#[test]
fn changed_style_or_derived_program_invalidates_the_captured_binding() {
    let (_root,request,source,cues,binding)=fixture();
    let mut changed=request;changed.configuration.style.font_size+=1;
    assert!(layout(&binding,&changed,&source,&cues).is_err());
    let mut forged=binding;forged.filter_program_sha256="f".repeat(64);
    assert!(layout(&forged,&changed,&source,&cues).is_err());
}
#[test]
fn current_asset_change_refuses_reuse_without_modifying_original_source() {
    let (_root,_request,_source,_cues,binding)=fixture();
    let file=&binding.logo.payload.settings.file;
    let mut bytes=std::fs::read(file).unwrap();bytes.push(0);std::fs::write(file,&bytes).unwrap();
    assert!(logo::recheck_binding(&binding.logo,&CancellationToken::default()).is_err());
    assert_eq!(std::fs::read(file).unwrap(),bytes);
}
#[test]
fn silent_master_remains_silent_without_an_implicit_audio_requirement() {
    let (_root,request,mut source,_cues,_binding)=fixture();source.audio=None;
    master::check_master_source(&source,&request.configuration).unwrap();
}
#[test]
fn fixed_delivery_argv_adds_one_png_input_without_changing_copied_audio_map() {
    let (_root,request,_source,cues,binding)=fixture();
    let mut args:Vec<std::ffi::OsString>=["-i","source.mkv","-i","source.mkv","-map","0:v:0",
        "-map","1:1","-c:a","copy","-vf","old","candidate.mp4"].into_iter().map(Into::into).collect();
    crate::video_assembly::media::creator_watermark::compose_bound_image_arguments(
        &mut args,&binding.logo,10,program(&binding.logo,&cues,&request.configuration.style).unwrap(),"[caption_image]").unwrap();
    let words:Vec<_>=args.iter().map(|s|s.to_string_lossy()).collect();
    assert_eq!(words.iter().filter(|s|s.as_ref()=="-i").count(),3);
    assert!(words.windows(2).any(|v|v[0]=="-map"&&v[1]=="1:1"));
    assert!(words.windows(2).any(|v|v[0]=="-c:a"&&v[1]=="copy"));
    assert!(words.windows(2).any(|v|v[0]=="-map"&&v[1]=="[caption_image]"));
    assert!(!words.iter().any(|s|s.as_ref()=="-vf"));
}
