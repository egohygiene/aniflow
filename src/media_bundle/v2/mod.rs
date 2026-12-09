//! Explicit archival master and reviewed SRT membership over current native owners.
//! Every member is opt-in; integrity is separate from creative and publishing approval.
mod types;
pub(super) mod owner;
mod storage;
pub use types::*;
pub use owner::plan;
pub use storage::{create, observe, status};
use super::{check, identifier, invalid, MAXIMUM_BUNDLE_BYTES, MAXIMUM_REQUEST_BYTES, MAXIMUM_VARIANTS};
use crate::{CancellationToken, Result};
pub const REQUEST_SCHEMA: &str = "aniflow.media-bundle-request/v2";
pub const PLAN_SCHEMA: &str = "aniflow.media-bundle-plan/v2";
pub const MANIFEST_SCHEMA: &str = "aniflow.media-bundle-manifest/v2";
pub const STATUS_SCHEMA: &str = "aniflow.media-bundle-status/v2";
#[cfg(test)]
mod tests;
