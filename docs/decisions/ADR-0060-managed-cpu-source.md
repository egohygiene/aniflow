---
id: ADR-0060
title: Explicit managed CPU dependencies and frozen source recipes
status: proposed
proposed: 2026-12-12
approved_by: null
approved_at: null
---

# ADR-0060 — Managed CPU source composition

## Context

An explicit native CPU engine is not a managed installation or source recipe.
Vulkan/NCNN parameter roles and automatic fallback cannot represent PyTorch CPU
dependencies without changing processing identity.

## Proposal

Reuse the existing managed archive/member/store/receipt/retention engine with a
separate CPU provider and full-prefix layout. Require pinned local catalog and
package identities or explicit local runtime/checkpoint pins. Preserve omitted
legacy configuration bytes. Lower only explicitly selected CPU work into the
existing fixed extraction/import/upscale/assembly recipe and exact native child
acceptance. Keep Flow responsible for transport and suite selection.

## Limits

No fake assets/digests/NCNN parameters, automatic fallback, package managers,
Python code execution during preparation, copied media/checkpoint engine or
implicit release qualification. Actual ABI/relocation/system-library/offline/
performance/RSS/model/license/quality evidence stays separate. Ordinary plans
are read/hash-only and media execution remains an independent authority.

## Status

Proposed, no approval. Source/controls only; all executable/schema/native/
package/media/install/release validation remains deferred and NOT RUN.

## Explicit local setup continuation

The existing bounded CPU layout/archive observer may write an exact private
catalog packet. Local archive seeding belongs to the managed store and must
reverify bytes before cache admission; ordinary acquisition then runs offline
with no network transport. This preserves immutable package IDs and existing
archive/member/receipt/retention owners. It does not build a Python runtime,
execute code/models, activate or repair a package, approve licensing/ABI or
manufacture a curated public artifact. Proposed status and null approval remain.

## Publisher production continuation

A source-authored offline producer can construct the supplied prefix/model layout
from a locked local relocatable-CPython archive, exact complete wheel closure,
checkpoint and retained license ingredients. Plan is read/hash-only. Its separate
explicit build operation executes the pinned interpreter/pip bootstrap without
network/index resolution; it is trusted publisher code execution, not runtime
preparation or a sandbox. The import-only profile omits generated console scripts/
bytecode and normalizes retained RECORD inventories to remove staging-dependent
metadata. A sorted uncompressed fixed-timestamp ZIP and ordinary draft request
flow back to the existing catalog/archive/store owner.

No curated download row, wheel/source authenticity, redistribution decision,
relocation/ABI/native/offline/quality proof or release is manufactured. Actual
production and all executable controls remain NOT RUN. Proposed/null approval
status remains unchanged.
