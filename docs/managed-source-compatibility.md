# Observe source compatibility before expensive work

```sh
aniflow --output json video prepare-source compatibility --request /absolute/private/request.json
```

The existing private preparation request supplies absolute source/FFprobe and
stream selections. User/project/explicit flags resolve through the same managed
settings. Models, FFmpeg, a cache and an output directory are not needed for this
observer. An existing exact FFprobe8.0.1 is required. Default scan bounds are
120 seconds, 64 MiB aggregate capture, 100,000 video frames and one million
aggregate frame/packet rows. The current managed extraction source pixel bound
is used; no limit is relaxed to make a source appear supported.

The result distinguishes profile_observed, refused and unavailable. Inspect
state, not command success alone. A refusal retains the bounded native reason
and a remediation, including unsupported source color/pixel/HDR/alpha/rotation,
CFR/offset/tail/selection, coded crop or AAC-LC declarations/packets. Wrong tool
identity, cancellation and deadline/state failures remain errors. There is no
automatic conversion, metadata relabel, audio removal or quality reduction.

The explicit full path reuses actual extraction/assembly validators. Compared
with legacy source/storage inspection, it additionally requests AAC extradata/
packet hashes/side data and H.264 uncropped frames plus initialized stream data.
At most seven tool calls share the existing total deadline/capture budget.
Coded/display rows count against the aggregate observation limit. Native and
read-only paths share one geometry validator, and one audio declaration helper;
no second source-admission or transform engine is introduced.

A successful profile observation is volatile and does not create an immutable
snapshot, reserve storage, validate decoded PCM or outputs, prove GPU support,
or authorize processing. Actual extraction/assembly retains fresh snapshot,
audio/decode/geometry and acceptance checks. Ordinary resolve/plan/status remain
unchanged. Reports contain local source/tool paths and should stay private.

Unsupported inputs remain intact. A future selected conversion must produce a
new file and explicitly describe its timing, color/precision and audio policy;
changing tags alone does not transform pixels or prove correct mastering.
Source and synthetic controls are authored, **NOT RUN**, pending Flow88.
