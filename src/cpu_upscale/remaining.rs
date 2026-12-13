//! CPU-specific entry into the existing opaque accepted-checkpoint credit owner.
pub use crate::upscayl_recovery::remaining::{ValidatedCredit,VerifiedSummary,Report,Limits,Cost,
    CPU_REPORT_SCHEMA as REPORT_SCHEMA,observe_cpu as observe};
