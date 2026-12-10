//! Explicit reviewed-SRT preview and selected local caption candidates.
mod provider;
mod runtime;
mod types;
pub(crate) mod master;
pub(crate) mod branded;
pub(crate) mod image;
pub use image::{PngCaptionBinding, REQUEST_SCHEMA as PNG_REQUEST_SCHEMA,
    OPERATION_SCHEMA as PNG_OPERATION_SCHEMA, DELIVERY_SCHEMA as PNG_DELIVERY_SCHEMA,
    REPORT_SCHEMA as PNG_REPORT_SCHEMA};
pub use branded::{BrandedCaptionBinding, REQUEST_SCHEMA as BRANDED_REQUEST_SCHEMA,
    OPERATION_SCHEMA as BRANDED_OPERATION_SCHEMA, DELIVERY_SCHEMA as BRANDED_DELIVERY_SCHEMA,
    REPORT_SCHEMA as BRANDED_REPORT_SCHEMA};
pub use master::{CaptionDeliveryObservation, MasterCaptionDeliveryReport, MasterCaptionMetadata,
    MASTER_CONFIGURATION_SCHEMA, MASTER_DELIVERY_SCHEMA, MASTER_OPERATION_SCHEMA, MASTER_REPORT_SCHEMA, MASTER_REQUEST_SCHEMA};
