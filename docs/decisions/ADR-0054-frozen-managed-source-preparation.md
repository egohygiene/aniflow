---
schema: aether.architecture-document/v1
id: aniflow-adr-0054
title: Frozen managed source preparation
kind: architecture-decision
version: 0.1.0
status: proposed
owners: [egohygiene]
created: 2026-12-10
updated: 2026-12-10
decision: null
approved_by: null
approved_at: null
---

# ADR-0054: Frozen managed source preparation

## Context

Managed source defaults already resolve through public builders into the exact
native recipe. Flow's fixed adapter admits that native recipe, while the CLI's
convenience preparation was coupled to beginning a media run.

## Proposed boundary

Expose preparation over the existing resolver/store/builders. Separate read-only
dependency/source planning, explicitly selected acquisition, immutable private
native-configuration materialization and current readback. Freeze default paths
and exact tool/model/runtime bytes before Flow planning; preserve ordinary
native source/temporal/checkpoint/media authority.

## Rationale and alternatives

Reusing native source recipes avoids another media engine or sibling Rust
dependency. Passing unresolved managed defaults directly into the existing
adapter would weaken its frozen configuration/approval identity. Requiring
users to manually write every resolved dependency pin duplicates existing
managed resolution and obstructs the requested suite workflow.

## Consequences and review triggers

Private preparation records contain paths and remain outside public releases.
Missing or changed dependencies refuse reuse. Failed preparation may retain
verified downloads/configuration retention without granting run acceptance.
No probe, GPU/media success, publisher authentication, human approval or
published-channel claim follows. Revisit when the native recipe or dependency/
cache/default/lifecycle semantics change. Compiler/tests/native qualification
remain NOT RUN; this proposal has no recorded ratification.
