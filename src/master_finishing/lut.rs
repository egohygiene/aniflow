//! A bounded, pinned SDR .cube asset; no renderer, auto-look or LUT discovery.
use super::{cancelled,invalid};
use crate::{CancellationToken,Result};
use crate::provider::require_sha256;
use serde::{Deserialize,Serialize};
use std::io::Read;
use std::path::{Path,PathBuf};

pub const MAXIMUM_BYTES:u64=4_194_304;
pub const PRIVATE_NAME:&str="look.cube";
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CubeLut {
    pub file:PathBuf,
    pub sha256:String,
    pub byte_count:u64,
    /// N cubed RGB triples, red coordinate varying fastest, as defined by .cube.
    pub size:u8,
}
impl CubeLut {
    pub fn validate(&self)->Result<()> {
        require_sha256(&self.sha256,"master finishing LUT")?;
        if !(self.file.is_absolute()&&self.file.to_str().is_some_and(|s|s.len()<=4096
                &&!s.chars().any(char::is_control)&&!s.split(['/', '\\']).any(|p|matches!(p,"."|".."))))
            ||self.byte_count==0||self.byte_count>MAXIMUM_BYTES||!(2..=33).contains(&self.size)
        {return Err(invalid("LUT needs a normalized absolute file, exact bytes and grid size2..33"));}
        Ok(())
    }
    pub fn observe_at(&self,file:&Path,token:&CancellationToken)->Result<()> {
        self.validate()?;cancelled(token)?;
        let before=crate::audio_inspection::process::hash_regular_controlled(file,MAXIMUM_BYTES,&||token.is_cancelled())
            .map_err(|_|invalid("selected LUT is unavailable, linked or changed"))?;
        if before!=(self.sha256.clone(),self.byte_count){return Err(invalid("selected LUT identity changed"));}
        let mut input=crate::audio_inspection::process::open_regular(file)
            .map_err(|_|invalid("selected LUT must be a regular nonsymlink file"))?;
        let mut raw=Vec::new();let mut buffer=[0_u8;65_536];
        loop {
            cancelled(token)?;
            let n=input.read(&mut buffer).map_err(|_|invalid("cannot read selected LUT"))?;
            if n==0{break;}
            if raw.len() as u64+n as u64>MAXIMUM_BYTES{return Err(invalid("LUT grew beyond its bound"));}
            raw.extend_from_slice(&buffer[..n]);
        }
        if raw.len() as u64!=self.byte_count||crate::destination::local::hash(&raw)!=self.sha256
            ||parse(&raw)?!=self.size
            ||crate::audio_inspection::process::hash_regular_controlled(file,MAXIMUM_BYTES,&||token.is_cancelled())
                .map_err(|_|invalid("selected LUT changed during admission"))?!=before
        {return Err(invalid("LUT bytes or declared grid changed during admission"));}
        cancelled(token)
    }
    pub fn observe(&self,token:&CancellationToken)->Result<()> {self.observe_at(&self.file,token)}
}
/// Only static 3D RGB SDR data is admitted. No shaper, custom range, executable
/// directives, external assets, over-range data or automatic color assumptions.
pub fn parse(bytes:&[u8])->Result<u8> {
    if bytes.is_empty()||bytes.len() as u64>MAXIMUM_BYTES||!bytes.is_ascii()
        ||bytes.iter().any(|b|(*b<32&&!b"\t\r\n".contains(b))||*b==127)
    {return Err(invalid("LUT requires bounded ASCII .cube text"));}
    let text=std::str::from_utf8(bytes).map_err(|_|invalid("LUT text is invalid"))?;
    let mut size=None;let mut count=0_u64;let mut title=false;let mut domain_min=false;let mut domain_max=false;
    for line in text.lines() {
        if line.len()>4096{return Err(invalid("LUT line exceeds4096bytes"));}
        let line=line.split('#').next().unwrap_or("").trim();
        if line.is_empty(){continue;}
        if let Some(value)=line.strip_prefix("TITLE ") {
            if title||count!=0||value.len()>256||!value.starts_with('"')||!value.ends_with('"')||value.len()<2 {
                return Err(invalid("LUT TITLE is duplicated, late or unsupported"));
            }title=true;continue;
        }
        let fields=line.split_ascii_whitespace().collect::<Vec<_>>();
        match fields[0] {
            "LUT_3D_SIZE"=>{
                if size.is_some()||count!=0||fields.len()!=2{return Err(invalid("LUT requires one size before samples"));}
                let n=fields[1].parse::<u8>().map_err(|_|invalid("LUT grid size is not an integer"))?;
                if !(2..=33).contains(&n){return Err(invalid("LUT grid size exceeds2..33"));}
                size=Some(n);
            }
            "DOMAIN_MIN"|"DOMAIN_MAX"=>{
                let minimum=fields[0]=="DOMAIN_MIN";
                if count!=0||fields.len()!=4||(minimum&&domain_min)||(!minimum&&domain_max) {
                    return Err(invalid("LUT domain is duplicated, late or malformed"));
                }
                let expected=if minimum{0.0}else{1.0};
                for field in &fields[1..] {
                    let value=field.parse::<f64>().map_err(|_|invalid("invalid LUT domain"))?;
                    if !value.is_finite()||value!=expected{return Err(invalid("only the explicit unit SDR LUT domain is supported"));}
                }
                if minimum{domain_min=true;}else{domain_max=true;}
            }
            _=>{
                let n=size.ok_or_else(||invalid("LUT samples must follow the declared3Dsize"))?;
                if fields.len()!=3{return Err(invalid("LUT rows require exactly three RGB coefficients"));}
                for field in fields {
                    let value=field.parse::<f64>().map_err(|_|invalid("LUT coefficient is not a number"))?;
                    if !value.is_finite()||!(0.0..=1.0).contains(&value){return Err(invalid("LUT coefficient is nonfinite or outside unit SDR range"));}
                }
                count+=1;
                if count>u64::from(n).pow(3){return Err(invalid("LUT has extra samples"));}
            }
        }
    }
    let n=size.ok_or_else(||invalid("LUT3Dsize is missing"))?;
    if count!=u64::from(n).pow(3){return Err(invalid("LUT sample count differs from size cubed"));}
    Ok(n)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn cube()->String {format!("TITLE \"Synthetic identity\"\nLUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 1 1 1\n{}",[
        "0 0 0","1 0 0","0 1 0","1 1 0","0 0 1","1 0 1","0 1 1","1 1 1"].join("\n"))}
    #[test]
    fn static_unit_cube_has_exact_grid_cardinality() {
        assert_eq!(parse(cube().as_bytes()).unwrap(),2);
        assert!(parse(format!("{}\n0 0 0",cube()).as_bytes()).is_err());
        assert!(parse(cube().rsplit_once('\n').unwrap().0.as_bytes()).is_err());
    }
    #[test]
    fn nonfinite_range_shaper_and_duplicate_headers_are_refused() {
        for changed in [
            cube().replace("1 1 1","NaN 1 1"),cube().replace("1 1 1","1.1 1 1"),
            cube().replace("DOMAIN_MAX 1 1 1","DOMAIN_MAX 2 1 1"),
            cube().replace("LUT_3D_SIZE 2","LUT_1D_SIZE 2"),
            cube().replace("LUT_3D_SIZE 2","LUT_3D_SIZE 2\nLUT_3D_SIZE 2"),
            cube().replace("LUT_3D_SIZE 2","LUT_3D_SIZE 34"),
            cube().replace("1 1 1","1 1 1 1"),
        ] {assert!(parse(changed.as_bytes()).is_err());}
    }
    #[test]
    fn changed_asset_cannot_be_admitted() {
        let directory=tempfile::tempdir().unwrap();let file=directory.path().join("look.cube");
        let raw=cube();std::fs::write(&file,&raw).unwrap();
        let asset=CubeLut {file:file.clone(),sha256:crate::destination::local::hash(raw.as_bytes()),byte_count:raw.len() as u64,size:2};
        asset.observe(&CancellationToken::default()).unwrap();
        std::fs::write(&file,format!("{raw}\n# changed")).unwrap();
        assert!(asset.observe(&CancellationToken::default()).is_err());
    }
}
