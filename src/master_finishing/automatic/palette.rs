use super::*;
use samples::Sample;
#[derive(Debug,Clone,PartialEq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Adjustment{
    pub gains:[f64;3],pub brightness:f64,pub contrast:f64,pub sample_count:u64,
    pub assumption:String,
}
pub(super) fn derive(samples:&[Sample],request:&Request)->Result<Adjustment>{
    if samples.is_empty()||samples.len()>usize::from(request.maximum_samples){
        return Err(invalid("bounded observed automatic color samples required"));
    }
    let mut rgb=[0.0;3];
    for s in samples{
        let y=(s.y_average-16.0)/219.0,u=(s.u_average-128.0)/224.0,v=(s.v_average-128.0)/224.0;
        let values=[y+1.5748*v,y-0.187324*u-0.468124*v,y+1.8556*u];
        for i in 0..3{rgb[i]+=values[i].clamp(1.0/255.0,1.0);}
    }
    for c in &mut rgb{*c/=samples.len() as f64;}
    let target=(rgb[0]+rgb[1]+rgb[2])/3.0;
    let mut gains=[1.0;3];
    if request.gray_world_balance{for i in 0..3{gains[i]=(target/rgb[i]).clamp(0.8,1.25);}}
    let(brightness,contrast)=match request.look{
        Look::Neutral=>(0.0,1.0),
        Look::Warm=>{gains[0]=(gains[0]*1.025).clamp(0.8,1.25);gains[2]=(gains[2]*0.975).clamp(0.8,1.25);(0.0,1.0)},
        Look::Cool=>{gains[0]=(gains[0]*0.975).clamp(0.8,1.25);gains[2]=(gains[2]*1.025).clamp(0.8,1.25);(0.0,1.0)},
        Look::SoftContrast=>(0.005,0.95),
    };
    Ok(Adjustment{gains,brightness,contrast,sample_count:samples.len() as u64,assumption:ASSUMPTION.into()})
}
/// Small fixed encoded-SDR cube, red-fastest order shared with the LUT owner.
pub(super) fn cube(a:&Adjustment)->Result<Vec<u8>>{
    if a.gains.iter().any(|v|!v.is_finite()||!(0.8..=1.25).contains(v))
        ||!a.brightness.is_finite()||!a.contrast.is_finite(){
        return Err(invalid("automatic color adjustment exceeds fixed profile"));
    }
    let mut text=String::from("LUT_3D_SIZE 17\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 1 1 1\n");
    for b in 0..17{for g in 0..17{for r in 0..17{
        let mut output=[0.0;3];
        for(i,value)in [r,g,b].into_iter().enumerate(){
            output[i]=(((f64::from(value)/16.0*a.gains[i])-0.5)*a.contrast+0.5+a.brightness).clamp(0.0,1.0);
        }
        text.push_str(&format!("{:.8} {:.8} {:.8}\n",output[0],output[1],output[2]));
    }}}
    let bytes=text.into_bytes();
    if bytes.len() as u64>LUT_BYTES||super::super::lut::parse(&bytes)?!=17{
        return Err(invalid("automatic color generated cube differs from finite LUT contract"));
    }Ok(bytes)
}
