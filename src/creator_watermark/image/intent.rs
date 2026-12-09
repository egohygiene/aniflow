use super::*;
pub fn intent(request:&Request,token:&CancellationToken)->Result<Intent> {
    cancelled(token)?;request.validate()?;
    let (source,artifact,geometry)=super::super::intent::observe_clean(&request.source_run_directory,&request.artifact_id,&request.configuration.tools)?;
    let image=bind(&request.configuration.image,artifact.width,artifact.height,token)?;
    if crate::final_video::observe(&request.source_run_directory)?!=source {return Err(invalid("accepted master changed during logo intent"));}
    recheck_binding(&image,token)?;
    let payload=IntentPayload{request:request.clone(),source,artifact,geometry,image};
    cancelled(token)?;
    Ok(Intent{schema:INTENT_SCHEMA.into(),intent_sha256:canonical_sha256(&payload)?,payload,
        filter_capability:"not_probed_by_read_only_intent".into(),creative_review:"awaiting; structural PNG and declared color are not visual approval".into(),publication_authority:"none".into()})
}
pub fn recheck(expected:&Intent,token:&CancellationToken)->Result<()> {
    if expected.schema!=INTENT_SCHEMA || expected.intent_sha256!=canonical_sha256(&expected.payload)?
        || intent(&expected.payload.request,token)?!=*expected {return Err(invalid("creator logo parent/PNG/configuration changed"));}
    Ok(())
}
