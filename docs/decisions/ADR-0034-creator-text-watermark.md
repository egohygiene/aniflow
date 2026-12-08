---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0034"
title: "Visible creator text over an accepted clean master"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/252"
pull_request: "https://github.com/egohygiene/aniflow/pull/280"
related: ["ADR-0026","ADR-0033"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: [{"type":"pull_request","url":"https://github.com/egohygiene/aniflow/pull/280","description":"Native text-watermark source checkpoint with authored controls; no executable qualification or full issue closure."}]
exceptions: []
approval: null
---

# ADR-0034 — Visible creator text

## Context

A creator needs a separate visibly branded delivery while retaining a clean
accepted master. Loose filter strings, host font discovery or a new rendering
engine would weaken current source, reproducibility, resource and acceptance
boundaries. Visible labeling and creative approval also need distinct authority.

## Decision

Add one fixed text-watermark capability over a current accepted clean archival
FFV1 RGB/BT.709 parent, with supported exact clock/geometry and optional exact
48 kHz mono/stereo AAC-LC copy. Preserve the clean parent and produce one
separate H.264 CRF18/medium faststart delivery under an explicit metadata policy.

Bind explicit single-line UTF-8 text, a pinned bounded static font, typed corner/
size/margin/color/opacity/box/outline settings and output geometry into a frozen
text/filter identity. Selected cmap4/12 mappings and global font metrics support
bounded planning; they do not authorize shaping or visual approval. Fixed
private filenames and literal text files with expansion=none keep caller
content and font paths outside filter grammar. The binding can be reused by
the share owner across both encoding passes.

Expose intent/recheck, native plan/run/resume and accepted observation/
completion through the existing Pipeline v3 provider and native media owners,
plus a thin explicit console adapter. Current source, font, components,
configuration, clock/audio, metadata/container, decode and retained layered
acceptance remain the reuse and completion authority. Private native work
retention and actual-filesystem storage admission use existing resource owners.

## Alternatives considered and rejected

Adopting arbitrary MP4s or recursively watermarked parents would obscure the
clean accepted origin. Creating another clean encode would expand the selected
output scope. A new renderer or caller-authored filter grammar would duplicate
native owners and weaken reproducibility. Font discovery would make intent
depend on unpinned host state. Treating cmap or a successful encode as creative
approval would collapse separate decisions.

## Consequences and tradeoffs

The initial native source/output profiles are deliberately finite; image
overlays, contact sheets, alternate output profiles and full variant coordination
remain separate. Native FFmpeg must provide drawtext; intent and plan do not
probe it. Asset/metric checks cannot establish actual appearance or every
language/shaping behavior. Font byte identity does not grant redistribution
rights. Attempt resource checks are cooperative, not OS quotas or a global
retention ceiling.

Visible text, successful media acceptance and a retained clean parent do not
establish authorship, cryptographic provenance, Identity adoption, publication
authority or native/release qualification. Creative review remains awaiting
and publication authority none. Existing private working reports retain
paths/text/font facts and are not public brand-kit artifacts.

## Implementation and evidence links

See [operator guide](../creator-text-watermark.md) and
[validation scope](../validation/aniflow-252-creator-text-watermark.md).
Repository-local request/intent/operation/report and text-binding schemas do
not register new organization contracts; affected_contracts remains empty.
Compiler, tests, schema engines, native/operator/visual and release checks are
NOT RUN in this checkpoint. The canonical proposal follows the current Hygiene
format; proposed status and null approval are preserved. Source merge does not
ratify this decision.

## Replacement or exit strategy

Keep the versioned intent/filter binding and existing clean parent. Introduce an
explicit migration or separately reviewed capability before changing renderer,
asset semantics, parent adoption, geometry, audio transformation or approval
authority. Preserve historical requests and retained acceptance evidence.

## Follow-up work

Finish any explicitly remaining #252 image/preview/variant work and intended
native/operator/visual qualification. #251/#254/#212 and flow #88 retain separate
coordination, under-cap share, integration and release acceptance.
