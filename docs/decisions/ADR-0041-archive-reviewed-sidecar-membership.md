---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0041"
title: "Explicit accepted archival and reviewed sidecar bundle membership"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/255"
pull_request: "https://github.com/egohygiene/aniflow/pull/287"
related: ["ADR-0036","ADR-0037","ADR-0038","ADR-0039","ADR-0040"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0041 — Accepted archive and reviewed sidecar membership

## Context

The v1 local media bundle contains a selected current H264 finishing subset.
The operator also needs the exact clean archival master and manually reviewed
SRT exports without replacing originals, exposing private evidence or turning
copy integrity into creative/release approval. Requiring a completed lossy child
solely to locate the lossless parent would add an unrelated dependency.

## Decision

Add explicit v2 request/plan/manifest/status contracts and a selected public
library/CLI archive profile. Preserve all four v1 schema blobs, serialized
types, identity tags and existing command routing. A v2 request can select zero
derivative IDs, but must select the archival master or reviewed SRT. It never
serializes an invalid empty v1 document; a private legacy input is created only
for a nonempty current derivative subset.

Construct an opaque AcceptedParent through the active current coordinator and
existing final-video owner. Bind its declared original, master, complete
handoff and exact parent identity, then recheck freshness. No derivative must
have run; the initialized current coordinator remains required. No caller
locator, persisted label or supplied accepted flag can mint this authority.

Select only the current accepted clean FFV1 master and/or an already attached
reviewed SRT. For SRT, reuse both existing source/indexed recipe status and
manual export owners. Join the recipe completion and actual accepted assembly
to that exact native parent, current separate word/timing reviews, audio/
timeline/recipe binding, export receipt and exact file bytes. Refuse unsupported
complete clock extents; never retime, clip, export or generate review.

Reuse the existing storage owner's nofollow/pinned-copy, private-request,
reserve and synced no-clobber marker helpers. Fixed relative public member names
and closed projections keep locators, native requests/review records and raw
loss detail private. Explicit selected SRT words become public content;
the manifest records only allowlisted review/clock/digest and loss-kind facts.

## Alternatives considered and rejected

A caller master/SRT path and acceptance flags would bypass existing native/
review authority. A nominal v1 nested request with empty IDs would violate its
own contract. Silent v1 widening or partial-directory auto-profile inference
would make legacy failure/identity behavior ambiguous. A general archive,
review store or new media execution engine would duplicate existing owners.

## Consequences and tradeoffs

Master-only and SRT-only packets become possible from an existing initialized
current coordinator, with no lossy child or new native operation. All selected
source/private evidence remains available for current status. Copying preserves
actual metadata scopes and exact bytes; it does not sanitize or prove that
encoded tags, credentials or signal marks are absent.

Review records remain source-bound attestations, not independently verified
reviewer identity or rendering/rights approval. Archival audio goals, full
creative/visual/audio review, complete required project membership, proofs and
publication remain pending. No fonts/models/logos/keys or unselected carriers
are included. Logical bounds and cooperative checks are not allocation/COW
measurement, permanent reservation, OS quota or hard kernel-I/O containment.

## Implementation and evidence links

See [archive guide](../archive-media-bundle.md),
[validation limits](../validation/aniflow-255-archive-reviewed-srt.md) and the
four repository-local v2 contracts under docs/contracts/. They do not register
an organization contract; affected_contracts remains empty.
The existing local governance and Hygiene policy v1.2.0 are followed;
the absent local policy-reference/ecosystem-context files are not invented.
This record remains proposed with null approval. Compiler, tests, schema
engines, native/Mac/operator and release checks are NOT RUN.

## Replacement or exit strategy

Retain old packets, original sources and version-specific readers. Extend
membership, offline verification, metadata sanitation, proof authority,
cleanup/resume, transcoding or publishing only through explicit reviewed
profiles. Current lossless parent and reviewed text owners remain canonical.

## Follow-up work

#255 retains destination goals, broader proof/member needs and the actual pilot.
#251/#253 retain native variant/caption composition. #212 and Flow #88 retain
full host/operator/media/testing/release acceptance. Source merge does not
ratify this proposal or publish media/software.
