//! Full native source declaration/frame/packet checks in the read-only observer.
//! No normalization, source mutation, media output, snapshot or run admission.
use super::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State { ProfileObserved, Refused, Unavailable }
#[derive(Debug, Clone, Serialize)]
pub struct Diagnostic {
    pub category: ErrorCategory,
    pub detail: String,
    pub next_action: String,
}
#[derive(Debug, Clone, Serialize)]
pub struct CompatibilityReport {
    pub schema: String,
    pub state: State,
    pub source_path: PathBuf,
    pub ffprobe: AudioToolPin,
    pub observation: Option<Report>,
    pub diagnostics: Vec<Diagnostic>,
    pub coded_geometry_checked: bool,
    pub selected_audio_packet_profile_checked: bool,
    pub decoded_pcm_acceptance_performed: bool,
    pub source_snapshot_created: bool,
    pub conversion_performed: bool,
    pub processing_authorized: bool,
    pub native_qualified: bool,
}
pub const SCHEMA: &str = "aniflow.read-only-source-compatibility/v1";
/// Uses the same native profile, geometry and AAC packet validators as execution.
/// Legacy inspect() retains its original calls/profile; full observation permits
/// one extra H.264 coded-geometry call under the same aggregate deadline/capture.
pub fn observe(request: &Request, token: &CancellationToken) -> Result<CompatibilityReport> {
    request.validate()?;
    let result = inspect_profile(request, token, true);
    if token.is_cancelled() { return Err(execution("source compatibility observation cancelled")); }
    let (state, observation, diagnostics) = match result {
        Ok(observation) => (State::ProfileObserved, Some(observation), vec![]),
        Err(error) if matches!(error.category(), ErrorCategory::Input | ErrorCategory::Media | ErrorCategory::Dependency) => {
            let state = if error.category() == ErrorCategory::Dependency { State::Unavailable } else { State::Refused };
            let detail = error.message().chars().take(2048).collect();
            let next_action = if state == State::Unavailable {
                "Select an existing exact FFprobe 8.0.1 and use the prerequisite doctor; no alternate executable or acquisition was attempted."
            } else {
                "Review the retained native refusal: source streams, CFR/offsets/tails, pixel/color/HDR/alpha/rotation, coded crop or AAC-LC packets. Preserve the original. Any conversion needs a separately selected output and explicit timing/color/audio policy; do not relabel input to bypass admission."
            };
            (state, None, vec![Diagnostic { category: error.category(), detail, next_action: next_action.into() }])
        }
        Err(error) => return Err(error),
    };
    let profile_observed = state == State::ProfileObserved;
    let audio_checked = profile_observed && observation.as_ref()
        .and_then(|value| value.temporal_inspection.selected.as_ref())
        .is_some_and(|selection| selection.audio.is_some());
    Ok(CompatibilityReport {
        schema: SCHEMA.into(), state, source_path: request.source_video.clone(),
        ffprobe: request.ffprobe.clone(), observation, diagnostics,
        coded_geometry_checked: profile_observed,
        selected_audio_packet_profile_checked: audio_checked,
        decoded_pcm_acceptance_performed: false, source_snapshot_created: false,
        conversion_performed: false, processing_authorized: false, native_qualified: false,
    })
}
