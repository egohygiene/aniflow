//! Fixed SDR 8-bit processing; a declared profile never grants visual approval.
use crate::{Result, destination::invalid};
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "aniflow.master-finishing-profile/v1";
pub const SCHEMA_LUT:&str="aniflow.master-finishing-profile/v2";
pub const PRECISION_LUT:&str="bt709_sdr_yuv444p8_lut_gbrp16_to_bgr0";
pub const LUT_PRECISION_SCOPE:&str="SDR BT709 RGB8 source; YUV444P8 restoration/numeric color; full-range GBRP16 tetrahedral3DLUT in unit encoded SDR domain; RGB8 bgr0 output; no HDR/linear-light/OCIO/automatic balance";
pub const PRECISION: &str = "bt709_sdr_yuv444p8_to_bgr0";
pub const PRECISION_SCOPE: &str = "SDR BT709; RGB8 full -> YUV444P8 limited -> denoise/deband/sharpen -> bounded numeric color -> RGB8 full bgr0; no HDR/LUT/OCIO/automatic balance";
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub schema: String,
    pub processing_precision: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spatial: Option<crate::spatial_polish::Profile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<ColorAdjust>,
    #[serde(default,skip_serializing_if="Option::is_none")]
    pub lut3d:Option<super::lut::CubeLut>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColorAdjust {
    pub brightness_thousandths: i16,
    pub contrast_thousandths: u16,
    pub saturation_thousandths: u16,
    pub gamma_thousandths: u16,
}
impl Profile {
    pub fn from_value(value: &serde_json::Value) -> Result<Self> {
        if !value.is_object() {
            return Err(invalid("master finishing profile must be an object"));
        }
        for name in ["spatial", "color", "lut3d"] {
            if value.get(name).is_some_and(|v| !v.is_object()) {
                return Err(invalid("selected master finishing records must be objects, never null/arrays"));
            }
        }
        if let Some(spatial) = value.get("spatial") {
            for name in ["denoise", "deband", "sharpen"] {
                if spatial.get(name).is_some_and(|v| !v.is_object()) {
                    return Err(invalid("selected restoration filters must be object records"));
                }
            }
        }
        if value.get("schema").and_then(serde_json::Value::as_str)==Some(SCHEMA)&&value.get("lut3d").is_some() {
            return Err(invalid("legacy master profile refuses any LUT extension presence"));
        }
        let profile: Self = crate::provider::decode_json(
            &crate::provider::canonical_json_bytes(value)?, "master finishing profile")
            .map_err(|_| invalid("master finishing profile does not match its closed numeric contract"))?;
        profile.validate()?; Ok(profile)
    }
    pub fn validate(&self) -> Result<()> {
        if !match self.schema.as_str() {
            SCHEMA=>self.processing_precision==PRECISION&&self.lut3d.is_none(),
            SCHEMA_LUT=>self.processing_precision==PRECISION_LUT&&self.lut3d.is_some(),
            _=>false,
        } || (self.spatial.is_none() && self.color.is_none() && self.lut3d.is_none()) {
            return Err(invalid("explicit master finishing requires at least one supported selected effect"));
        }
        if let Some(lut)=&self.lut3d {lut.validate()?;}
        if let Some(spatial) = &self.spatial { spatial.validate()?; }
        if let Some(color) = &self.color {
            if (self.spatial.is_none() && self.lut3d.is_none() && color.brightness_thousandths == 0
                && color.contrast_thousandths == 1000 && color.saturation_thousandths == 1000
                && color.gamma_thousandths == 1000)
                || !(-100..=100).contains(&color.brightness_thousandths)
                || !(500..=1500).contains(&color.contrast_thousandths)
                || color.saturation_thousandths > 2000
                || !(500..=2000).contains(&color.gamma_thousandths)
            { return Err(invalid("master finishing color settings exceed the bounded SDR profile")); }
        }
        Ok(())
    }
    pub(crate) fn versioned_schema(&self,legacy:&str)->String {
        if self.lut3d.is_some(){format!("{}/v2",legacy.strip_suffix("/v1").expect("fixed schema v1"))}else{legacy.to_owned()}
    }
    pub fn precision_scope(&self)->&'static str {
        if self.lut3d.is_some(){LUT_PRECISION_SCOPE}else{PRECISION_SCOPE}
    }
    pub fn observe_assets(&self,token:&crate::CancellationToken)->Result<()> {
        self.validate()?;if let Some(lut)=&self.lut3d{lut.observe(token)?;}Ok(())
    }
    pub fn identity_sha256(&self) -> Result<String> {
        self.validate()?; crate::provider::canonical_sha256(self)
    }
    /// Existing spatial compiler order is retained; the finite color step follows.
    /// Explicit range/matrix conversions expose the precision loss, even in FFV1.
    pub fn filter(&self) -> Result<String> {
        self.validate()?;
        let mut filters = vec![
            "scale=in_range=full:out_range=limited:out_color_matrix=bt709:in_primaries=bt709:out_primaries=bt709:in_transfer=bt709:out_transfer=bt709".to_owned(),
            "format=pix_fmts=yuv444p".to_owned(),
        ];
        if let Some(spatial) = &self.spatial { filters.extend(spatial.filters()?); }
        if let Some(color) = &self.color {
            filters.push(format!("eq=brightness={}:contrast={}:saturation={}:gamma={}:eval=init",
                decimal(i32::from(color.brightness_thousandths)),
                decimal(i32::from(color.contrast_thousandths)),
                decimal(i32::from(color.saturation_thousandths)),
                decimal(i32::from(color.gamma_thousandths))));
        }
        filters.push("scale=in_range=limited:out_range=full:in_color_matrix=bt709:in_primaries=bt709:out_primaries=bt709:in_transfer=bt709:out_transfer=bt709".into());
        if self.lut3d.is_some() {
            filters.push("format=pix_fmts=gbrp16le".into());
            filters.push("lut3d=file=look.cube:interp=tetrahedral".into());
        }
        filters.extend(["format=pix_fmts=bgr0".into(),"setsar=1".into()]);
        Ok(filters.join(","))
    }
}
fn decimal(value: i32) -> String {
    format!("{}{}.{:03}", if value < 0 { "-" } else { "" },
        value.unsigned_abs() / 1000, value.unsigned_abs() % 1000)
}
