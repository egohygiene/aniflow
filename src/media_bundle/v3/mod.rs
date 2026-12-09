//! Selected current numeric audio and dated destination goals over native members.
mod types;
mod goals;
mod owner;
mod storage;
pub use types::*;
pub use owner::plan;
pub use storage::{create,observe,status};
use super::{check,invalid,identifier,MAXIMUM_REQUEST_BYTES,MAXIMUM_VARIANTS,MAXIMUM_BUNDLE_BYTES};
use crate::{CancellationToken,Result};
pub const REQUEST_SCHEMA:&str="aniflow.media-bundle-request/v3";
pub const PLAN_SCHEMA:&str="aniflow.media-bundle-plan/v3";
pub const MANIFEST_SCHEMA:&str="aniflow.media-bundle-manifest/v3";
pub const STATUS_SCHEMA:&str="aniflow.media-bundle-status/v3";
#[cfg(test)]
mod tests;
