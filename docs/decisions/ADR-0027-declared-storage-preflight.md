---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0027"
title: "Keep declared pre-extraction storage planning outside execution authority"
status: "proposed"
date: "2026-12-07"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/250"
pull_request: "https://github.com/egohygiene/aniflow/pull/273"
related: ["ADR-0003","ADR-0004","ADR-0009"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence:
  - type: "pull_request"
    url: "https://github.com/egohygiene/aniflow/pull/273"
    description: "Bounded declared-input source checkpoint; no executable qualification or full issue acceptance."
  - type: "commit"
    url: "https://github.com/egohygiene/aniflow/commit/40f22df1acfa3ade06afef5224fb3f78e92e07a1"
    description: "Functional source snapshot before the current decision/handoff correction."
exceptions: []
approval: null
---

# ADR-0027 — Declared pre-extraction storage planning

## Context

Issue #250's December 5 operator request needs useful planning before PNG
extraction and when Upscayl/model files are unavailable. The existing indexed
resource observer requires a complete PNG index and pinned components, making
that observer too late for this particular planning question. Existing source,
recovery and assembly owners retain hard admission and acceptance.

## Decision

Add one pure typed library calculation and a console-only bounded JSON adapter.
They accept declared geometry, rational count/clock, native/requested scales,
partition, finite role allowances and filesystem placement. They do not
observe media, measure storage, acquire tools, write run state or grant
processing/reuse authority.

The primary fresh allowance/free comparison grants no credit to untrusted
caller claims. A separately labelled conditional scenario can explain claimed
existing frames; existing owners must reconstruct accepted compatibility
before any actual reuse. Already allocated lengths stay separate from new
demand. Logical-byte summation, PNG assumptions, native-image lower bounds and
supplied free space are not measured allocation or guarantees of completion.

## Alternatives considered and rejected

Constructing a pretend full recovery configuration or frame index would
fabricate prerequisites or evidence. Adding another FFmpeg/extraction/storage
execution engine would duplicate current owners. Treating caller assertions
as validated resume credit would reduce free-space requirements without
acceptance evidence. None belongs in this proposal.

## Consequences and tradeoffs

A useful model-free arithmetic report can be authored now, while actual
source-video inspection, filesystem identity/free observation, compatible
checkpoint credit and low-space enforcement remain #249/#250 integration work.
PNG compression, physical allocation, driver/tensor/RSS requirements and
repeated failure retention retain explicit uncertainty.

The repository-local wire identifiers are
`aniflow.upscayl-storage-preflight-request/v1` and
`aniflow.upscayl-storage-preflight-report/v1`. They do not register new
organization contract identifiers; `affected_contracts` is therefore empty.

## Implementation and evidence links

[PR #273](https://github.com/egohygiene/aniflow/pull/273) contains the scoped
source and authored controls. [Operator scope](../upscayl-storage-preflight.md)
and [validation limits](../validation/aniflow-250-declared-storage-preflight.md)
distinguish source inspection from unrun compiler/schema/native checks.

This new record follows the front matter and required sections in
[Hygiene policy v1.2.0](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/POLICY.md).
It does not adopt a repository-wide policy reference or migrate legacy
decisions. Status remains proposed, approval is null and merge is not human
lifecycle acceptance.

## Replacement or exit strategy

Keep this report non-authoritative until a separately reviewed integration
supplies actual owner observations. A replacement preserves the versioned wire
contract or provides an explicit migration. Retain this record and all prior
evidence if a human later rejects, deprecates or supersedes the proposal.

## Follow-up work

Review before estimates become admission authority, automatic calibration or
cleanup, or before observed host/model evidence and new execution effects
are introduced. #249/#250 retain source-entry, reserve and native qualification.
[flow #88](https://github.com/egohygiene/flow/issues/88) remains the final pass.
