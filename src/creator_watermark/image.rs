//! Explicit pinned static PNG creator logo; ordinary text v1 remains separate.
pub(crate) mod asset;
mod intent;
pub use asset::{bind, filter, recheck_binding, ImageBinding, ImageSettings, ImageStyle, ColorIntent, AlphaMode, BINDING_SCHEMA};
pub use intent::{intent, recheck};
pub(crate) use super::runtime::image_run_at as run_at;
pub use super::runtime::{image_plan as plan, image_run as run, image_resume as resume, image_observe as observe};
use super::*;
use crate::CancellationToken;
pub const PROVIDER_ID: &str = "org.egohygiene.aniflow.creator-image-watermark";
pub const CAPABILITY_ID: &str = "aniflow/render-creator-image";
pub const REQUEST_SCHEMA: &str = "aniflow.creator-image-request/v1";
pub const INTENT_SCHEMA: &str = "aniflow.creator-image-intent/v1";
pub const OPERATION_SCHEMA: &str = "aniflow.creator-image-operation/v1";
pub const REPORT_SCHEMA: &str = "aniflow.creator-image-report/v1";
pub const MAXIMUM_IMAGE_BYTES: u64 = 16_777_216;
pub const INSPECTION_SCOPE: &str = "static_RGBA8_PNG_CRC_and_dimensions; explicit_sRGB_straight_alpha; native_complete_RGBA_decode; not_color_truth_or_visual_approval";
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration { pub schema:String, pub tools:AssemblyConfiguration, pub image:ImageSettings }
impl Configuration {
    pub fn validate(&self)->Result<()> {
        self.tools.validate()?; self.image.validate()?;
        if self.schema!="aniflow.creator-image-configuration/v1" || self.tools.delivery_metadata.is_none()
            || self.tools.delivery_crf!=18 || self.tools.preset!="medium" {
            return Err(invalid("creator image requires explicit metadata policy and H264 CRF18/medium"));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema:String, pub source_run_directory:PathBuf, pub artifact_id:String,
    pub configuration:Configuration, pub provider_executable:PathBuf,
}
impl Request {
    pub fn validate(&self)->Result<()> {
        self.configuration.validate()?;
        let absolute=|p:&std::path::Path| p.is_absolute() && p.to_str().is_some_and(|s|
            s.len()<=4096 && !s.chars().any(char::is_control) && !s.split(['/', '\\']).any(|v|matches!(v,"."|"..")));
        if self.schema!=REQUEST_SCHEMA || self.artifact_id.is_empty() || self.artifact_id.len()>64
            || !absolute(&self.source_run_directory) || !absolute(&self.provider_executable)
            || !absolute(&self.configuration.tools.ffmpeg.executable) || !absolute(&self.configuration.tools.ffprobe.executable) {
            return Err(invalid("creator image needs normalized absolute paths and exact accepted source identity"));
        }
        Ok(())
    }
    pub fn load(path:impl AsRef<std::path::Path>)->Result<Self> {
        use std::io::Read as _;
        let mut data=Vec::new();
        crate::audio_inspection::process::open_regular(path.as_ref()).map_err(|_|invalid("image request requires a regular nonsymlink file"))?
            .take(65_537).read_to_end(&mut data).map_err(|_|invalid("cannot read bounded image request"))?;
        Self::from_json_slice(&data)
    }
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        if bytes.len()>65_536 {return Err(invalid("creator image request exceeds 64 KiB"));}
        let value:serde_json::Value=crate::provider::decode_json(bytes,"creator image request").map_err(|_|invalid("invalid closed creator image request"))?;
        let c=&value["configuration"]; let i=&c["image"]; let tools=&c["tools"];
        if !value.is_object() || !c.is_object() || !i.is_object() || !i["style"].is_object()
            || !i["style"]["position"].is_string() || !i["color_intent"].is_string() || !i["alpha_mode"].is_string()
            || !tools.is_object() || !tools["ffmpeg"].is_object() || !tools["ffprobe"].is_object()
            || !tools["delivery_metadata"].is_object() || !tools["delivery_metadata"]["mode"].is_string()
            || !tools["delivery_metadata"]["approved"].is_object() {
            return Err(invalid("creator image requires object records and string enums"));
        }
        let request:Self=crate::provider::decode_json(bytes,"creator image request").map_err(|_|invalid("creator image differs from closed request fields"))?;
        request.validate()?; Ok(request)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntentPayload {
    pub request:Request, pub source:FinalVideoHandoff, pub artifact:FinalVideoArtifact,
    pub geometry:ResolvedGeometry, pub image:ImageBinding,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intent { pub schema:String, pub intent_sha256:String, pub payload:IntentPayload,
    pub filter_capability:String, pub creative_review:String, pub publication_authority:String }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Operation { pub schema:String, pub intent:Intent }
impl Operation {
    pub(crate) fn validate(&self)->Result<()> {
        let p=&self.intent.payload; p.request.validate()?; p.image.validate()?;
        super::intent::check_master(&p.artifact,&p.request.configuration.tools)?;
        if self.schema!=OPERATION_SCHEMA || self.intent.schema!=INTENT_SCHEMA || self.intent.intent_sha256!=canonical_sha256(p)?
            || !p.source.artifacts.contains(&p.artifact) || p.request.artifact_id!=p.artifact.artifact_id
            || p.image.payload.settings!=p.request.configuration.image || p.image.payload.width!=p.artifact.width || p.image.payload.height!=p.artifact.height
            || p.geometry!=super::intent::geometry(&p.artifact)? || self.intent.filter_capability!="not_probed_by_read_only_intent"
            || self.intent.creative_review!="awaiting; structural PNG and declared color are not visual approval"
            || self.intent.publication_authority!="none" || canonical_json_bytes(self)?.len()>262_144 {
            return Err(invalid("creator image operation differs from exact clean-parent/PNG/filter identity"));
        }
        Ok(())
    }
    pub(crate) fn reference()->crate::ConfigurationSchemaReference {
        crate::ConfigurationSchemaReference {id:OPERATION_SCHEMA.into(),version:"1.0.0".into(),
            sha256:local::hash(include_bytes!("../../docs/contracts/creator-image-operation-v1.schema.json"))}
    }
    pub(crate) fn configuration(&self)->Result<crate::ProviderConfiguration> {
        self.validate()?; let value=serde_json::to_value(self).map_err(|_|invalid("cannot encode image operation"))?;
        crate::ProviderConfiguration::new(crate::ProviderReference{id:PROVIDER_ID.into(),version:"1.0.0".into()},
            crate::CapabilityReference{id:CAPABILITY_ID.into(),version:"1.0.0".into()},Self::reference(),
            value.as_object().ok_or_else(||invalid("image operation must be object"))?.iter().map(|(k,v)|(k.clone(),v.clone())).collect())
    }
    pub(crate) fn manifest(&self)->Result<crate::ProviderManifest> { super::native::image_manifest(self) }
    pub(crate) fn output_limit(&self)->u64 { self.intent.payload.request.configuration.tools.maximum_output_bytes }
    pub(crate) fn working_bytes(&self)->Result<u64> {
        let p=&self.intent.payload; let decoded=u64::from(p.image.payload.settings.width)*u64::from(p.image.payload.settings.height)*4;
        let size=p.artifact.byte_count.checked_mul(2).and_then(|v|v.checked_add(self.output_limit().checked_mul(3)?))
            .and_then(|v|v.checked_add(REPORT_BYTES*3+268_435_456))
            .and_then(|v|v.checked_add(p.image.payload.byte_count.checked_mul(3)?))
            .and_then(|v|v.checked_add(decoded.checked_mul(3)?)).ok_or_else(||invalid("creator image working allowance overflow"))?;
        if size>p.request.configuration.tools.maximum_working_bytes {return Err(invalid("image/source/candidate/report allowance exceeds working budget"));}
        Ok(size)
    }
    pub(crate) fn selection(&self)->crate::temporal::StreamSelection {
        let audio=self.intent.payload.artifact.audio.is_some();
        crate::temporal::StreamSelection {video_stream:Some(0),audio_stream:audio.then_some(1),no_audio:!audio,
            discard_streams:vec![],audio_extent:audio.then_some(crate::temporal::AudioExtentPolicy::PreserveExact)}
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DecodedImage { pub source_sha256:String, pub rgba_sha256:String, pub rgba_byte_count:u64,
    pub width:u32,pub height:u32,pub pixel_format:String,pub alpha_mode:String,pub color_intent:String }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema:String,pub operation:Operation,pub provider_lock_sha256:String,pub output_sha256:String,
    pub output_bytes:u64,pub filter_sha256:String,pub clean_parent_role:String,pub output_role:String,
    pub media:VideoExportMedia,pub image_decode:DecodedImage,pub image_inspection_scope:String,
    pub creative_review:String,pub publication_authority:String,
}
/// Exact current native branded output; the independent clean source remains retained.
pub fn completion(root:&std::path::Path,token:&CancellationToken)->Result<FinalVideoHandoff> {
    cancelled(token)?;crate::final_video::observe_creator_image(root)
}

#[cfg(test)]
pub(crate) mod tests;
