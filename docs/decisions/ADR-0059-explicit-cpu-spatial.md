---
id: ADR-0059
title: Explicit pinned CPU spatial processing through existing native owners
status: proposed
proposed: 2026-12-12
approved_by: null
approved_at: null
---

# ADR-0059 — Explicit CPU spatial profile

## Context

The managed Vulkan backend is not a CPU implementation. Backend fallback would
change model/algorithm/reuse identity after failure. A useful CPU option needs
explicit model/runtime bindings, complete-frame checks, finite native recovery
and honest host/quality limits.

## Proposal

Use current immutable Pipeline v3 fixed chunk/collect acceptance, process
supervision, source/index admission, PNG decode, storage guards and assembly.
Wrap the pinned official Real-ESRGAN0.3.0 helper with explicit CPU/FP32 native
2x/4x RRDB selection, caller-pinned complete CPython prefix, local licensed
checkpoint and weights-only loading. Translate swallowed upstream model tile
errors into fatal chunk failures. No automatic fallback or acquisition is added.

A CPU-specific spatial index retains the original clock, ordinals and geometry.
Native CLI/library plus existing assembly are the bounded first surface.
Managed/Flow selection, frozen provisioning and CPU-to-RIFE remain follow-through.

## Constraints and alternatives

An ordinary venv can import an unpinned external base; require the selected
sealed nonsymlink prefix and verify actual interpreter prefixes. Reimplementing
inference/tiling/checkpoint recovery duplicates owners and hides upstream
behavior. Source identity cannot qualify ABI, dependency licensing, system
libraries, performance, RSS, offline behavior or quality. No OS sandbox/quota is
claimed.

## Status and evidence

Proposed and unratified. Implementation, refusal controls and contracts are
authored only. All compiler/build/test/fmt/lint/schema/native/model/GPU/host/Mac/
Homebrew/CI/install/tag/release execution remains NOT RUN. Flow171 P3/A9 and
Flow88/Aniflow302 retain integration, intended-host review, final audit and
coordinated distribution.
