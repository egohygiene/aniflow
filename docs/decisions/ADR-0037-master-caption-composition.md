---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0037"
title: "Explicit reviewed captions directly from the clean archival master"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/253"
pull_request: "https://github.com/egohygiene/aniflow/pull/283"
related: ["ADR-0026","ADR-0034","ADR-0035","ADR-0036"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0037 — Direct-master reviewed caption composition

## Context

The existing caption v1 owner accepts a selected H.264 destination copy.
A finite publishing workflow also needs a captioned sibling of the accepted
clean FFV1 archival master. Converting that master to uncaptioned H.264 first
would add another lossy generation. Supplied lyrics, actual preview bytes and
their separate review must remain authoritative.

## Decision

Add an explicit caption request/configuration/operation v2 profile for direct
clean-master burn-in through the existing caption/native runtime. Preserve
exact CFR clocks, original AAC packets or silence, explicit range/color and
metadata policy, complete decode and standard current native acceptance.
Keep the original/master unchanged and create one independent captioned
H.264 derivative.

An explicitly versioned finite-project/coordinator v2 selects only the new
independent captioned role and a genuine supplied current preview/declaration.
The existing opaque accepted-selection boundary derives its output from
current native evidence, exact configuration/input/output identities and
verified mapped copies.

## Alternatives considered and rejected

Adopting an arbitrary MP4 or pretending an FFV1 master is a v1 H.264 source
would bypass the source contract. Generating an uncaptioned lossy intermediate
would repeat encoding. Another font/process/media engine duplicates owners.
Automatic transcription or manufactured preview approval would change the
manual supplied-SRT workflow and its review authority.

## Consequences and tradeoffs

Legacy caption v1 and its soft-mux profile retain their wire/schema identities.
New v2 wrappers and version-paired containers expose the additional metadata
acceptance without silently upgrading older reports. Caption-review is absent
from non-caption coordinator v1 serialization. Legacy project and finishing
containers explicitly refuse configuration v2.

Initial support is direct-master burn-in. Master soft mux, branded-captioned
and caption-share combinations remain unavailable. Pinned font-header admission
is not glyph, shaping, license or player qualification. Selected-frame review
authorizes candidate generation; complete-file creative review remains
separate. Native resource monitoring and retained work remain cooperative,
without lifetime quotas or hard-crash recovery guarantees.

## Implementation and evidence links

See [operator guide](../master-caption-composition.md) and
[qualification record](../validation/aniflow-253-master-caption-composition.md).
The new schemas are repository-owned local wire contracts, not registered
organization contracts; affected_contracts therefore remains empty.
Compiler, tests, schema/continuity engines and native/media/Mac checks are
NOT RUN. Source integration does not qualify the profile or accept this ADR.
The pinned [Hygiene policy](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/POLICY.md)
owns lifecycle and human disposition.

## Replacement or exit strategy

Keep v1 identities and retained checkpoints stable. Broader fused branding,
sharing or subtitle-player profiles require their own explicit bounded
compatibility/acceptance extension. Changed source, SRT, font, style, renderer,
tools or preview declaration must not adopt stale accepted work.

## Follow-up work

Issue #253 retains real glyph/readability/player, clock/audio/color/metadata,
stop/resume and native platform qualification. Issue #251 retains broader
combinations; #255 owns accepted media packaging. Parent #212 and final
flow #88 retain complete pilot/suite acceptance. Actual human review,
publication, release and ADR disposition remain separate.
