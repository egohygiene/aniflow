---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0050"
title: "Explicit full-master restoration and numeric color candidate"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/256"
pull_request: "https://github.com/egohygiene/aniflow/pull/293"
related: ["ADR-0025","ADR-0045"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0050 — Full-master restoration and numeric color

## Context

The existing spatial compiler is used only by a short silent deflicker renderer.
A complete accepted clean master needs a separate selected native candidate
without rerunning original upscale/interpolation, replacing originals, changing
audio/clocks or pretending that an excerpt renderer implements full-master work.

## Decision

Add an explicit master_finishing public owner and thin CLI over current accepted
original assembly/recipe FFV1 masters. Reuse current assembly probes, exact media
observations, process/storage helpers and native v3 checkpoints. Encode an actual
full-duration same-geometry FFV1 RGB8 candidate with exact AAC passthrough.
The original accepted clean master stays the unchanged bypass/control.

Require an explicit fixed 8-bit BT709 processing-precision selection. Compile
existing numeric denoise/deband/sharpen in that order, followed by bounded numeric
brightness/contrast/saturation/gamma and explicit YUV444/RGB range conversion.
Bind request, profile, filter, tools/provider, metadata, resources and current
original acceptance into native identity. Unsupported LUT/OCIO/automatic balance/
temporal/other precision selectors are refused, never silently ignored.

Observe acceptance only through the exact current native plan, checkpoints,
full candidate/report bytes, complete clocks/audio and metadata/decode gates.
Expose its actual published candidate path/hash/full private report and pending review;
bind the immutable native report only to stable artifact ID/fixed relative path, never an attempt locator;
do not widen old FinalVideoHandoff schemas or label it an approved clean master.
Use existing explicit new-source admission for another journey until a reviewed
versioned derivative-to-finishing owner exists.

## Alternatives considered and rejected

Reusing the excerpt-only silent renderer cannot preserve a complete audiovisual
master. Caller filter strings or a new generic processing engine add uncontrolled
surface and duplicate owners. Replacing the clean source destroys the bypass.
Silently adding a derivative variant to the old closed handoff would imply
unsupported downstream authority. Copying an exit code or declaring acceptance
cannot substitute for current native source/checkpoint/media evidence.

## Consequences and tradeoffs

An actual complete optional processing lane becomes available in source.
FFV1 encodes the processed RGB result losslessly but8-bit conversions/restoration
can change information; output remains a candidate. Native provider execution is
cooperative and bounded, not a hard memory/disk/I-O sandbox. Whole-stage failures
retain private work; no within-stage resume or automatic adoption is claimed.
Native availability, performance, color fidelity and creative quality need actual
host and representative/full media qualification.

## Implementation and evidence links

See [guide](../master-finishing.md), [validation scope](../validation/aniflow-256-full-master-finishing.md)
and the repository-local master-finishing contracts in [the contract index](../contracts/README.md).
Existing local governance and Hygiene policy v1.2.0 remain; no organization
contract registration, absent policy-reference/context file or global adoption is
invented. This proposal has null approval. All executable/native checks are NOT RUN.

## Replacement or exit strategy

Preserve originals and versioned native runs/reports. Broader color/precision,
LUT/OCIO, automatic balance, comparisons/review and downstream accepted variants
must extend explicit owners/contracts with reviewed semantics. No output or
publication authority is retroactively invented for old candidates.

## Follow-up work

#256 retains actual intended-host/profile qualification, representative comparisons,
genuine creative review and unimplemented retained color/LUT/OCIO/temporal scope.
#248/#250 retain managed native checks. #212 and flow #88 retain final verification
and releases. Merging source neither ratifies this proposal nor closes those gates.

## Automatic SDR preparation continuation — December14,2026

The proposed existing full-master boundary also includes explicit bounded
sampled gray-world/look preparation. It reuses current clean-parent admission,
pinned isolated process execution, private local evidence I/O and the ordinary
v2 LUT renderer. Sampling creates no video candidate and changes no default.
A separate explicit ordinary render retains full source/audio/clock acceptance.
The assumed global neutral scene, mild gain limits and unchanged bypass remain
visible. Actual native/color/visual qualification and compatible OCIO/temporal/
other precision work remain unfinished under Flow171 A9. This continuation
does not ratify the proposal or supply an approval.

## Compatible OCIO continuation — December14,2026

A separate explicit preparation can bake a selected self-contained OCIO2.3.2
configuration to a17-cubed unit-SDR CUBE through the existing isolated owner.
Only fixed input/output color spaces and a closed non-file transform subset are
allowed; external assets, context/environment substitution and aliases are
refused. OCIO owns transform semantics; the existing CUBE reader owns finite
unit-range/order/grid admission. A new private receipt-last result can feed
ordinary master-finishing v2. It does not render, alter defaults or approve a look.
Declared source/version and actual binary/configuration bytes do not attest
linked library versions, native fidelity, HDR/other precision or visual quality.
Those remain explicit qualification requirements; proposed approval is unchanged.
