# Complete share video

`aniflow video share` creates a separate MP4 from one current accepted clean
FFV1 master. It keeps the full frame count, exact clock, resolution, audio
extent and accepted AAC packets. The default cap is **exclusive decimal
105 MB**: the final file must contain at most **104,999,999 bytes**.

Use the original accepted master run, not an already branded H.264 export.
A watermark can be rendered directly from the same clean master during the
final share encode, using the text owner's typed font/style configuration.
Both passes use the same frozen text/font/filter identity; there is no lossy
branded intermediate. The clean master and other accepted work remain separate.

## Prepare the request

Copy [the explicit request example](contracts/examples/share-video-request-v1.example.json)
and replace its absolute paths and synthetic tool hashes. Select the exact
`artifact_id` from `aniflow video completion <accepted-run> --public-summary`
(or the private completion view when local locators are needed). The selected
artifact must be a complete accepted clean archival master, not a destination
or subtitle derivative. Tools use the existing pinned FFmpeg/ffprobe 8.0.1 owner.

The new profile requires explicit `preset: "medium"`, a delivery metadata policy,
all policy fields and nullable `watermark`. A null watermark means an unbranded
share copy. To brand the copy, use the same `TextSettings` accepted by the
[creator watermark owner](creator-text-watermark.md); the default Incompris
size is 0.04 of video width, with both margins based on width.

The example's four GiB working allowance is an example, not a universal
requirement. Planning admits both source snapshots, all possible retained
candidate attempts and pass logs, faststart scratch, tools, reports, output
copies and each attempt's text/font assets against the configured bound.
The configured maximum is an admission ceiling, not bytes reserved in advance.
Use the complete allowance and actual disk state to choose an appropriate
location and reserve. No storage reservation or hard filesystem quota is claimed.

## Plan, encode and inspect

Run these with the newly built version:

```sh
aniflow video share plan --request share.json
mkdir -p .cache/aniflow/share
aniflow video share run --request share.json \
  --output-directory "$PWD/.cache/aniflow/share"
```

The existing Pipeline v3 runtime creates and prints a fresh run directory
under that parent. Keep that printed directory for status and resume:

```sh
aniflow video share status --run-directory /absolute/printed/run
aniflow --output json video share status --run-directory /absolute/printed/run
aniflow video share resume --request share.json \
  --run-directory /absolute/printed/run
aniflow video completion /absolute/printed/run --public-summary
```

The accepted video is under `artifacts/share/<output_name>` in that run.
A finished status reports its actual byte count. No destination file is
overwritten. Names are single portable MP4 basenames; spaces, Unicode and a
leading dash remain literal argv/path values.

For a different exclusive decimal cap, change `exclusive_maximum_bytes`, or use
`--max-mb 100` consistently on plan, run and resume. Fractional values have at
most six decimal places; one MB always means 1,000,000 bytes. Also configure
sufficient candidate/output/working allowances. Changing any cap or other
intent input makes an old run ineligible for stale resume.

## Budget, two passes and audio

The seed bitrate uses exact rational duration and integer floor/ceil arithmetic.
It subtracts explicit container/metadata overhead and a copied-audio reserve,
then refuses a result below the configured video bitrate floor. The initial
5% overhead and 192,000 bit/s plus 65,536-byte AAC reserve are planning choices,
not promises of an encoder's resulting size.

The current profile **copies accepted AAC-LC 48 kHz mono/stereo packets**, or
preserves a source with no audio. It does not encode AAC at 192 kbit/s, downmix,
normalize, discard audio, or invent audio timing equivalence. Native source
inspection checks the actual AAC payload against the declared reserve before
encoding. If it is larger, increase that explicit reserve and replan. A
`require_silent` policy refuses an audio-bearing source. The reference workflow's
AAC 192k conversion needs a separately validated timing/priming owner.

Pass one encodes video to a null muxer over an owned pipe. Pass two writes MP4
with the same rate, encoder, fixed filters, pinned font/text, clock and private
statistics. MP4 muxing, faststart, approved metadata and selected branding finish
before size acceptance. Each complete candidate must pass full decode, frame
coverage, exact source clock, geometry/color, AAC packet/configuration/timing,
container/metadata and byte-identity checks. `-fs`, trimming, FPS changes,
resolution fallback and audio fallback are absent.

A complete oversized candidate lowers the next bitrate by bounded integer
feedback, retaining an additional configured safety factor. Every retry starts
a fresh pair and private statistics. At most four attempts are configurable
(default three). Exhaustion, the quality floor, candidate/log growth, loss of
free-space reserve, cancellation, a tool error or the finite deadline fail
without accepting a truncated or unproven file. A resource-aborted candidate
is retained but is not a complete oversized observation and is not used for
automatic feedback. Increase explicit resource allowances or change policy
deliberately before starting a new intent.

## Recovery and evidence

The completion handoff projects its one direct accepted master input. The full
parent handoff and transitive provenance remain hash-bound in the private
operation/report; ancestor inputs are not flattened beyond the handoff contract.

Provider work is retained outside the runtime's disposable candidate directory
using its existing canonical provider-work relationship. Successful and failed
attempt trees keep private logs/candidates and bounded receipts. Generic v3
resume can reuse an exact already accepted stage. Incomplete pass statistics
never authorize reuse: an explicit resume starts a new bounded invocation.
Each later explicit resume may retain another invocation; the per-invocation
bound is not a lifetime retention quota. Cleanup remains an explicit later step.

The whole-provider supervisor timeout and guarded pass runner provide finite
process control. The free-space/candidate/log callbacks are cooperative checks,
not kernel quotas or hard preemption of blocked I/O. Existing observation and
validation owners retain their separate finite tool limits. Completion grants
no upload, publication, proof, native release or creative-quality approval.

[Request](contracts/share-video-request-v1.schema.json),
[operation](contracts/share-video-operation-v1.schema.json) and
[private report](contracts/share-video-report-v1.schema.json) schemas bundle
their references locally under absolute schema IDs. Rust additionally validates
cross-field policy, exact current acceptance and byte-bound relationships.
See [authored controls and outstanding qualification](validation/aniflow-254-complete-share.md).
