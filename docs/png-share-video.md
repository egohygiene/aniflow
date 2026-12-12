# PNG-branded share video

Share request/intent/operation/report/status v3 selects one pinned static RGBA8
PNG while the existing share owner keeps duration, audio, metadata and final-byte
acceptance. Source, ten contracts and fourteen controls are authored;
compiler/schema/native/test execution is **NOT RUN** for this checkpoint.

The exclusive decimal cap is **105,000,000 bytes**. Accepted complete output
must be at most **104,999,999 bytes**, after PNG rendering, H264 encoding,
copied AAC, metadata and faststart muxing. An allocator estimate is not a size
guarantee. Oversized, truncated, incomplete or retry-exhausted candidates stay
unaccepted. No content/audio drop, implicit resolution/FPS change, gain,
downmix, resampling or recursive lossy intermediate is introduced.

Start from one currently accepted full-range RGB/BT709 clean FFV1 master.
An actually silent source remains silent; admitted AAC-LC 48 kHz mono/stereo
packets are copied with their existing exact clock/packet checks.
[Closed synthetic request](contracts/examples/share-video-request-v3.example.json)
shows the image selection alongside the explicit share budget. Replace all
synthetic paths/digests and use tools/limits appropriate to the admitted master.
Logo and share configuration select identical pinned tools and metadata policy;
the PNG configuration retains CRF18/medium as its existing typed configuration
contract, while share execution uses the explicit bitrate/two-pass budget.

```text
aniflow video share plan --request png-share.json
aniflow video share run --request png-share.json --output-directory /absolute/separate/share-runs
aniflow video share status --run-directory /absolute/actual/share-run
aniflow video share resume --request png-share.json --run-directory /absolute/actual/share-run
```

Use the actual run directory reported by the run command. The optional existing
`--max-mb 104` can select a smaller cap; this v3 profile rejects limits above105.
Planning reads current source/asset/tool identities and computes bounds, without
encoding, native capability probes, downloads, writing media or approval.
PNG bind inspection checks static structure/CRC/dimensions and exact bytes;
it does not establish native decoding, color truth, appearance or licensing.

Each isolated attempt copies the exact PNG and performs a bounded complete RGBA
decode through the existing image owner. Both share passes use the identical
fixed graph, input0 master and input1 RGBA snapshot. Exact PNG/RGBA identities
are rechecked between passes. The final report retains the winning attempt's
PNG source and RGBA digest/shape. No caller path or arbitrary filter enters
the graph. Failed statistics grant no implicit pass-two reuse; an explicit
resume retains failures and starts a new exact compatible pair.

All configured retry candidates, PNG/RGBA files, logs, copies and faststart work
are included in existing storage admission. Existing low-space, per-process/
overall timeout and cancellation owners stay active. Complete picture/audio
decode, geometry/frame clock/extent, copied AAC, metadata/container observations
and actual final bytes are checked before output promotion and on current
status. New native availability or final visual quality is not inferred here.

Finite coordinator request v8 / project v7 selects `watermarked_share`
with exact image/share owner hashes. Independently selected PNG-only, clean and
clean-share outputs retain their original owners and clean master.
A PNG/style change invalidates branded descendants while clean-share owner bytes
remain unchanged. No extra variants are generated automatically.

Legacy share v1/v2 and coordinator v1–v7 do not silently acquire new extension
fields. PNG captions use the separate [reviewed profile](png-master-captions.md).
The explicitly versioned [PNG-caption share v4](png-caption-share-video.md)
now authors that combined compositor family; legacy caption-share v2 still
refuses PNG requests. Its execution/native/creative qualification remains open.
Final creative/audio/destination/player approval, actual Mac/OS qualification,
broader standalone import/bundle work and suite releases remain #299/#302.
