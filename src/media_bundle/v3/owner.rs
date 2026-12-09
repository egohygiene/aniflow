use super::*;
use crate::destination::local;
use crate::provider::canonical_sha256;
use std::path::PathBuf;
#[derive(Debug,Clone)]
pub(crate) struct Prepared {pub(crate) plan:Plan,pub(crate) files:Vec<(PathBuf,String,(String,u64))>,pub(crate) protected:Vec<PathBuf>}
fn source(request:&Request,token:&CancellationToken)->Result<(BundlePlan,Vec<(PathBuf,String,(String,u64))>,Vec<PathBuf>)> {
    Ok(match &request.bundle {
        BundleRequest::Variants{request}=>{let value=super::super::owner::prepare(request,token)?;
            (BundlePlan::Variants{plan:value.plan},value.files,value.protected)},
        BundleRequest::Archive{request}=>{let value=super::super::v2::owner::prepare(request,token)?;
            (BundlePlan::Archive{plan:value.plan},value.files,value.protected)},
    })
}
pub(crate) fn prepare(request:&Request,token:&CancellationToken)->Result<Prepared> {
    request.validate()?;check(token)?;
    let (base,files,mut protected)=source(request,token)?;
    let original_protected=protected.clone();
    let mut evaluated=Vec::new();
    for selected in &request.goals {
        check(token)?;
        let goal=goals::observe(request.bundle.coordinator(),selected,token)?;
        let member=&files.iter().find(|(_,relative,_)|relative==&format!("variants/{}.mp4",selected.variant_id))
            .ok_or_else(||invalid("goal has no exact copied member"))?.2;
        if goal.parent_binding_sha256!=base.parent()||goal.subject_sha256!=member.0||goal.subject_bytes!=member.1
        {return Err(invalid("goal subject differs from selected bundle member or exact clean-parent authority"));}
        if let Some(qc)=&selected.final_audio_qc{protected.push(qc.directory.clone());}
        evaluated.push(goal);
    }
    let (current,current_files,current_protected)=source(request,token)?;
    if current!=base||current_files!=files||current_protected!=original_protected {
        return Err(invalid("selected bundle authority changed during current goal preparation"));
    }
    evaluated.sort_by(|a,b|a.variant_id.cmp(&b.variant_id));
    protected.sort();protected.dedup();
    let bytes=files.iter().try_fold(0_u64,|sum,(_,_,(_,n))|
        sum.checked_add(*n).ok_or_else(||invalid("goal bundle byte sum overflow")))?;
    let projected=bytes.checked_add(local::bytes(request)?.len() as u64).and_then(|n|n.checked_add(local::DOCUMENT_BYTES))
        .ok_or_else(||invalid("goal bundle document allowance overflow"))?;
    if projected>request.bundle.maximum(){return Err(invalid("selected media, goal request and bounded manifest exceed maximum_bundle_bytes"));}
    let plan=Plan {schema:PLAN_SCHEMA.into(),request_sha256:canonical_sha256(request)?,source_bundle_plan:base,
        goals:evaluated,projected_package_bytes:projected,
        package_size_basis:"exact selected member bytes plus actual private v3 request and a 2 MiB manifest allowance; source selection allowances are not additive".into(),
        native_qualified:false,creative_approval:"not_performed".into(),publication_authority:"none".into(),publication_ready:false};
    local::bytes(&plan)?;
    check(token)?;
    Ok(Prepared{plan,files,protected})
}
pub fn plan(request:&Request,token:&CancellationToken)->Result<Plan>{Ok(prepare(request,token)?.plan)}
pub(crate) fn manifest(plan:&Plan)->Result<Manifest>{
    Ok(Manifest {schema:MANIFEST_SCHEMA.into(),bundle_id:canonical_sha256(&("aniflow.media-bundle-identity/v3",plan))?,
        plan:plan.clone(),integrity_state:"complete_exact_selected_members_and_current_goal_observations; not_goal_match_or_publication_approval".into()})
}
