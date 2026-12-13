---
id: ADR-0062
title: Admit a foreign MP4 into an explicit retained master
status: proposed
proposed: 2026-12-13
approved_by: null
approved_at: null
---

# ADR-0062 — Imported video finishing

## Context

A user may already have a complete MP4 and want clean delivery, branding, manual
SRT captions or a size-bounded share copy without frame extraction/upscaling.
A raw file is not an existing Aniflow master or evidence of its production history.

## Proposal

Use a distinct fixed source-video-import facade over the existing v3 provider,
native validator, media process, storage and acceptance owners. Read-only intent
pins source bytes and explicit configuration; execution performs native admission.
The finite initial profile is H264 limited BT709 YUV420p8, square/unrotated/
progressive exact zero-origin CFR, even display dimensions 2..8192 and 1..100000
frames, video index0 plus explicit AAC-LC 48k mono/stereo index1 or no audio.
Refuse unknown/HDR/10-bit/VFR/extra-track profiles instead of silently normalizing.

Retain the original. Create FFV1 RGB8 from a fixed explicit conversion; compare
every decoded source frame in that same conversion domain with the decoded new
master, preserve exact video/audio clocks and AAC packets, and verify full decode,
metadata policy and MP4 structure through the shared native media owner.
The conversion is not mathematically lossless relative to source YUV values and
does not recover detail or remove baked captions/marks.

Only current accepted native completion projects the new FFV1 artifact as a clean
archival master. Here clean means no newly added finishing. Imported history,
ownership, rights, source truth, creative approval and proof remain unattested.
Existing finishing-from-export resolves this master and calls the ordinary
coordinator; no duplicate finishing DAG or synthetic upstream run is created.

## Consequences and gates

Workspace and original source/tools must be disjoint. Finite scratch/output/free
space bounds and current source/tool/configuration identities govern run/resume.
Old or changed evidence refuses. Partial native work retains recovery evidence.
No source overwrite, cleanup, model fetch or publishing action is authorized.

Proposed, not accepted; approvals remain null. All authored controls are NOT RUN
under the deferred sweep agreement. Actual codec/conversion identity, audio/clock,
metadata, native host, media/creative, installation and release review remain.
