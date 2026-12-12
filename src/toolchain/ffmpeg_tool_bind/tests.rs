//! Local protocol fixtures only; not actual FFmpeg/native qualification.
use super::*;
#[cfg(unix)]
fn executable(root:&Path,role:&str)->PathBuf{
    use std::os::unix::fs::PermissionsExt;
    let file=root.join(role);
    std::fs::write(&file,format!("#!/bin/sh\n[ \"$#\" -eq 1 ] && [ \"$1\" = -version ] || exit 19\nprintf '%s\\n' '{role} version 8.0.1'\n")).unwrap();
    std::fs::set_permissions(&file,std::fs::Permissions::from_mode(0o755)).unwrap();file
}
fn request(root:&Path)->preparation::Request{
    preparation::Request::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":preparation::REQUEST_SCHEMA,"source_video":root.join("original.mp4"),"allow_download":false,
        "configuration":{"schema":"aniflow.managed-music-video/v1","output_scale":2,"frames_per_chunk":8}
    })).unwrap()).unwrap()
}
#[cfg(unix)]
#[test]
fn binding_preserves_original_and_other_settings_then_rejects_changed_bound_code(){
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    let ffmpeg=executable(&root,"ffmpeg");let ffprobe=executable(&root,"ffprobe");
    let base=request(&root);std::fs::write(&base.source_video,b"media must never be probed").unwrap();
    let directory=root.join("binding");
    let receipt=prepare(&base,&ffmpeg,&ffprobe,false,&directory,&CancellationToken::default()).unwrap();
    assert_eq!(receipt.request.configuration.output_scale,2);
    assert_eq!(receipt.request.configuration.frames_per_chunk,8);
    assert_eq!(receipt.request.configuration.tool_pins.as_ref(),Some(&receipt.tools));
    assert!(!receipt.source_probed&&!receipt.build_performed&&!receipt.acquisition_performed&&!receipt.native_qualified);
    assert_eq!(std::fs::read_dir(&directory).unwrap().count(),2);
    assert_eq!(std::fs::read(&base.source_video).unwrap(),b"media must never be probed");
    let mut changed=std::fs::read(&ffmpeg).unwrap();changed.extend_from_slice(b"# changed bytes\n");
    std::fs::write(&ffmpeg,changed).unwrap();
    let observed=prerequisites::observe(&receipt.request.configuration,&CancellationToken::default()).unwrap();
    assert_eq!(observed.tools[0].state,prerequisites::ToolState::PinMismatch);
    assert!(observed.tools[0].observed_version.is_none());
    let stale=root.join("stale");
    assert!(prepare(&receipt.request,&ffmpeg,&ffprobe,false,&stale,&CancellationToken::default()).is_err());
    assert!(!stale.exists());
    let rebound=prepare(&receipt.request,&ffmpeg,&ffprobe,true,&root.join("rebound"),&CancellationToken::default()).unwrap();
    assert_ne!(receipt.tools.ffmpeg.sha256,rebound.tools.ffmpeg.sha256);
}
#[cfg(unix)]
#[test]
fn occupied_or_cancelled_packet_never_invokes_capture_or_overwrites(){
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    let base=request(&root);let directory=root.join("occupied");std::fs::create_dir(&directory).unwrap();
    std::fs::write(directory.join("canary"),b"retain").unwrap();
    assert!(prepare(&base,&root.join("missing-ffmpeg"),&root.join("missing-ffprobe"),false,&directory,&CancellationToken::default()).is_err());
    assert_eq!(std::fs::read(directory.join("canary")).unwrap(),b"retain");
    let token=CancellationToken::default();token.cancel();let output=root.join("cancelled");
    assert!(prepare(&base,&root.join("missing-ffmpeg"),&root.join("missing-ffprobe"),false,&output,&token).is_err());
    assert!(!output.exists());
}
#[test]
fn default_serialization_stays_unbound_and_tuple_pins_do_not_become_objects(){
    let settings=managed::ManagedMusicVideoConfiguration::default();
    let value=serde_json::to_value(&settings).unwrap();assert!(value.get("tool_pins").is_none());
    assert_eq!(serde_json::from_value::<managed::ManagedMusicVideoConfiguration>(value).unwrap(),settings);
    assert!(serde_json::from_value::<prerequisites::ToolPins>(serde_json::json!([])).is_err());
    assert!(serde_json::from_value::<prerequisites::ToolPins>(serde_json::json!({
        "ffmpeg":["/synthetic/ffmpeg","8.0.1","a".repeat(64)],
        "ffprobe":{"executable":"/synthetic/ffprobe","version":"8.0.1","sha256":"b".repeat(64)}
    })).is_err());
}