use crate::destination::{cancelled, invalid, local};
use crate::frame_io::{ensure_canonical_directory, identity};
use crate::music_video_recipe::{
    lyrics,
    manual::{ManualReview, ReviewDecision},
};
use crate::provider::{canonical_json_bytes, canonical_sha256};
use crate::temporal::RationalTime;
use crate::{CancellationToken, Result};
pub(crate) use provider::execute_invocation;
pub use runtime::{
    delivery_plan, delivery_report, delivery_resume, delivery_run, preview_plan, preview_resume,
    preview_run, preview_status, master_delivery_report, branded_delivery_report, png_delivery_report, observe_delivery,
};
pub(crate) use runtime::{delivery_run_at, preview_run_at, current_delivery_operation};
use std::path::Path;
pub use types::*;
pub const PROVIDER_ID: &str = "org.egohygiene.aniflow.caption-render";
const SCHEMA: &str = "aniflow.caption-operation/v1";
const FONT_BYTES: u64 = 16_777_216;
const PREVIEW_SCOPE: &str = "selected_frames_only; soft_mux_player_typography_not_qualified; full_delivery_review_remains_separate";
const DELIVERY_SCOPE: &str = "supplied_preview_declaration_authorizes_candidate_generation_only; full_delivery_creative_review_not_performed";
fn mapped(error: anyhow::Error) -> crate::Error {
    crate::Error::from_anyhow(crate::ErrorCategory::Media, error)
}
fn hex(value: &str) -> bool {
    value.len() == 6 && value.bytes().all(|b| b.is_ascii_hexdigit())
}
impl CaptionConfiguration {
    pub fn validate(&self) -> Result<()> {
        self.settings.validate()?;
        if self.schema == MASTER_CONFIGURATION_SCHEMA { master::validate_configuration_paths(self)?; }
        crate::provider::require_sha256(&self.font.sha256, "caption font")?;
        if !matches!(self.schema.as_str(), "aniflow.caption-configuration/v1" | MASTER_CONFIGURATION_SCHEMA)
            || (self.schema == "aniflow.caption-configuration/v1" && self.settings.delivery_metadata.is_some())
            || (self.schema == MASTER_CONFIGURATION_SCHEMA
                && (self.mode != CaptionMode::BurnIn || self.settings.delivery_metadata.is_none()))
            || !(8..=128).contains(&self.style.font_size)
            || self.style.bottom_margin > 4096
            || !hex(&self.style.foreground)
            || !hex(&self.style.box_color)
            || self.preview_cue_indices.len() > 8
            || (self.schema == MASTER_CONFIGURATION_SCHEMA && self.preview_cue_indices.iter().any(|index| *index > 63))
            || self
                .preview_cue_indices
                .iter()
                .enumerate()
                .any(|(i, n)| self.preview_cue_indices[..i].contains(n))
        {
            return Err(invalid(
                "caption configuration needs finite plain-text style, explicit font and existing native settings; metadata remux remains separately selected",
            ));
        }
        Ok(())
    }
}
impl CaptionRequest {
    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 65_536 {
            return Err(invalid("caption request exceeds 64 KiB"));
        }
        if let Ok(header) = serde_json::from_slice::<serde_json::Value>(bytes) {
            branded::request_shape(&header)?;
            image::request_shape(&header)?;
            if matches!(header.get("schema").and_then(serde_json::Value::as_str), Some(MASTER_REQUEST_SCHEMA | branded::REQUEST_SCHEMA | image::REQUEST_SCHEMA)) {
                master::request_shape(&header)?;
                let request: Self = crate::provider::decode_json(bytes, "caption v2 request")
                    .map_err(|_| invalid("caption v2 request does not match its closed fields"))?;
                request.validate()?;
                return Ok(request);
            }
        }
        let value: Self = crate::provider::decode_json(bytes, "caption request")?;
        value.validate()?;
        Ok(value)
    }
    pub fn validate(&self) -> Result<()> {
        self.configuration.validate()?;
        branded::validate_request(self)?;
        image::validate_request(self)?;
        if self.is_archival_master_profile() { master::validate_request_paths(self)?; }
        if !matches!(self.schema.as_str(), "aniflow.caption-request/v1" | MASTER_REQUEST_SCHEMA | branded::REQUEST_SCHEMA | image::REQUEST_SCHEMA)
            || (self.is_archival_master_profile() != (self.configuration.schema == MASTER_CONFIGURATION_SCHEMA))
            || self.artifact_id.is_empty()
            || self.artifact_id.len() > 64
        {
            return Err(invalid(
                "caption request needs its exact selected video artifact",
            ));
        }
        Ok(())
    }
}
fn frame_at(time: crate::audio_analysis::AudioRationalTime, rate: RationalTime) -> Result<u64> {
    rate.validate().map_err(mapped)?;
    if time.numerator < 0 || time.denominator == 0 || rate.numerator() <= 0 {
        return Err(invalid("caption time must be a nonnegative exact interval"));
    }
    let top = (time.numerator as u128)
        .checked_mul(rate.numerator() as u128)
        .ok_or_else(|| invalid("caption frame clock overflow"))?;
    let bottom = u128::from(time.denominator)
        .checked_mul(u128::from(rate.denominator()))
        .ok_or_else(|| invalid("caption frame clock overflow"))?;
    u64::try_from(top.div_ceil(bottom)).map_err(|_| invalid("caption ordinal exceeds its bound"))
}
fn cues(
    lyrics: &lyrics::ReviewedLyricsRendering,
    video: &crate::final_video::FinalVideoArtifact,
) -> Result<Vec<CaptionCue>> {
    lyrics.document.validate()?;
    if lyrics.delivery.delivery_extent != video.video_interval
        || lyrics.document.cues.is_empty()
        || lyrics.document.cues.len() > 64
    {
        return Err(invalid(
            "caption rendering requires 1..64 complete cues in the exact selected picture extent; no implicit excerpt/trim",
        ));
    }
    let mut output = Vec::new();
    let mut previous = 0;
    for cue in &lyrics.document.cues {
        if cue.text.trim().is_empty()
            || cue.text.chars().count() > 512
            || cue.text.lines().count() > 4
            || cue.text.contains(['<', '>', '{', '}'])
        {
            return Err(invalid(
                "initial caption renderer accepts bounded plain authored lines without rich markup",
            ));
        }
        let crate::timed_text::CueTiming::Interval { start, end } = cue.timing else {
            return Err(invalid("caption cues require explicit intervals"));
        };
        let first = frame_at(start, video.frame_rate)?;
        let last = frame_at(end, video.frame_rate)?;
        if first >= last || last > video.frame_count || first < previous {
            return Err(invalid(
                "caption intervals overlap on the selected CFR grid, fall outside picture or have no visible frame",
            ));
        }
        output.push(CaptionCue {
            id: cue.id.clone(),
            text: cue.text.clone(),
            first_frame: first,
            end_frame: last,
        });
        previous = last;
    }
    Ok(output)
}
fn selection(configuration: &CaptionConfiguration, cues: &[CaptionCue]) -> Result<Vec<u64>> {
    let indices = if configuration.preview_cue_indices.is_empty() {
        let mut v = vec![0, cues.len() / 2, cues.len() - 1];
        v.sort();
        v.dedup();
        v
    } else {
        configuration.preview_cue_indices.clone()
    };
    let mut ordinals = Vec::new();
    for index in indices {
        let cue = cues
            .get(index)
            .ok_or_else(|| invalid("preview cue index is outside the reviewed carrier"))?;
        ordinals.push(cue.first_frame + (cue.end_frame - cue.first_frame - 1) / 2);
    }
    ordinals.sort();
    ordinals.dedup();
    Ok(ordinals)
}
fn capture(
    request: &CaptionRequest,
    renderer_sha256: &str,
    token: &CancellationToken,
) -> Result<CaptionOperation> {
    cancelled(token)?;
    request.validate()?;
    let completion = crate::final_video::observe(&request.video_run_directory)?;
    let source = completion
        .artifacts
        .iter()
        .find(|a| a.artifact_id == request.artifact_id)
        .ok_or_else(|| invalid("selected accepted video artifact missing"))?
        .clone();
    if identity(
        &source.locator,
        request.configuration.settings.maximum_source_bytes,
    )? != (source.sha256.clone(), source.byte_count)
        || u64::from(source.width) * u64::from(source.height)
            > request.configuration.settings.maximum_pixels
    {
        return Err(invalid(
            "caption source exceeds selected media/pixel bounds",
        ));
    }
    if request.is_archival_master_profile() {
        master::check_master_source(&source, &request.configuration)?;
    } else {
        if source.artifact_id == "captioned_delivery"
            || source.variant != crate::final_video::FinalVideoVariant::DestinationCopy
            || source.video_codec != "h264"
            || source.pixel_format != "yuv420p"
            || source.color_primaries != "bt709"
            || source.color_transfer != "bt709"
            || source.color_matrix != "bt709"
            || source.color_range != "tv"
            || !crate::final_video::square_pixels(&source.sample_aspect_ratio)
            || source.orientation_degrees != 0
            || source.video_interval.start != RationalTime::ZERO
            || source.frame_count == 0
            || source.frame_count > 100_000
            || request.configuration.style.bottom_margin >= source.height
            || source
                .audio
                .as_ref()
                .is_some_and(|a| a.codec != "aac" || a.profile != "LC")
        {
            return Err(invalid(
                "caption source must be a current uncaptioned fixed H.264 SDR/CFR destination copy with original AAC and square/unrotated zero-origin picture",
            ));
        }
    }
    let lyrics = lyrics::observe_delivery(
        &request.lyrics_run_directory,
        &request.lyrics_delivery_directory,
    )?;
    let cues = cues(&lyrics, &source)?;
    let preview_ordinals = selection(&request.configuration, &cues)?;
    let font = observe_font(&request.configuration.font)?;
    crate::video_assembly::observe_components(&request.configuration.settings)?;
    let creator_text = branded::capture(request, &source, &cues, token)?;
    let creator_image = image::capture(request, &source, &cues, token)?;
    let result = CaptionOperation {
        schema: if request.schema == image::REQUEST_SCHEMA { image::OPERATION_SCHEMA }
            else if request.schema == branded::REQUEST_SCHEMA { branded::OPERATION_SCHEMA }
            else if request.is_archival_master_profile() { MASTER_OPERATION_SCHEMA } else { SCHEMA }.into(),
        work: CaptionWork::Preview,
        renderer_sha256: renderer_sha256.into(),
        request: request.clone(),
        source: CaptionSource {
            completion_id: completion.completion_id,
            plan_sha256: completion.plan_sha256,
            run_manifest_sha256: completion.run_manifest_sha256,
            artifact: source,
        },
        lyrics,
        font_byte_count: font.1,
        cues,
        preview_ordinals,
        preview: None,
        declaration: None,
        creator_text,
        creator_image,
    };
    result.validate()?;
    cancelled(token)?;
    Ok(result)
}
/// Current local font admission shared with inert toolchain preparation. Header
/// and byte identity establish neither glyph coverage nor font licensing.
pub(crate) fn observe_font(font: &CaptionFont) -> Result<(String, u64)> {
    let observed = identity(&font.file, FONT_BYTES)?;
    if observed.0 != font.sha256 {
        return Err(invalid("caption font changed"));
    }
    use std::io::Read;
    let mut head = [0u8; 4];
    crate::audio_inspection::process::open_regular(&font.file)
        .map_err(|_| invalid("font unavailable"))?
        .read_exact(&mut head)
        .map_err(|_| invalid("font header truncated"))?;
    if !matches!(&head, b"OTTO" | b"\0\x01\0\0") {
        return Err(invalid(
            "initial caption font requires one explicitly pinned TrueType/OpenType face; no font collection or discovery",
        ));
    }
    if identity(&font.file, FONT_BYTES)? != observed {
        return Err(invalid("caption font changed during inspection"));
    }
    Ok(observed)
}
impl CaptionOperation {
    pub(crate) fn context(&self) -> Result<String> {
        if self.request.schema == image::REQUEST_SCHEMA {
            return canonical_sha256(&("aniflow.caption-preview-context/v3", &self.renderer_sha256,
                &self.request, &self.source, &self.lyrics, self.font_byte_count, &self.cues,
                &self.preview_ordinals, &self.creator_image, image::LAYOUT_POLICY));
        }
        if self.request.schema == branded::REQUEST_SCHEMA {
            return canonical_sha256(&("aniflow.caption-preview-context/v2", &self.renderer_sha256,
                &self.request, &self.source, &self.lyrics, self.font_byte_count, &self.cues,
                &self.preview_ordinals, &self.creator_text, branded::LAYOUT_POLICY));
        }
        canonical_sha256(&(
            "aniflow.caption-preview-context/v1",
            &self.renderer_sha256,
            &self.request,
            &self.source,
            &self.lyrics,
            self.font_byte_count,
            &self.cues,
            &self.preview_ordinals,
            "drawtext-file-plain-cfr/1",
        ))
    }
    pub(crate) fn validate(&self) -> Result<()> {
        self.request.validate()?;
        branded::validate_operation(self)?;
        image::validate_operation(self)?;
        crate::provider::require_sha256(&self.renderer_sha256, "caption renderer implementation")?;
        if self.schema != if self.request.schema == image::REQUEST_SCHEMA { image::OPERATION_SCHEMA }
            else if self.request.schema == branded::REQUEST_SCHEMA { branded::OPERATION_SCHEMA }
            else if self.is_archival_master_profile() { MASTER_OPERATION_SCHEMA } else { SCHEMA }
            || self.cues != cues(&self.lyrics, &self.source.artifact)?
            || self.preview_ordinals != selection(&self.request.configuration, &self.cues)?
            || self.font_byte_count > FONT_BYTES
        {
            return Err(invalid(
                "caption operation differs from its exact source/carrier/frame selection",
            ));
        }
        if self.is_archival_master_profile() { master::check_master_source(&self.source.artifact, &self.request.configuration)?; }
        match self.work {
            CaptionWork::Preview if self.preview.is_none() && self.declaration.is_none() => {}
            CaptionWork::Deliver => {
                let binding = self
                    .preview
                    .as_ref()
                    .ok_or_else(|| invalid("caption delivery needs accepted preview evidence"))?;
                let declaration = self.declaration.as_ref().ok_or_else(|| {
                    invalid("caption delivery needs a supplied preview declaration")
                })?;
                declaration.validate()?;
                validate_declaration(&self.context()?, binding, declaration)?;
            }
            _ => {
                return Err(invalid(
                    "caption preview cannot contain a declaration or existing preview",
                ));
            }
        }
        local::bytes(self)?;
        Ok(())
    }
    fn schema_reference(&self) -> crate::ConfigurationSchemaReference {
        if self.request.schema == image::REQUEST_SCHEMA {
            return crate::ConfigurationSchemaReference {
                id: image::OPERATION_SCHEMA.into(), version: "4.0.0".into(),
                sha256: local::hash(include_bytes!("../../docs/contracts/caption-operation-v4.schema.json")),
            };
        }
        if self.request.schema == branded::REQUEST_SCHEMA {
            crate::ConfigurationSchemaReference {
                id: branded::OPERATION_SCHEMA.into(), version: "3.0.0".into(),
                sha256: local::hash(include_bytes!("../../docs/contracts/caption-operation-v3.schema.json")),
            }
        } else if self.is_archival_master_profile() {
            crate::ConfigurationSchemaReference {
                id: MASTER_OPERATION_SCHEMA.into(), version: "2.0.0".into(),
                sha256: local::hash(include_bytes!("../../docs/contracts/caption-operation-v2.schema.json")),
            }
        } else {
            crate::ConfigurationSchemaReference {
                id: SCHEMA.into(), version: "1.0.0".into(),
                sha256: local::hash(include_bytes!("../../docs/contracts/caption-operation-v1.schema.json")),
            }
        }
    }
    fn configuration(&self) -> Result<crate::ProviderConfiguration> {
        self.validate()?;
        let value = serde_json::to_value(self)
            .map_err(|_| invalid("cannot serialize caption operation"))?;
        crate::ProviderConfiguration::new(
            crate::ProviderReference {
                id: PROVIDER_ID.into(),
                version: "1.0.0".into(),
            },
            crate::CapabilityReference {
                id: self.work.capability().into(),
                version: "1.0.0".into(),
            },
            self.schema_reference(),
            value
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        )
    }
    fn manifest(&self) -> Result<crate::ProviderManifest> {
        let port = |name: &str, kind: &str, role: &str, stream: &str| serde_json::json!({"name":name,"artifact_type":kind,"artifact_role":role,"stream_role":stream,"cardinality":"one","immutable":true});
        let mut value = serde_json::json!({"schema":"aniflow.provider-manifest/v1","provider":{"id":PROVIDER_ID,"version":"1.0.0","display_name":"aniflow selected caption preview/delivery"},"configuration_schemas":[self.schema_reference()],"capabilities":[{
            "id":self.work.capability(),"version":"1.0.0","kind":"assembler_encoder","configuration_schema":self.schema_reference(),
            "inputs":[port("source","video/mp4","temporal_source","video"),port("srt","application/x-subrip","temporal_component","subtitle"),port("font","application/octet-stream","intermediate","attachment")],
            "outputs":[port("media",self.work.media_type(),if self.work==CaptionWork::Preview {"intermediate"}else{"candidate_master"},"video"),port("evidence","application/vnd.aniflow.caption-report+json","validation_evidence","timed_metadata")],
            "batching":"whole_artifact","max_concurrency":1,"requirements":{"tools":crate::video_assembly::component_inventory(&self.request.configuration.settings).tools.iter().map(|t|serde_json::json!({"id":t.id,"version_requirement":format!("={}",t.version),"sha256":t.sha256})).collect::<Vec<_>>(),"codecs":[],"models":[],"compute":{"minimum_cpu_threads":1,"minimum_memory_mib":0,"minimum_storage_mib":0,"gpu":"forbidden","network":"forbidden"}},
            "behavior":{"determinism":"environment_dependent","fidelity":if self.work==CaptionWork::Deliver&&self.request.configuration.mode==CaptionMode::SoftMux {"lossless"}else{"lossy"},"cacheable":false,"content_changes":self.work==CaptionWork::Preview||self.request.configuration.mode==CaptionMode::BurnIn,"side_effects":["filesystem_read","filesystem_write","environment_read","subprocess"]},"lifecycle":{"progress":"none","cancellation":"process_signal"}}],
            "provenance":{"required":["input_digests","output_digests","pipeline_configuration","effective_configuration","provider_identity","capability_identity","tool_versions","codec_versions","model_identities","validation_evidence"]}});
        if self.creator_text.is_some() {
            value["capabilities"][0]["inputs"].as_array_mut().ok_or_else(|| invalid("caption ports missing"))?
                .push(port("creator_font","application/octet-stream","intermediate","attachment"));
        }
        if self.creator_image.is_some() {
            value["capabilities"][0]["inputs"].as_array_mut().ok_or_else(|| invalid("caption ports missing"))?
                .push(port("creator_logo", "image/png", "intermediate", "attachment"));
        }
        crate::ProviderManifest::from_json_slice(&canonical_json_bytes(&value)?)
    }
    fn working_bytes(&self) -> Result<u64> {
        let settings = &self.request.configuration.settings;
        let tools = crate::video_assembly::observe_components(settings)?;
        let total = self
            .source
            .artifact
            .byte_count
            .checked_mul(3)
            .and_then(|n| n.checked_add(settings.maximum_output_bytes.checked_mul(3)?))
            .and_then(|n| {
                n.checked_add(
                    settings
                        .maximum_frame_bytes
                        .checked_mul(self.preview_ordinals.len() as u64 * 2)?,
                )
            })
            .and_then(|n| n.checked_add((tools[0].1 + tools[1].1).checked_mul(2)?))
            .and_then(|n| n.checked_add(self.font_byte_count * 2 + 268_435_456))
            .ok_or_else(|| invalid("caption storage bound overflow"))?;
        let total = total.checked_add(self.creator_text.as_ref().map_or(0, |binding|
            binding.creator.font_byte_count() * 3 + binding.creator.text_byte_count() * 3))
            .ok_or_else(|| invalid("combined caption font/text storage bound overflow"))?;
        let total = total.checked_add(self.creator_image.as_ref().map_or(0, |binding| {
            let p = &binding.logo.payload;
            p.byte_count * 3 + u64::from(p.settings.width) * u64::from(p.settings.height) * 4 * 3
        })).ok_or_else(|| invalid("PNG caption storage allowance overflow"))?;
        if total > settings.maximum_working_bytes {
            return Err(invalid(
                "caption source/tools/preview/native evidence exceed selected working-byte admission",
            ));
        }
        Ok(total)
    }
}
fn validate_declaration(
    context: &str,
    binding: &PreviewBinding,
    declaration: &ManualReview,
) -> Result<()> {
    declaration.validate()?;
    for hash in [
        &binding.report_sha256,
        &binding.context_sha256,
        &binding.subject_sha256,
    ] {
        crate::provider::require_sha256(hash, "caption preview binding")?;
    }
    if declaration.decision != ReviewDecision::Approve
        || binding.context_sha256 != context
        || declaration.context_sha256 != binding.context_sha256
        || declaration.subject_sha256 != binding.subject_sha256
    {
        return Err(invalid(
            "caption declaration must approve the exact selected preview context and bytes",
        ));
    }
    Ok(())
}
impl CaptionWork {
    fn stage(self) -> &'static str {
        match self {
            Self::Preview => "caption_preview",
            Self::Deliver => "caption_delivery",
        }
    }
    fn capability(self) -> &'static str {
        match self {
            Self::Preview => "aniflow/caption-preview",
            Self::Deliver => "aniflow/caption-delivery",
        }
    }
    fn media_type(self) -> &'static str {
        match self {
            Self::Preview => "application/vnd.aniflow.caption-preview-png-set",
            Self::Deliver => "video/mp4",
        }
    }
    fn artifact(self) -> &'static str {
        match self {
            Self::Preview => "caption_frames",
            Self::Deliver => "captioned_delivery",
        }
    }
    fn evidence(self) -> &'static str {
        match self {
            Self::Preview => "caption_preview_evidence",
            Self::Deliver => "caption_delivery_evidence",
        }
    }
}
#[cfg(test)]
mod tests;
