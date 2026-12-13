//! CPU adapter into the same runtime acceptance observer and single-copy estimator.
use super::*;
fn weights(plan:&crate::PipelineV3Plan)->Result<Vec<(String,u64)>>{
    plan.payload.stages.iter().filter(|stage|stage.capability.id==crate::cpu_upscale::CHUNK)
        .map(|stage|{
            if stage.provider_lock.payload.provider.id!=crate::cpu_upscale::PROVIDER{
                return Err(refusal(ErrorCategory::State,"CPU checkpoint producer differs"));
            }
            let port=stage.inputs.iter().find(|port|port.port=="frames")
                .ok_or_else(||refusal(ErrorCategory::State,"CPU checkpoint frame inputs missing"))?;
            let count=u64::try_from(port.artifacts.len()).map_err(|_|refusal(ErrorCategory::Input,"CPU checkpoint count overflow"))?;
            if !(1..=256).contains(&count){return Err(refusal(ErrorCategory::State,"CPU checkpoint partition unsupported"));}
            Ok((stage.id.clone(),count))
        }).collect()
}
pub fn observe(run:impl AsRef<Path>,current:&crate::cpu_upscale::Request,limits:Limits,
    token:&CancellationToken)->Result<ValidatedCredit>{
    observe_inner(run.as_ref(),current,limits,token).map_err(|error|
        refusal(error.category(),"CPU remaining observation refused changed/unavailable source, runtime, checkpoint or finite allowance"))
}
fn observe_inner(run:&Path,current:&crate::cpu_upscale::Request,limits:Limits,
    token:&CancellationToken)->Result<ValidatedCredit>{
    limits.validate()?;let budget=Budget::new(limits,token)?;
    let(plan,bindings,bounds)=crate::cpu_upscale::remaining_inputs(current,token)?;budget.check()?;
    let source=current_geometry(&plan,&current.frame_index,&budget)?;
    let weights=weights(&plan)?;
    let total=weights.iter().try_fold(0u64,|sum,(_,count)|add(sum,*count))?;
    if weights.is_empty()||weights.len()>1024||total!=source.frame_count{
        return Err(refusal(ErrorCategory::State,"CPU native partition does not cover exact current source"));
    }
    let observed=crate::run_v3::observe_reusable(run,&plan,&bindings,bounds.into(),&budget)?;
    let(units,verified_accepted_pngs,verified_accepted_png_bytes)=current_units(&observed.accepted,
        weights.iter().map(|(id,count)|(id.as_str(),*count)),Profile::Cpu,&budget)?;
    if verified_accepted_pngs>source.frame_count{return Err(refusal(ErrorCategory::State,"CPU accepted count exceeds current source"));}
    let(final_plan,_,_)=crate::cpu_upscale::remaining_inputs(current,token)?;budget.check()?;
    if final_plan!=plan{return Err(refusal(ErrorCategory::State,"CPU source/runtime/model/tool/settings changed during observation"));}
    let unit_count=units.len() as u64;
    let scale=u8::try_from(current.settings.model.scale()).map_err(|_|refusal(ErrorCategory::Configuration,"CPU scale overflow"))?;
    Ok(ValidatedCredit{profile:Profile::Cpu,source,native_scale:scale,output_scale:scale,
        frames_per_checkpoint:current.settings.frames_per_chunk,units,
        summary:VerifiedSummary{plan_sha256:observed.plan_sha256,manifest_sha256:observed.manifest_sha256,
            current_configuration_sha256:canonical_sha256(&current.settings)?,checked_stages:observed.checked_stages,
            uncredited_stages:observed.uncredited_stages,verified_checkpoint_units:unit_count,
            verified_accepted_pngs,verified_accepted_png_bytes},limits,cost:budget.cost()})
}
