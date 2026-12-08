//! Exact integer/rational planning and bounded feedback; no floating point.
use super::*;
use crate::temporal::RationalTime;
fn narrow(value:u128)->Result<u64> {
    u64::try_from(value).map_err(|_| invalid("share allocation arithmetic overflow"))
}
fn ceil(n:u128,d:u128)->Result<u64> {
    if d==0 { return Err(invalid("share duration divisor is zero")); }
    narrow(n/d+u128::from(n%d!=0))
}
pub fn decimal_megabytes(value:&str)->Result<u64> {
    if value.is_empty() || value.len()>24 { return Err(invalid("share MB requires a finite positive decimal")); }
    let parts=value.split('.').collect::<Vec<_>>();
    if parts.len()>2 || parts[0].is_empty() || !parts[0].bytes().all(|b|b.is_ascii_digit())
        || parts.get(1).is_some_and(|s|s.is_empty()||s.len()>6||!s.bytes().all(|b|b.is_ascii_digit())) {
        return Err(invalid("share MB uses decimal bytes with at most six fractional digits"));
    }
    let whole=parts[0].parse::<u64>().map_err(|_|invalid("share MB overflow"))?;
    let fraction=parts.get(1).map_or(Ok(0),|p|format!("{p:0<6}").parse::<u64>())
        .map_err(|_|invalid("share MB overflow"))?;
    whole.checked_mul(1_000_000).and_then(|n|n.checked_add(fraction)).filter(|n|*n>0)
        .ok_or_else(||invalid("share MB must be positive without overflow"))
}
pub fn allocate(policy:&SharePolicy,video:RationalTime,audio:Option<RationalTime>)->Result<ShareBudget> {
    policy.validate()?;
    video.validate().map_err(|_| invalid("share video duration is invalid"))?;
    if let Some(v)=audio { v.validate().map_err(|_| invalid("share audio duration is invalid"))?; }
    if video<=RationalTime::ZERO || audio.is_some_and(|v|v<=RationalTime::ZERO) {
        return Err(invalid("share budgeting requires exact positive video/audio durations"));
    }
    let accepted=policy.exclusive_maximum_bytes.checked_sub(1).ok_or_else(||invalid("share cap underflow"))?;
    let payload=narrow(u128::from(accepted)*u128::from(1_000_000-policy.overhead_parts_per_million)/1_000_000)?;
    let reserve=match (&policy.audio,audio) {
        (ShareAudio::RequireSilent,Some(_))=>return Err(invalid("silent share policy cannot discard accepted audio")),
        (ShareAudio::CopyAcceptedAacOrSilent{reserve_bits_per_second,extra_bytes},Some(duration))=>{
            let n=u64::try_from(duration.numerator()).map_err(|_|invalid("share audio duration is not positive"))?;
            ceil(u128::from(*reserve_bits_per_second)*u128::from(n),8*u128::from(duration.denominator()))?
                .checked_add(*extra_bytes).ok_or_else(||invalid("share audio reserve overflow"))?
        }
        (_,None)=>0,
    };
    let video_bytes=payload.checked_sub(reserve).filter(|v|*v>0)
        .ok_or_else(||invalid("share audio/container reserve leaves no video budget"))?;
    let numerator=u64::try_from(video.numerator()).map_err(|_|invalid("share duration is not positive"))?;
    let rate=narrow(u128::from(video_bytes)*8*u128::from(video.denominator())/u128::from(numerator))?
        .min(policy.maximum_video_bits_per_second);
    if rate<policy.minimum_video_bits_per_second { return Err(invalid("share budget is impossible at the configured video bitrate floor; increase the cap or choose a separate explicit policy")); }
    Ok(ShareBudget {video_duration:video,audio_duration:audio,accepted_maximum_bytes:accepted,payload_allowance_bytes:payload,audio_reserve_bytes:reserve,initial_video_bits_per_second:rate,estimate_is_size_guarantee:false})
}
pub fn retry_rate(policy:&SharePolicy,previous:u64,actual_bytes:u64)->Result<u64> {
    policy.validate()?;
    if actual_bytes<policy.exclusive_maximum_bytes || previous<=policy.minimum_video_bits_per_second { return Err(invalid("share retry has no complete oversized candidate or quality-floor headroom")); }
    let proposed=narrow(u128::from(previous)*u128::from(policy.exclusive_maximum_bytes-1)
        *u128::from(1_000_000-policy.retry_safety_parts_per_million)/(u128::from(actual_bytes)*1_000_000))?
        .min(previous-1);
    if proposed<policy.minimum_video_bits_per_second { return Err(invalid("share retry would cross the configured quality floor")); }
    Ok(proposed)
}
pub fn is_under_cap(policy:&SharePolicy,bytes:u64)->bool {
    bytes>0 && bytes<policy.exclusive_maximum_bytes
}
