---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0043"
title: "Reviewed caption compositors in bounded direct-master sharing"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/254"
pull_request: "https://github.com/egohygiene/aniflow/pull/292"
related: ["ADR-0035","ADR-0037","ADR-0039","ADR-0040","ADR-0041"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0043 — Reviewed caption sharing

## Context

The current share encoder has exact two-pass/retry/native acceptance but only
an optional creator-text compositor. Master captions already have genuine
source/SRT/font/preview/review owners. Consuming their earlier H264 delivery
would add a lossy generation and would hide the common clean master.

## Decision

Add explicit share request/intent/operation/report/status v2. Bind the current
existing CaptionOperation and genuine preview declaration to the same accepted
clean FFV1 master and exact tools. Require share watermark null when the
caption program carries optional combined creator text. Keep the new cap
exclusive and at most 105000000 bytes.

Use the same existing selected_filter in both passes and every retry, with
bounded owned SRT/font/cue/creator assets and exact before/after observations.
Reuse current process, Pipeline v3, clock/AAC, metadata, decode, size, storage
and checkpoint owners. No generic engine or extra H264 parent is introduced.

Coordinator v5/project v4 select captioned-share or combined-caption-share
through the existing Share owner. Exactly one plain OR combined review family
may include its matching non-share sibling; independent Clean/text/share
selections remain explicit. Preserve all old wire/schema/hash/limit behavior.

## Alternatives considered and rejected

Chaining a lossy captioned output spends quality and obscures source authority.
A caller accepted flag, loose report or synthesized declaration cannot replace
the current genuine preview owner. Different pass filters invalidate two-pass
statistics. Silent font/layout relocation, truncation or audio changes would
erase the authored selection and complete-source requirement.

## Consequences and tradeoffs

Current reviewed captions are required before a caption share can plan. The
combined profile retains explicit top creator placement and single-line cue
limits. Changing source, either font, text/style, tools, renderer, preview or
review invalidates incompatible work. Low-bitrate readability and genuine
complete-file creative decisions remain unqualified.

Requests stay64 KiB. Native v1 operation admission remains 256 KiB; only explicit
v2 admits 2 MiB. The existing finite coordinator plan stays 2 MiB total, retaining
a possibly tighter composed limit. Exact selected input and per-attempt asset
allowances add to existing retained candidate/statistics/report budgets.
All limits are cooperative owner checks, not OS quotas or hard I/O preemption.

## Implementation and evidence links

See [usage](../reviewed-caption-share.md) and
[source qualification scope](../validation/aniflow-254-reviewed-caption-share.md).
Native 14487b1, bridge 8c0278b and assembled df8a0c1 are immutable source review
pins, not executable evidence. Ten closed local schemas and fifteen controls
are authored; old schema files are untouched. Local wire IDs are not new
organization contract registrations, so affected_contracts remains empty.
This proposed record follows Hygiene policy 1.2.0 at
a05b14f8b9e2772124f879f818e09a911e996ad8 without claiming fleet adoption.

## Replacement or exit strategy

Use a new explicit profile before combining image overlays, mixed review
families, soft subtitle tracks or additional unsupported layouts. Keep exact
original/source/native evidence and old request interpretation rather than
silently migrating their current acceptance or approval.

## Follow-up work

#254/#253/#251/#212 retain actual intended-host, failure/recovery, native
clock/audio fidelity, font/readability and genuine final creative review.
Release/platform/publication acceptance remains separate and final Flow #88
stays open. No key use, signing or publication is authorized by this record.
ADR0043 remains proposed with null approval.
