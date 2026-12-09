use super::*;
use crate::creator_watermark::text::Position;
use serde_json::json;

// Complete tiny uncompressed PNG carrier; these controls never invoke a decoder.
fn chunk(out:&mut Vec<u8>,kind:&[u8;4],payload:&[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());out.extend_from_slice(kind);out.extend_from_slice(payload);
    let mut crc=u32::MAX;
    for byte in kind.iter().chain(payload.iter()) {
        crc^=u32::from(*byte);
        for _ in 0..8 {crc=if crc&1!=0 {(crc>>1)^0xedb88320} else {crc>>1};}
    }
    out.extend_from_slice(&(!crc).to_be_bytes());
}
fn png(color:u8,extra:Option<(&[u8;4],&[u8])>)->Vec<u8> {
    let mut out=vec![137,80,78,71,13,10,26,10];
    let mut header=Vec::new();header.extend_from_slice(&4_u32.to_be_bytes());header.extend_from_slice(&2_u32.to_be_bytes());
    header.extend_from_slice(&[8,color,0,0,0]);chunk(&mut out,b"IHDR",&header);
    if let Some((kind,payload))=extra {chunk(&mut out,kind,payload);}
    let channels=if color==6 {4} else {3};
    let mut raw=Vec::new();
    for _ in 0..2 {raw.push(0);for _ in 0..4 {raw.extend_from_slice(&[1,2,3]);if channels==4 {raw.push(128);}}}
    let length=raw.len() as u16;
    let mut deflate=vec![0x78,0x01,0x01];deflate.extend_from_slice(&length.to_le_bytes());
    deflate.extend_from_slice(&(!length).to_le_bytes());deflate.extend_from_slice(&raw);
    let (mut a,mut b)=(1_u32,0_u32);for byte in raw {a=(a+u32::from(byte))%65521;b=(b+a)%65521;}
    deflate.extend_from_slice(&((b<<16)|a).to_be_bytes());chunk(&mut out,b"IDAT",&deflate);chunk(&mut out,b"IEND",&[]);out
}
fn request()->Request {
    Request::from_json_slice(include_bytes!("../../../docs/contracts/examples/creator-image-request-v1.example.json")).unwrap()
}
pub(crate) fn selected()->(tempfile::TempDir,ImageSettings) {
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    let data=png(6,None);let file=root.join("creator 'é% logo.png");std::fs::write(&file,&data).unwrap();
    let mut s=request().configuration.image;s.file=file;s.sha256=local::hash(&data);s.width=4;s.height=2;(temporary,s)
}
#[test]
fn image_default_is_distinct_and_text_reference_remains_four_percent() {
    let s=ImageStyle::default();
    assert_eq!((s.width_basis_points,s.margin_x_width_basis_points,s.margin_y_width_basis_points,s.opacity_basis_points),(2000,200,200,10000));
    let text=crate::creator_watermark::text::TextStyle::default();
    assert_eq!((text.size_width_basis_points,text.opacity_basis_points),(400,4500));
    assert_eq!(serde_json::to_value(request()).unwrap()["configuration"]["image"]["style"]["width_basis_points"],2000);
}
#[test]
fn only_static_straight_rgba8_structure_is_admitted_without_changing_rgb_owner() {
    let (temporary,s)=selected();let root=temporary.path().canonicalize().unwrap();
    let bound=bind(&s,1920,1080,&CancellationToken::default()).unwrap();
    assert_eq!((bound.payload.logo_width,bound.payload.logo_height,bound.payload.margin_x,bound.payload.margin_y),(384,192,38,38));
    assert!(crate::frame_io::inspect_png(&s.file,4,2,MAXIMUM_IMAGE_BYTES).is_err());
    let rgb=root.join("rgb.png");std::fs::write(&rgb,png(2,None)).unwrap();
    assert!(crate::frame_io::inspect_png(&rgb,4,2,MAXIMUM_IMAGE_BYTES).is_ok());
    assert!(crate::frame_io::inspect_creator_png(&rgb,4,2,MAXIMUM_IMAGE_BYTES).is_err());
}
#[test]
fn conflicting_color_animated_chunks_crc_and_trailing_data_are_refused() {
    let (_temporary,s)=selected();
    for data in [
        png(6,Some((b"cICP",&[1,1,0,1]))),
        png(6,Some((b"gAMA",&50994_u32.to_be_bytes()))),
        png(6,Some((b"acTL",&[0,0,0,1,0,0,0,0]))),
        {let mut v=png(6,None);v[29]^=1;v},
        {let mut v=png(6,None);v.push(0);v},
    ] {
        std::fs::write(&s.file,data).unwrap();
        assert!(crate::frame_io::inspect_creator_png(&s.file,4,2,MAXIMUM_IMAGE_BYTES).is_err());
    }
    for data in [png(6,Some((b"cICP",&[1,13,0,1]))),png(6,Some((b"sRGB",&[0]))),png(6,Some((b"gAMA",&45455_u32.to_be_bytes())))] {
        std::fs::write(&s.file,data).unwrap();
        assert!(crate::frame_io::inspect_creator_png(&s.file,4,2,MAXIMUM_IMAGE_BYTES).is_ok());
    }
}
#[test]
fn finite_corner_filter_binds_explicit_color_alpha_and_never_interpolates_paths() {
    let (_temporary,mut s)=selected();
    for (position,x,y) in [(Position::TopLeft,38,38),(Position::TopRight,1498,38),(Position::BottomLeft,38,850),(Position::BottomRight,1498,850)] {
        s.style.position=position;s.style.opacity_basis_points=4500;
        let b=bind(&s,1920,1080,&CancellationToken::default()).unwrap();let f=filter(&b).unwrap();
        assert!(f.contains(&format!("overlay=x={x}:y={y}:")));
        assert!(f.contains("transferin=iec61966-2-1")&&f.contains("transfer=709"));
        assert!(f.contains("colorchannelmixer=aa=0.4500")&&f.contains("alpha=straight"));
        assert!(f.contains("[2:v:0]")&&f.contains("eof_action=repeat:shortest=0"));
        assert!(!f.contains(s.file.to_str().unwrap())&&!f.contains("creator '"));
    }
}
#[test]
fn layout_refuses_clipping_and_stale_binding_fields() {
    let (_temporary,mut s)=selected();let token=CancellationToken::default();
    s.height=2048;assert!(bind(&s,1920,1080,&token).is_err());s.height=2;
    s.style.margin_y_width_basis_points=2000;assert!(bind(&s,1920,200,&token).is_err());s.style=ImageStyle::default();
    let original=bind(&s,1920,1080,&token).unwrap();
    for kind in 0..5 {
        let mut b=original.clone();match kind {0=>b.payload.logo_width+=1,1=>b.payload.settings.style.opacity_basis_points=9999,
            2=>b.payload.settings.sha256="d".repeat(64),3=>b.payload.filter_program_sha256="e".repeat(64),_=>b.binding_sha256="f".repeat(64)}
        assert!(b.validate().is_err());
    }
}
#[test]
fn exact_pin_change_and_cancellation_refuse_without_replacing_original() {
    let (_temporary,s)=selected();let token=CancellationToken::default();let b=bind(&s,1920,1080,&token).unwrap();
    let original=std::fs::read(&s.file).unwrap();let mut changed=original.clone();changed.push(0);std::fs::write(&s.file,&changed).unwrap();
    assert!(recheck_binding(&b,&token).is_err());assert_eq!(std::fs::read(&s.file).unwrap(),changed);
    token.cancel();assert_eq!(bind(&s,1920,1080,&token).unwrap_err().category(),crate::ErrorCategory::Execution);
}
#[test]
fn request_refuses_implicit_alpha_color_style_and_unknown_or_private_values() {
    let value=serde_json::to_value(request()).unwrap();
    for kind in 0..10 {
        let mut v=value.clone();match kind {
            0=>v=json!([]),1=>v["configuration"]["image"]=json!([]),2=>v["configuration"]["image"]["style"]=json!(null),
            3=>v["configuration"]["image"]["color_intent"]=json!("bt709"),4=>v["configuration"]["image"]["alpha_mode"]=json!("premultiplied"),
            5=>v["configuration"]["image"]["style"]["position"]=json!({"bottom_right":null}),
            6=>v["configuration"]["image"]["filter"]=json!("private-unapproved-filter"),
            7=>v["configuration"]["tools"]["delivery_metadata"]["mode"]=json!({"preserve":null}),
            8=>v["configuration"]["image"]["width"]=json!(2049),_=>v["configuration"]["tools"]["delivery_crf"]=json!(22)}
        let error=Request::from_json_slice(&serde_json::to_vec(&v).unwrap()).unwrap_err();
        assert!(!error.to_string().contains("private-unapproved-filter"));
    }
    let duplicate=serde_json::to_string(&value).unwrap().replacen("\"schema\":","\"schema\":\"wrong\",\"schema\":",1);
    assert!(Request::from_json_slice(duplicate.as_bytes()).is_err());
    assert!(super::super::native::NativeOperation::from_value(&json!({"schema":"aniflow.creator-image-operation/v2"})).is_err());
}
#[test]
fn unaccepted_source_and_cancelled_intent_do_not_create_or_replace_media() {
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    let source=root.join("source");std::fs::create_dir(&source).unwrap();let original=source.join("original.mp4");
    std::fs::write(&original,b"unaccepted source").unwrap();
    let mut selected=request();selected.source_run_directory=source.clone();
    assert!(intent(&selected,&CancellationToken::default()).is_err());
    assert_eq!(std::fs::read(&original).unwrap(),b"unaccepted source");assert_eq!(std::fs::read_dir(&source).unwrap().count(),1);
    assert_eq!(std::fs::read_dir(&root).unwrap().count(),1);
    let token=CancellationToken::default();token.cancel();
    assert_eq!(intent(&selected,&token).unwrap_err().category(),crate::ErrorCategory::Execution);
}
