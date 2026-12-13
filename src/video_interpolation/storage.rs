//! Pure cardinality/geometry and logical storage declarations for the serial RIFE owner.
//! No file observation, native launch, source clock/acceptance or capacity authority.
use super::*;
use serde::{Serialize,Deserialize};
pub const SCHEMA:&str="aniflow.rife-storage-declaration/v1";
pub const REPORT_SCHEMA:&str="aniflow.rife-storage-allowance/v1";
pub const CHILD_METADATA_ALLOWANCE_BYTES:u64=134_217_728;
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Declaration{
    pub schema:String,pub host:RifeHost,pub preset:RifePreset,pub device_id:i32,
    pub width:u32,pub height:u32,pub source_frame_count:u64,
    pub maximum_frame_bytes:u64,pub maximum_artifact_bytes:u64,
    pub input_frame_bytes:u64,pub component_bytes:u64,
    pub input_index_bytes:u64,pub output_index_bytes:u64,pub capture_bytes:u64,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize)]
pub struct Allowance{
    pub schema:String,pub declaration_sha256:String,
    pub width:u32,pub height:u32,pub source_frame_count:u64,pub output_frame_count:u64,
    pub maximum_png_bytes_per_frame:u64,pub input_frame_bytes:u64,pub output_frame_bytes:u64,
    pub component_bytes:u64,pub native_stage_allowance_bytes:u64,
    pub native_stage_minimum_reservation_bytes:u64,pub minimum_reservation_fits_selected_limit:bool,
    pub declared_child_additional_bytes:u64,pub fits_selected_native_artifact_limit:bool,
    pub resources:RifeResources,pub selected_device_id:i32,
    pub copy_basis:String,pub actual_clock_validated:bool,pub files_observed:bool,
    pub memory_measured:bool,pub processing_authorized:bool,pub native_qualified:bool,
}
fn sum(values:&[u64])->Result<u64>{
    values.iter().try_fold(0u64,|a,b|a.checked_add(*b).ok_or_else(||invalid("RIFE allowance overflow")))
}
/// The same per-PNG formula used by the native renderer and both spatial facades.
pub fn png_frame_bound(width:u32,height:u32,maximum:u64)->Result<u64>{
    let raw=u64::from(width).checked_mul(3).and_then(|row|row.checked_add(1))
        .and_then(|row|row.checked_mul(u64::from(height))).and_then(|n|n.checked_mul(2))
        .and_then(|n|n.checked_add(65_536)).ok_or_else(||invalid("RIFE PNG allowance overflow"))?;
    Ok(raw.min(maximum))
}
/// Exact existing native stage sum. Callers retain their current file/pin checks.
pub fn native_stage_allowance(frame:u64,output_frames:u64,source_bytes:u64,
    component_bytes:u64,input_index_bytes:u64,output_index_bytes:u64)->Result<u64>{
    let generated=frame.checked_mul(output_frames.checked_add(3)
        .ok_or_else(||invalid("RIFE frame cardinality overflow"))?)
        .ok_or_else(||invalid("RIFE frame allowance overflow"))?;
    sum(&[source_bytes,generated,component_bytes,input_index_bytes,output_index_bytes])
}
pub fn declare(input:&Declaration)->Result<Allowance>{
    if input.schema!=SCHEMA||input.width==0||input.height==0
        ||!(1..=RIFE_MAXIMUM_FRAMES/2).contains(&input.source_frame_count)
        ||!(1024..=67_108_864).contains(&input.maximum_frame_bytes)
        ||!(1_048_576..=1_099_511_627_776).contains(&input.maximum_artifact_bytes)
        ||input.input_index_bytes>67_108_864||input.output_index_bytes>RIFE_MAXIMUM_INDEX_BYTES
        ||input.capture_bytes>67_108_864||!(-1..=31).contains(&input.device_id)
        ||!matches!(input.host.operating_system.as_str(),"macos"|"linux")
        ||!matches!(input.host.architecture.as_str(),"aarch64"|"x86_64")
        ||input.host.total_memory_mib<4096||input.host.available_memory_mib==0
        ||input.host.available_memory_mib>input.host.total_memory_mib{
        return Err(invalid("RIFE declaration exceeds the finite serial profile"));
    }
    let resources=super::resolve_resources_for(&input.host,input.preset,input.width,input.height)?;
    let output=input.source_frame_count.checked_mul(2).ok_or_else(||invalid("RIFE output count overflow"))?;
    let frame=png_frame_bound(input.width,input.height,input.maximum_frame_bytes)?;
    let minimum=native_stage_allowance(frame,output,0,0,0,0)?;
    let native=native_stage_allowance(frame,output,input.input_frame_bytes,input.component_bytes,
        input.input_index_bytes,input.output_index_bytes)?;
    // Conservative logical copies across child input/candidate/accepted state.
    // This is an explicit allowance, not measured filesystem allocation or quota.
    let child=sum(&[native.checked_mul(3).ok_or_else(||invalid("RIFE child allowance overflow"))?,
        CHILD_METADATA_ALLOWANCE_BYTES,input.capture_bytes.checked_mul(2).ok_or_else(||invalid("RIFE capture allowance overflow"))?])?;
    Ok(Allowance{schema:REPORT_SCHEMA.into(),declaration_sha256:canonical_sha256(input)?,
        width:input.width,height:input.height,source_frame_count:input.source_frame_count,output_frame_count:output,
        maximum_png_bytes_per_frame:frame,input_frame_bytes:input.input_frame_bytes,
        output_frame_bytes:frame.checked_mul(output).ok_or_else(||invalid("RIFE output allowance overflow"))?,
        component_bytes:input.component_bytes,native_stage_allowance_bytes:native,
        native_stage_minimum_reservation_bytes:minimum,minimum_reservation_fits_selected_limit:minimum<=input.maximum_artifact_bytes,
        declared_child_additional_bytes:child,fits_selected_native_artifact_limit:native<=input.maximum_artifact_bytes,
        resources,selected_device_id:input.device_id,
        copy_basis:"three native-stage logical allowances plus128MiB child metadata and two captures; conservative selected ceilings, not physical peak or retry lifetime".into(),
        actual_clock_validated:false,files_observed:false,memory_measured:false,processing_authorized:false,native_qualified:false})
}
#[cfg(test)]mod tests{
    use super::*;
    fn declaration()->Declaration{Declaration{schema:SCHEMA.into(),host:RifeHost{operating_system:"linux".into(),
        architecture:"x86_64".into(),total_memory_mib:32768,available_memory_mib:16384},preset:RifePreset::Balanced,
        device_id:-1,width:16,height:16,source_frame_count:2,maximum_frame_bytes:67_108_864,
        maximum_artifact_bytes:68_719_476_736,input_frame_bytes:8192,component_bytes:1024,
        input_index_bytes:256,output_index_bytes:512,capture_bytes:65536}}
    #[test]fn serial_count_and_copies_do_not_claim_native_clock_memory_or_files(){
        let d=declaration();let a=declare(&d).unwrap();assert_eq!(a.output_frame_count,4);
        assert_eq!(a.native_stage_allowance_bytes,8192+a.maximum_png_bytes_per_frame*7+1024+256+512);
        assert!(a.declared_child_additional_bytes>a.native_stage_allowance_bytes);
        assert!(!a.actual_clock_validated&&!a.files_observed&&!a.memory_measured&&!a.processing_authorized&&!a.native_qualified);
    }
    #[test]fn finite_native_limits_and_independent_temporal_memory_are_retained(){
        let mut d=declaration();d.source_frame_count=50001;assert!(declare(&d).is_err());
        let mut d=declaration();d.width=3840;d.height=2160;assert!(declare(&d).is_err());
        let mut d=declaration();d.host.available_memory_mib=1;assert!(declare(&d).is_err());
        let mut d=declaration();d.component_bytes=u64::MAX;assert!(declare(&d).is_err());
        assert!(native_stage_allowance(u64::MAX,4,0,0,0,0).is_err());
    }
    #[test]fn spatial_scale_changes_resource_identity_and_oversized_allowance_is_explicit(){
        let d=declaration();let mut changed=d.clone();changed.width*=2;changed.height*=2;
        assert_ne!(declare(&d).unwrap().declaration_sha256,declare(&changed).unwrap().declaration_sha256);
        let mut changed=d;changed.maximum_artifact_bytes=1_048_576;changed.component_bytes=2_097_152;
        let allowance=declare(&changed).unwrap();assert!(!allowance.fits_selected_native_artifact_limit);
        assert!(allowance.minimum_reservation_fits_selected_limit);
        changed.source_frame_count=50000;assert!(!declare(&changed).unwrap().minimum_reservation_fits_selected_limit);
    }
}
