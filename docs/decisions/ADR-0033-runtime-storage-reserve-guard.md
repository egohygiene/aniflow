---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0033"
title: "Monitor existing processing reserves without changing serialized identities"
status: "proposed"
date: "2026-12-07"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/250"
pull_request: "https://github.com/egohygiene/aniflow/pull/279"
related: ["ADR-0027","ADR-0029","ADR-0030"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0033 - Runtime storage reserve guard

## Context

Initial and per-stage/frame/chunk storage checks cannot observe a reserve drop
during a long FFmpeg/Upscayl operation or file copy. Replacing the process,
filesystem, checkpoint or configuration owners would expand authority and
invalidate otherwise compatible plans.

## Decision

Compose an ephemeral descriptor-bound Unix reserve guard with the existing
process loop and selected bounded copy paths. Reuse the existing
minimum_free_bytes without new serialized fields. Keep legacy entry points
uncontrolled and add explicitly guarded variants with nonserialized typed
failures. Process stop/wait scope stays exactly with the existing owner.
Native wrappers force boundary samples and poll at a fixed 100 ms cadence.

Copies sample the actual opened destination filesystem and charge the next
bounded write. Internal work directories preserve stable ancestor aliases while
refusing drift. Retain native attempts under the existing provider-work sibling
scope and retain partial collection views by a best-effort same-filesystem move,
without allocating another full copy. Complete collection views remain
disposable; accepted native inputs retain their authority and bytes.

## Alternatives considered and rejected

A serialized polling policy changes compatibility for an implementation detail.
Changing legacy audio diagnostic contracts to represent storage errors spreads
policy across unrelated owners. New process loops, cleanup/adoption, silent
reserve floors, source-volume guesses and cross-filesystem retention copies
duplicate owners or hide allocation/acceptance consequences.

## Consequences and tradeoffs

This is cooperative best-effort monitoring, not reservation or native proof.
Blocked kernel I/O and concurrent allocation are not preempted or prevented.
The inherited policy stops only its direct selected child. Keep retained work
bounded per attempt and expose the lack of a lifetime retry quota.

Retaining successful native extraction work raises the runtime and declared
extraction allowance to three PNG copies. Serialized settings, defaults and
fingerprint bytes remain unchanged; tighter honest admission may require a
larger explicit working ceiling. Recovery's already imported originals and
existing three-copy upscale output budget remain unchanged.

## Implementation and evidence links

See [runtime scope and commands](../runtime-storage-guard.md).
Private Rust-only guard/result types introduce no organization contract; affected
contracts is empty. This record follows Hygiene policy v1.2.0 at
a05b14f8b9e2772124f879f818e09a911e996ad8. Current compile, tests, formatting,
schema, native/Mac/GPU and physical filesystem checks are NOT RUN. Remote source
inspection and exact blob readback are limited evidence.

## Replacement or exit strategy

Keep the additive entry points and historical serialized identities if this
proposal is rejected. A future reservation backend or changed public policy
needs explicit review and migration rather than silently granting stronger
allocation, retry, cleanup or acceptance guarantees.

## Follow-up work

Issues #250/#212 and flow #88 retain native fault, physical allocation,
checkpoint/resume and full-video qualification. The proposal remains unapproved
with null approval; source implementation or merge does not ratify it.
