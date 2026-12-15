---
schema: egohygiene.architecture-decision/v1
id: ADR-0065
title: Bounded short-video watermark composition and decode-only evidence
status: proposed
date: 2026-12-14
decision_scope: repository
visibility: public
owners: [egohygiene/aniflow]
issue: https://github.com/egohygiene/flow/issues/171
related: [ADR-0063, ADR-0064]
supersedes: []
superseded_by: []
implementation_status: in_progress
approval: null
---
# ADR-0065: Bounded short-video watermark composition

Compose ADR0063's exact licensed unkeyed frame algorithm over an already
accepted complete short clean FFV1 RGB8 BT709 clip through the existing
media/process/PNG/storage/retained-artifact owners. Keep exact original source
and copied AAC, separate marked FFV1 and H.264 candidates, fixed serial batches
and finite source/frame/work/capture/time/memory policies.

Use a shared reviewed algorithm initialization with a separate decode-only
helper. Compare actual decoded control/marked-PNG/FFV1/H.264 pixels, exact
native frame hashes, one-bit-wrong-token control and unmarked pixel metrics.
Never re-embed final frames and mislabel the new signal as final detection.
Keep existing real JPEG/crop/resize frame-lab controls; record detection
failure honestly. Full original timing/audio and final media checks remain
owned by the established assembly/destination validators.

The private receipt binds the exact retained work tree. Status reads retained
evidence only and grants no fresh inference, robustness, perceptual, identity,
native/platform or publishing authority. Whole-job deadline admission is
cooperative between composite phases, not a hard process-wide RSS/wall claim.
No production watermark, general graph/decoder/runner, automatic excerpt,
model installer or public token distribution is added.

This proposal is unratified. Source inclusion and authored controls are not
actual native evidence or a product/release qualification.
