use super::*;
use std::collections::BTreeMap;
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Sample{
    pub original_frame:u64,pub pts:i64,pub pts_time:f64,
    pub y_average:f64,pub u_average:f64,pub v_average:f64,
}
/// Parse bounded fixed signalstats output. Approximate printed time is checked
/// only for sample alignment; it is not a replacement exact-clock authority.
pub(super) fn parse(bytes:&[u8],p:&Plan)->Result<Vec<Sample>>{
    if bytes.len() as u64>p.maximum_trace_bytes{return Err(invalid("automatic color trace exceeds bound"));}
    let text=std::str::from_utf8(bytes).map_err(|_|invalid("automatic color trace must be UTF8"))?;
    let mut rows=Vec::new();let mut frame=None;let mut pts=0i64;let mut seconds=0f64;
    let mut values=BTreeMap::<String,f64>::new();
    fn finish(rows:&mut Vec<Sample>,frame:Option<u64>,pts:i64,seconds:f64,
        values:&BTreeMap<String,f64>,p:&Plan)->Result<()>{
        if let Some(frame)=frame{
            if frame!=rows.len() as u64||frame>=p.sample_count{return Err(invalid("automatic color sample order/count differs"));}
            let get=|key:&str|values.get(key).copied().ok_or_else(||invalid("automatic color channel average missing"));
            let original_frame=frame*p.stride;
            let expected=original_frame as f64/p.artifact.frame_rate.as_seconds_f64();
            if pts<0||rows.last().is_some_and(|last|last.pts>=pts)
                ||!seconds.is_finite()||seconds<0.0||(seconds-expected).abs()>0.001{
                return Err(invalid("automatic color printed sample time differs from admitted CFR grid"));
            }
            rows.push(Sample{original_frame,pts,pts_time:seconds,y_average:get("YAVG")?,
                u_average:get("UAVG")?,v_average:get("VAVG")?});
        }Ok(())
    }
    for line in text.lines(){
        if line.is_empty(){continue;}
        if line.len()>512{return Err(invalid("automatic color metadata line bound"));}
        if line.starts_with("frame:"){
            finish(&mut rows,frame,pts,seconds,&values,p)?;values.clear();
            let parts=line.split_whitespace().collect::<Vec<_>>();
            if parts.len()!=3{return Err(invalid("automatic color frame header differs"));}
            frame=Some(parts[0].strip_prefix("frame:").and_then(|v|v.parse().ok())
                .ok_or_else(||invalid("automatic color frame ordinal invalid"))?);
            pts=parts[1].strip_prefix("pts:").and_then(|v|v.parse().ok())
                .ok_or_else(||invalid("automatic color PTS invalid"))?;
            seconds=parts[2].strip_prefix("pts_time:").and_then(|v|v.parse().ok())
                .ok_or_else(||invalid("automatic color printed time invalid"))?;
        }else{
            if frame.is_none()||values.len()>=64{return Err(invalid("automatic color metadata membership exceeds bound"));}
            let (key,value)=line.strip_prefix("lavfi.signalstats.").and_then(|v|v.split_once('='))
                .ok_or_else(||invalid("unexpected automatic color stdout"))?;
            if key.is_empty()||key.len()>32||!key.bytes().all(|v|v.is_ascii_uppercase()||v.is_ascii_digit()){
                return Err(invalid("automatic color metadata key differs"));
            }
            let number:f64=value.parse().map_err(|_|invalid("automatic color number invalid"))?;
            if values.insert(key.into(),number).is_some(){
                return Err(invalid("duplicate or nonfinite automatic color metadata"));
            }
            if ["YAVG","UAVG","VAVG"].contains(&key)&&(!number.is_finite()||!(0.0..=255.0).contains(&number)){
                return Err(invalid("automatic color channel precision differs"));
            }
        }
    }
    finish(&mut rows,frame,pts,seconds,&values,p)?;
    if rows.len() as u64!=p.sample_count{return Err(invalid("incomplete automatic color samples"));}
    Ok(rows)
}
