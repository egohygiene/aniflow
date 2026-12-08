---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0031"
title: "Expose managed source storage observation through the normal recipe command"
status: "proposed"
date: "2026-12-07"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/249"
pull_request: "https://github.com/egohygiene/aniflow/pull/277"
related: ["ADR-0025","ADR-0027","ADR-0028","ADR-0029","ADR-0030"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0031 — Managed source storage preflight

## Context

The explicit operator owner needs a detailed request. The ordinary managed
source journey already owns defaults, user/project/CLI precedence and dependency
selection. Issue #249 needs those settings to reach source/storage observation
before acquisition or extraction, without a second media or capacity engine.

## Decision

Add an exclusive `video music-video --storage-preflight` mode with a required
prospective output parent. A public managed-experience adapter plans selected
dependencies, pins only an already available FFprobe and delegates to the
existing operator owner. It never prepares/acquires/resolves tools or creates
runtime state. Unsupported selected interpolation/indexed/native-custom profiles
are refused. Legacy plan, processing and resume contracts remain unchanged.

The new path-free result separates effective selection/policy, catalog
declarations, explicit observed role lengths, future copy allowances, separate
cache acquisition costs and the unchanged nested operator evidence. Known
requested output-pixel violations are refused; processing compatibility and
authority remain false. Preflight alone canonicalizes selected tool aliases;
this local hash observation is not publisher authenticity.

## Alternatives considered and rejected

Making the old plan launch probes would change existing effects. Lowering through
normal prepare_source would risk acquisition and require model presence before
inspection. Reconstructing probe or free-space logic would duplicate owners.
Treating all same-device comparisons as whole-run readiness would omit the cache,
native admission and future allocation uncertainty.

## Consequences and tradeoffs

Normal flags become useful before model downloads. The supported profile is
deliberately narrower than arbitrary native configurations. Bounded dependency
selection can precede the separate cooperative observation deadline. Catalog,
encoder/copy/failure and manual native-scale assumptions remain declarations;
free samples are volatile, no full peak/reservation is proven, and no runtime
fingerprint or accepted-checkpoint rule changes.

## Implementation and evidence links

See [operator guide](../managed-source-storage-preflight.md),
[closed result schema](../contracts/managed-source-storage-preflight-v1.schema.json)
and [validation limits](../validation/aniflow-249-managed-source-preflight.md).
This record follows Hygiene policy v1.2.0 at
a05b14f8b9e2772124f879f818e09a911e996ad8. The wire identifier is repository-local,
so affected_contracts is empty. This proposal is unapproved; source inclusion
does not ratify it or establish executed/native acceptance.

## Replacement or exit strategy

Keep the result identifier compatible or introduce an explicit version migration
for broader selected profiles or authoritative resource admission. Retain this
proposal and its evidence if rejected, superseded or deprecated.

## Follow-up work

Issues #249/#250/#212 retain actual source-video/runtime/native qualification,
validated remaining work and enforcement. The final flow #88 sweep owns broader
test/refactor/release acceptance. Review before automatic acquisition,
processing authorization, reservation, cleanup or publication behavior.
