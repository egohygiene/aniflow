//! Thin finite selection into the existing spatial native runner.
use super::*;
use crate::{CancellationToken,PipelineV3Plan,PipelineV3RunOutcome,PipelineV3RunProgress};
pub use crate::video_interpolation::spatial::runtime::SpatialRequest as CpuRequest;
pub fn plan(request:&CpuRequest,token:&CancellationToken)->Result<PipelineV3Plan>{
    super::super::spatial::runtime::plan_selected(request,Kind::Cpu,token)
}
pub(crate) fn run_at<F:FnMut(&PipelineV3RunProgress)>(request:CpuRequest,root:&Path,expected:&PipelineV3Plan,
    token:&CancellationToken,progress:F)->Result<PipelineV3RunOutcome>{
    super::super::spatial::runtime::run_at_selected(request,root,expected,Kind::Cpu,token,progress)
}
pub fn resume<F:FnMut(&PipelineV3RunProgress)>(request:CpuRequest,root:&Path,token:&CancellationToken,
    progress:F)->Result<PipelineV3RunOutcome>{
    super::super::spatial::runtime::resume_selected(request,root,Kind::Cpu,token,progress)
}
