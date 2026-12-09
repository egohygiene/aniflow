---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0040"
title: "Explicit branded captions directly from a clean master"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/253"
pull_request: "https://github.com/egohygiene/aniflow/pull/286"
related: ["ADR-0034","ADR-0037","ADR-0039"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0040 — Branded master captions

## Context

Independent creator text and reviewed master captions already have native
owners. Chaining their H264 deliveries would add an unnecessary lossy parent
and would reuse a preview that does not depict the actual combined output.
A finite explicit combined profile needs exact layout, source and genuine
review bindings while preserving old configuration and native identities.

## Decision

Add explicit caption request/operation v3 with creator text and exact combined
font/layout bindings, retaining the existing caption configuration v2.
Use only a current accepted FFV1 master and supplied reviewed SRT. Require
explicit top-left/right creator placement and bounded single-line bottom
captions, with static supported cmap/global metric admission and a gap of at
least 16 pixels. Do not silently relocate the existing bottom-right branding
preset or wrap/crop authored cue text.

Compose the same existing master conversion, creator text and caption program
for preview and the one final H264 encode. Bind the exact combined context and
current accepted preview declaration before delivery. Existing native owners
retain full decode, rational clock/copied AAC, metadata/container and current
technical acceptance; no generated declaration or new acceptance engine is added.

Explicit finite-project v3/coordinator v4 select watermarked_captioned while
retaining independent existing clean/text/share siblings. One combined review
cannot stand in for a different plain-caption preview. The unchanged opaque
accepted handle remains derived from current native owner evidence and exact
mapped output bytes.

## Alternatives considered and rejected

A lossy intermediate would spend quality and obscure the common clean parent.
Two independent preview approvals would not depict overlap in the final image.
Arbitrary filters, automatic layout movement or manufactured review would erase
typed settings and human authority. Widening old schemas or including absent
extension fields would change legacy fingerprints.

## Consequences and tradeoffs

The initial combined profile accepts only explicit top creator placement and
single-line caption cues fitting conservative static allowances. It refuses
unsupported layouts instead of asserting shaping, font licensing or visual
quality. Genuine combined preview review is required; complete-file audio/
visual review and publication remain separate later gates.

New optional fields are omitted for legacy request/operation serialization;
old schemas, contexts, native ports and unaffected sibling identities stay
unchanged. Exact source, both fonts, text/style/layout, tools, preview and
declaration must remain current. Optional clean selection preserves the
predecessor v3 owner and cannot be inferred from a retained archival master.
Caption-share and master soft mux remain outside this profile.

## Implementation and evidence links

See [usage](../branded-master-captions.md) and
[validation scope](../validation/aniflow-253-branded-master-captions.md).
Native functional review is pinned at
f563ac188f425b41e3d9a5bab8566c4a9024b18c; functional coordinator/controls review
is pinned at bc61bb3ef1554539108127b3ffad1ebe316800c7. Eleven new closed schemas
and thirteen authored controls are assembled with explicit execution limits.
Repository-local wire schemas are
not new organization registrations, so affected_contracts remains empty.
This proposed record follows Hygiene policy 1.2.0 anatomy at
a05b14f8b9e2772124f879f818e09a911e996ad8 without claiming fleet adoption.
All executable/schema-engine/native and release checks are NOT RUN.

## Replacement or exit strategy

Use a new explicit profile/version before broadening layout, combining shared
encode review contexts, admitting soft tracks or applying captions to a share
encode. Preserve old requests and exact accepted original/master/native
evidence rather than silently migrating their interpretation or approvals.

## Follow-up work

#253 retains actual font/glyph/readability/player and complete-file reviews.
#255 retains broader packaging; #251/#212 and Flow #88 retain native/operator/
failure/recovery and release qualification. ADR0040 remains proposed with
null approval; implementation or merge does not ratify it.
