---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0047"
title: "Explicit pinned PNG finishing coordination"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/251"
pull_request: "https://github.com/egohygiene/aniflow/pull/294"
related: ["ADR-0036","ADR-0039","ADR-0042","ADR-0043","ADR-0044"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "implemented"
evidence: ["https://github.com/egohygiene/aniflow/blob/abdfb2ec75b652c81453bbba50cd6084f3b117ea/docs/validation/aniflow-251-png-finishing-coordinator.md"]
exceptions: []
approval: null
---

# ADR-0047 — Pinned PNG finishing coordination

## Context

A standalone pinned PNG creator owner now retains exact current clean-master,
image/color/alpha/tool and native acceptance. Finite finishing still dispatches
visible branding through text. Operators need the image owner in ordinary
run/resume/status and selected-member bundles without a new renderer or a lossy
intermediate. Existing Watermarked is a generic branding role; bundle member
contracts do not promise text/font-only semantics.

## Decision

Add explicit project v5/coordinator v6 with typed creator_image and the existing
generic Watermarked role. New CreatorImage owner requests delegate to the
existing image/native lifecycle through an exact fixed-child bridge. Preserve
native plan/current report/final-video authority, generation/revision, locks,
current-source checks and no-replace mapped exports. Protect the PNG alongside
source/tools/output/state. Keep originals retained.

Require exact image-configuration digest and matching project tools. New raw
project records require explicit nullable captions/share keys and object/string
shapes. Legacy v1-v5 omit and reject creator_image, even explicit null.
Version6 permits independent Watermarked/Clean/CleanShare only; typed image
share/caption compositors are absent and therefore refuse.

Existing opaque AcceptedVariant and generic bundle Member/Acceptance bindings
supply current image derivatives to bundle v1/v2/v3 without new roles, widened
old schemas, fake legacy embedding or a separate bundle engine.

## Alternatives considered and rejected

A new global ImageWatermarked role would duplicate the generic role and force
new bundle contracts without a semantic consumer need. Interpreting image
settings in old coordinator versions changes their wire and native identity.
An arbitrary filter/graph or separate renderer bypasses existing media owners.
Rendering from an intermediate branded H264 adds an avoidable lossy generation.

## Consequences and tradeoffs

The new profile is deliberately narrow. It retains the standalone static PNG,
explicit sRGB/straight-alpha, source clock/AAC/metadata/decode and actual filter
support limits. Optional clean/share children remain independent; PNG changes
do not change their owner bytes. New source/configuration cannot replace mapped
outputs or acquire stale native acceptance.

The declared project is read-only and never marks media ready. Actual native
completion, verified mapped copies, final creative/audio/visual review and
publication remain separate. Existing 2 MiB finite-plan limits and cooperative
storage/reserve/cancellation limits remain; these are not OS quotas or hard I/O
preemption. Generic bundle integrity is not authorship or creative approval.

## Implementation and evidence links

See the [operator guide](../png-finishing-coordinator.md) and
[validation scope](../validation/aniflow-251-png-finishing-coordinator.md).
The source/contracts/control pin is
[5b21c9edfb86eeb10a10ceef94109d285a0da516](https://github.com/egohygiene/aniflow/commit/5b21c9edfb86eeb10a10ceef94109d285a0da516).
Ten controls and five contracts are authored; all executable qualification is
NOT RUN. Static source/reference checks do not qualify a native backend.

This proposed record follows
[Hygiene policy v1.2.0](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/POLICY.md).
These wire profiles are repository-local and are not registered organization
contracts, so affected_contracts stays empty. Source implementation does not
ratify this proposal; approval remains null.

## Replacement or exit strategy

Retain every prior request/plan/status schema, owner identity and accepted
historical run. Add broader image composition only through explicit native
owners and reviewed versions. A changed PNG/profile/source uses fresh compatible
child/mapping identity; never reinterpret old accepted bytes or overwrite media.

## Follow-up work

Qualify real PNG/native execution, exact child reuse, mapped-copy recovery,
interruption/storage behavior and existing bundle consumption. #251/#252/#212
and Flow#88 retain complete operator/creative/native/release goals. Image-share,
caption/image combination and preview composition need explicit owners before
they are supported. Historical failure receipts and uncertain causes remain.
