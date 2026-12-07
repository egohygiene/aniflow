# Reviewed reference handoff lab

An opt-in **source-checkout experiment** for
[aniflow #267](https://github.com/egohygiene/aniflow/issues/267).
It evaluates a small manual data boundary, not a production provider, cloud
executor or new video pipeline. flow continues to own real external execution,
routing, credentials, upload and spending authority.

All new compiler/test/formatter/Clippy/schema/native/media checks are **NOT RUN**:
the selected managed environment failed startup. Authoring these commands and
tests is not proof they pass. [#64](https://github.com/egohygiene/aniflow/issues/64) is closed as
superseded; [#267](https://github.com/egohygiene/aniflow/issues/267) owns this
experiment's execution/evaluation, [#212](https://github.com/egohygiene/aniflow/issues/212)
retains Aniflow acceptance, and [flow #88](https://github.com/egohygiene/flow/issues/88)
owns the final suite validation. These open owners are not passing results or
additional execution authority.

## What crosses the boundary

The lab reads the existing public ReferenceManifest type and calls its
authoritative validate method. It selects the exact first and last entries,
preserving source ordinals, rational source intervals, PNG/pixel hashes and
original source identity. Identical pictures at different positions remain
distinct; a one-frame source has one review digest entry and both endpoint
roles.

A separately supplied review document binds the exact manifest bytes and the
ordered endpoint hashes. Supply a real local review of those exact images
before using your own material. The lab checks the reference, reviewer and
timestamp structure; it does not authenticate a human or manufacture approval.
Authored tests use clearly named synthetic review fixtures.

The portable handoff contains an opaque caller-selected request ID, manifest
and review digests, source digest, and the two existing reference records.
Their filenames are fixed generated basenames, never absolute paths.
Every readback reconstructs the handoff from the frozen manifest/review bytes
and compares selected images. Admission summaries must match the retained exact
owner report and returned candidate; editable state fields alone cannot mark
an outcome admitted. This is local integrity checking, not authentication of a
hostile owner who can forge all files.

Portable status excludes prompts, producer/account identifiers, credentials,
local paths and raw errors. Review/private documents and native run outputs
remain private. A digest binds bytes; it is not authorship or authenticity.

The five adjacent schemas describe this experimental wire shape only. They
are outside the production contract registry and may change during evaluation.

Their absolute `$id` values identify canonical schema locations. For offline
validation, register the five local lab files plus the existing reference
manifest, sampling and temporal-inspection schemas under their canonical
repository-path URLs; those identifiers are not HTTP download instructions.
The focused Python check uses a closed local registry and refuses retrieval.

Schema structural limits do not implement the exact manifest/time relationship,
runtime file checks or current deadline. Rust enforces UTF-8 byte bounds and
Unicode-control exclusions, which can be stricter than JSON Schema string
character limits. Neither schema validity nor a manifest grants v3 acceptance.

## Prepare a private local request

Use a reviewed immutable checkout and a compatible aniflow executable built
from that implementation. This example is intentionally excluded by Cargo's
existing package include list; it is not a command installed by cargo install.

Locate accepted reference outputs using the existing
[reference workflow](../../docs/reference-frames.md); do not adopt guessed
leftover PNG folders. Keep their source and accepted run untouched.

Create a PRIVATE review file after inspecting the exact first/last images:

~~~json
{
  "schema": "aniflow.reference-handoff-review-lab/v1",
  "manifest_sha256": "REPLACE_WITH_EXACT_MANIFEST_SHA256",
  "selected_sha256": ["FIRST_PNG_SHA256", "LAST_PNG_SHA256"],
  "reviewer": "YOUR_ACTUAL_LOCAL_REVIEWER",
  "reviewed_at": "ACTUAL_RFC3339_REVIEW_INSTANT",
  "decision": "reviewed-for-handoff"
}
~~~

The second entry is omitted only for a single-image first/last source. Do not
reuse the example date or auto-approve changed frames.

Create a PRIVATE request with explicit finite policy:

~~~json
{
  "schema": "aniflow.reference-handoff-private-lab/v1",
  "producer_label": "local synthetic fixture producer",
  "account_label": "not selected",
  "prompt": "",
  "upload_approval": null,
  "spending_approval": null,
  "maximum_cost_minor": 0,
  "currency": "USD",
  "deadline_unix_seconds": 0,
  "maximum_attempts": 1,
  "maximum_returned_bytes": 16777216
}
~~~

Replace deadline zero with a real future Unix-seconds deadline at most 24 hours
away. Zero is deliberately invalid. No costs or remote effects are selected.
For a future external caller, upload and spending selection need their actual
private approval references, finite cost/currency/attempt/time budgets and
observed status. A positive cost ceiling without spending approval is refused.
This lab never interprets such records as authority to call a real service;
fake-submit refuses selected upload authority and never incurs a cost.

The new workspace must be disjoint from reference images and must not exist.
Its parent must already exist. For example, with actual explicit paths:

~~~sh
cargo run --example reference_frame_handoff_lab -- prepare \
  --workspace "/absolute/private-handoff-runs/trial-001" \
  --request-id "opaque-trial-001" \
  --manifest "/absolute/accepted-reference-run/manifest.json" \
  --frames "/absolute/accepted-reference-run/frames" \
  --review "/absolute/private-review.json" \
  --private-request "/absolute/private-request.json"
~~~

Preparation validates/hashes bounded inputs before creating its own directory,
copies only the selected references, and preserves caller files. It reads no
environment dump and contacts no service. On Unix, lab directories use 0700
and created files use 0600; Windows ACL/privacy qualification is not established.
Do not commit a real lab workspace or its private request/review.

## Simulate a returned candidate and interrupted acknowledgement

Provide an explicitly selected wholly synthetic video fixture and its observed
SHA-256. The fixture producer **copies those bytes**; it does not generate a
clip from the references. That deliberately prevents a fake protocol test from
masquerading as semantic video-generation evidence.

~~~sh
cargo run --example reference_frame_handoff_lab -- fake-submit \
  --workspace "/absolute/private-handoff-runs/trial-001" \
  --fixture "/absolute/synthetic-return.mp4" \
  --fixture-sha256 "ACTUAL_FIXTURE_SHA256"
cargo run --example reference_frame_handoff_lab -- status \
  --workspace "/absolute/private-handoff-runs/trial-001"
~~~

A private one-attempt reservation binds both the portable handoff and frozen
private request before copying the candidate. A retry with the same identity
returns the stored response; it does not create a second submission. The
authored interrupted-ack test stops after response copying and before local
acknowledgement, then checks the same reservation/result on retry.

A reservation without a complete matching candidate reports
ambiguous-retained-submission. It cannot automatically resubmit. Real external
providers may have ambiguous acknowledgement and may lack an idempotency API:
flow/manual operators must query the provider's actual job key or reconcile
that ambiguity, never infer exactly-once behavior from this fixture.

A cached response can be looked up after its submission deadline. The deadline
is a fresh-submission admission guard, not an OS I/O watchdog or power-loss
guarantee. Only one finite, at-most-64-MiB copy is permitted; native admission
has its separately selected existing execution/time/resource limits.
A new prompt/policy/frame selection requires a new explicit workspace and
request identity. It cannot silently reuse the old private binding.

Each mutation takes a create-new writer lease. After a hard crash, retain an
unknown writer.lock or state.next for manual inspection; there is no force
unlock, automatic cleanup, retry loop or deletion of another run. Same-directory
rename/file sync supports this local interruption experiment but does not prove
power-loss durability, directory fsync, Windows replacement behavior or a
hostile concurrent filesystem sandbox.

## Admit the actual returned bytes through aniflow

Returned status is NOT media acceptance. fake-submit intentionally accepts
opaque pinned fixture bytes. The only path that records admitted status calls
the existing production frame-extraction run or resume API.

Prepare the existing pinned
[extraction configuration](../../docs/video-frame-extraction.md), selecting
actual local FFmpeg/ffprobe 8.0.1 tools, streams and finite source/frame/storage/
timeout bounds for a short synthetic clip. Choose a separate existing run parent.
Then explicitly invoke:

~~~sh
cargo run --example reference_frame_handoff_lab -- admit-returned \
  --workspace "/absolute/private-handoff-runs/trial-001" \
  --configuration "/absolute/extraction.json" \
  --aniflow-executable "/absolute/pinned/aniflow" \
  --run-parent "/absolute/native-admission-runs"
~~~

This invokes native tools and writes an ordinary isolated v3 extraction run;
unlike prepare/status/fake-submit it is not an inert transport operation.
To reuse an explicitly inspected interrupted native run, also supply
--resume-run "/absolute/native-admission-runs/EXACT_RUN". The existing owner
alone decides checkpoint compatibility and acceptance. The lab adds no frame
scheduler, fake decoder, media validator or PNG-to-video assembler.

Only a successful actual owner outcome and exact returned-source/evidence-byte
readback can populate the portable admission summary: candidate/report hashes,
observed width/height/frame count, rational frame period and derived duration.
Unacceptable source/stream/timing, missing native tools or failed owner execution
cannot mark the candidate admitted. Originals and selected reference files are
not replaced. Admission is structural media evidence, separate from a new
human review of the returned clip or proof that a producer used the references.

## Future check commands and disposition

After restoring an executor, run:

~~~sh
cargo fmt --all -- --check
cargo test --example reference_frame_handoff_lab
cargo clippy --example reference_frame_handoff_lab -- -D warnings
python3 -B tests/reference_handoff_schema.py
~~~

The Python schema check requires already installed `jsonschema` and
`referencing`; it installs nothing and contacts no service. Its synthetic
values establish structure only and do not grant image review or native
admission. This new regression is authored and **NOT RUN**.

Run applicable owner schema/name checks and the repository's normal checks
under the existing authorization/deferral. Then execute one short wholly
synthetic returned clip through actual native admission and retain its exact
source/tool/run/evidence identities. Run malformed/tampered references, wrong
review, private-data canaries, deadline/budget, ambiguity and refusal controls.

This boundary is worth evaluating because it preserves reviewed source/time
identity across a manual creative step while retaining ordinary aniflow source
admission. It does not demonstrate model quality or real provider idempotency.
Record the actual experiment result before deciding whether to add a supported
handoff API. Real external execution remains with flow #80; #257 and suite #88
retain optional-AI and final qualification scope. This draft closes no proof or
native release gate and accepts no ADR.
