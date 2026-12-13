//! CPU archive layout; the existing managed store owns installation.
use super::*;
use super::catalog::relative;
pub(super) fn validate(package:&ManagedPackage)->crate::Result<()> {
    let layout=package.cpu_profile.as_ref().ok_or_else(||dependency("CPU package needs a full-prefix layout"))?;
    relative(&layout.prefix)?;relative(&layout.site_packages)?;
    let v=semver::Version::parse(&layout.python_version).map_err(|_|dependency("CPU Python needs an exact version"))?;
    let scale=match package.model_id.as_str() {
        "realesrgan_x2plus"=>2,"realesrgan_x4plus_anime6b"=>4,
        _=>return Err(dependency("CPU package requires a supported official PyTorch RRDB model")),
    };
    let prefix=format!("{}/",layout.prefix);
    if !matches!(package.platform.os.as_str(),"macos"|"linux")
        || v.major!=3||!(10..=12).contains(&v.minor)||!v.pre.is_empty()||!v.build.is_empty()
        || package.model_scale!=scale||!package.executable.starts_with(&prefix)
        || !layout.site_packages.ends_with("/site-packages")
        || (package.platform.os=="macos"&&!layout.minimum_macos_major.is_some_and(|v|(11..=99).contains(&v)))
        || (package.platform.os!="macos"&&layout.minimum_macos_major.is_some())
        || !package.files().any(|f|f.path.starts_with(&format!("{}{}/",prefix,layout.site_packages))&&f.role==ManagedFileRole::Runtime)
        || package.files().any(|f|f.role==ManagedFileRole::ModelWeights&&f.path.starts_with(&prefix)) {
        return Err(dependency("CPU package needs a distinct complete Python prefix, external checkpoint, exact scale and declared host objective"));
    }
    Ok(())
}
#[cfg(test)]mod tests {
    use super::*;
    fn package()->ManagedPackage {
        let file=|path:&str,role,executable|ManagedFile{member:String::new(),path:path.into(),sha256:"a".repeat(64),length:1,role,executable};
        let files=vec![file("python/bin/python3",ManagedFileRole::Executable,true),
            file("python/lib/python3.11/site-packages/realesrgan/utils.py",ManagedFileRole::Runtime,false),
            file("models/model.pth",ManagedFileRole::ModelWeights,false),file("LICENSE",ManagedFileRole::License,false)];
        ManagedPackage{id:"synthetic-cpu".into(),provider:ManagedProvider::CpuRealesrgan,version:"0.3.0".into(),
            platform:ManagedPlatform{os:"linux".into(),arch:"x86_64".into()},backend:"cpu".into(),
            cpu_profile:Some(ManagedCpuLayout{prefix:"python".into(),site_packages:"lib/python3.11/site-packages".into(),
                python_version:"3.11.11".into(),minimum_macos_major:None}),
            source_revision:"synthetic-only".into(),model_id:"realesrgan_x2plus".into(),model_scale:2,
            executable:"python/bin/python3".into(),artifacts:files.into_iter().enumerate().map(|(i,f)|ManagedArtifact{
                id:format!("file-{i}"),url:format!("https://github.com/example/release/file-{i}"),sha256:"b".repeat(64),
                length:1,format:ManagedArtifactFormat::Raw,files:vec![f]}).collect(),
            licenses:vec![ManagedLicense{spdx:"BSD-3-Clause".into(),path:"LICENSE".into(),source_url:"https://github.com/example/source/LICENSE".into()}],
            notes:vec!["Synthetic declaration, not installed/native qualification".into()]}
    }
    #[test]fn cpu_does_not_invent_ncnn_parameter_or_inherit_vulkan_backend(){
        let p=package();p.validate().unwrap();
        assert!(!p.files().any(|f|f.role==ManagedFileRole::ModelParameter));
        let mut p=package();p.backend="vulkan".into();assert!(p.validate().is_err());
        let mut p=package();p.artifacts[1].files[0].role=ManagedFileRole::ModelParameter;assert!(p.validate().is_err());
        let mut p=package();p.model_scale=4;assert!(p.validate().is_err());
    }
    #[test]fn omitted_cpu_metadata_does_not_change_legacy_package_shape(){
        let mut p=package();p.provider=ManagedProvider::Upscayl;p.backend="vulkan".into();p.cpu_profile=None;
        assert!(serde_json::to_value(&p).unwrap().get("cpu_profile").is_none());
        assert!(!serde_json::to_vec(&p).unwrap().windows(11).any(|w|w==b"cpu_profile"));
    }
    #[test]fn prefix_and_host_objectives_are_explicit(){
        let mut p=package();p.cpu_profile=None;assert!(p.validate().is_err());
        let mut p=package();p.cpu_profile.as_mut().unwrap().prefix="../outside".into();assert!(p.validate().is_err());
        let mut p=package();p.platform.os="macos".into();assert!(p.validate().is_err());
        p.cpu_profile.as_mut().unwrap().minimum_macos_major=Some(13);p.validate().unwrap();
        p.platform.os="windows".into();assert!(p.validate().is_err());
    }
}
