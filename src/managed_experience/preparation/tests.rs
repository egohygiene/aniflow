//! Authored local synthetic preparation controls; NOT RUN, no native executables.
use super::*;
use crate::toolchain::managed::{bundled_catalog,ManagedArtifact};
struct NoTransport;
impl ManagedDownloader for NoTransport {
    fn download(&self,_:&ManagedArtifact,_:&Path,_:&ManagedControl)->Result<()> {
        panic!("manual/offline preparation must never invoke transport")
    }
}
pub(crate) fn fixture()->(tempfile::TempDir,Request) {
    let temporary=tempfile::tempdir().unwrap();let root=temporary.path().canonicalize().unwrap();
    for name in ["source.mp4","ffmpeg","ffprobe","upscayl-bin","anime.param","anime.bin"] {
        std::fs::write(root.join(name),format!("synthetic local {name}; never executed")).unwrap();
    }
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        for name in ["ffmpeg","ffprobe","upscayl-bin"]{
            std::fs::set_permissions(root.join(name),std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }
    let configuration:ManagedMusicVideoConfiguration=serde_json::from_value(serde_json::json!({
        "schema":MANAGED_MUSIC_VIDEO_SCHEMA,"ffmpeg":root.join("ffmpeg"),"ffprobe":root.join("ffprobe"),
        "tools":{"cache_directory":root.join("managed"),"offline":true,"no_download":true,
            "upscayl":{"executable":root.join("upscayl-bin"),"version":"2.15.0","model":"realesr-animevideov3",
                "model_param":root.join("anime.param"),"model_weights":root.join("anime.bin")}},
        "output_scale":2
    })).unwrap();
    (temporary,Request {schema:REQUEST_SCHEMA.into(),source_video:root.join("source.mp4"),configuration,allow_download:false})
}
pub(crate) fn prepared()->(tempfile::TempDir,Prepared) {
    let (root,request)=fixture();let result=prepare(&request,&bundled_catalog().unwrap(),&NoTransport,&ManagedControl::default()).unwrap();
    (root,result)
}
#[test]
fn read_only_plan_hashes_source_but_creates_neither_store_nor_media() {
    let (_root,request)=fixture();let plan=plan(&request,&bundled_catalog().unwrap(),&CancellationToken::default()).unwrap();
    assert_eq!(plan.source.path,request.source_video);assert!(plan.source.byte_count>0);
    assert!(!plan.media_probe_performed&&!plan.media_processing_performed&&!plan.native_qualified);
    assert!(!request.configuration.tools.cache_directory.unwrap().exists());
}
#[test]
fn manual_preparation_freezes_native_recipe_without_processing_or_transport() {
    let (_root,result)=prepared();result.recheck(&CancellationToken::default()).unwrap();
    assert_eq!(result.native_configuration.schema,"aniflow.source-music-video-recipe/v1");
    assert!(!result.media_processing_performed&&!result.native_qualified);
    assert!(result.retention_references.is_empty());
    assert!(!result.effective.tools.cache_directory.as_ref().unwrap().exists());
}
#[test]
fn changed_source_and_mandatory_or_model_bytes_refuse_reuse() {
    for which in 0..4 {
        let (_root,result)=prepared();
        let file=match which {0=>&result.source.path,1=>result.effective.ffmpeg.as_ref().unwrap(),
            2=>&result.upscayl.param_path,_=>&result.upscayl.weights_path};
        std::fs::write(file,b"changed selected bytes").unwrap();
        assert!(result.recheck(&CancellationToken::default()).is_err());
    }
}
#[test]
fn changed_effective_scale_or_explicit_model_selection_is_not_a_compatible_preparation() {
    let (_root,result)=prepared();let mut changed=result.clone();changed.effective.output_scale=4;
    assert!(changed.validate().is_err());
    let mut changed=result;changed.upscayl.model_id="different-model".into();
    assert!(changed.validate().is_err());
}
#[test]
fn closed_request_refuses_unknown_version_fields_relative_paths_and_duplicate_keys() {
    let (_root,request)=fixture();let value=serde_json::to_value(request).unwrap();
    for case in 0..4 {
        let mut bad=value.clone();match case {0=>bad["schema"]="other/v1".into(),
            1=>bad["source_video"]="relative.mp4".into(),2=>bad["arbitrary_filter"]="private".into(),
            _=>bad["configuration"]["output_scale"]=1.into()}
        assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let bytes=serde_json::to_string(&value).unwrap();
    let duplicate=bytes.replacen("{","{\"schema\":\"other/v1\",",1);
    assert!(Request::from_json_slice(duplicate.as_bytes()).is_err());
}
#[test]
fn request_identity_captures_download_selection_and_cancellation_stops_preparation() {
    let (_root,request)=fixture();let mut other=request.clone();other.allow_download=true;
    assert_ne!(canonical_sha256(&request).unwrap(),canonical_sha256(&other).unwrap());
    let token=CancellationToken::default();token.cancel();
    let control=ManagedControl {cancellation:token,..ManagedControl::default()};
    assert!(prepare(&request,&bundled_catalog().unwrap(),&NoTransport,&control).is_err());
}
