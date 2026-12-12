//! Declared-input storage planning before PNG extraction or model acquisition.
//!
//! This pure calculation observes no files, media, tools, models or free space.
//! Its conditional reuse scenario is never checkpoint or execution authority.
//! The separate `filesystem` child observes local placement capacity; it does
//! not change this calculation's declared input basis or authority flags.
use super::{invalid, resources, UPSCAYL_MAXIMUM_CHUNKS, UPSCAYL_MAXIMUM_CHUNK_FRAMES, UPSCAYL_MAXIMUM_FRAMES};
use crate::provider::{canonical_sha256, decode_json};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub mod filesystem;

pub const REQUEST_SCHEMA: &str = "aniflow.upscayl-storage-preflight-request/v1";
pub const REPORT_SCHEMA: &str = "aniflow.upscayl-storage-preflight-report/v1";
pub const CPU_REQUEST_SCHEMA:&str="aniflow.cpu-storage-preflight-request/v1";
pub const CPU_REPORT_SCHEMA:&str="aniflow.cpu-storage-preflight-report/v1";
pub const MAXIMUM_REQUEST_BYTES: usize = 65_536;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Geometry {
    pub width: u32,
    pub height: u32,
    pub frame_count: u64,
    pub frame_rate_numerator: u64,
    pub frame_rate_denominator: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilesystemDeclaration {
    pub id: String,
    pub available_bytes: Option<u64>,
    pub reserve_bytes: u64,
    /// Already allocated logical bytes, excluding the frame bytes below.
    pub other_existing_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Placement {
    pub extracted: String,
    pub upscaled: String,
    pub assembly: String,
    pub components: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExistingFrameClaims {
    pub extracted_frames: u64,
    pub extracted_bytes: u64,
    pub upscaled_frames: u64,
    pub upscaled_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdditionalAllowances {
    pub source_copy_bytes: u64,
    pub master_bytes: u64,
    pub delivery_bytes: u64,
    pub mux_and_faststart_bytes: u64,
    pub future_retained_failure_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrerequisiteState {
    Unverified,
    DeclaredAvailable,
    DeclaredUnavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prerequisite {
    pub role: String,
    pub state: PrerequisiteState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub schema: String,
    pub source: Geometry,
    pub native_scale: u8,
    pub output_scale: u8,
    /// 1 selects the existing per-frame limit; 2..256 selects bounded chunks.
    pub frames_per_checkpoint: u16,
    pub selected_component_bytes: u64,
    pub placement: Placement,
    pub filesystems: Vec<FilesystemDeclaration>,
    pub existing_frame_claims: ExistingFrameClaims,
    pub additional_allowances: AdditionalAllowances,
    pub prerequisites: Vec<Prerequisite>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeometryCosts {
    pub input_width: u32,
    pub input_height: u32,
    pub requested_width: u32,
    pub requested_height: u32,
    pub native_width: u32,
    pub native_height: u32,
    pub frame_count: u64,
    pub frame_rate_numerator: u64,
    pub frame_rate_denominator: u64,
    pub duration_numerator: u64,
    pub duration_denominator: u64,
    pub input_png_allowance_bytes: u64,
    pub output_png_allowance_bytes: u64,
    pub native_rgb24_bytes_per_image: u64,
    pub native_float32_rgb_bytes_per_image: u64,
    pub native_intermediate_png_written_by_current_adapter: bool,
    pub input_allowance_within_current_png_cap: bool,
    pub output_allowance_within_current_png_cap: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub role: String,
    pub filesystem_id: String,
    pub fresh_additional_allowance_bytes: u64,
    pub declared_already_allocated_bytes: u64,
    /// Unverified arithmetic scenario; never used by the free-space comparison.
    pub conditional_remaining_allowance_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FilesystemEstimate {
    pub id: String,
    pub declared_available_bytes: Option<u64>,
    pub reserve_bytes: u64,
    pub declared_already_allocated_bytes: u64,
    pub fresh_additional_allowance_bytes: u64,
    pub required_free_before_any_reuse_credit_bytes: u64,
    pub planning_fits_declared_free_before_credit: Option<bool>,
    pub planning_headroom_bytes: Option<u64>,
    pub planning_shortfall_bytes: Option<u64>,
    pub conditional_remaining_allowance_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    pub schema: String,
    pub request_sha256: String,
    pub input_basis: String,
    pub png_allowance_method: String,
    pub geometry: GeometryCosts,
    pub items: Vec<Item>,
    pub filesystems: Vec<FilesystemEstimate>,
    pub prerequisites: Vec<Prerequisite>,
    pub reuse_credit_basis: String,
    pub temporal_validation_performed: bool,
    pub source_scan_performed: bool,
    pub source_scan_cost: String,
    pub peak_method: String,
    pub simultaneous_native_images_assumed: u64,
    pub native_working_memory_measured: bool,
    pub allocated_blocks_measured: bool,
    pub free_space_observed: bool,
    pub processing_authorized: bool,
    pub output_reuse_authority: String,
    pub native_qualified: bool,
}

fn add(a: u64, b: u64) -> Result<u64> {
    a.checked_add(b).ok_or_else(|| invalid("storage preflight byte sum overflow"))
}
fn mul(a: u64, b: u64) -> Result<u64> {
    a.checked_mul(b).ok_or_else(|| invalid("storage preflight byte product overflow"))
}
fn token(value: &str) -> bool {
    !value.is_empty() && value.len() <= 64
        && value.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
fn png_allowance(width: u32, height: u32) -> Result<u64> {
    let scanlines = mul(add(mul(u64::from(width), 3)?, 1)?, u64::from(height))?;
    // Declared planning method, not a universal compressed-PNG upper bound.
    add(add(scanlines, scanlines.div_ceil(100))?, 65_536)
}
fn scaled(value: u32, scale: u8) -> Result<u32> {
    value.checked_mul(u32::from(scale))
        .ok_or_else(|| invalid("storage preflight geometry overflow"))
}

impl Request {
    /// Read one bounded regular request without creating state or following a
    /// final symlink. This observes request bytes only, never the declared media.
    pub fn load(path: impl AsRef<std::path::Path>) -> Result<Self> {
        use std::io::Read as _;
        let file = crate::audio_inspection::process::open_regular(path.as_ref())
            .map_err(|_| invalid("storage preflight request must be an available regular nonsymlink file"))?;
        let metadata = file.metadata()
            .map_err(|_| invalid("storage preflight request metadata is unavailable"))?;
        if !metadata.is_file() || metadata.len() > MAXIMUM_REQUEST_BYTES as u64 {
            return Err(invalid("storage preflight request exceeds its regular-file/64 KiB limit"));
        }
        let mut bytes = Vec::new();
        file.take(MAXIMUM_REQUEST_BYTES as u64 + 1).read_to_end(&mut bytes)
            .map_err(|_| invalid("storage preflight request cannot be read"))?;
        Self::from_json_slice(&bytes)
    }

    pub fn from_json_slice(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > MAXIMUM_REQUEST_BYTES {
            return Err(invalid("storage preflight request exceeds 64 KiB"));
        }
        // Serde structs also accept positional sequences, and a unit enum may
        // accept an object representation. Keep the published JSON shape exact.
        // Decode the original bytes again into Self so duplicate fields are
        // still rejected rather than erased by the temporary Value.
        let shape: serde_json::Value = decode_json(bytes, "storage preflight request")?;
        if !shape.is_object()
            || ["source", "placement", "existing_frame_claims", "additional_allowances"]
                .iter().any(|key| !shape.get(key).is_some_and(serde_json::Value::is_object))
            || !shape.get("filesystems").and_then(serde_json::Value::as_array)
                .is_some_and(|values| values.iter().all(|value| value.is_object()
                    && value.get("available_bytes").is_some()))
            || !shape.get("prerequisites").and_then(serde_json::Value::as_array)
                .is_some_and(|values| values.iter().all(|value| value.is_object()
                    && value.get("state").is_some_and(serde_json::Value::is_string)))
        {
            return Err(invalid("storage preflight JSON requires object records and string prerequisite states"));
        }
        let request: Self = decode_json(bytes, "storage preflight request")?;
        request.validate()?;
        Ok(request)
    }

    pub fn validate(&self) -> Result<()> {
        let s = &self.source;
        let cpu=self.schema==CPU_REQUEST_SCHEMA;
        if !matches!(self.schema.as_str(),REQUEST_SCHEMA|CPU_REQUEST_SCHEMA) || s.width == 0 || s.height == 0
            || s.width > 16_384 || s.height > 16_384 || s.frame_count == 0
            || !(1..=1_000_000_000).contains(&s.frame_rate_numerator)
            || !(1..=1_000_000_000).contains(&s.frame_rate_denominator)
            || (if cpu {!matches!(self.native_scale,2|4)||self.output_scale!=self.native_scale||self.frames_per_checkpoint<2}
                else {self.native_scale!=4}) || !(2..=4).contains(&self.output_scale)
            || !(1..=256).contains(&self.frames_per_checkpoint)
        {
            return Err(invalid("unsupported declared storage preflight geometry, clock or partition"));
        }
        let per = u64::from(self.frames_per_checkpoint);
        let maximum = if per == 1 { UPSCAYL_MAXIMUM_FRAMES as u64 }
            else { mul(per, UPSCAYL_MAXIMUM_CHUNKS as u64)?.min(UPSCAYL_MAXIMUM_CHUNK_FRAMES as u64) };
        if s.frame_count > maximum {
            return Err(invalid("declared frame count exceeds the existing selected partition limit"));
        }
        let width = scaled(s.width, self.output_scale)?;
        let height = scaled(s.height, self.output_scale)?;
        if mul(u64::from(width), u64::from(height))? > 134_217_728 {
            return Err(invalid("declared output exceeds the existing recovery pixel ceiling"));
        }
        if self.filesystems.is_empty() || self.filesystems.len() > 8 {
            return Err(invalid("storage preflight requires one to eight declared filesystems"));
        }
        let ids: BTreeSet<_> = self.filesystems.iter().map(|f| f.id.as_str()).collect();
        if ids.len() != self.filesystems.len() || ids.iter().any(|id| !token(id)) {
            return Err(invalid("filesystem identifiers must be unique bounded portable tokens"));
        }
        for id in [&self.placement.extracted, &self.placement.upscaled,
                   &self.placement.assembly, &self.placement.components] {
            if !ids.contains(id.as_str()) {
                return Err(invalid("storage placement references an undeclared filesystem"));
            }
        }
        let c = &self.existing_frame_claims;
        if c.extracted_frames > s.frame_count || c.upscaled_frames > s.frame_count
            || (c.extracted_frames == 0) != (c.extracted_bytes == 0)
            || (c.upscaled_frames == 0) != (c.upscaled_bytes == 0)
        {
            return Err(invalid("existing frame claims must have bounded counts and consistent byte presence"));
        }
        if self.prerequisites.len() > 16
            || self.prerequisites.iter().any(|p| !token(&p.role))
            || self.prerequisites.iter().map(|p| &p.role).collect::<BTreeSet<_>>().len() != self.prerequisites.len()
        {
            return Err(invalid("prerequisites require at most sixteen unique bounded role tokens"));
        }
        for role in ["ffmpeg", "ffprobe", if cpu {"python"}else{"upscayl"}, "model", "runtime"] {
            if !self.prerequisites.iter().any(|p| p.role == role) {
                return Err(invalid("declare each selected prerequisite as unverified, available or unavailable"));
            }
        }
        Ok(())
    }
}

/// Calculate a non-authoritative allowance from declarations only.
/// No supplied claim becomes measured evidence or checkpoint-reuse permission.
pub fn estimate(request: &Request) -> Result<Report> {
    request.validate()?;
    let s = &request.source;
    let per = u64::from(request.frames_per_checkpoint);
    let input_png = png_allowance(s.width, s.height)?;
    let output_width = scaled(s.width, request.output_scale)?;
    let output_height = scaled(s.height, request.output_scale)?;
    let native_width = scaled(s.width, request.native_scale)?;
    let native_height = scaled(s.height, request.native_scale)?;
    let output_png = png_allowance(output_width, output_height)?;
    let c = &request.existing_frame_claims;
    let p = &request.placement;
    let mut items = Vec::new();
    let mut push = |role: &str, filesystem: &str, fresh, allocated, conditional| {
        items.push(Item {
            role: role.into(), filesystem_id: filesystem.into(),
            fresh_additional_allowance_bytes: fresh,
            declared_already_allocated_bytes: allocated,
            conditional_remaining_allowance_bytes: conditional,
        });
    };
    // Native private, disposable candidate and accepted extraction copies may
    // coexist until outer validation/publication. Credit only an accepted copy.
    let extracted_copies = mul(s.frame_count, 3)?;
    push("extracted-pngs", &p.extracted, mul(extracted_copies, input_png)?,
         c.extracted_bytes, mul(extracted_copies - c.extracted_frames, input_png)?);
    // Match the existing three-copy output policy. Only the claimed accepted
    // copy receives a conditional credit; candidate/failure copies remain.
    let output_copies = mul(s.frame_count, 3)?;
    push("upscaled-candidate-and-accepted-pngs", &p.upscaled, mul(output_copies, output_png)?,
         c.upscaled_bytes, mul(output_copies - c.upscaled_frames, output_png)?);
    let metadata = resources::checkpoint_metadata_bound(s.frame_count, per)?;
    push("append-only-checkpoint-metadata", &p.upscaled, metadata, 0, metadata);
    let scratch = mul(per, add(input_png, output_png)?)?;
    push("active-png-scratch", &p.upscaled, scratch, 0, scratch);
    let reports = mul(4, super::UPSCAYL_MAXIMUM_REPORT_BYTES)?;
    push("shared-report-allowance", &p.upscaled, reports, 0, reports);
    let components = mul(request.selected_component_bytes, 2)?;
    push("component-snapshot-copies", &p.components, components, 0, components);
    let a = &request.additional_allowances;
    for (role, volume, bytes) in [
        ("source-copy", &p.extracted, a.source_copy_bytes),
        ("lossless-master", &p.assembly, a.master_bytes),
        ("lossy-delivery", &p.assembly, a.delivery_bytes),
        ("mux-and-faststart-copies", &p.assembly, a.mux_and_faststart_bytes),
        ("additional-future-retained-failures", &p.upscaled, a.future_retained_failure_bytes),
    ] {
        push(role, volume, bytes, 0, bytes);
    }
    let mut totals = BTreeMap::<&str, (u64, u64, u64)>::new();
    for f in &request.filesystems {
        totals.insert(&f.id, (0, f.other_existing_bytes, 0));
    }
    for item in &items {
        let total = totals.get_mut(item.filesystem_id.as_str())
            .ok_or_else(|| invalid("undeclared filesystem during storage calculation"))?;
        total.0 = add(total.0, item.fresh_additional_allowance_bytes)?;
        total.1 = add(total.1, item.declared_already_allocated_bytes)?;
        total.2 = add(total.2, item.conditional_remaining_allowance_bytes)?;
    }
    let mut filesystems = Vec::new();
    for f in &request.filesystems {
        let (fresh, allocated, conditional) = totals[f.id.as_str()];
        let required = add(fresh, f.reserve_bytes)?;
        filesystems.push(FilesystemEstimate {
            id: f.id.clone(), declared_available_bytes: f.available_bytes,
            reserve_bytes: f.reserve_bytes, declared_already_allocated_bytes: allocated,
            fresh_additional_allowance_bytes: fresh,
            required_free_before_any_reuse_credit_bytes: required,
            planning_fits_declared_free_before_credit: f.available_bytes.map(|free| free >= required),
            planning_headroom_bytes: f.available_bytes.map(|free| free.saturating_sub(required)),
            planning_shortfall_bytes: f.available_bytes.map(|free| required.saturating_sub(free)),
            conditional_remaining_allowance_bytes: conditional,
        });
    }
    let native_rgb = mul(mul(u64::from(native_width), u64::from(native_height))?, 3)?;
    Ok(Report {
        schema:(if request.schema==CPU_REQUEST_SCHEMA{CPU_REPORT_SCHEMA}else{REPORT_SCHEMA}).into(), request_sha256: canonical_sha256(request)?,
        input_basis: "declared_not_inspected".into(),
        png_allowance_method: "RGB24 scanlines plus 1 percent and 64 KiB per image; planning assumption, not a universal PNG bound or measured compression".into(),
        geometry: GeometryCosts {
            input_width: s.width, input_height: s.height,
            requested_width: output_width, requested_height: output_height,
            native_width, native_height, frame_count: s.frame_count,
            frame_rate_numerator: s.frame_rate_numerator, frame_rate_denominator: s.frame_rate_denominator,
            duration_numerator: mul(s.frame_count, s.frame_rate_denominator)?,
            duration_denominator: s.frame_rate_numerator,
            input_png_allowance_bytes: input_png, output_png_allowance_bytes: output_png,
            native_rgb24_bytes_per_image: native_rgb,
            native_float32_rgb_bytes_per_image: mul(native_rgb, 4)?,
            native_intermediate_png_written_by_current_adapter: false,
            input_allowance_within_current_png_cap: input_png <= 268_435_456,
            output_allowance_within_current_png_cap: output_png <= 268_435_456,
        },
        items, filesystems, prerequisites: request.prerequisites.clone(),
        reuse_credit_basis: "unverified caller claims affect only the separately labelled conditional scenario; fresh free-space comparisons receive no credit; existing owners must reconstruct exact accepted checkpoints".into(),
        temporal_validation_performed: false, source_scan_performed: false,
        source_scan_cost: "not performed; actual read-only source scan and its finite I/O cost belong to the source-entry integration".into(),
        peak_method: "conservative sum of coexisting declared logical allowances, not an observed temporal or filesystem allocation peak".into(),
        simultaneous_native_images_assumed: 1,
        native_working_memory_measured: false, allocated_blocks_measured: false,
        free_space_observed: false, processing_authorized: false,
        output_reuse_authority: "none".into(), native_qualified: false,
    })
}

#[cfg(test)]
mod tests;
