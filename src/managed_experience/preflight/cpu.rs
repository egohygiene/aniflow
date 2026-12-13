//! CPU selection metadata only; source/filesystem observation stays shared.
use super::*;
use crate::managed_experience::cpu as owner;
pub(super) struct Metadata {
    pub catalog_bytes:u64,pub version:String,pub scale:u8,
    pub explicit_model_bytes:u64,pub model_copy_allowance:u64,pub runtime_declared_bytes:u64,
}
pub(super) fn metadata(settings:&ManagedMusicVideoConfiguration,token:&CancellationToken)->Result<Metadata> {
    let (selection,_)=owner::selected(settings).ok_or_else(||configuration("CPU selection missing"))?;
    let scale=u8::try_from(selection.model().scale()).map_err(|_|configuration("CPU model scale overflow"))?;
    match selection {
        owner::Selection::Local{python,runtime,weights,weights_sha256,..}=>{
            check(token)?;
            let exact=crate::frame_io::identity(weights,1_073_741_824).ok()
                .filter(|v|v.0==*weights_sha256&&v.1>0);
            Ok(Metadata{catalog_bytes:0,version:python.version.clone(),scale,
                explicit_model_bytes:exact.as_ref().map_or(0,|v|v.1),
                model_copy_allowance:exact.map_or(1_073_741_824,|v|v.1),
                runtime_declared_bytes:runtime.byte_count})
        }
        owner::Selection::Managed{package_id,..}=>{
            let catalog=owner::catalog(settings,token)?.ok_or_else(||configuration("CPU pinned catalog missing"))?;
            let package=catalog.package(package_id)?;
            let layout=package.cpu_profile.as_ref().ok_or_else(||configuration("CPU package prefix layout missing"))?;
            let prefix=format!("{}/",layout.prefix);
            let total=package.files().try_fold(0_u64,|sum,f|add(sum,f.length))?;
            let runtime=package.files().filter(|f|f.path.starts_with(&prefix))
                .try_fold(0_u64,|sum,f|add(sum,f.length))?;
            let weights=package.files().find(|f|f.role==crate::toolchain::managed::ManagedFileRole::ModelWeights)
                .ok_or_else(||configuration("CPU checkpoint missing"))?;
            Ok(Metadata{catalog_bytes:total,version:layout.python_version.clone(),scale,
                explicit_model_bytes:0,model_copy_allowance:weights.length,runtime_declared_bytes:runtime})
        }
    }
}
