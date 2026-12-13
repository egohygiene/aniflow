//! Exact retained dependency observation, never default selection or cleanup.
use super::*;
use crate::toolchain::managed::{ManagedIdentity,ManagedStore};
pub const SCHEMA:&str="aniflow.managed-source-preparation-lifecycle/v1";
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dependency {
    pub provider:String,pub ownership:String,pub identity:Option<ManagedIdentity>,
    pub retention_reference:Option<String>,pub current_retention_observed:bool,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema:String,pub configuration_sha256:String,pub dependencies:Vec<Dependency>,
    pub policy:String,pub acquisition_performed:bool,pub cleanup_authority:bool,pub native_qualified:bool,
}
pub(super) fn check(prepared:&Prepared,token:&CancellationToken)->Result<Report> {
    prepared.validate()?;
    let mut dependencies=Vec::new();
    let mut inspect=|provider:&str,options:&ManagedOptions,tool:&ResolvedManagedTool|->Result<()> {
        stopped(token)?;
        let identity=match (&tool.package_id,&tool.package_sha256,&tool.catalog_revision) {
            (None,None,None)=>{
                if !tool.installation_roots.is_empty()||!tool.runtime_files.is_empty(){return Err(invalid("manual dependencies cannot claim managed lifecycle roots"));}
                None
            }
            (Some(id),Some(sha),Some(revision))=>Some(ManagedIdentity {package_id:id.clone(),package_sha256:sha.clone(),catalog_revision:revision.clone()}),
            _=>return Err(invalid("partial managed dependency identity")),
        };
        let reference=if let Some(identity)=&identity {
            let root=options.cache_directory.as_ref().ok_or_else(||invalid("retained managed cache is not frozen"))?;
            let store=ManagedStore::new(root)?;
            let reference=format!("configuration-{}",prepared.configuration_sha256);
            let current=store.inspect_retained(identity,&reference)?;
            if tool.installation_roots!=vec![root.clone(),current.root] {
                return Err(invalid("frozen managed lifecycle roots differ from exact retained package"));
            }
            Some(reference)
        }else{None};
        dependencies.push(Dependency {provider:provider.into(),
            ownership:if identity.is_some(){"managed_retained_configuration"}else{"manual_external"}.into(),
            current_retention_observed:identity.is_some(),identity,retention_reference:reference});
        Ok(())
    };
    if let Some(tool)=&prepared.upscayl{inspect("upscayl",&prepared.effective.tools,tool)?;}
    if let (Some(config),Some(tool))=(&prepared.effective.interpolation,&prepared.rife){inspect("rife",&config.tools,tool)?;}
    if let Some(cpu)=&prepared.cpu {
        let identity=cpu.managed.as_ref().map(|binding|binding.identity.clone());
        let reference=if let Some(binding)=&cpu.managed {
            let reference=format!("configuration-{}",prepared.configuration_sha256);
            let retained=ManagedStore::new(&binding.cache_root)?.inspect_retained(&binding.identity,&reference)?;
            if retained.root!=binding.installation_root {
                return Err(invalid("CPU retained installation differs from the frozen package"));
            }
            Some(reference)
        }else{None};
        dependencies.push(Dependency{provider:"cpu_realesrgan".into(),
            ownership:if identity.is_some(){"managed_retained_configuration"}else{"manual_external"}.into(),
            current_retention_observed:identity.is_some(),identity,retention_reference:reference});
    }
    stopped(token)?;
    Ok(Report {schema:SCHEMA.into(),configuration_sha256:prepared.configuration_sha256.clone(),dependencies,
        policy:"configuration_scoped; explicit lifecycle release only after all matching runs/packets are reconciled".into(),
        acquisition_performed:false,cleanup_authority:false,native_qualified:false})
}
pub fn observe(prepared:&Prepared,token:&CancellationToken)->Result<Report> {
    prepared.recheck(token)?;check(prepared,token)
}
#[cfg(test)]
mod tests;
