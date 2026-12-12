//! Inert pinned source-provisioning assets, independent of model acquisition.
//! Never invokes Homebrew, a compiler, transport, tools or a service.
use crate::{CancellationToken, Error, ErrorCategory, Result};
use crate::provider::canonical_json_bytes;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Component, Path, PathBuf};

pub const PLAN_SCHEMA: &str = "aniflow.ffmpeg-source-setup-plan/v2";
pub const RECEIPT_SCHEMA: &str = "aniflow.ffmpeg-source-setup-receipt/v2";
pub const FORMULA: &str = include_str!("../../packaging/homebrew/aniflow-ffmpeg@8.0.1.rb");
const SOURCE_MANIFEST: &str = include_str!("../../packaging/homebrew/ffmpeg-8.0.1-source.json");
const GUIDE: &str = include_str!("../../packaging/homebrew/FFMPEG-SOURCE-SETUP.md");
#[derive(Debug, Clone, Serialize)]
pub struct SourcePin {
    pub repository: String, pub revision: String, pub license: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct Plan {
    pub schema: String, pub required_version: String,
    pub ffmpeg: SourcePin, pub x264: SourcePin,
    pub finishing_sources: Vec<SourcePin>,
    pub declared_finishing_filters: Vec<String>,
    pub ffmpeg_tag_object: String,
    pub supported_formula_os: Vec<String>,
    pub selected_license_profile: String,
    pub formula_sha256: String,
    pub requires_explicit_external_build: bool,
    pub download_performed: bool, pub compiler_invoked: bool,
    pub installed_binary_pins_available: bool,
    pub native_qualified: bool, pub published_release: bool,
}
fn hash(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
pub fn plan() -> Plan {
    Plan {
        schema: PLAN_SCHEMA.into(), required_version: "8.0.1".into(),
        ffmpeg: SourcePin { repository: "https://github.com/FFmpeg/FFmpeg.git".into(),
            revision: "894da5ca7d742e4429ffb2af534fcda0103ef593".into(), license: "GPL-2.0-or-later (selected gpl/libx264 build)".into() },
        x264: SourcePin { repository: "https://github.com/mirror/x264.git".into(),
            revision: "31e19f92f00c7003fa115047ce50978bc98c3a0d".into(), license: "GPL-2.0-or-later".into() },
        finishing_sources: vec![
            SourcePin {repository:"https://github.com/sekrit-twc/zimg.git".into(),revision:"f819b14e8f39d1282400b0d9543e8ef73c1b2bbd".into(),license:"WTFPL-2.0; upstream COPYING".into()},
            SourcePin {repository:"https://github.com/freetype/freetype.git".into(),revision:"42608f77f20749dd6ddc9e0536788eaad70ea4b5".into(),license:"GPL-2.0-or-later selected from upstream dual license".into()},
            SourcePin {repository:"https://github.com/harfbuzz/harfbuzz.git".into(),revision:"33a3f8de60dcad7535f14f07d6710144548853ac".into(),license:"Old MIT; upstream COPYING and applicable subdirectory notices".into()},
        ],
        declared_finishing_filters: ["drawtext","zscale","overlay","scale","format"].into_iter().map(str::to_owned).collect(),
        ffmpeg_tag_object: "d22ecc4f6f3fca77b3e71b18641ceddb25973e97".into(),
        supported_formula_os: vec!["macos".into()],
        selected_license_profile: "GPL-2.0-or-later".into(),
        formula_sha256: hash(FORMULA.as_bytes()), requires_explicit_external_build: true,
        download_performed: false, compiler_invoked: false,
        installed_binary_pins_available: false, native_qualified: false, published_release: false,
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Asset { pub filename: String, pub sha256: String, pub byte_count: u64 }
#[derive(Debug, Clone, Serialize)]
pub struct Receipt {
    pub schema: String, pub directory: PathBuf, pub plan: Plan,
    pub files: Vec<Asset>, pub completed: bool,
    pub build_performed: bool, pub installation_performed: bool,
}
fn invalid(message: &str) -> Error { Error::new(ErrorCategory::Input, message) }
fn stopped(token: &CancellationToken) -> Result<()> {
    if token.is_cancelled() {
        Err(Error::new(ErrorCategory::Execution, "FFmpeg source setup cancelled"))
    } else { Ok(()) }
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)] {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let mut file = options.open(path).map_err(|_| invalid("fresh FFmpeg setup asset required"))?;
    file.write_all(bytes).and_then(|_| file.sync_all())
        .map_err(|_| Error::new(ErrorCategory::Io, "FFmpeg setup asset write failed"))
}
/// Write only a fresh bounded private recipe packet; its receipt is written last.
/// Partial packets remain incomplete and are never adopted or overwritten.
pub fn prepare(directory: &Path, token: &CancellationToken) -> Result<Receipt> {
    stopped(token)?;
    if !directory.is_absolute()
        || directory.components().any(|part| matches!(part, Component::CurDir | Component::ParentDir))
        || !directory.to_str().is_some_and(|value| value.len() <= 4096 && !value.chars().any(char::is_control)
            && !value.split(['/', '\\']).any(|part| matches!(part, "." | ".."))) {
        return Err(invalid("FFmpeg setup requires a normalized absolute output path"));
    }
    let parent = directory.parent().ok_or_else(|| invalid("FFmpeg setup parent required"))?;
    crate::frame_io::ensure_canonical_directory(parent)?;
    crate::frame_io::require_absent(directory)?;
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)] {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(directory).map_err(|_| invalid("fresh FFmpeg setup directory required"))?;
    crate::frame_io::ensure_canonical_directory(directory)?;
    let mut files = Vec::new();
    for (filename, content) in [
        ("aniflow-ffmpeg@8.0.1.rb", FORMULA),
        ("source-manifest.json", SOURCE_MANIFEST),
        ("README.md", GUIDE),
    ] {
        stopped(token)?;
        write_new(&directory.join(filename), content.as_bytes())?;
        files.push(Asset { filename: filename.into(), sha256: hash(content.as_bytes()),
            byte_count: content.len() as u64 });
    }
    stopped(token)?;
    let receipt = Receipt { schema: RECEIPT_SCHEMA.into(), directory: directory.to_path_buf(),
        plan: plan(), files, completed: true, build_performed: false, installation_performed: false };
    write_new(&directory.join("receipt.json"), &canonical_json_bytes(&receipt)?)?;
    std::fs::File::open(directory).and_then(|file| file.sync_all())
        .map_err(|_| Error::new(ErrorCategory::Io, "FFmpeg setup directory sync failed"))?;
    stopped(token)?;
    Ok(receipt)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn setup_writes_exact_inert_assets_and_never_adopts_an_existing_packet() {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().canonicalize().unwrap().join("recipe");
        let receipt = prepare(&output, &CancellationToken::default()).unwrap();
        assert!(!receipt.build_performed && !receipt.installation_performed);
        assert!(!receipt.plan.installed_binary_pins_available && !receipt.plan.native_qualified);
        for asset in &receipt.files {
            let bytes = std::fs::read(output.join(&asset.filename)).unwrap();
            assert_eq!(hash(&bytes), asset.sha256);
            assert_eq!(bytes.len() as u64, asset.byte_count);
        }
        assert_eq!(std::fs::read_dir(&output).unwrap().count(), 4);
        assert!(prepare(&output, &CancellationToken::default()).is_err());
    }
    #[test]
    fn cancellation_and_bad_output_shape_create_nothing() {
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("cancelled");
        let token = CancellationToken::default(); token.cancel();
        assert!(prepare(&output, &token).is_err());
        assert!(!output.exists());
        assert!(prepare(Path::new("relative"), &CancellationToken::default()).is_err());
    }
}

#[cfg(test)]
mod finishing_sources {
    use super::*;
    #[test]
    fn recipe_manifest_and_plan_retain_same_pinned_finishing_closure_without_build_claims(){
        let selected=plan();let manifest:serde_json::Value=serde_json::from_str(SOURCE_MANIFEST).unwrap();
        assert_eq!(selected.schema,"aniflow.ffmpeg-source-setup-plan/v2");
        assert_eq!(selected.finishing_sources.len(),3);
        for (name,pin) in ["zimg","freetype","harfbuzz"].into_iter().zip(&selected.finishing_sources) {
            assert_eq!(manifest["finishing_libraries"][name]["revision"],pin.revision);
            assert_eq!(pin.revision.len(),40);
        }
        assert!(selected.declared_finishing_filters.iter().any(|name|name=="drawtext"));
        assert!(selected.declared_finishing_filters.iter().any(|name|name=="zscale"));
        assert!(!selected.compiler_invoked&&!selected.native_qualified&&!selected.published_release);
    }
}
