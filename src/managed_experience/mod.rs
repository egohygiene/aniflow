//! User-facing dependency resolution before the existing exact native contracts.
//! Planning observes paths and store receipts without downloads or native probes.
//! Execution acquires only selected missing managed roles, then freezes their
//! bytes in the ordinary source recipe and native stage configurations.
mod builders;
pub mod cpu;
pub mod preflight;
pub mod prerequisites;
pub mod preparation;
pub mod recovered_chunks;
mod resolve;
mod types;
pub use builders::{
    build_rife, build_source, build_source_bypass, build_source_cpu, build_source_cpu_with_rife, local_ffmpeg_pin, source_assembly_working_bytes,
    source_validator_storage_admission,
};
pub use resolve::*;
pub(crate) use resolve::macos_product_version;
pub use types::*;
