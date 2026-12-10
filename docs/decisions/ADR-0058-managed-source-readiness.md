---
id: ADR-0058
title: Explicit managed source readiness and pinned prerequisite setup
status: proposed
proposed: 2026-12-10
approved_by: null
approved_at: null
---

# ADR-0058 — Explicit managed source readiness

## Context

File identities and PNG estimates do not establish exact tool versions, full
source compatibility, selected GPU support or native working-policy fit.
Moving codec packages cannot satisfy an exact8.0.1 requirement reproducibly.

## Proposal

Reuse the existing native process, source/audio/geometry, component, storage and
admission owners through explicit versioned observations. Keep ordinary plans
and retained status read/hash-only. Materialize only inert pinned source-build
assets; external build, installation and final distribution stay separate.
Maintain exact source/recipe/tool/model/settings identities, bounded effects,
private no-clobber work and typed uncertainty. Never auto-normalize media or
silently switch models/devices/algorithms/caps. Keep the selected GPL codec
build distinct from the Rust license. An evaluated CPU candidate is not an
available native backend.

## Alternatives and constraints

A moving FFmpeg dependency cannot establish the required version. Treating
file presence, synthetic results or estimated compression as qualification
would erase native/review requirements. A duplicate probe/runner or automatic
post-failure fallback would undermine the existing ownership and exact reuse.

## Status and evidence

Proposed, unratified. Flow171 P1–P4 source drafts implement these explicit
boundaries for review. Compiler/tests/schema/native/model/Mac/media/Homebrew
execution and package publication remain NOT RUN. Actual intended-host/video
and final trust/release acceptance retain Flow88 / Aniflow302.

## Managed cache capacity extension

An explicit cache-inclusive resource review composes store-owned logical costs
with the existing filesystem grouping owner. The installer renames partial
archives and completed staging trees rather than charging a second installed
copy. New archive/staging/root-metadata demand is distinct from already-present
occupancy. Separate cache subpaths are observed and cross-device rename demand
is a blocker. This does not acquire, repair, delete, reserve or infer GPU/native
readiness. This extension is proposed, not ratified or executed qualification.

## Source target bypass and native frame check

An observed managed bypass carries no neural pins. Its native policy-only
mode reuses actual indexed/accepted-frame target decisions and refuses an
execute mismatch without fallback. Source observation never replaces native
frame/clock/decoded acceptance. The source Rust tool field becomes optional;
ordinary JSON/default behavior remains unchanged. This remains a proposed,
unexecuted implementation boundary; no policy or native release is ratified.
