//! Concrete text/image selection inside the existing fixed creator owner.
//! This enum has no wire tag: each existing/versioned operation keeps its bytes.
use super::*;
use std::path::Path;
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) enum NativeOperation {Text(Operation),Image(image::Operation)}
#[derive(Clone,Copy)]
pub(crate) struct Profile {
    pub pipeline:&'static str,pub stage:&'static str,pub provider:&'static str,pub capability:&'static str,
    pub registration_label:&'static str,pub asset_id:&'static str,pub asset_port:&'static str,
    pub asset_type:&'static str,pub evidence_type:&'static str,
}
pub(crate) struct Asset<'a> {pub path:&'a Path,pub sha256:&'a str,pub bytes:u64,pub maximum:u64}
impl NativeOperation {
    pub(crate) fn profile(&self)->Profile {match self {
        Self::Text(_)=>Profile{pipeline:"creator-text-watermark",stage:"creator_text",provider:PROVIDER_ID,capability:CAPABILITY_ID,
            registration_label:"aniflow-creator-text-v1",asset_id:"creator_font",asset_port:"font",asset_type:"application/octet-stream",
            evidence_type:"application/vnd.aniflow.creator-text-report+json"},
        Self::Image(_)=>Profile{pipeline:"creator-image-watermark",stage:"creator_image",provider:image::PROVIDER_ID,capability:image::CAPABILITY_ID,
            registration_label:"aniflow-creator-image-v1",asset_id:"creator_logo",asset_port:"logo",asset_type:"image/png",
            evidence_type:"application/vnd.aniflow.creator-image-report+json"},
    }}
    pub(crate) fn is_image(&self)->bool {matches!(self,Self::Image(_))}
    pub(crate) fn validate(&self)->Result<()> {match self {Self::Text(v)=>v.validate(),Self::Image(v)=>v.validate()}}
    pub(crate) fn configuration(&self)->Result<crate::ProviderConfiguration> {match self {Self::Text(v)=>v.configuration(),Self::Image(v)=>v.configuration()}}
    pub(crate) fn manifest(&self)->Result<crate::ProviderManifest> {match self {Self::Text(v)=>v.manifest(),Self::Image(v)=>v.manifest()}}
    pub(crate) fn value(&self)->Result<serde_json::Value> {match self {
        Self::Text(v)=>serde_json::to_value(v),Self::Image(v)=>serde_json::to_value(v)
    }.map_err(|_|invalid("creator native operation cannot be encoded"))}
    pub(crate) fn from_value(value:&serde_json::Value)->Result<Self> {
        match value.get("schema").and_then(serde_json::Value::as_str) {
            Some(OPERATION_SCHEMA)=>serde_json::from_value(value.clone()).map(Self::Text),
            Some(image::OPERATION_SCHEMA)=>serde_json::from_value(value.clone()).map(Self::Image),
            _=>return Err(invalid("unsupported explicit creator operation family")),
        }.map_err(|_|invalid("creator operation differs from its closed native fields"))
    }
    pub(crate) fn refresh(&self,token:&crate::CancellationToken)->Result<Self> {match self {
        Self::Text(v)=>Ok(Self::Text(Operation{schema:OPERATION_SCHEMA.into(),intent:intent(&v.intent.payload.request,token)?})),
        Self::Image(v)=>Ok(Self::Image(image::Operation{schema:image::OPERATION_SCHEMA.into(),intent:image::intent(&v.intent.payload.request,token)?})),
    }}
    pub(crate) fn recheck(&self,token:&crate::CancellationToken)->Result<()> {match self {
        Self::Text(v)=>recheck(&v.intent,token),Self::Image(v)=>image::recheck(&v.intent,token)
    }}
    pub(crate) fn tools(&self)->&AssemblyConfiguration {match self {
        Self::Text(v)=>&v.intent.payload.request.configuration.tools,Self::Image(v)=>&v.intent.payload.request.configuration.tools
    }}
    pub(crate) fn provider_executable(&self)->&Path {match self {
        Self::Text(v)=>&v.intent.payload.request.provider_executable,Self::Image(v)=>&v.intent.payload.request.provider_executable
    }}
    pub(crate) fn artifact(&self)->&FinalVideoArtifact {match self {Self::Text(v)=>&v.intent.payload.artifact,Self::Image(v)=>&v.intent.payload.artifact}}
    pub(crate) fn source(&self)->&FinalVideoHandoff {match self {Self::Text(v)=>&v.intent.payload.source,Self::Image(v)=>&v.intent.payload.source}}
    pub(crate) fn geometry(&self)->&ResolvedGeometry {match self {Self::Text(v)=>&v.intent.payload.geometry,Self::Image(v)=>&v.intent.payload.geometry}}
    pub(crate) fn asset(&self)->Asset<'_> {match self {
        Self::Text(v)=>Asset{path:&v.intent.payload.text.payload.settings.font.file,
            sha256:&v.intent.payload.text.payload.settings.font.sha256,bytes:v.intent.payload.text.font_byte_count(),maximum:text::MAXIMUM_FONT_BYTES},
        Self::Image(v)=>Asset{path:&v.intent.payload.image.payload.settings.file,
            sha256:&v.intent.payload.image.payload.settings.sha256,bytes:v.intent.payload.image.payload.byte_count,maximum:image::MAXIMUM_IMAGE_BYTES},
    }}
    pub(crate) fn materialize(&self,root:&Path,token:&crate::CancellationToken,reserve:u64)->Result<()> {match self {
        Self::Text(v)=>text::materialize(&v.intent.payload.text,root,token,reserve),
        Self::Image(v)=>image::asset::materialize(&v.intent.payload.image,root,token,reserve),
    }}
    pub(crate) fn verify_asset(&self,root:&Path,token:&crate::CancellationToken)->Result<()> {match self {
        Self::Text(v)=>{text::verify_materialized(&v.intent.payload.text,root,token)?;text::recheck(&v.intent.payload.text,token)},
        Self::Image(v)=>{image::asset::verify_materialized(&v.intent.payload.image,root,token)?;image::recheck_binding(&v.intent.payload.image,token)},
    }}
    pub(crate) fn filter_sha256(&self)->&str {match self {Self::Text(v)=>v.intent.payload.text.filter_sha256(),Self::Image(v)=>&v.intent.payload.image.payload.filter_sha256}}
    pub(crate) fn selection(&self)->crate::temporal::StreamSelection {match self {Self::Text(v)=>v.selection(),Self::Image(v)=>v.selection()}}
    pub(crate) fn output_limit(&self)->u64 {match self {Self::Text(v)=>v.output_limit(),Self::Image(v)=>v.output_limit()}}
    pub(crate) fn working_bytes(&self)->Result<u64> {match self {Self::Text(v)=>v.working_bytes(),Self::Image(v)=>v.working_bytes()}}
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
#[serde(untagged)]
pub(crate) enum NativeReport {Text(Report),Image(image::Report)}
impl NativeReport {
    pub(crate) fn read(path:&Path,is_image:bool)->Result<Self> {
        if is_image {Ok(Self::Image(read_document(path)?))} else {Ok(Self::Text(read_document(path)?))}
    }
    pub(crate) fn operation(&self)->NativeOperation {match self {Self::Text(v)=>NativeOperation::Text(v.operation.clone()),Self::Image(v)=>NativeOperation::Image(v.operation.clone())}}
    pub(crate) fn media(&self)->&VideoExportMedia {match self {Self::Text(v)=>&v.media,Self::Image(v)=>&v.media}}
    pub(crate) fn output_sha256(&self)->&str {match self {Self::Text(v)=>&v.output_sha256,Self::Image(v)=>&v.output_sha256}}
    pub(crate) fn output_bytes(&self)->u64 {match self {Self::Text(v)=>v.output_bytes,Self::Image(v)=>v.output_bytes}}
    pub(crate) fn provider_lock_sha256(&self)->&str {match self {Self::Text(v)=>&v.provider_lock_sha256,Self::Image(v)=>&v.provider_lock_sha256}}
    pub(crate) fn filter_sha256(&self)->&str {match self {Self::Text(v)=>&v.filter_sha256,Self::Image(v)=>&v.filter_sha256}}
    pub(crate) fn validate_specific(&self)->Result<()> {
        let valid=match self {
            Self::Text(v)=>v.schema==REPORT_SCHEMA && v.clean_parent_role=="retained_clean_archival_master; not_a_new_clean_encode"
                && v.output_role=="watermarked_delivery"
                && v.glyph_mapping_scope=="consistent_selected_cmap4_or12_mapping_and_global_metric_allowance_only; not_shaping_or_visual_approval"
                && v.creative_review=="awaiting; actual full candidate appearance remains separately reviewed" && v.publication_authority=="none",
            Self::Image(v)=>{
                let s=&v.operation.intent.payload.image.payload.settings;
                crate::provider::require_sha256(&v.image_decode.rgba_sha256,"complete decoded logo RGBA")?;
                v.schema==image::REPORT_SCHEMA && v.clean_parent_role=="retained_clean_archival_master; not_a_new_clean_encode"
                    && v.output_role=="watermarked_delivery" && v.image_inspection_scope==image::INSPECTION_SCOPE
                    && v.creative_review=="awaiting; actual full candidate appearance remains separately reviewed" && v.publication_authority=="none"
                    && v.image_decode.source_sha256==s.sha256 && v.image_decode.width==s.width && v.image_decode.height==s.height
                    && v.image_decode.rgba_byte_count==u64::from(s.width)*u64::from(s.height)*4
                    && v.image_decode.pixel_format=="rgba" && v.image_decode.alpha_mode=="straight" && v.image_decode.color_intent=="explicit_srgb_declaration"
            }
        };
        if !valid {return Err(invalid("creator native report family or acceptance scope differs from the selected profile"));}
        Ok(())
    }
}
pub(crate) fn image_manifest(op:&image::Operation)->Result<crate::ProviderManifest> {
    op.validate()?;
    let port=|name:&str,kind:&str,role:&str,stream:&str|serde_json::json!({"name":name,"artifact_type":kind,"artifact_role":role,"stream_role":stream,"cardinality":"one","immutable":true});
    let tools=&op.intent.payload.request.configuration.tools;
    crate::ProviderManifest::from_json_slice(&canonical_json_bytes(&serde_json::json!({
        "schema":"aniflow.provider-manifest/v1",
        "provider":{"id":image::PROVIDER_ID,"version":"1.0.0","display_name":"aniflow selected creator PNG"},
        "configuration_schemas":[image::Operation::reference()],
        "capabilities":[{"id":image::CAPABILITY_ID,"version":"1.0.0","kind":"assembler_encoder","configuration_schema":image::Operation::reference(),
        "inputs":[port("source","video/mp4","temporal_source","video"),port("logo","image/png","intermediate","attachment")],
        "outputs":[port("media","video/mp4","candidate_master","video"),port("evidence","application/vnd.aniflow.creator-image-report+json","validation_evidence","timed_metadata")],
        "batching":"whole_artifact","max_concurrency":1,
        "requirements":{"tools":crate::video_assembly::component_inventory(tools).tools.iter().map(|t|serde_json::json!({"id":t.id,"version_requirement":format!("={}",t.version),"sha256":t.sha256})).collect::<Vec<_>>(),
            "codecs":[],"models":[],"compute":{"minimum_cpu_threads":1,"minimum_memory_mib":0,"minimum_storage_mib":0,"gpu":"forbidden","network":"forbidden"}},
        "behavior":{"determinism":"environment_dependent","fidelity":"lossy","cacheable":false,"content_changes":true,
            "side_effects":["filesystem_read","filesystem_write","environment_read","subprocess"]},"lifecycle":{"progress":"none","cancellation":"process_signal"}}],
        "provenance":{"required":["input_digests","output_digests","pipeline_configuration","effective_configuration","provider_identity","capability_identity","tool_versions","codec_versions","model_identities","validation_evidence"]}
    }))?)
}

#[cfg(test)]
mod legacy_tests;
