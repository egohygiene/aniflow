//! Explicit shot-isolated temporal profile and recorded segment facts.
use super::*;
use crate::temporal::RationalTime;

pub const SCHEMA:&str="aniflow.master-temporal/v1";
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deflicker{pub window:u8,pub mode:crate::deflicker_preview::Mode}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdaptiveDenoise{
    pub window:u8,pub threshold_a_thousandths:u16,pub threshold_b_thousandths:u16,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile{
    pub schema:String,
    /// First frame of each new shot; zero and the final endpoint are implicit.
    pub cuts:Vec<u64>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub deflicker:Option<Deflicker>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub denoise:Option<AdaptiveDenoise>,
    /// Aggregate retained encoded segment bytes, not a per-segment multiplier.
    pub maximum_segment_bytes:u64,
    /// Conservative declared filter-buffer admission, not OS/whole-process RSS.
    pub buffer_admission_bytes:u64,
}
impl Profile{
    pub fn validate(&self)->Result<()>{
        if self.schema!=SCHEMA||self.cuts.len()>31||self.cuts.first()==Some(&0)
            ||self.cuts.windows(2).any(|w|w[0]>=w[1])
            ||self.cuts.iter().any(|n|*n>=100_000)
            ||self.deflicker.is_none()&&self.denoise.is_none()
            ||!(1..=68_719_476_736).contains(&self.maximum_segment_bytes)
            ||!(1..=68_719_476_736).contains(&self.buffer_admission_bytes){
            return Err(invalid("temporal finishing requires selected finite effects, ordered cuts and explicit segment/buffer admissions"));
        }
        if let Some(d)=&self.deflicker{
            if !(3..=31).contains(&d.window)||d.window%2!=1{
                return Err(invalid("full-master deflicker requires odd3..31 window"));
            }
        }
        if let Some(d)=&self.denoise{
            if !(5..=31).contains(&d.window)||d.window%2!=1
                ||!(1..=100).contains(&d.threshold_a_thousandths)
                ||d.threshold_b_thousandths<d.threshold_a_thousandths
                ||d.threshold_b_thousandths>200{
                return Err(invalid("adaptive temporal denoise requires odd5..31 window and bounded ordered thresholds"));
            }
        }
        Ok(())
    }
    pub fn maximum_window(&self)->u8{
        self.deflicker.as_ref().map_or(0,|d|d.window)
            .max(self.denoise.as_ref().map_or(0,|d|d.window))
    }
    pub fn segments(&self,frames:u64)->Result<Vec<(u64,u64)>>{
        self.validate()?;
        if frames==0||frames>100_000||self.cuts.last().is_some_and(|n|*n>=frames){
            return Err(invalid("temporal cuts must lie strictly within the accepted full master"));
        }
        let mut start=0;let mut values=Vec::new();
        for end in self.cuts.iter().copied().chain(std::iter::once(frames)){
            if end-start<u64::from(self.maximum_window()){
                return Err(invalid("a declared shot is shorter than the temporal window; choose a smaller valid window or separate unprocessed journey"));
            }
            values.push((start,end));start=end;
        }
        Ok(values)
    }
    pub fn buffer_bytes(&self,a:&FinalVideoArtifact,sixteen:bool)->Result<u64>{
        self.segments(a.frame_count)?;
        let bytes=u64::from(a.width).checked_mul(u64::from(a.height))
            .and_then(|n|n.checked_mul(if sixteen{6}else{3}))
            .and_then(|n|n.checked_mul(u64::from(self.maximum_window())))
            .and_then(|n|n.checked_mul(2))
            .ok_or_else(||invalid("temporal filter-buffer declaration overflow"))?;
        if bytes==0||bytes>self.buffer_admission_bytes{
            return Err(invalid("conservative temporal buffer declaration exceeds selected admission; no RAM availability or total RSS is inferred"));
        }
        Ok(bytes)
    }
    pub fn filters(&self)->Result<Vec<String>>{
        self.validate()?;let mut filters=Vec::new();
        if let Some(d)=&self.deflicker{
            filters.push(format!("deflicker=size={}:mode={}",d.window,
                if d.mode==crate::deflicker_preview::Mode::Mean{"am"}else{"median"}));
        }
        if let Some(d)=&self.denoise{
            let number=|v:u16|format!("{}.{:03}",v/1000,v%1000);
            filters.push(format!("atadenoise=0a={}:0b={}:1a={}:1b={}:2a={}:2b={}:s={}:p=7:a=p:0s=32767:1s=32767:2s=32767",
                number(d.threshold_a_thousandths),number(d.threshold_b_thousandths),
                number(d.threshold_a_thousandths),number(d.threshold_b_thousandths),
                number(d.threshold_a_thousandths),number(d.threshold_b_thousandths),d.window));
        }
        Ok(filters)
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SegmentEvidence{
    pub first_frame:u64,pub frame_count:u64,pub relative_path:String,
    pub sha256:String,pub byte_count:u64,pub frame_period:RationalTime,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence{
    pub schema:String,pub source_sha256:String,pub profile_sha256:String,
    pub segments:Vec<SegmentEvidence>,pub segment_bytes:u64,pub declared_filter_buffer_bytes:u64,
    pub exact_join_filter:String,pub scope:String,pub native_qualified:bool,pub creative_approval:bool,
}
pub fn join_filter(a:&FinalVideoArtifact)->Result<String>{
    let period=a.frame_rate.reciprocal().map_err(|_|invalid("accepted temporal source rate unavailable"))?;
    if period.numerator()<=0||period.numerator()>i64::from(i32::MAX)||period.denominator()>i32::MAX as u64{
        return Err(invalid("temporal source clock cannot fit fixed native timebase"));
    }
    // This restores only the already-admitted zero-origin exact CFR grid.
    Ok(format!("settb=expr={}/{},setpts=N,format=pix_fmts=bgr0,setsar=1",
        period.numerator(),period.denominator()))
}
impl Evidence{
    pub(crate) fn validate(&self,operation:&Operation)->Result<()>{
        let p=&operation.intent.payload;let profile=&p.request.configuration.profile;
        let temporal=profile.temporal.as_ref().ok_or_else(||invalid("temporal evidence without selected temporal profile"))?;
        let expected=temporal.segments(p.artifact.frame_count)?;
        let period=p.artifact.frame_rate.reciprocal().map_err(|_|invalid("temporal evidence source clock"))?;
        if self.schema!="aniflow.master-temporal-evidence/v1"||self.source_sha256!=p.artifact.sha256
            ||self.profile_sha256!=p.profile_sha256||self.segments.len()!=expected.len()
            ||self.declared_filter_buffer_bytes!=temporal.buffer_bytes(&p.artifact,profile.sixteen_bit())?
            ||self.exact_join_filter!=join_filter(&p.artifact)?
            ||self.scope!="recorded isolated-shot native observations plus independently checked final media; no fresh segment execution or creative qualification"
            ||self.native_qualified||self.creative_approval{
            return Err(invalid("temporal evidence differs from exact selected source/profile"));
        }
        let mut total=0u64;
        for(i,(s,(start,end)))in self.segments.iter().zip(expected).enumerate(){
            crate::provider::require_sha256(&s.sha256,"temporal segment")?;
            if s.first_frame!=start||s.frame_count!=end-start||s.frame_period!=period
                ||s.relative_path!=format!("segment-{i:02}.mp4")||s.byte_count==0
                ||s.byte_count>operation.output_limit(){
                return Err(invalid("temporal segment membership/clock/size differs"));
            }
            total=total.checked_add(s.byte_count).ok_or_else(||invalid("temporal segment byte overflow"))?;
        }
        if total!=self.segment_bytes||total>temporal.maximum_segment_bytes{
            return Err(invalid("temporal aggregate segment bytes exceed admission"));
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests;
