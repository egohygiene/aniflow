---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0039"
title: "Explicit clean delivery through finite native coordination"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/251"
pull_request: "https://github.com/egohygiene/aniflow/pull/285"
related: ["ADR-0036","ADR-0037","ADR-0038"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0039 — Explicit clean-delivery coordination

## Context

The finite planner names a clean role, while executable coordinator v1/v2
support text/share and independent captions only. Retaining an archival master
does not produce a separate unbranded H264 delivery. That delivery must use
current native source and validation owners without forcing a watermark or
another lossy parent. Existing request and child identities must remain usable.

## Decision

Add explicit coordinator request/plan/status v3 and optional typed
clean_delivery configuration, omitted from every legacy serialized request.
Reject field presence even null in v1/v2. Version3 requires an actual clean role,
the existing destination-video configuration with exact project delivery tools,
no upscale and exact accepted master dimensions. Keep independent caption v2
review selection and unaffected text/share owners intact.

Delegate planning, execution, resume and current report observation to the
existing destination-video owner. Keep exact native request/plan/current
FFV1 master, complete clock/copied AAC, scoped metadata/decode and final_video
acceptance as authority. Existing per-binding child state, writer and mapped
no-replace copy supply the unchanged opaque AcceptedVariant for Clean.

## Alternatives considered and rejected

Calling the archival master a new delivery would erase its separate identity.
Encoding an unmarked intermediate through the creator-text owner would invent
an overlay selection. A second media engine or caller accepted flag would
duplicate or invert native authority. Widening old request schemas would alter
legacy fingerprints and interpretation.

## Consequences and tradeoffs

A clean profile change invalidates only its corresponding native child; old
outputs and unchanged sibling bindings remain retained. The initial clean
profile rejects resize, padding and alternate lossy parents. Manual destination
requirements remain supplied declarations, not live policy authentication,
creative approval or posting permission. Native owner source-port/container
declarations retain their previous scope without claiming new qualification.

The typed Rust Request gains an optional field initialized to None by legacy
struct literals. Wire bytes omit that field when None; old schemas stay exact.
Current source/plan/bytes must remain available to reobserve accepted outputs.
Logical storage/reserve and cancellation guards remain cooperative.

## Implementation and evidence links

See [usage](../clean-delivery-coordinator.md) and
[validation limits](../validation/aniflow-251-clean-delivery.md).
The three new schemas are repository-local contracts; affected_contracts
remains empty because no organization contract registration is added.
This proposal follows Hygiene policy 1.2.0 at
a05b14f8b9e2772124f879f818e09a911e996ad8 for its record anatomy.
No repository-wide inheritance or ratification is claimed.
Eight controls are authored; every executable/schema/native check is NOT RUN.

## Replacement or exit strategy

Preserve version-paired requests and retained native acceptance. Use another
explicit version/profile before broadening clean source/geometry, destination
effect or approval semantics. Retain original/master and existing child
fingerprints rather than rewriting history or silently migrating old outputs.

## Follow-up work

#251 retains broader finite combinations and actual native acceptance.
#253 owns combined caption/branding profiles; #255 owns package member breadth.
#212 and Flow#88 retain full operator, native, quality and release evidence.
ADR0039 remains proposed with null approval until genuine disposition.
