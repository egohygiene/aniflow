//! Explicit bounded tool observation and fresh private pinned-request delivery.
//! Never downloads, builds, installs, scans media or acquires a model.
use crate::managed_experience::{self as managed,preparation,prerequisites};
use crate::destination::{invalid,local};
use crate::provider::{canonical_json_bytes,canonical_sha256};
use crate::{CancellationToken,Result};
use serde::Serialize;
use std::path::{Path,PathBuf};
pub const RECEIPT_SCHEMA:&str="aniflow.ffmpeg-tool-bind-receipt/v1";
#[derive(Debug,Clone,Serialize)]
pub struct Receipt {
    pub schema:String,pub directory:PathBuf,pub request:preparation::Request,
    pub request_sha256:String,pub request_file_sha256:String,pub request_file_bytes:u64,
    pub tools:prerequisites::ToolPins,pub version_banners_observed:bool,pub completed:bool,
    pub source_probed:bool,pub acquisition_performed:bool,pub build_performed:bool,
    pub installation_performed:bool,pub native_qualified:bool,
}
fn normalized(path:&Path)->Result<()>{
    if !path.is_absolute()||path.to_str().is_none_or(|s|s.len()>4096||s.chars().any(char::is_control)
        ||s.split(['/', '\\']).any(|p|matches!(p,"."|".."))) {
        return Err(invalid("tool binding requires explicit normalized absolute UTF-8 paths"));
    }
    Ok(())
}
fn disjoint(directory:&Path,selected:&preparation::Request,ffmpeg:&Path,ffprobe:&Path)->Result<()>{
    for path in [selected.source_video.as_path(),ffmpeg,ffprobe] {
        if directory.starts_with(path)||path.starts_with(directory) {
            return Err(invalid("tool binding packet must be disjoint from selected source and tools"));
        }
    }
    Ok(())
}
pub fn prepare(base:&preparation::Request,ffmpeg:&Path,ffprobe:&Path,replace_existing_pins:bool,
    directory:&Path,token:&CancellationToken)->Result<Receipt>
{
    crate::destination::cancelled(token)?;base.validate()?;
    for path in [ffmpeg,ffprobe,directory]{normalized(path)?;}
    local::parent(directory)?;disjoint(directory,base,ffmpeg,ffprobe)?;
    let ffmpeg=ffmpeg.canonicalize().map_err(|_|invalid("selected FFmpeg executable unavailable"))?;
    let ffprobe=ffprobe.canonicalize().map_err(|_|invalid("selected ffprobe executable unavailable"))?;
    disjoint(directory,base,&ffmpeg,&ffprobe)?;
    let mut selected=base.clone();
    selected.configuration.ffmpeg=Some(ffmpeg.clone());selected.configuration.ffprobe=Some(ffprobe.clone());
    if replace_existing_pins {selected.configuration.tool_pins=None;}
    selected.validate()?;
    // The existing owner supplies30s shared deadline,65KiB captures, cancellation
    // and pre/post byte checks. A stale expected pin is refused before launch.
    let tools=prerequisites::require_compatible(&selected.configuration,token)?;
    selected.configuration.tool_pins=Some(tools.clone());selected.validate()?;
    let recheck=||->Result<()> {
        crate::destination::cancelled(token)?;
        prerequisites::require_pins_match(&selected.configuration,
            &managed::local_ffmpeg_pin(Some(&ffmpeg),"ffmpeg")?,
            &managed::local_ffmpeg_pin(Some(&ffprobe),"ffprobe")?)
    };
    recheck()?;
    let bytes=canonical_json_bytes(&selected)?;
    if bytes.len()>262_144{return Err(invalid("bound preparation request exceeds256KiB"));}
    local::directory(directory)?;
    local::write(&directory.join("preparation-request.json"),&bytes)?;
    recheck()?;
    let receipt=Receipt {schema:RECEIPT_SCHEMA.into(),directory:directory.to_path_buf(),
        request_sha256:canonical_sha256(&selected)?,request_file_sha256:local::hash(&bytes),
        request_file_bytes:bytes.len() as u64,request:selected,tools,version_banners_observed:true,completed:true,
        source_probed:false,acquisition_performed:false,build_performed:false,installation_performed:false,native_qualified:false};
    local::write(&directory.join("receipt.json"),&canonical_json_bytes(&receipt)?)?;
    local::sync(directory)?;crate::destination::cancelled(token)?;Ok(receipt)
}
#[cfg(test)]
mod tests;
