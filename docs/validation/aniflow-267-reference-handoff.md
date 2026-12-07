# #267 reviewed reference handoff experiment

Base source: c6ec54f2c9028886b0440b4ab91b61e57ccd3ada.
The open finishing planner #268 remains separate; no production source,
global command/schema registry, dependency or existing roadmap/continuity file
is changed by this experiment.

[Operator procedure and boundaries](../../experiments/reference-frame-handoff/README.md).

## Implemented source

- A source-checkout-only Rust example consumes the existing public
  ReferenceManifest validator and preserves exact first/last ordinals,
  rational intervals and source/image/pixel identities.
- A caller-supplied same-manifest review and private request select the exact
  handoff. Portable handoff/status omit prompts, account/producer labels, local
  paths and raw failures; human authenticity is explicitly unverified.
- The local fake producer copies one explicit synthetic fixture. Frozen request
  hashes and a create-new reservation prevent a retry from silently creating a
  second local response. A partial/changed reservation remains ambiguous and
  refuses automatic resubmission. This is not real-provider exactly-once proof.
- Returned-clip admission invokes only the existing frame-extraction run/resume
  owner. Actual accepted evidence is reread before recording observed geometry,
  frame count, rational clock/duration and candidate/report hashes.
- Five closed schemas are experimental descriptions outside the production
  registry. All actual external generation, upload, credentials and spending
  remain outside this lab and owned by flow/manual callers.

## Authored controls

Twelve synthetic test functions cover exact endpoint/review binding and source
preservation; wrong manifest/order/timing; missing spending permission and
finite deadline/attempt/byte bounds; interrupted acknowledgement and cached
lookup; ambiguous missing candidate; changed private/reference/fixture bytes;
existing workspace, unknown fields, symlinked input, concurrent writer refusal;
failure to mark returned bytes admitted when native inputs are missing;
frozen manifest/review mutation; and forged/private-canary admission claims
without a matching actual retained owner report.
The PNG fixtures are generated 2×2 RGB images; the fake returned protocol bytes
are deliberately not claimed as a valid native clip.

The actual-media route is deliberately not faked into a passing test. The guide
requires separately running a short synthetic valid clip with selected native
tools and recording the existing owner's real acceptance. Human returned-clip
review, model usefulness and external provider retries remain separate.

## Actual validation status

The managed execution environment explicitly failed startup. New compiler,
formatter, Clippy, test, schema-engine, CLI/example, native/media/model and
hosted qualification are **NOT RUN**. Pure source/JSON/reference inspection and
remote byte preservation are narrower evidence. No test count is reported as
a pass and no source-only record stands in for native admission.

[#64](https://github.com/egohygiene/aniflow/issues/64) is closed as superseded,
with its still-applicable final validation scope transferred to
[flow #88](https://github.com/egohygiene/flow/issues/88). Current experiment
execution/evaluation remains under [#267](https://github.com/egohygiene/aniflow/issues/267),
and [#212](https://github.com/egohygiene/aniflow/issues/212) retains Aniflow
acceptance. Historical source receipts retain their original dates and limits.
No real provider, paid call, upload, credential, private media, model, new
release/tag or hosted dispatch is involved. #267 stays open until its actual
evaluation and remaining acceptance are reconciled; open ownership is not a
passing result or new execution authority.

Decision impact: ADR not required for this isolated opt-in evaluation of the
existing manual reference handoff and existing aniflow admission owner.
No production contract, repository ownership, release support or architecture
decision lifecycle is changed.
