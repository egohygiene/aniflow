use super::*;
use crate::creator_watermark::text::Position;
use std::path::{Path, PathBuf};
pub const BINDING_SCHEMA:&str="aniflow.creator-image-binding/v1";
pub(crate) const IMAGE_FILENAME:&str="creator-logo.png";
pub(crate) const RAW_FILENAME:&str="creator-logo.rgba";
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum ColorIntent { Srgb }
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub enum AlphaMode { Straight }
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageStyle {
    pub position:Position,pub width_basis_points:u16,pub margin_x_width_basis_points:u16,
    pub margin_y_width_basis_points:u16,pub opacity_basis_points:u16,
}
impl Default for ImageStyle {
    fn default()->Self {Self {position:Position::BottomRight,width_basis_points:2000,
        margin_x_width_basis_points:200,margin_y_width_basis_points:200,opacity_basis_points:10000}}
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageSettings {
    pub file:PathBuf,pub sha256:String,pub width:u32,pub height:u32,
    pub color_intent:ColorIntent,pub alpha_mode:AlphaMode,pub style:ImageStyle,
}
impl ImageSettings {
    pub fn validate(&self)->Result<()> {
        crate::provider::require_sha256(&self.sha256,"creator PNG digest")?;
        if !self.file.is_absolute() || !self.file.to_str().is_some_and(|s|s.len()<=4096
            && !s.chars().any(char::is_control) && !s.split(['/', '\\']).any(|p|matches!(p,"."|"..")))
            || !(1..=2048).contains(&self.width) || !(1..=2048).contains(&self.height)
            || !(100..=5000).contains(&self.style.width_basis_points)
            || self.style.margin_x_width_basis_points>2000 || self.style.margin_y_width_basis_points>2000
            || !(1..=10000).contains(&self.style.opacity_basis_points) {
            return Err(invalid("image needs an exact local static RGBA8 PNG, finite geometry and bounded placement/opacity"));
        }
        Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImagePayload {
    pub settings:ImageSettings,pub width:u32,pub height:u32,pub byte_count:u64,
    pub logo_width:u32,pub logo_height:u32,pub margin_x:u32,pub margin_y:u32,
    pub scaling_policy:String,pub filter_program_sha256:String,pub filter_sha256:String,
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageBinding {pub schema:String,pub binding_sha256:String,pub payload:ImagePayload}
fn layout(s:&ImageSettings,width:u32,height:u32)->Result<(u32,u32,u32,u32)> {
    s.validate()?;
    if !(2..=16384).contains(&width) || !(2..=16384).contains(&height) || width%2!=0 || height%2!=0 {
        return Err(invalid("image overlay requires supported even master geometry"));
    }
    let w=u64::from(width)*u64::from(s.style.width_basis_points)/10000;
    let h=(w*u64::from(s.height)+u64::from(s.width)/2)/u64::from(s.width);
    let x=u64::from(width)*u64::from(s.style.margin_x_width_basis_points)/10000;
    let y=u64::from(width)*u64::from(s.style.margin_y_width_basis_points)/10000;
    if w==0 || h==0 || w>8192 || h>8192 || w+2*x>u64::from(width) || h+2*y>u64::from(height) {
        return Err(invalid("resolved PNG size and width-relative safe margins exceed the unchanged master canvas"));
    }
    Ok((w as u32,h as u32,x as u32,y as u32))
}
fn program(p:&ImagePayload)->Result<String> {
    let x=match p.settings.style.position {Position::BottomRight|Position::TopRight=>p.width-p.logo_width-p.margin_x,
        Position::BottomLeft|Position::TopLeft=>p.margin_x};
    let y=match p.settings.style.position {Position::BottomRight|Position::BottomLeft=>p.height-p.logo_height-p.margin_y,
        Position::TopRight|Position::TopLeft=>p.margin_y};
    let alpha=format!("{}.{:04}",p.settings.style.opacity_basis_points/10000,p.settings.style.opacity_basis_points%10000);
    let geometry=crate::destination::video::resolve_geometry(p.width,p.height,
        &crate::destination::video::GeometryRule::ExactAspect {width:p.width,height:p.height},false)?;
    Ok(format!("[0:v:0]format=gbrp[creator_base];[2:v:0]format=gbrap16le,zscale=w={}:h={}:filter=lanczos:primariesin=709:transferin=iec61966-2-1:matrixin=gbr:rangein=full:primaries=709:transfer=709:matrix=gbr:range=full,format=rgba,colorchannelmixer=aa={alpha}[creator_logo];[creator_base][creator_logo]overlay=x={x}:y={y}:eof_action=repeat:shortest=0:format=gbrp:alpha=straight,{}[creator_image]",
        p.logo_width,p.logo_height,geometry.filter("pc")?))
}
fn filter_identity(p:&ImagePayload)->Result<String> {
    canonical_sha256(&("aniflow.creator-image-filter/v1",&p.filter_program_sha256,&p.settings.sha256,p.byte_count,p.width,p.height))
}
impl ImageBinding {
    pub fn validate(&self)->Result<()> {
        let p=&self.payload; let resolved=layout(&p.settings,p.width,p.height)?;
        if self.schema!=BINDING_SCHEMA || self.binding_sha256!=canonical_sha256(&(BINDING_SCHEMA,p))?
            || p.byte_count==0 || p.byte_count>MAXIMUM_IMAGE_BYTES
            || resolved!=(p.logo_width,p.logo_height,p.margin_x,p.margin_y)
            || p.scaling_policy!="width_floor; proportional_height_nearest_integer; explicit_sRGB_to_BT709; straight_alpha"
            || p.filter_program_sha256!=local::hash(program(p)?.as_bytes()) || p.filter_sha256!=filter_identity(p)? {
            return Err(invalid("PNG overlay binding differs from its exact asset/placement/color/alpha program"));
        }
        Ok(())
    }
}
pub fn bind(s:&ImageSettings,width:u32,height:u32,token:&CancellationToken)->Result<ImageBinding> {
    cancelled(token)?;s.validate()?;
    crate::frame_io::ensure_canonical_directory(s.file.parent().ok_or_else(||invalid("PNG parent missing"))?)?;
    let pin=crate::frame_io::inspect_creator_png(&s.file,s.width,s.height,MAXIMUM_IMAGE_BYTES)?;
    if pin.0!=s.sha256 {return Err(invalid("selected PNG bytes differ from exact configured digest"));}
    let (w,h,x,y)=layout(s,width,height)?;
    let mut p=ImagePayload {settings:s.clone(),width,height,byte_count:pin.1,logo_width:w,logo_height:h,margin_x:x,margin_y:y,
        scaling_policy:"width_floor; proportional_height_nearest_integer; explicit_sRGB_to_BT709; straight_alpha".into(),
        filter_program_sha256:String::new(),filter_sha256:String::new()};
    p.filter_program_sha256=local::hash(program(&p)?.as_bytes());p.filter_sha256=filter_identity(&p)?;
    let result=ImageBinding {schema:BINDING_SCHEMA.into(),binding_sha256:canonical_sha256(&(BINDING_SCHEMA,&p))?,payload:p};
    if crate::frame_io::inspect_creator_png(&s.file,s.width,s.height,MAXIMUM_IMAGE_BYTES)?!=pin {return Err(invalid("PNG changed during binding"));}
    cancelled(token)?;result.validate()?;Ok(result)
}
pub fn recheck_binding(binding:&ImageBinding,token:&CancellationToken)->Result<()> {
    binding.validate()?;
    if bind(&binding.payload.settings,binding.payload.width,binding.payload.height,token)?!=*binding {
        return Err(invalid("creator PNG binding is stale"));
    } Ok(())
}
pub fn filter(binding:&ImageBinding)->Result<String> {binding.validate()?;program(&binding.payload)}
pub(crate) fn materialize(binding:&ImageBinding,root:&Path,token:&CancellationToken,reserve:u64)->Result<()> {
    recheck_binding(binding,token)?;
    crate::frame_io::copy_pinned_with_reserve(&binding.payload.settings.file,&root.join(IMAGE_FILENAME),
        &(binding.payload.settings.sha256.clone(),binding.payload.byte_count),MAXIMUM_IMAGE_BYTES,token,reserve)
}
pub(crate) fn verify_materialized(binding:&ImageBinding,root:&Path,token:&CancellationToken)->Result<()> {
    cancelled(token)?;binding.validate()?;
    if crate::frame_io::inspect_creator_png(&root.join(IMAGE_FILENAME),binding.payload.settings.width,binding.payload.settings.height,MAXIMUM_IMAGE_BYTES)?
        !=(binding.payload.settings.sha256.clone(),binding.payload.byte_count) {return Err(invalid("private PNG snapshot changed"));}
    cancelled(token)
}
