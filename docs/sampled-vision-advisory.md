# Reviewed sampled vision advice

This explicit optional path sends up to eight selected current reference PNGs
and normalized final-video records to one operator-selected local image-capable
Ollama model. It preserves the existing record-only advisory workflow and manual
SRT process. Nothing is installed or downloaded by these commands.

The source checkpoint is authored and statically inspected. Compiler, tests,
schema engines, native extraction, Python/provider/service/model calls, Mac
qualification, usefulness review, CI and release checks are **NOT RUN**.

## Prepare existing accepted samples

First produce the final H264 destination copy through the existing native owner.
Use the existing [reference-frame workflow](reference-frames.md) on that exact
file with explicit pinned extraction settings, source stream selection and
sampling policy. This feature observes that current accepted reference run; it
does not extract frames or accept a loose manifest.

The new request selects the final run/artifact, the existing reference run,
the identical extraction settings, provider executable and sampling policy,
and strictly increasing `selected_sample_ordinals` (zero-based sample indices,
not original frame ordinals). The opaque reader rederives the native plan from
current source/tool identities; checks current complete native status,
checkpoint, required integrity validations, manifest, inventory and every PNG;
then rechecks them. The manifest's decoded RGB evidence remains native producer
evidence, not a new decoder pass performed by this reader.

The accepted reference source hash, bytes, width, height, frame count and
rational period must equal the selected current zero-origin, unrotated,
square-pixel H264 final subject. These are final-file frame/PTS citations.
Original pre-edit/source-frame mapping and whole-movie review are unavailable.

## Bind a genuine sharing decision

Begin with `review: null` and explicitly select `enabled: true`.
Supply a new `aniflow.amv-vision-runtime/v1` configuration with the existing
local deployment record, `modality: "reviewed_png_frames"`, finite budgets,
exact installed model name/digest/runtime version and loopback endpoint.

```sh
aniflow video advisory prepare-vision --request vision-request.json --configuration vision-runtime.json --json
```

Preparation reads current native evidence and returns the portable packet,
`review_context_sha256` and `review_subject_sha256`; it makes no model call.
Review the exact selected PNGs locally. If you choose to share them with the
selected service, supply your own existing-format `aniflow.manual-review/v1`
record with those exact hashes, an explicit approve/reject decision, reviewer
and notes. There is no auto-approve command or generated approving example.

The review context binds the packet and complete private deployment/budgets;
the subject binds ordered selected image hashes and exact frame/PTS records.
Changed media, native evidence, selection, endpoint, model or configuration
invalidates the declaration. This is a supplied sharing declaration. Reviewer
identity is not independently authenticated, and it grants no creative,
technical, rights or publishing approval.

The checked-in request/configuration examples are disabled templates. Their
model/tool paths and model digest are placeholders, not qualified installations.

## Optional one-shot local invocation

```sh
aniflow video advisory run-vision-local --request vision-request.json --configuration vision-runtime.json --host host.json --output-directory /absolute/fresh/private-vision-run --json
```

Host observations use the existing `HostResources` contract. Disabled requests
read no model/host documents and create no workspace. Enabled execution uses
the existing registered provider runtime, direct Python argv, cancellation and
deadline ownership, bounded captures and one output. It takes private pinned
PNG copies in a fresh disjoint no-clobber directory; no existing media changes.

The adapter validates every selected file/hash/byte count/dimension/order,
raw aggregate and the complete base64 JSON request size before contacting the
service. It observes version, unique selected model digest and
`/api/show`'s actual `vision` capability before and after the single chat.
Observable remote/cloud markers, redirects, unsupported/text-only models,
drift, unselected images and malformed replies are refused. No pull/create,
model acquisition, retry, paid fallback, tool call or publishing endpoint exists.

The service egress-disabled flag is an operator declaration. A loopback address,
model digest and capability response cannot prove arbitrary server code never
forwards requests, authenticate model weights, establish an OS network sandbox
or qualify image understanding. A service/provider refusal yields no advisory;
malformed successful output is refused. Deferred real-model usefulness remains
an explicit acceptance gap in #257.

## Inspect advice and telemetry

`notes-vision --request ... --configuration ... --packet ... --candidate ...`
validates supplied untrusted candidates against current exact source/review
authority without invoking a model. Both supplied and generated advice keep
`provider_execution_observed: false`; separate runtime telemetry reports
the observed child and service-reported usage/capability/image counts.

Only selected fact/image IDs and exact final frame/PTS citations are admitted.
Known fact values and image records are copied from the current packet, rather
than accepting model-authored measurements. Suggestions and questions remain
unverified text, with no semantic/pixel-quality or complete-film guarantee.
No separate audio/lyric files, raw metadata carriers, private source paths or full movie is sent. Selected PNG pixels may contain visible lyrics or other text; the explicit sharing review covers those pixels.
No audio/lyric quality is inferred from image samples.

Portable telemetry exposes safe state/digests/bounds/counts only. Invocation,
complete request/configuration, execution report and PNG copies remain private.
The run result intentionally identifies its private directory; redact that
locator before sharing. Never publish the private run directory as a bundle.
Advisory note text is untrusted output and needs human review before reuse.

## Bounds and deferred qualification

Selection: 1–8 images; each up to 8 MiB; aggregate up to 16 MiB; per-image
pixels up to 16,777,216; complete chat JSON up to 32 MiB. The selected runtime
configuration may lower these limits. Source references retain their existing
native extraction bounds; observation starts no decoder or extraction process.

Private working bytes/reserve, captures, JSON sizes, model context/output,
single-call count and timeout are finite. Storage/deadline/cancellation checks
are cooperative with the existing runtime, not an OS memory quota, allocation
reservation or hard filesystem containment. Partial work may remain private
after refusal/cancellation; no cleanup or loose-output reuse is inferred.

See [validation evidence](validation/aniflow-257-reviewed-sampled-vision.md),
[ADR-0051](decisions/ADR-0051-reviewed-sampled-vision.md), the ten registered
`amv-vision*`/`amv-ollama-vision-result` contracts and #257.
Actual model usefulness, native/operator pilots, privacy/egress qualification
and deep compatibility/release testing remain separate work under Flow #88.
