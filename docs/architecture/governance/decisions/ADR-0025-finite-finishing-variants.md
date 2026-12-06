---
schema: aether.architecture-decision/v1
id: aniflow-adr-0025
title: Plan finite explicit finishing variants from one accepted clean master
kind: architecture-decision
status: proposed
owners: [egohygiene]
scope: [aniflow]
governed_by: [architecture-decisions]
supersedes: []
superseded_by: []
related: [aniflow-architecture, aniflow-adr-0012, aniflow-adr-0014, aniflow-adr-0017]
---

# ADR-0025 — Finite finishing variants

## Context

#251 needs explicit clean, branded, captioned and share output selections that
reuse an accepted master. Existing native owners provide accepted assembly,
captions, metadata and selected destination work. Typed branding and two-pass
share-budget execution remain #252/#254 work. A general graph scheduler or
second acceptance database would duplicate those owners.

## Proposal

Put a closed, bounded read-only planning module beneath the existing finishing
recipe. Require current original-source and clean archival-master identities;
keep derivative mappings outside that accepted workspace. Emit only explicitly
listed roles, with stable IDs, required/optional flags, safe distinct paths,
existing delivery/caption/audio intent and selected manual destinations.

Keep the whole-project inventory digest, per-variant media binding and
output/review mapping separate. Compatible encode groups omit output identity
and final metadata remux, allowing future native owners to avoid repeated
lossy encodes. Every share pass binds the same selected filter-chain identity.
A source/master/checkpoint change invalidates descendants; optional finishing
changes affect only variants that select those settings.

The fixed ordered preview reports omitted steps, owner prerequisites and review
points. Opaque future-owner configuration digests remain explicitly unadmitted.
No output, acceptance, measured resource admission, human decision or compatible
checkpoint reuse follows from a plan. Existing native owners retain process,
cancellation/resume, validation and final-byte authority. flow retains cross-tool
selection and orchestration; no sibling dependency is introduced.

## Consequences and review triggers

The first version exposes plan-only library/CLI delivery. Native per-variant
composition, required-failure aggregation, persistent state, selective accepted
reuse and existing-exported-video admission remain explicit follow-ups.
Peak scratch/candidate/retry space stays unknown until native owners provide
their resource plans. Existing #64/consumer/native qualification and the known
alignment cancellation failure remain open.

Review this proposal before execution APIs, new roles, alternate audio
policies, credentials/marks, mutable plans, arbitrary dependencies, shared
physical encodes or automatic approval are introduced. Source inclusion is not
ADR ratification, media qualification, operator authorization or publication.
