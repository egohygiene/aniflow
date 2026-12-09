---
schema: "egohygiene.architecture-decision/v1"
id: "ADR-0044"
title: "Selected current final-audio and destination bundle goals"
status: "proposed"
date: "2026-12-08"
decision_scope: "repository"
visibility: "public"
owners: ["egohygiene/aniflow"]
issue: "https://github.com/egohygiene/aniflow/issues/255"
pull_request: "https://github.com/egohygiene/aniflow/pull/290"
related: ["ADR-0038","ADR-0041"]
supersedes: []
superseded_by: []
affected_repositories: ["egohygiene/aniflow"]
affected_contracts: []
implementation_status: "in_progress"
evidence: []
exceptions: []
approval: null
---

# ADR-0044 — Selected bundle goals

## Context

Existing bundles retain accepted media and optional final-QC observations but
leave policy/destination goals unevaluated. Existing policy, destination and
posting owners already distinguish exact current subjects, operator-supplied
requirements, numeric observations and genuine publishing review. A bundle
extension should compose them without creating another meter or approval path.

## Decision

Add an explicit v3 request/plan/manifest/status and thin goal-bundle CLI.
Each input wraps a valid v1 variants or v2 archive request, plus unique selected
variant goals. Preserve every old schema blob, input identity and command route.
Each selected base owner's current acceptance/review/QC gates remain required;
a fresh goal receipt never replaces an invalid base receipt.

A separate explicit goal-QC pin observes the current complete native final
subject through existing final_qc. Bind native child, full completion/artifact,
bytes, audio/clock and configuration, normalizing only the mapped locator.
Admit no-window/no-tail metrics or the owner-validated entire ExactPresentedAudio
view. No decoded-tail meter substitutes for missing presented evidence, and no
excerpt or new PCM/media operation is introduced.

Call existing policy_check assess/recheck and destination preflight/recheck
using internally derived exact native inputs. Missing QC stays pending;
silent/measurement/scope gaps stay unavailable; outside goals stay outside.
Public projection retains only safe typed outcomes, measured/unavailable
quantities, bounds, dates and identity/configuration digests. Private purpose/
checker text, native objects and locators remain local.

Reuse existing bounded fresh no-clobber copy and marker helpers. Reobserve
current member and selected goal authority before final commit and on status.
Completion means exact selected media and faithful current observations,
including pending/outside/unavailable, never native/publication readiness.

## Alternatives considered and rejected

Treating any source/master meter as final QC, inventing zero for unavailable
measurements, or using nonpresented decoded AAC tails would change the subject.
Implicitly widening old bundle QC would break existing profile guarantees.
Replacing source gates with new receipts or allowing goal JSON to grant human/
platform approval would invert existing authority. Another audio/normalization/
posting engine would duplicate current domain owners.

## Consequences and tradeoffs

H264-only and archive/sidecar bundles can carry selected per-variant goals with
unchanged source bytes. Whole presented evidence remains useful when complete
decoder PCM has an explicitly retained nonpresented tail. Existing source-plan
QC fields retain their input-owner meaning; the v3 goal list owns comparisons.
Master/SRT goals, metadata sanitation, musical quality and full creative/rights
review remain separate.

Supplied dated destination evidence is not authenticated live platform policy.
Numeric matches do not qualify the meter or approve publishing. Current status
requires original native/QC/manual inputs; unavailable originals do not delete
copies. Logical budget/reserve checks are cooperative, not COW/allocation/OS
quota or hard I/O containment. No generic recovery/cleanup engine is added.

## Implementation and evidence links

See [guide](../bundle-goals.md),
[validation limits](../validation/aniflow-255-selected-final-audio-goals.md) and
the four repository-local v3 contracts. They do not register an organization
contract; affected_contracts remains empty.
Existing local governance and Hygiene policy v1.2.0 remain unchanged.
This proposal has null approval; source inclusion is not ratification.
Compiler, tests, schemas, native/operator/model/CI/release checks are NOT RUN.

## Replacement or exit strategy

Keep old packets/readers and version-specific native ownership. Add broader
subjects, master goals, new measurements, automatic gain/transcode, live policy
or publishing only through explicit reviewed profiles and genuine current
evidence. Preserve original media and historical qualification limits.

## Follow-up work

#255/#212 retain real final-file goal/metadata/pilot/creative acceptance.
Existing posting declarations remain mandatory for that separate owner.
Flow #88 retains deep tests, native host/recovery and release qualification.
