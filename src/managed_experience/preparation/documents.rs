//! Fresh private preparation packets. Exact marker/hash readback, no media run.
use super::*;
use std::io::Read as _;
pub const RECEIPT_SCHEMA:&str="aniflow.managed-source-preparation-receipt/v1";
pub const STATUS_SCHEMA:&str="aniflow.managed-source-preparation-status/v1";
const MEMBERS:[&str;3]=["configuration.json","prepared.json","receipt.json"];
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {pub directory:PathBuf,pub receipt_sha256:String}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {pub path:PathBuf,pub sha256:String,pub byte_count:u64}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema:String,request_sha256:String,source_sha256:String,
    configuration_sha256:String,configuration_bytes:u64,prepared_sha256:String,prepared_bytes:u64,
    media_processing_performed:bool,native_qualified:bool,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema:String,pub artifact:Pin,pub request_sha256:String,pub source:SourceSubject,
    pub configuration:Document,pub prepared:Document,pub state:String,
    pub current_bytes_observed:bool,pub media_processing_performed:bool,pub native_qualified:bool,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub target_bypass:Option<super::target::BypassBinding>,
}
fn document(path:&Path,bytes:&[u8])->Document {
    Document {path:path.into(),sha256:crate::destination::local::hash(bytes),byte_count:bytes.len() as u64}
}
fn read(path:&Path,maximum:u64)->Result<Vec<u8>> {
    let mut file=crate::audio_inspection::process::open_regular(path)
        .map_err(|_|invalid("private preparation member unavailable"))?;
    let mut bytes=Vec::new();file.by_ref().take(maximum+1).read_to_end(&mut bytes)
        .map_err(|_|invalid("private preparation member cannot be read"))?;
    if bytes.is_empty()||bytes.len() as u64>maximum{return Err(invalid("private preparation member exceeds bounds"));}
    #[cfg(unix)] {
        use std::os::unix::fs::{MetadataExt,PermissionsExt};
        let facts=file.metadata().map_err(|_|invalid("preparation member metadata unavailable"))?;
        if facts.nlink()!=1||facts.permissions().mode()&0o077!=0{return Err(invalid("preparation member must remain singly linked and private"));}
    }
    Ok(bytes)
}
fn protected(output:&Path,prepared:&Prepared)->Result<()> {
    absolute(output)?;
    guard_cache_separation(&prepared.effective.tools,&[output.into()])?;
    if let Some(config)=&prepared.effective.interpolation {guard_cache_separation(&config.tools,&[output.into()])?;}
    let mut paths=vec![prepared.source.path.as_path(),
        prepared.effective.ffmpeg.as_deref().ok_or_else(||invalid("frozen FFmpeg missing"))?,
        prepared.effective.ffprobe.as_deref().ok_or_else(||invalid("frozen ffprobe missing"))?];
    for tool in prepared.upscayl.iter().chain(prepared.rife.iter()) {
        paths.extend([tool.executable.as_path(),tool.param_path.as_path(),tool.weights_path.as_path()]);
        paths.extend(tool.runtime_files.iter().map(|file|file.path.as_path()));
    }
    if let Some(cpu)=&prepared.cpu {
        paths.extend([cpu.python.executable.as_path(),cpu.runtime.root.as_path(),cpu.weights.as_path()]);
        if let Some(binding)=&cpu.managed{
            paths.extend([binding.catalog.as_path(),binding.cache_root.as_path(),binding.installation_root.as_path()]);
        }
    }
    paths.extend(super::super::cpu::paths(&prepared.effective));
    for input in paths {
        if output.starts_with(input)||input.starts_with(output){return Err(invalid("preparation output overlaps source/dependency bytes"));}
    }
    Ok(())
}
fn membership(root:&Path)->Result<()> {
    crate::frame_io::ensure_canonical_directory(root)?;
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        if std::fs::metadata(root).map_err(|_|invalid("preparation root unavailable"))?.permissions().mode()&0o077!=0 {
            return Err(invalid("preparation directory is no longer private"));
        }
    }
    let mut found=Vec::new();
    for entry in std::fs::read_dir(root).map_err(|_|invalid("cannot inspect preparation membership"))? {
        if found.len()==3{return Err(invalid("unexpected private preparation member"));}
        let entry=entry.map_err(|_|invalid("cannot inspect preparation member"))?;
        let name=entry.file_name().into_string().map_err(|_|invalid("invalid preparation member name"))?;
        let facts=std::fs::symlink_metadata(entry.path()).map_err(|_|invalid("preparation member unavailable"))?;
        if !MEMBERS.contains(&name.as_str())||!facts.is_file()||facts.file_type().is_symlink(){return Err(invalid("unexpected or linked preparation member"));}
        found.push(name);
    }
    found.sort();if found.as_slice()!=MEMBERS.map(str::to_owned).as_slice(){return Err(invalid("preparation packet is incomplete"));}Ok(())
}
/// The output must be new and its parent canonical. Partial packets have no
/// completion marker; callers retain them for explicit reconciliation.
pub fn materialize(prepared:&Prepared,output:&Path,token:&CancellationToken)->Result<Report> {
    stopped(token)?;prepared.recheck(token)?;protected(output,prepared)?;
    crate::frame_io::ensure_canonical_directory(output.parent().ok_or_else(||invalid("preparation output parent missing"))?)?;
    crate::frame_io::require_absent(output)?;
    crate::destination::local::directory(output)?;
    let configuration=canonical_json_bytes(&prepared.native_configuration)?;
    let data=canonical_json_bytes(prepared)?;
    let receipt=Receipt {schema:RECEIPT_SCHEMA.into(),request_sha256:prepared.request_sha256.clone(),
        source_sha256:prepared.source.sha256.clone(),configuration_sha256:prepared.configuration_sha256.clone(),
        configuration_bytes:configuration.len() as u64,prepared_sha256:crate::destination::local::hash(&data),
        prepared_bytes:data.len() as u64,media_processing_performed:false,native_qualified:false};
    crate::destination::local::write(&output.join(MEMBERS[0]),&configuration)?;
    stopped(token)?;
    crate::destination::local::write(&output.join(MEMBERS[1]),&data)?;
    prepared.recheck(token)?;stopped(token)?;
    let marker=canonical_json_bytes(&receipt)?;
    crate::destination::local::sync(output)?;
    crate::destination::local::write(&output.join(MEMBERS[2]),&marker)?;
    crate::destination::local::sync(output)?;
    observe(&Pin {directory:output.into(),receipt_sha256:crate::destination::local::hash(&marker)},token)
}
/// Guard before any selected download; inspect actual frozen paths again before
/// writing. Failed acquisition may retain managed cache work, never a media run.
pub fn prepare_to(request:&Request,catalog:&ManagedCatalog,downloader:&dyn ManagedDownloader,
    control:&ManagedControl,output:&Path)->Result<Report>
{
    request.validate()?;absolute(output)?;crate::frame_io::require_absent(output)?;
    crate::frame_io::ensure_canonical_directory(output.parent().ok_or_else(||invalid("preparation output parent missing"))?)?;
    guard_cache_separation(&request.configuration.tools,&[request.source_video.clone(),output.into()])?;
    if output.starts_with(&request.source_video)||request.source_video.starts_with(output){return Err(invalid("preparation output overlaps source"));}
    if let Some(rife)=&request.configuration.interpolation {guard_cache_separation(&rife.tools,&[output.into()])?;}
    let prepared=super::prepare(request,catalog,downloader,control)?;
    materialize(&prepared,output,&control.cancellation)
}
/// Exact retained readback; no default selection, acquisition, native probe or
/// media processing. The caller pins the marker instead of trusting existence.
pub fn observe(pin:&Pin,token:&CancellationToken)->Result<Report> {
    stopped(token)?;absolute(&pin.directory)?;require_sha256(&pin.receipt_sha256,"preparation marker")?;
    membership(&pin.directory)?;
    let marker=read(&pin.directory.join(MEMBERS[2]),16_384)?;
    if crate::destination::local::hash(&marker)!=pin.receipt_sha256{return Err(invalid("preparation marker changed"));}
    let receipt:Receipt=crate::provider::decode_json(&marker,"preparation receipt")?;
    if receipt.schema!=RECEIPT_SCHEMA||receipt.media_processing_performed||receipt.native_qualified
        ||receipt.configuration_bytes==0||receipt.configuration_bytes>DOCUMENT_BYTES
        ||receipt.prepared_bytes==0||receipt.prepared_bytes>DOCUMENT_BYTES{return Err(invalid("invalid preparation receipt fields/authority"));}
    let config=read(&pin.directory.join(MEMBERS[0]),DOCUMENT_BYTES)?;
    let data=read(&pin.directory.join(MEMBERS[1]),DOCUMENT_BYTES)?;
    if (crate::destination::local::hash(&config),config.len() as u64)!=(receipt.configuration_sha256.clone(),receipt.configuration_bytes)
        ||(crate::destination::local::hash(&data),data.len() as u64)!=(receipt.prepared_sha256.clone(),receipt.prepared_bytes) {
        return Err(invalid("preparation configuration or captured inputs changed"));
    }
    let prepared=Prepared::from_json_slice(&data)?;
    if prepared.request_sha256!=receipt.request_sha256||prepared.source.sha256!=receipt.source_sha256
        ||canonical_json_bytes(&prepared.native_configuration)?!=config {return Err(invalid("preparation members are not the same exact native recipe"));}
    prepared.recheck(token)?;protected(&pin.directory,&prepared)?;membership(&pin.directory)?;
    for (name,expected) in [(MEMBERS[0],document(&pin.directory.join(MEMBERS[0]),&config)),
        (MEMBERS[1],document(&pin.directory.join(MEMBERS[1]),&data)),
        (MEMBERS[2],document(&pin.directory.join(MEMBERS[2]),&marker))] {
        stopped(token)?;
        if crate::frame_io::identity(&pin.directory.join(name),DOCUMENT_BYTES)?!=(expected.sha256,expected.byte_count) {
            return Err(invalid("preparation changed during retained observation"));
        }
    }
    Ok(Report {schema:STATUS_SCHEMA.into(),artifact:pin.clone(),request_sha256:prepared.request_sha256,
        source:prepared.source,configuration:document(&pin.directory.join(MEMBERS[0]),&config),
        prepared:document(&pin.directory.join(MEMBERS[1]),&data),state:"prepared_unqualified".into(),
        target_bypass:prepared.target_bypass,
        current_bytes_observed:true,media_processing_performed:false,native_qualified:false})
}
/// Inspect managed retention only after the exact complete packet is current.
pub fn lifecycle(pin:&Pin,token:&CancellationToken)->Result<super::lifecycle::Report> {
    let before=observe(pin,token)?;
    let bytes=read(&before.prepared.path,DOCUMENT_BYTES)?;
    if (crate::destination::local::hash(&bytes),bytes.len() as u64)!=(before.prepared.sha256.clone(),before.prepared.byte_count) {
        return Err(invalid("prepared lifecycle input changed"));
    }
    let prepared=Prepared::from_json_slice(&bytes)?;
    let report=super::lifecycle::observe(&prepared,token)?;
    if canonical_sha256(&observe(pin,token)?)?!=canonical_sha256(&before)? {
        return Err(invalid("preparation changed during lifecycle readback"));
    }
    Ok(report)
}
#[cfg(test)]
mod tests;

/// Return the existing owner-decoded preparation bracketed by exact packet
/// observation. No path/default reselection, transport, tool invocation or write.
pub fn load_current(pin:&Pin,token:&CancellationToken)->Result<Prepared>{
    let before=observe(pin,token)?;
    let bytes=read(&pin.directory.join("prepared.json"),DOCUMENT_BYTES)?;
    if document(&pin.directory.join("prepared.json"),&bytes)!=before.prepared{
        return Err(invalid("prepared member changed during current handoff"));
    }
    let prepared=Prepared::from_json_slice(&bytes)?;
    prepared.recheck(token)?;
    if canonical_sha256(&observe(pin,token)?)?!=canonical_sha256(&before)?{
        return Err(invalid("preparation packet changed during current handoff"));
    }
    Ok(prepared)
}
