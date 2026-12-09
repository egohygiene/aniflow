use super::*;
use crate::destination::local;
use crate::final_video::FinalVideoVariant;
use crate::music_video_recipe::{self as recipe, finishing::coordinator::{self, AcceptedParent}};
use crate::provider::canonical_sha256;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub(crate) struct Prepared {
    pub(crate) plan: Plan,
    pub(crate) files: Vec<(PathBuf, String, (String, u64))>,
    pub(crate) protected: Vec<PathBuf>,
}
fn archival(parent: &AcceptedParent) -> Result<ArchivalMaster> {
    let a = parent.artifact();
    let h = parent.completion();
    if a.variant != FinalVideoVariant::CleanArchivalMaster || a.video_codec != "ffv1" || a.byte_count == 0 {
        return Err(invalid("archive bundle requires the current native clean FFV1 master"));
    }
    Ok(ArchivalMaster {
        relative_path: "archive/clean-master.mkv".into(), sha256: a.sha256.clone(), byte_count: a.byte_count,
        media: super::super::owner::media(a),
        acceptance: ParentAcceptance {
            accepted_binding_sha256: parent.binding_sha256().into(), completion_id: h.completion_id.clone(),
            plan_sha256: h.plan_sha256.clone(), run_manifest_sha256: h.run_manifest_sha256.clone(),
            delivery_acceptance_sha256: h.delivery_acceptance_sha256.clone(), artifact_id: a.artifact_id.clone(),
            producer_lock_sha256: a.producer_lock_sha256.clone(), stage_invocation_sha256: a.stage_invocation_sha256.clone(),
            stage_checkpoint_sha256: a.stage_checkpoint_sha256.clone(), private_report_sha256: a.private_report_sha256.clone(),
            observation_scope: "current native clean-parent acceptance and exact master bytes; no new decode or meter".into(),
        },
        audio_qc: if a.audio.is_some() { "pending archival-master audio goals and separate genuine audio review" }
            else { "accepted silent source; numeric audio QC not applicable" }.into(),
        creative_review: "pending separate full-master visual/audio review; no decision synthesized".into(),
        proof_state: "not_selected; no signature, certificate, invisible mark or timestamp adopted".into(),
    })
}
pub(super) fn exact_recipe_parent(expected:&crate::final_video::FinalVideoHandoff,
    recipe:&crate::final_video::FinalVideoHandoff,assembly:&crate::final_video::FinalVideoHandoff)->Result<()> {
    if recipe!=expected || assembly!=expected {
        return Err(invalid("reviewed SRT recipe/assembly is not this exact accepted clean parent"));
    }
    Ok(())
}
fn sidecar(selection: &ReviewedSrtSelection, parent: &AcceptedParent, token: &CancellationToken)
    -> Result<(ReviewedSrt, PathBuf, Vec<PathBuf>)>
{
    check(token)?;
    let root = &selection.recipe_run_directory;
    crate::frame_io::ensure_canonical_directory(root)?;
    // Reuse both existing entry owners. Each status already checks the attached
    // request, original audio/clock, separate current reviews and exact exports.
    let (complete, attachment, assembly) = match recipe::entry_kind(root)? {
        recipe::MusicVideoEntryKind::Indexed => {
            let status = recipe::status(root)?;
            let assembly = status.phases.iter().find(|p| p.phase == recipe::MusicVideoPhase::Assembly)
                .filter(|p| p.state == recipe::MusicVideoPhaseState::Complete)
                .and_then(|p| p.run_directory.clone());
            (status.complete, status.lyrics_delivery, assembly)
        }
        recipe::MusicVideoEntryKind::Source => {
            let status = recipe::status_source(root)?;
            let assembly = status.phases.iter().find(|p| p.phase == recipe::SourceMusicVideoPhase::Assembly)
                .filter(|p| p.state == recipe::MusicVideoPhaseState::Complete)
                .and_then(|p| p.run_directory.clone());
            (status.complete, status.lyrics_delivery, assembly)
        }
    };
    if !complete { return Err(invalid("reviewed SRT requires a complete current source or indexed recipe")); }
    let attachment = attachment.ok_or_else(|| invalid("selected recipe has no current reviewed lyric attachment"))?;
    let assembly = assembly.ok_or_else(|| invalid("selected recipe has no accepted assembly child"))?;
    exact_recipe_parent(parent.completion(), &crate::final_video::observe(root)?,
        &crate::final_video::observe_assembly(&assembly)?)?;
    let output = root.join("lyrics-delivery");
    let rendering = recipe::lyrics::observe_delivery(&attachment.workflow, &output)?;
    if rendering.delivery != attachment.delivery || rendering.delivery.runtime_qualified {
        return Err(invalid("selected SRT differs from the current exact attached words/timing/export context"));
    }
    let master = parent.artifact();
    let mut extent = master.video_interval;
    if let Some(audio) = &master.audio {
        extent = crate::temporal::TimeRange::new(extent.start.min(audio.interval.start), extent.end.max(audio.interval.end))
            .map_err(|_| invalid("accepted master has an unsupported complete audio/picture extent"))?;
    }
    if rendering.delivery.delivery_extent != extent {
        return Err(invalid("reviewed SRT delivery extent differs from the complete accepted master clock; no retiming is performed"));
    }
    let exports = rendering.delivery.exports.iter().filter(|e| e.format == crate::timed_text::TimedTextFormat::Srt)
        .collect::<Vec<_>>();
    if exports.len() != 1 || rendering.srt_byte_count == 0 || exports[0].filename != "lyrics.srt"
        || rendering.srt_file != output.join("lyrics.srt")
        || exports[0].sha256 != rendering.srt_sha256 || exports[0].byte_count != rendering.srt_byte_count
        || crate::frame_io::identity(&rendering.srt_file, crate::timed_text::MAX_EVIDENCE_BYTES)?
            != (rendering.srt_sha256.clone(), rendering.srt_byte_count)
    { return Err(invalid("selected reviewed SRT is missing, ambiguous or differs from its exact native export")); }
    let export = exports[0];
    let mut kinds = Vec::new();
    for loss in &export.losses { if !kinds.contains(&loss.kind) { kinds.push(loss.kind); } }
    let member = ReviewedSrt {
        relative_path: "sidecars/lyrics.srt".into(), sha256: rendering.srt_sha256.clone(),
        byte_count: rendering.srt_byte_count, attachment_sha256: canonical_sha256(&attachment)?,
        recipe_intent_sha256: attachment.intent_sha256.clone(),
        assembly_manifest_sha256: attachment.assembly_manifest_sha256.clone(),
        audio_receipt_sha256: attachment.audio_receipt_sha256.clone(),
        delivery_receipt_sha256: attachment.delivery_receipt_sha256.clone(),
        request_sha256: rendering.delivery.request_sha256.clone(), input_sha256: rendering.delivery.input_sha256.clone(),
        timeline_sha256: rendering.delivery.timeline_sha256.clone(),
        words_review_sha256: rendering.delivery.words_review_sha256.clone(),
        timing_review_sha256: rendering.delivery.timing_review_sha256.clone(),
        offset: rendering.delivery.offset, delivery_extent: rendering.delivery.delivery_extent,
        loss_count: export.losses.len() as u64, loss_kinds: kinds, carrier_omissions: export.carrier_omissions.clone(),
        review_scope: "current separate word/timing review records bound by existing recipe/manual owners; reviewer identity is not independently authenticated".into(),
        render_review: "not_performed; sidecar export does not approve mux, burn-in, player appearance or publishing".into(),
    };
    // Private evidence stays available and disjoint; only the exact selected
    // SRT carrier becomes a public member. Review records/requests remain local.
    let protected = vec![root.clone(), assembly, attachment.workflow.clone(), output,
        attachment.request.audio_file.clone(), rendering.srt_file.clone()];
    parent.recheck(token)?;
    check(token)?;
    Ok((member, rendering.srt_file, protected))
}
pub(crate) fn prepare(request: &Request, token: &CancellationToken) -> Result<Prepared> {
    request.validate()?; check(token)?;
    let parent = coordinator::accepted_parent(&request.coordinator_run_directory, token)?;
    let mut variants = Vec::new();
    let mut files = Vec::new();
    let mut protected = vec![request.coordinator_run_directory.clone(), parent.run_directory().to_path_buf(),
        parent.artifact().locator.clone()];
    if let Some(legacy) = request.variants_request() {
        let selected = super::super::owner::prepare(&legacy, token)?;
        if selected.plan.parent_binding_sha256 != parent.binding_sha256() {
            return Err(invalid("variant subset and archival selection have different current clean parents"));
        }
        variants = selected.plan.members;
        files = selected.files;
        protected.extend(selected.protected);
    }
    let archival_master = if request.include_archival_master {
        let member = archival(&parent)?;
        files.push((parent.artifact().locator.clone(), member.relative_path.clone(),
            (member.sha256.clone(), member.byte_count)));
        Some(member)
    } else { None };
    let reviewed_srt = if let Some(selection) = &request.reviewed_srt {
        let (member, source, inputs) = sidecar(selection, &parent, token)?;
        files.push((source, member.relative_path.clone(), (member.sha256.clone(), member.byte_count)));
        protected.extend(inputs);
        Some(member)
    } else { None };
    files.sort_by(|a,b| a.1.cmp(&b.1));
    protected.sort(); protected.dedup();
    let media_bytes = files.iter().try_fold(0_u64, |sum, (_,_,(_,bytes))|
        sum.checked_add(*bytes).ok_or_else(|| invalid("archive bundle byte sum overflow")))?;
    let projected = media_bytes.checked_add(local::bytes(request)?.len() as u64)
        .and_then(|n| n.checked_add(local::DOCUMENT_BYTES))
        .ok_or_else(|| invalid("archive bundle document allowance overflow"))?;
    if projected > request.maximum_bundle_bytes {
        return Err(invalid("selected archive, sidecar, variants and bounded documents exceed maximum_bundle_bytes"));
    }
    let plan = Plan {
        schema: PLAN_SCHEMA.into(), request_sha256: canonical_sha256(request)?,
        parent_binding_sha256: parent.binding_sha256().into(), public_metadata: request.public_metadata.clone(),
        variants, archival_master, reviewed_srt, projected_package_bytes: projected,
        package_size_basis: "exact selected logical file bytes plus actual private request and a 2 MiB manifest allowance; not allocated blocks or COW".into(),
        publication_ready: false, publication_authority: "none; selected-member integrity is not publication approval".into(),
        native_qualified: false,
        publication_gates: "destination goals, full final creative/audio/visual review and explicit publishing remain separate pending gates".into(),
    };
    local::bytes(&plan)?;
    parent.recheck(token)?;
    if let Some(selection) = &request.reviewed_srt {
        let (current, _, _) = sidecar(selection, &parent, token)?;
        if Some(&current) != plan.reviewed_srt.as_ref() {
            return Err(invalid("selected reviewed SRT changed during preparation"));
        }
    }
    check(token)?;
    Ok(Prepared { plan, files, protected })
}
pub fn plan(request: &Request, token: &CancellationToken) -> Result<Plan> {
    Ok(prepare(request, token)?.plan)
}
pub(crate) fn manifest(plan: &Plan) -> Result<Manifest> {
    Ok(Manifest { schema: MANIFEST_SCHEMA.into(),
        bundle_id: canonical_sha256(&("aniflow.media-bundle-identity/v2", plan))?,
        plan: plan.clone(), integrity_state: "complete_exact_selected_members; not_publication_approval".into() })
}
