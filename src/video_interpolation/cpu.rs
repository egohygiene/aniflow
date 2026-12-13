//! Explicit accepted CPU spatial input over the existing serial RIFE pair owner.
use super::*;
use serde::{Serialize,Deserialize};
use std::path::PathBuf;
use super::spatial::{SpatialBinding,collection::{self,Kind,Index}};
pub mod runtime;
pub const PROVIDER_ID:&str="org.egohygiene.aniflow.cpu-rife";
pub const CAPABILITY_ID:&str="aniflow/cpu-rife-interpolation";
pub const OUTPUT_SCHEMA:&str="aniflow.rife-cpu-output-index/v1";
pub const OUTPUT_TYPE:&str="application/vnd.aniflow.rife-cpu-output-index+json";
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CpuInput{pub binding:SpatialBinding,pub index:crate::cpu_upscale::SpatialIndex}
pub(crate) struct Observation{pub input:CpuInput,pub frames:PathBuf,pub index_path:PathBuf}
pub(crate) fn observe_cpu(root:&Path)->Result<Observation>{
    let selected=collection::observe(root,Kind::Cpu)?;
    let Index::Cpu(index)=selected.index else{return Err(invalid("CPU RIFE cannot adopt NCNN collector authority"));};
    Ok(Observation{input:CpuInput{binding:selected.binding,index},frames:selected.frames,index_path:selected.index_path})
}
impl CpuInput{
    pub fn validate_binding(&self)->Result<PathBuf>{
        self.index.validate()?;
        let current=observe_cpu(&self.binding.run_directory)?;
        if current.input!=*self{return Err(invalid("CPU RIFE input differs from exact current native CPU acceptance"));}
        Ok(current.frames)
    }
}
pub fn plan(configuration:&RifeConfiguration,index:&crate::cpu_upscale::SpatialIndex)->Result<RifePlan>{
    index.validate()?;
    let mut selected=super::plan(configuration,&index.source_index)?;
    selected.frame_index_sha256=canonical_sha256(index)?;
    selected.resources=Some(super::resolve_resources(configuration,index.output_width,index.output_height)?);
    if !selected.enabled||selected.output_frame_count>100_000{
        return Err(invalid("CPU RIFE requires enabled interpolation and at most 50000 accepted spatial source frames"));
    }
    Ok(selected)
}
pub(crate) fn validate_output(output:&RifeOutputIndex,configuration:&RifeConfiguration,
    index:&crate::cpu_upscale::SpatialIndex)->Result<()>{
    output.validate_mapping(plan(configuration,index)?,&index.frames,OUTPUT_SCHEMA)
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Wrapper {
    pub schema: String,
    pub configuration: RifeConfiguration,
    pub spatial: SpatialBinding,
}
impl Wrapper {
    pub(crate) fn validate(&self) -> Result<()> {
        self.configuration.validate()?;
        if self.schema != "aniflow.cpu-rife-configuration/v1" || !self.configuration.enabled {
            return Err(invalid("spatial RIFE requires its enabled fixed profile"));
        }
        for sha in [&self.spatial.manifest_sha256, &self.spatial.index_sha256] {
            require_sha256(sha, "spatial RIFE binding")?;
        }
        Ok(())
    }
    fn reference(&self) -> crate::ConfigurationSchemaReference {
        if self.configuration.settings.managed_runtime.is_some() {
            return crate::ConfigurationSchemaReference {
                id: "aniflow.cpu-rife-configuration-managed/v1".into(),
                version: "1.0.0".into(),
                sha256: format!(
                    "{:x}",
                    Sha256::digest(include_bytes!(
                        "../../docs/contracts/cpu-rife-configuration-managed-v1.schema.json"
                    ))
                ),
            };
        }
        crate::ConfigurationSchemaReference {
            id: "aniflow.cpu-rife-configuration/v1".into(),
            version: "1.0.0".into(),
            sha256: format!(
                "{:x}",
                Sha256::digest(include_bytes!(
                    "../../docs/contracts/cpu-rife-configuration-v1.schema.json"
                ))
            ),
        }
    }
    pub(crate) fn provider_configuration(&self) -> Result<crate::ProviderConfiguration> {
        self.validate()?;
        let value = serde_json::to_value(self)
            .map_err(|_| invalid("cannot serialize spatial RIFE settings"))?;
        crate::ProviderConfiguration::new(
            crate::ProviderReference {
                id: PROVIDER_ID.into(),
                version: "1.0.0".into(),
            },
            crate::CapabilityReference {
                id: CAPABILITY_ID.into(),
                version: "1.0.0".into(),
            },
            self.reference(),
            value
                .as_object()
                .unwrap()
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        )
    }
    pub(crate) fn manifest(&self) -> Result<crate::ProviderManifest> {
        self.validate()?;
        let source = RifeProviderConfiguration {
            schema: RIFE_PROVIDER_CONFIGURATION_SCHEMA_V1.into(),
            configuration: self.configuration.clone(),
        }
        .manifest()?;
        let mut value = serde_json::to_value(source)
            .map_err(|_| invalid("cannot project spatial RIFE capability"))?;
        value["provider"]["id"] = serde_json::json!(PROVIDER_ID);
        value["configuration_schemas"] = serde_json::json!([self.reference()]);
        let cap = &mut value["capabilities"][0];
        cap["id"] = serde_json::json!(CAPABILITY_ID);
        cap["configuration_schema"] = serde_json::json!(self.reference());
        cap["inputs"][1]["artifact_type"] =
            serde_json::json!(crate::cpu_upscale::INDEX_TYPE);
        cap["outputs"][1]["artifact_type"] = serde_json::json!(OUTPUT_TYPE);
        crate::ProviderManifest::from_json_slice(&crate::provider::canonical_json_bytes(&value)?)
    }
}

#[cfg(all(test,unix))]mod tests;
