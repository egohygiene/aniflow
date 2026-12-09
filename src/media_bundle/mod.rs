//! Selected accepted local media copies. Integrity completion is not publication approval.
mod types;
pub mod v2;
pub mod v3;
mod owner;
mod storage;
pub use types::*;
pub use owner::plan;
pub use storage::{create,observe,status};
use crate::{CancellationToken,Error,ErrorCategory,Result};
pub const REQUEST_SCHEMA:&str="aniflow.media-bundle-request/v1";
pub const PLAN_SCHEMA:&str="aniflow.media-bundle-plan/v1";
pub const MANIFEST_SCHEMA:&str="aniflow.media-bundle-manifest/v1";
pub const STATUS_SCHEMA:&str="aniflow.media-bundle-status/v1";
pub const MAXIMUM_REQUEST_BYTES:usize=65_536;
pub(crate) const MAXIMUM_VARIANTS:usize=16;
pub(crate) const MAXIMUM_BUNDLE_BYTES:u64=1_099_511_627_776;
pub(crate) fn invalid(message:&str)->Error {Error::new(ErrorCategory::State,message)}
pub(crate) fn check(token:&CancellationToken)->Result<()> {
    if token.is_cancelled(){Err(Error::new(ErrorCategory::Execution,"media bundle operation cancelled"))}else{Ok(())}
}
pub(crate) fn identifier(value:&str)->bool {
    !value.is_empty() && value.len()<=64 && value.as_bytes()[0].is_ascii_lowercase()
        && value.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b"-_".contains(&b))
}
#[cfg(test)]
mod tests;
