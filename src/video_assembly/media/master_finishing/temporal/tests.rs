//! Pure native-argv controls; no media/tool process is invoked by these fixtures.
use super::*;
#[test]
fn separate_shots_reset_pts_and_compile_only_the_selected_finite_chain(){
    let op=crate::master_finishing::temporal::tests::operation(false);
    let a=segment_filter(&op,0,15);let b=segment_filter(&op,15,30);
    assert!(a.starts_with("trim=start_frame=0:end_frame=15,setpts=PTS-STARTPTS,"));
    assert!(b.starts_with("trim=start_frame=15:end_frame=30,setpts=PTS-STARTPTS,"));
    assert!(a.contains("deflicker=size=5:mode=median")&&a.contains("atadenoise=0a=0.020:0b=0.040"));
    assert!(!a.contains("split=")&&!a.contains("concat="));
}
#[test]
fn joined_video_uses_safe_fixed_list_and_original_audio_metadata_input(){
    let op=crate::master_finishing::temporal::tests::operation(false);
    let before=super::super::tests::before();
    let source=Path::new("/synthetic/source $ literal/video.mp4");
    let list=Path::new("/synthetic/private/temporal.ffconcat");
    let args=concat_arguments(&op,&op.intent.payload.request.configuration.tools,source,
        Path::new("/synthetic/output.mp4"),&before,list).unwrap();
    let text:Vec<_>=args.iter().map(|a|a.to_str().unwrap()).collect();
    assert!(text.windows(4).any(|w|w==["-f","concat","-safe","1"]));
    assert!(text.windows(2).any(|w|w==["-i",list.to_str().unwrap()]));
    assert_eq!(text.iter().filter(|v|**v==source.to_str().unwrap()).count(),1);
    for denied in ["-r","-ss","-t","-shortest","-af","-ar","-ac"]{assert!(!text.contains(&denied));}
    assert!(text.windows(2).any(|w|w==["-vf","settb=expr=1/30,setpts=N,format=pix_fmts=bgr0,setsar=1"]));
    let op16=crate::master_finishing::temporal::tests::operation(true);
    let args16=concat_arguments(&op16,&op16.intent.payload.request.configuration.tools,source,
        Path::new("/synthetic/output16.mp4"),&before,list).unwrap();
    assert!(args16.iter().any(|a|a.as_os_str()==std::ffi::OsStr::new("-noauto_conversion_filters")));
}
