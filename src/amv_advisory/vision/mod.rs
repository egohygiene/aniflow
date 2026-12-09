//! Explicit reviewed bounded PNG samples; untrusted advice never grants approval.
mod types;
mod owner;
mod runtime;
pub use types::*;
pub use owner::{prepare,validate_candidate};
pub use runtime::{run,RunResult,Telemetry,State};
use crate::{CancellationToken,Result};
use crate::destination::{cancelled,invalid,local};
pub const REQUEST_SCHEMA:&str="aniflow.amv-vision-request/v1";
pub const CONFIGURATION_SCHEMA:&str="aniflow.amv-vision-runtime/v1";
pub const PACKET_SCHEMA:&str="aniflow.amv-vision-packet/v1";
pub const CANDIDATE_SCHEMA:&str="aniflow.amv-vision-candidate/v1";
pub const ADVISORY_SCHEMA:&str="aniflow.amv-vision/v1";
#[cfg(test)]
mod tests;
