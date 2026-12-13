//! One finite accepted-spatial observer shared by NCNN and CPU RIFE adapters.
use super::*;
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub(crate) enum Kind{Ncnn,Cpu}
impl Kind{
    pub(crate) fn index_id(self)->&'static str{match self{Self::Ncnn=>"upscaled_index",Self::Cpu=>"cpu_index"}}
    pub(crate) fn frames_id(self)->&'static str{match self{Self::Ncnn=>"upscaled_frames",Self::Cpu=>"cpu_frames"}}
    pub(crate) fn input_type(self)->&'static str{match self{Self::Ncnn=>"application/vnd.aniflow.upscayl-output-index+json",Self::Cpu=>crate::cpu_upscale::INDEX_TYPE}}
    pub(crate) fn output_schema(self)->&'static str{match self{Self::Ncnn=>OUTPUT_SCHEMA,Self::Cpu=>super::super::cpu::OUTPUT_SCHEMA}}
    pub(crate) fn capability(self)->&'static str{match self{Self::Ncnn=>CAPABILITY_ID,Self::Cpu=>super::super::cpu::CAPABILITY_ID}}
    pub(crate) fn provider(self)->&'static str{match self{Self::Ncnn=>PROVIDER_ID,Self::Cpu=>super::super::cpu::PROVIDER_ID}}
    pub(crate) fn pipeline(self)->&'static str{match self{Self::Ncnn=>"serial-spatial-rife-interpolation",Self::Cpu=>"serial-cpu-spatial-rife-interpolation"}}
    fn collector(self,provider:&str,capability:&str)->bool{
        match self{
            Self::Ncnn=>matches!(provider,UPSCAYL_COLLECT_PROVIDER_ID|UPSCAYL_CHUNK_COLLECT_PROVIDER_ID),
            Self::Cpu=>provider==crate::cpu_upscale::PROVIDER&&capability==crate::cpu_upscale::COLLECT,
        }
    }
    pub(crate) fn wrapper(self,configuration:RifeConfiguration,spatial:SpatialBinding)
        ->Result<(crate::ProviderManifest,crate::ProviderConfiguration)>{
        match self{
            Self::Ncnn=>{let value=Wrapper{schema:"aniflow.spatial-rife-configuration/v1".into(),configuration,spatial};
                Ok((value.manifest()?,value.provider_configuration()?))},
            Self::Cpu=>{let value=super::super::cpu::Wrapper{schema:"aniflow.cpu-rife-configuration/v1".into(),configuration,spatial};
                Ok((value.manifest()?,value.provider_configuration()?))},
        }
    }
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) enum Index{Ncnn(UpscaylOutputIndex),Cpu(crate::cpu_upscale::SpatialIndex)}
impl Index{
    pub(crate) fn source(&self)->&RifeFrameIndex{match self{Self::Ncnn(v)=>&v.source_index,Self::Cpu(v)=>&v.source_index}}
    pub(crate) fn width(&self)->u32{match self{Self::Ncnn(v)=>v.output_width,Self::Cpu(v)=>v.output_width}}
    pub(crate) fn height(&self)->u32{match self{Self::Ncnn(v)=>v.output_height,Self::Cpu(v)=>v.output_height}}
    pub(crate) fn frames(&self)->&[RifeFrame]{match self{Self::Ncnn(v)=>&v.frames,Self::Cpu(v)=>&v.frames}}
    pub(crate) fn validate(&self)->Result<()>{match self{Self::Ncnn(v)=>v.validate(),Self::Cpu(v)=>v.validate()}}
    pub(crate) fn plan(&self,cfg:&RifeConfiguration)->Result<RifePlan>{match self{Self::Ncnn(v)=>super::plan(cfg,v),Self::Cpu(v)=>super::super::cpu::plan(cfg,v)}}
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub(crate) struct Collection{
    pub(crate) binding:SpatialBinding,pub(crate) index:Index,pub(crate) frames:PathBuf,
    pub(crate) index_path:PathBuf,pub(crate) bytes:u64,
}
pub(crate) fn observe(root:&Path,kind:Kind)->Result<Collection>{
    ensure_canonical_directory(root)?;
    let before = crate::status_v3(root)?;
    if before.payload.state != crate::PipelineV3RunState::Complete
        || before.payload.delivery.is_none()
    {
        return Err(invalid(
            "spatial RIFE requires current complete accepted native spatial output",
        ));
    }
    let workspace = crate::PipelineV3Workspace::open_read_only(root)?;
    let value: serde_json::Value =
        crate::destination::local::read_bounded(&workspace.plan(), 67_108_864)?;
    let plan =
        crate::PipelineV3Plan::from_json_slice(&crate::provider::canonical_json_bytes(&value)?)
            .map_err(mapped)?;
    let select = |id: &str| -> Result<&crate::ArtifactEvidence> {
        let entries = before
            .payload
            .outputs
            .iter()
            .filter(|o| o.id == id)
            .collect::<Vec<_>>();
        if entries.len() != 1 {
            return Err(invalid("accepted spatial output missing or ambiguous"));
        }
        Ok(entries[0])
    };
    let index_artifact=select(kind.index_id())?;
    let frame_artifact=select(kind.frames_id())?;
    let own = |a: &crate::ArtifactEvidence| -> Result<PathBuf> {
        let path = root.join(
            a.relative_path
                .as_deref()
                .ok_or_else(|| invalid("spatial locator missing"))?,
        );
        if !path.starts_with(root) || path.canonicalize().ok().as_deref() != Some(path.as_path()) {
            return Err(invalid("spatial output escaped its canonical run"));
        }
        Ok(path)
    };
    let index_path = own(index_artifact)?;
    let frames = own(frame_artifact)?;
    if identity(&index_path, 67_108_864)?
        != (index_artifact.sha256.clone(), index_artifact.byte_count)
    {
        return Err(invalid("accepted spatial index changed"));
    }
    let index=match kind{
        Kind::Ncnn=>Index::Ncnn(crate::destination::local::read_bounded(&index_path,67_108_864)?),
        Kind::Cpu=>Index::Cpu(crate::destination::local::read_bounded(&index_path,67_108_864)?),
    };
    index.validate()?;
    let source=index.source().temporal_inspection.source_sha256.as_str();
    if plan.plan_sha256 != before.payload.plan_sha256
        || !plan
            .payload
            .inputs
            .iter()
            .any(|i| i.id == "source_video" && i.content_sha256 == source)
        || !plan.payload.stages.iter().any(|s|kind.collector(&s.provider_lock.payload.provider.id,&s.capability.id)
            &&[kind.index_id(),kind.frames_id()].iter().all(|id|
                s.outputs.iter().any(|o|o.artifacts.iter().any(|a|a.id==*id))))
        || frame_artifact.kind != crate::ArtifactKind::Directory
        || index_artifact.kind != crate::ArtifactKind::File
    {
        return Err(invalid(
            "spatial input lacks the exact native collector/source authority",
        ));
    }
    let names = index.frames().iter()
        .map(|f| std::ffi::OsString::from(&f.filename))
        .collect::<Vec<_>>();
    inventory(&frames, &names)?;
    let declaration = crate::AuthoredPipelineInput {
        id: "spatial_frames".into(),
        artifact_type: "application/vnd.aniflow.rife-frames".into(),
        artifact_role: crate::ArtifactRole::Intermediate,
        stream_role: Some(crate::StreamRole::Video),
    };
    let observed =
        crate::pipeline_v3::hash_pipeline_input(&declaration, &frames).map_err(mapped)?;
    if observed.byte_count != frame_artifact.byte_count
        || observed.file_count != frame_artifact.file_count
    {
        return Err(invalid("accepted spatial directory changed"));
    }
    // Run outputs use the provider evidence digest contract, while new inputs
    // use portable planning digests. status_v3 owns the former; PNG checks and
    // an unchanged accepted manifest bridge the fresh planning identity.
    for frame in index.frames() {
        if inspect_png(
            &frames.join(&frame.filename),
            index.width(),
            index.height(),
            268_435_456,
        )?
        .0 != frame.sha256
        {
            return Err(invalid(
                "accepted spatial PNG differs from its native index",
            ));
        }
    }
    if crate::status_v3(root)? != before
        || identity(&index_path, 67_108_864)?.0 != index_artifact.sha256
    {
        return Err(invalid("Native spatial acceptance changed during spatial binding"));
    }
    Ok(Collection{binding:SpatialBinding{run_directory:root.to_path_buf(),manifest_sha256:before.manifest_sha256.clone(),
        index_sha256:index_artifact.sha256.clone()},index,frames,index_path,bytes:observed.byte_count})
}
