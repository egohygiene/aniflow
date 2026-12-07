# #251 source integration and contract identity repair — December 7, 2026

## Exact integration inputs

- Main: `3e0311b1e1982895fa5049eddf41da836beefed9`, tree
  `9993fcacbf49e78ac8cb5a2b8749eed293fab967`, after #271.
- Original #268 head: `f181b84271cfcb39dbd521dc14c1714fbe5e0b49`.
- Original common base: `c6ec54f2c9028886b0440b4ab91b61e57ccd3ada`.
- The integration commit has current main as its first parent and the original
  #268 head as its additional parent. The original branch is not rewritten.

All seventeen original #268 semantic changes are retained except its colliding
unmerged decision file. The five changed Rust files, their authored controls,
CLI command identity and existing command-schema registration are identical to
the original #268 head. Current-main files outside the explicit integration
diff are preserved, including all nine #271 paths and current CONTINUITY.md.

The integration is a source checkpoint. It does not close #251, infer execution
from ancestry, or promote any support, acceptance, release or publication state.

## Decision identity and retained authority

The original unmerged proposal used
`docs/architecture/governance/decisions/ADR-0025-finite-finishing-variants.md`
with legacy key `aniflow-adr-0025`. Main already owns ADR-0025 for managed
selected toolchains. That existing file, rationale and proposed disposition are
unchanged.

The finishing proposal now uses unused
[`ADR-0026`](../decisions/ADR-0026-finite-finishing-variants.md), current
`egohygiene.architecture-decision/v1` front matter, seven required sections,
its original December 6 date, `status: proposed` and `approval: null`.
Current references are updated. The original dated
[checkpoint receipt](aniflow-251-variant-plan-checkpoint.md) is unchanged and
retains the identifier and tracker state it observed. The original #268 source
is still available through its immutable commit and retained ancestry.

The new canonical index links the existing historical collection; this change
does not migrate that collection, ratify any proposal, introduce a repository
policy-reference, or claim historical ADR conformance. It also restores the
current historical index's missing link to main's managed-toolchain ADR-0025.

## Closed finishing schema dependency scope

The two new variant contracts used relative `$id` values containing an extra
path segment while using sibling and parent-relative `$ref` values.
A conforming resolver uses the declared resource identity as its base; these
identifiers therefore point references away from the intended checked-in files.

Seven root identifiers are corrected to their absolute canonical schema
locations, with every other JSON field and wire `schema` constant preserved:

- finishing-variants-request-v1.schema.json
- finishing-variants-plan-v1.schema.json
- finishing-request-v1.schema.json
- final-video-handoff-v1.schema.json
- delivery-metadata-summary-v1.schema.json
- delivery-metadata-policy-v1.schema.json
- caption-configuration-v1.schema.json

The actual selected reference closure contains eleven files. The existing
music-video-intent, temporal-inspection, pipeline-run-outcome and video-assembly
provider resources already use canonical absolute identifiers and are unchanged.
No unrelated schema migration is included. The identifiers name resources;
the GitHub HTML locations are not claimed as downloadable JSON endpoints.

`tests/finishing_variants_schema.py` authors six offline regressions using
`jsonschema` and `referencing`: canonical identities/schema syntax, nested
caption/metadata request validation, nested master/audio/metadata plan
validation, rejected nested request and plan values, and refusal of unregistered
resources. All eleven resources are registered from explicit local files;
network retrieval is always refused. Fixtures are synthetic shape data,
not Rust planner output, native media evidence or actual source acceptance.

On an executor with those packages already installed, the intended command is:

```sh
python3 -B tests/finishing_variants_schema.py
```

## Review evidence and limits

Connector-side JSON parsing, root-ID-only structural equality, declared
canonical identities, 36 selected reference edges and their target JSON
Pointers were inspected. The eleven-resource selected closure has no nested
`$id`. This is deterministic source/reference inspection, not a JSON Schema
engine run or cross-engine conformance proof.

Original #268 library, CLI/parser, command envelope and schema-source wiring
were inspected against their existing owners. No Rust implementation is changed
by this integration repair. Twenty-two original Rust unit methods and one CLI
parser method remain authored; the six Python methods are also authored.

**Compiler, tests, formatter, Clippy, Python execution, JSON Schema engine,
native/media/model/GPU checks are NOT RUN.** The selected workspace remains
unavailable. No hosted checks are dispatched or guards changed. Current owners
are #251 for this workflow, #212 for aniflow acceptance, and flow #88 for the
final suite pass. Closed/superseded #64 is historical, not a newly open gate.

Native variant coordination, typed #252/#254 execution, fused master-to-caption
finishing, resource admission, cancellation/resume, compatible accepted reuse,
required-failure aggregation, actual final bytes/hashes and supplied review
remain explicit follow-ups. No real media, provider call, upload, spending,
key/license choice, signing, tag, release or publication occurs.
