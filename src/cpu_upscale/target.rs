//! CPU admission over the existing identity-bound target policy.
//! Never rescale pixels, switch models or infer a neural dependency for bypass.
use super::*;
use crate::upscale_target::{self,GeometryDecision,UpscaleTargetDecision,UpscaleTargetInput,
    UpscaleTargetPolicy,UpscaleTargetResources};
pub fn geometry(configuration:&Configuration,width:u32,height:u32,policy:&UpscaleTargetPolicy)->Result<GeometryDecision>{
    let decision=upscale_target::decide_geometry(width,height,Some(policy))?;
    if let Some(scale)=decision.output_scale {
        if u32::from(scale)!=configuration.model.scale()
            ||configuration.dimensions(width,height)?!=(decision.effective_width,decision.effective_height){
            return Err(invalid("CPU target needs the selected native model scale; no implicit rescale or model substitution"));
        }
    }
    Ok(decision)
}
pub fn decide(configuration:&Configuration,input:&UpscaleTargetInput,policy:&UpscaleTargetPolicy)->Result<UpscaleTargetDecision>{
    let decision=upscale_target::decide(input,Some(policy))?;
    let expected=geometry(configuration,input.width,input.height,policy)?;
    if decision.status!=expected.status||decision.output_scale!=expected.output_scale
        ||decision.effective_width!=expected.effective_width||decision.effective_height!=expected.effective_height{
        return Err(invalid("CPU target changed its exact current-frame geometry decision"));
    }
    Ok(decision)
}
pub fn resources(decision:&UpscaleTargetDecision,configuration:&Configuration)->Result<UpscaleTargetResources>{
    decision.validate()?;
    let Some(scale)=decision.output_scale else{return decision.bypass_resources();};
    if u32::from(scale)!=configuration.model.scale()
        ||configuration.dimensions(decision.input.width,decision.input.height)?
            !=(decision.effective_width,decision.effective_height){
        return Err(invalid("CPU target cannot use a different native model/output geometry"));
    }
    let mut result=decision.geometry_resources()?;
    result.native_intermediate_pixels_per_frame=Some(result.effective_pixels_per_frame);
    result.maximum_output_frame_bytes=Some(configuration.maximum_output_frame_bytes);
    result.maximum_output_png_bytes=Some(decision.input.frame_count.checked_mul(configuration.maximum_output_frame_bytes)
        .ok_or_else(||invalid("CPU target output-byte ceiling overflow"))?);
    result.maximum_working_bytes=Some(configuration.maximum_working_bytes);
    result.minimum_free_bytes=Some(configuration.minimum_free_bytes);
    Ok(result)
}
