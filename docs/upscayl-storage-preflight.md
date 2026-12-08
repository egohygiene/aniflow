# Plan storage before extracting an Upscayl video

The public library's `upscayl_recovery::storage_preflight::estimate` calculates
a finite **declared-input planning allowance** without an input PNG index, a
source video, Upscayl, models, downloads or a run directory. This is the first
source checkpoint for [#250](https://github.com/egohygiene/aniflow/issues/250).
It does not yet implement the source-video scan/integration requested by #249.

```sh
aniflow --output json video upscale-storage-estimate \
  --request docs/contracts/examples/upscayl-storage-preflight-request-v1.example.json
```

The command reads one regular nonsymlink JSON request, capped at 64 KiB, and
prints the ordinary machine envelope. It has no output-directory, acquisition,
execution, resume or apply option. It observes the request bytes only. The
example has synthetic declarations, including a 1280×720, 5,400-frame source
at exactly 30000/1001 fps, native 4× processing and requested 2× output.
Its available-byte figures and delivery allowances are examples, not observations
or recommended full-video budgets. Do not run media processing because this
report says that a declaration fits.

The schemas are [request](contracts/upscayl-storage-preflight-request-v1.schema.json)
and [report](contracts/upscayl-storage-preflight-report-v1.schema.json). Their
absolute GitHub-location identifiers are logical schema identities, not a
promise that a JSON Schema engine can download a document from that HTML URL.
They use local definitions only. Rust additionally checks partition limits,
placement membership, unique identifiers, required prerequisite roles,
cross-field count/byte consistency and checked arithmetic.

## Assumptions and finite terms

- Geometry, total frame count and rational frame rate are explicit declarations.
  Duration retains the exact fraction `frame_count × denominator / numerator`;
  it does not establish observed CFR, decoded count, timing or audio acceptance.
- The PNG allowance is RGB24 scanline bytes `(3 × width + 1) × height`, plus
  one percent rounded upward and 64 KiB per image. This deliberately labelled
  planning method is independent of compressed source-video size. It is not a
  universal PNG bound, sampled compression result or the provider's hard cap.
  Provider padding/metadata, a different encoder or real PNG sizes may exceed
  it. The report separately says whether it fits the current 256 MiB PNG cap.
- Extraction charges three coexisting PNG copies: retained native work,
  disposable candidate and accepted publication. The upscale output term follows
  the existing three-copy candidate/accepted-output allowance. Active PNG scratch covers one
  selected checkpoint. Append-only metadata reuses the exact existing
  per-frame/chunk calculation; four maximum report allowances and two selected
  component-snapshot copies stay explicit.
- The current adapter writes no separate native4× PNG when final2× is selected.
  Native4× RGB24 and float32 RGB quantities are **one-image representation
  lower bounds**, not measured tensor/GPU/RSS/NCNN requirements. The assumption
  is one active native image; checkpoint scratch is not proof of neural
  concurrency, memory use or throughput.
- Supply finite master, delivery, mux/faststart, source-copy and additional
  future-failure allowances explicitly. Zero means that the caller budgets zero
  for that role, not that an encoder was proved to need zero. Exact CRF delivery
  size is unknown before encoding. The sum assumes these selected allowances
  coexist; it is conservative stage summation, not an observed temporal peak.
- Repeated failures can retain more data than one selected planning attempt.
  There is no finite lifetime retry allocation, automatic cleanup or storage
  reservation. Current processing/admission owners retain their hard policies.

## File systems and existing allocation

Use one identifier for each actual filesystem and assign all roles on that
filesystem to that identifier. Several roles sharing one identifier aggregate
before the free-space comparison. Distinct strings do not prove distinct
devices; this pure API cannot detect aliases, mounts or filesystem identities.

For each filesystem, declare available bytes (or null), a reserve and other
already allocated logical bytes. Existing PNG counts/lengths are separate from
those other bytes: do not list the same allocation twice. Existing bytes are
reported separately and never added as newly required free space.

The primary fresh-run/free-space comparison grants **no reuse credit** to a
JSON claim. Separately, `conditional_remaining_allowance_bytes` shows arithmetic
if claimed existing frames were later reconstructed as exactly accepted and
compatible by the existing source/recovery owners. It reduces the extracted
term by only one accepted copy per claimed input frame and only one of the three output copies by claimed
accepted output frames. This unverified scenario does not authorize reuse and
cannot make the primary free-space result pass.

Available/allocated figures are supplied, not measured. Logical lengths are not
allocated blocks or guarantees about APFS copy-on-write, compression, sparse
files, snapshots, quotas or concurrent writers. Actual source-entry integration
must observe relevant filesystem identity/free space, reconstruct compatible
checkpoints, account for retained attempts, and recheck the reserve during
extraction/upscale/assembly. The [runtime reserve guard](runtime-storage-guard.md)
adds cooperative checks; actual #249/#250 qualification outcomes remain open.

## Qualification

All new compilation, tests, formatting, schema-engine, native/provider/media
and no-write execution checks are **NOT RUN**. The managed executor is still
starting; remote source/JSON/URI inspection is narrower evidence.

Useful authored controls cover arithmetic/overflow, model-free geometry,
rational clocks, partition caps, missing prerequisites, unknown/alternate JSON
shapes, separate filesystem placement, insufficient declared space, already
allocated bytes, untrusted reuse claims, bounded nonsymlink request loading
and a console journey that checks request preservation/no local output.

On a working executor, run the applicable normal repository checks plus:

```sh
cargo test --locked --lib upscayl_recovery::storage_preflight
cargo test --locked --test upscayl_storage_preflight_cli
```

Native Mac/Upscayl/GPU/full-video fault, throughput, physical allocation,
extraction/resume and human seam/motion acceptance are not qualified here.
The existing measured [indexed resource observer](upscayl-resources.md) remains
unchanged in authority. This new estimate grants no media acceptance,
processing, deletion, publication or output-reuse permission.

The public planning boundary is recorded in [proposed ADR-0027](decisions/ADR-0027-declared-storage-preflight.md). It remains unaccepted.
