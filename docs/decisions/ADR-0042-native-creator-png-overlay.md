---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0042"
title: "Explicit native creator PNG overlay over the clean master"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/252"
pull_request: "https://github.com/egohygiene/aniflow/pull/291"
related: ["ADR-0034","ADR-0036","ADR-0037","ADR-0040"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "implemented"
evidence: ["https://github.com/egohygiene/aniflow/blob/bc81adebe5ddbef03007f1a43b998188066ec22f/docs/validation/aniflow-252-native-logo-overlay.md"]
exceptions: []
approval: null
---

# ADR-0042 — Native creator PNG overlay

## Context

The visible text entry preserves an accepted clean archival master while
creating one branded delivery. A creator also needs a selected local PNG logo
with transparency. Treating image bytes as text, accepting arbitrary filters or
burning into an already lossy delivery would weaken asset identity or introduce
another encode. Exact source clocks, audio and existing acceptance must remain
owned by the native media path.

## Decision

Add a separate creator_watermark::image public API and explicit image CLI
commands. New image request/binding/intent/operation/report v1 contracts bind
the current accepted clean FFV1 parent, exact static RGBA8 PNG, declared sRGB/
straight-alpha interpretation, complete typed placement and pinned processing
configuration. Preserve the text v1 wire, default 4% size and fixed argv behavior.

Use a private concrete text/image selection inside the existing creator owner.
Keep its ordinary native Pipeline v3 lifecycle, process, source observation,
metadata/container, clock/audio, full decode and final-video acceptance.
The image entry performs one complete pinned PNG-to-RGBA decode, retains exact
decoded-byte identity and uses a fixed scale/sRGB-to-BT.709/straight-alpha
program before one final H.264 delivery encode. Original clean media stays
retained; no second clean encode or caller acceptance flag is introduced.

Read-only intent/plan inspect current source/asset structure and identity.
Only native execution can observe decoder/filter support and accepted media.
Explicit color declarations, structural checks and technical output acceptance
remain distinct from measured color truth and genuine full-candidate review.

## Alternatives considered and rejected

A free-form FFmpeg overlay string would expose filter grammar and bypass typed
resource/asset bindings. Reusing the text operation's wire for PNGs would
silently change its contract and historical identity. Rendering from an
uncaptioned lossy delivery adds an avoidable generation. A second pipeline,
provider framework or acceptance database duplicates existing native owners.

## Consequences and tradeoffs

The initial asset profile is deliberately narrow: one static noninterlaced
RGBA8 PNG, at most 16 MiB and 2048 pixels per axis, with a restricted supported
chunk/color vocabulary. Unsupported artwork refuses rather than being silently
converted. Width-relative geometry and safe margins preserve the canvas;
global opacity composes with existing per-pixel alpha.

The Rust default uses 20% width, 2% width-relative margins, bottom-right and
100% global opacity. JSON requests still require the complete style explicitly.
Declared sRGB/straight alpha is not independent color measurement. Complete
native decode and fixed program identity do not establish visual quality or
publication approval. FFmpeg build support remains an actual native gate.

Standalone image output does not add coordinator logo selection, caption/logo
composition, share encoding or previews. Private locators/assets/native reports
stay private; selected final media is the delivery artifact. Storage monitoring
is cooperative rather than an OS quota, permanent reservation or hard I/O limit.

## Implementation and evidence links

See the [operator guide](../creator-image-watermark.md) and
[validation scope](../validation/aniflow-252-native-logo-overlay.md).
Functional source is pinned at
[c3d5f328d0ec5fc439504e22f1c76cdf818697eb](https://github.com/egohygiene/aniflow/commit/c3d5f328d0ec5fc439504e22f1c76cdf818697eb).
These image wire contracts are repository-local and are not registered
organization contracts; affected_contracts therefore remains empty.

This proposed record follows the pinned
[Hygiene policy v1.2.0](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/POLICY.md).
No absent local policy-reference or ecosystem-context file is invented.
Compiler, formatting, tests, schema engines, native/media/Mac/visual checks,
CI and release qualification are NOT RUN. Source implementation or merge is
not human ratification; approval remains null.

## Replacement or exit strategy

Preserve the text family, old accepted runs, original clean media and exact
asset/component pins. Introduce broader formats, color interpretations,
placement, composition or publication authority through explicit reviewed
profiles. Changed PNG/source/style/tools require fresh compatible native
planning and acceptance; do not adopt stale work or reinterpret old evidence.

## Follow-up work

Issue #252 retains real appearance, decoder/filter/platform, storage and
interruption qualification plus later requested image composition. #251/#253/
#254 own their finite coordinator/caption/share profiles. #212 and flow #88
retain complete operator/pilot/release acceptance. No automated visual
approval, authorship claim, signing, upload or publication is added.
