//! Observed source target binding, independent of neural asset availability.
use super::*;
use crate::audio_inspection::AudioToolPin;
use crate::upscale_target::{GeometryDecision,decide_geometry};
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BypassBinding{
    pub source_sha256:String,pub source_byte_count:u64,pub width:u32,pub height:u32,pub frame_count:u64,
    pub ffprobe:AudioToolPin,pub policy_sha256:String,pub source_profile_report_sha256:String,
    pub decision:GeometryDecision,pub decoded_pcm_acceptance_performed:bool,
}
impl BypassBinding{
    pub fn validate(&self,request:&Request,effective:&ManagedMusicVideoConfiguration,source:&SourceSubject)->Result<()>{
        let policy=effective.upscale_target.as_ref().ok_or_else(||invalid("target bypass lost its selected policy"))?;
        require_sha256(&self.source_profile_report_sha256,"source target profile report")?;
        if self.source_sha256!=source.sha256||self.source_byte_count!=source.byte_count
            ||self.policy_sha256!=canonical_sha256(policy)?||self.frame_count==0
            ||self.frame_count>effective.maximum_frames||self.decoded_pcm_acceptance_performed
            ||self.ffprobe.version!="8.0.1"||Some(&self.ffprobe.executable)!=effective.ffprobe.as_ref()
            ||self.decision.output_scale.is_some()||request.configuration.upscale_target.as_ref()!=Some(policy)
            ||decide_geometry(self.width,self.height,Some(policy))?!=self.decision{
            return Err(invalid("target bypass binding differs from its exact source, policy or probe"));
        }
        require_sha256(&self.ffprobe.sha256,"source target ffprobe pin")?;
        Ok(())
    }
}
pub(super) fn observe(request:&Request,effective:&ManagedMusicVideoConfiguration,source:&SourceSubject,
    token:&CancellationToken)->Result<Option<BypassBinding>>{
    let Some(policy)=effective.upscale_target.as_ref()else{return Ok(None);};
    stopped(token)?;
    let ffprobe=local_ffmpeg_pin(effective.ffprobe.as_deref(),"ffprobe")?;
    let input=crate::temporal::read_only::Request{
        source_video:request.source_video.clone(),ffprobe:ffprobe.clone(),selection:effective.source_selection.clone(),
        limits:crate::temporal::read_only::Limits{maximum_source_bytes:effective.maximum_source_bytes,
            timeout_milliseconds:120_000,maximum_capture_bytes:67_108_864,
            maximum_video_frames:usize::try_from(effective.maximum_frames).map_err(|_|invalid("target frame count unsupported"))?,
            maximum_observations:1_000_000,maximum_source_pixels:effective.maximum_source_pixels},
    };
    let profile=crate::temporal::read_only::compatibility::observe(&input,token)?;
    let observed=profile.observation.as_ref().ok_or_else(||Error::new(ErrorCategory::Media,
        profile.diagnostics.first().map(|d|d.detail.clone()).unwrap_or_else(||"source profile unavailable for target selection".into())))?;
    if observed.source_sha256!=source.sha256||observed.source_byte_count!=source.byte_count{
        return Err(invalid("source changed during target profile observation"));
    }
    let decision=decide_geometry(observed.width,observed.height,Some(policy))?;
    super::super::cpu::require_target_scale(effective,&decision)?;
    if decision.output_scale.is_some(){return Ok(None);}
    let binding=BypassBinding{source_sha256:source.sha256.clone(),source_byte_count:source.byte_count,
        width:observed.width,height:observed.height,frame_count:observed.frame_count,ffprobe,
        policy_sha256:canonical_sha256(policy)?,source_profile_report_sha256:canonical_sha256(&profile)?,
        decision,decoded_pcm_acceptance_performed:false};
    binding.validate(request,effective,source)?;stopped(token)?;Ok(Some(binding))
}
