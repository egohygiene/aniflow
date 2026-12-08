---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0029"
title: "Keep observed filesystem capacity separate from storage admission"
status: "proposed"
date: "2026-12-07"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/250"
pull_request: null
related: ["ADR-0003","ADR-0009","ADR-0027"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence:
  - type: "issue"
    url: "https://github.com/egohygiene/aniflow/issues/250"
    description: "Operator requests actual read-only placement/free-space context before expensive media work; native acceptance remains open."
exceptions: []
approval: null
---

# ADR-0029 — Observed filesystem capacity without admission authority

## Context

Issue #250 requires useful free-space context before extraction or model
presence. ADR-0027 deliberately keeps its pure declared-input arithmetic
separate from actual source, filesystem and checkpoint observations. Path
labels alone cannot establish whether workspace/output allowances compete for
the same capacity.

The existing cache storage owner already defines checked Unix writer-available
bytes. Existing native processing owners retain their own reserve checks,
source/checkpoint compatibility and effects. A new read-only observation
boundary must not turn snapshots into admission or cleanup authority.

## Decision

Add an independent bounded placement observation owner beneath
`storage_preflight::filesystem`. Accept one to eight explicit prospective
directories, inspect the nearest canonical existing directory without creating
state, and retain read-only no-follow directory descriptors while checking
visible ancestry before and after the observation.

Reuse the cache owner's checked `f_bavail × f_frsize` policy through safe
descriptor-bound `fstatvfs`. Group observed roles by Unix `st_dev` within the
call. For aliases, compare one minimum sampled availability against the sum of
fresh logical demand plus the maximum requested remaining-headroom floor.

Keep failed or unsupported placements unknown. Only this owner constructs its
opaque in-memory snapshot; copied reports cannot be adopted as new
observations. Serialized/debug reports omit requested paths and canonical
ancestors. They grant no checkpoint reuse, processing admission, storage
reservation or cleanup authority.

## Alternatives considered and rejected

Role/path strings cannot establish filesystem identity. Summing available bytes
per alias would duplicate capacity. Summing a minimum-headroom reserve per role
would misrepresent one shared floor. Shelling out to platform-specific disk
commands would introduce parsing/execution and duplicate existing Unix
availability semantics. Treating caller declarations or serialized reports as
fresh authenticated observations would fabricate evidence.

## Consequences and tradeoffs

Metadata/query counts are bounded, but kernel or network-filesystem latency
has no hard wall-time guarantee. Descriptor identity and visible-path
rechecks do not provide a global path sandbox or reservation.

`st_dev` identifies an observed logical filesystem, not underlying pools.
Distinct APFS/btrfs/network device identities can share capacity, and quotas,
mount views or concurrent users can invalidate independent-capacity assumptions.
Observed bytes, caller logical allowances and physical allocation stay separate.
Non-Unix capacity remains unsupported rather than inferred.

The local output contracts are
`aniflow.filesystem-storage-observation/v1` and
`aniflow.filesystem-storage-comparison/v1`. No organization contract identifier
is invented; `affected_contracts` is therefore empty. Existing declared-input
schema labels/native flags and runtime cache admission behavior are preserved.

## Implementation and evidence links

[Usage and limits](../filesystem-storage-observation.md) identify the public
owner, private snapshot and explicit gaps.
[The checkpoint record](../validation/aniflow-250-filesystem-observation.md)
separates source inspection from authored/unrun controls.
The locked nix 0.31.3 [safe API](https://github.com/nix-rust/nix/blob/v0.31.3/src/sys/statvfs.rs)
provides descriptor-bound `fstatvfs<Fd: AsFd>`; no new dependency or unsafe
Rust is introduced.

This new record follows
[Hygiene policy v1.2.0](https://github.com/egohygiene/hygiene/blob/a05b14f8b9e2772124f879f818e09a911e996ad8/docs/decisions/POLICY.md).
It does not migrate historical decisions or adopt a repository-wide policy
reference. Status stays proposed and approval null; merge is not ratification.

## Replacement or exit strategy

A separately reviewed observation backend may support additional hosts while
preserving explicit uncertainty and versioned contract compatibility. Keep
this owner non-authoritative; hard admission or new effects require their own
decision review and actual evidence. A human disposition retires or replaces
the proposal without rewriting its original rationale.

## Follow-up work

#249 can compose source observations, declared logical allowances and this
independent filesystem layer. #250 retains native resource/resume/fault and
reserve enforcement, #212 retains aniflow acceptance, and flow #88 remains the
final suite pass. Physical allocation, quotas/shared pools, actual native/Mac
behavior and full-video qualification remain unproven.
