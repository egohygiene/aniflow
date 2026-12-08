---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0038"
title: "Local selected-member media bundle integrity"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/255"
pull_request: "https://github.com/egohygiene/aniflow/pull/284"
related: ["ADR-0036","ADR-0037"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0038 — Selected media bundle integrity

## Context

An operator needs an inspectable local collection of selected accepted finishing
variants without distributing native/private requests or conflating copied-byte
integrity with destination, human review or posting approval. Existing posting
packets target one destination/file and require their own genuine declaration.
They must not be silently broadened or bypassed for a multi-member integrity
checkpoint.

## Decision

Add one public library owner and thin console adapter that select 1..16 variant
IDs from a current coordinator run. Only its opaque, freshly reobserved native
accepted view supplies media authority. Bundle input contains no caller media
locator, accepted boolean or substitute hash. The accepted native binding
transitively identifies exact source/configuration/provider/plan; common parent
binding and current mapped-copy identity remain required.

Copy the current accepted H.264 subset into a new disjoint bounded private
staging root using existing nofollow/create-new, pinned copy, synchronization,
storage-admission and live reserve owners. Keep private request/QC pointers under
private/ and approved media/projection under public/. Publish a fully synced
public manifest last with no-clobber atomic completion semantics. Recheck exact
private/public membership, canonical manifest bytes, current producer/QC
authority and copied hashes on observation. Missing marker is incomplete;
failure retains staged media/requests rather than adopting or deleting them.

Reuse optional existing pinned complete-final-file audio-QC observations only
when the current native child completion, entire accepted artifact and complete
audio policy/profile match. Normalize only the coordinator's copied locator.
Retain measured-or-unavailable values without running meters or inferring goal
matches. Retained native media validation, copied-byte integrity, destination
goals, genuine creative/audio/visual reviews and publication authority remain
distinct. Integrity is limited to the selected subset, not every project-required
output, and never makes publication_ready true.

## Alternatives considered and rejected

Caller artifact paths or serialized Complete states would invert native
acceptance authority. A general archive engine, new DAG or new acceptance/QC
database would duplicate existing owners. Copying private native reports or
flattening requests would disclose unrelated local context. Running measurement
or forging review declarations to make a packet appear ready would collapse
separate gates. Changing the existing single-file posting owner would weaken
its supplied-review boundary.

## Consequences and tradeoffs

The initial packet excludes the clean archival parent, sidecars, fonts/models/
logos/certificates and arbitrary media; the original accepted clean master stays
retained at its source. Full project membership, destination loudness/true-peak
goals, creative approvals and optional proof/signature/timestamp adoption remain
separate. Public URLs are supplied references, not fetched or verified claims.

Current status depends on original producer/QC evidence. Missing originals do
not delete copied bytes but prevent current readiness assertions. Partial
packets are preserved for inspection and require a fresh root rather than
automatic adoption/resume. Owned incomplete temporary marker data may be removed;
media/request retention is separate. A cancellation observed after marker commit
can leave a valid committed integrity packet.

Logical byte allowances and cooperative reserve/cancellation checks are not
allocated-block measurement, COW guarantees, hard kernel-I/O preemption or OS
quotas. Public bundle hashes are integrity references, not authenticated identity,
authorship proof, creative review or posting permission.

## Implementation and evidence links

See [operator guide](../media-bundle.md) and
[validation scope](../validation/aniflow-255-selected-media-bundle.md).
The four request/plan/manifest/status schemas are repository-local contracts;
affected_contracts remains empty because no organization registration is added.
This proposal uses Hygiene policy v1.2.0 at
ff4abbb19da40e73aeb0a83a9b0b904ef6faabed and the existing local decision indexes.
It remains proposed with null approval. Compiler, tests, schema engines, native,
operator and release checks are NOT RUN. Source merge does not ratify a decision.

## Replacement or exit strategy

Preserve versioned public manifest and private input boundaries. Add explicit
reviewed migration or separately selected owner extensions before portable
offline verification, archival/sidecar membership, new proof authority,
automatic cleanup/adoption, measurement, goal evaluation or publishing actions.
Retain prior packets and historical native acceptance.

## Follow-up work

#255 retains full destination/QC/review/pilot acceptance and any additional
artifact classes. #251/#253 own current variant/caption composition; #212 and
Flow #88 retain integration and release qualification. Account posting, URLs,
keys, software releases and uploads require their separate authorized workflow.
