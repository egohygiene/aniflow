# Existing-video admission checkpoint

Refs: egohygiene/flow#171 A4, A6 and proposed ADR0062.

- Closed typed request/intent/operation, exact source pin, explicit audio/metadata/native tools and bounded work.
- Existing v3 native provider/validator/run/resume/status and current acceptance/checkpoint projection; no synthetic upstream assembly.
- Shared full-video FFV1 encoding/postflight and full source-to-master RGB8 framehash equality. Exact AAC packets and complete clocks are retained.
- CLI intent/plan/run/resume/status, final-video projection and ordinary finishing-from-export handoff.
- Original bytes retained; no extraction, model, upscaling, implicit crop, normalization, download or publication.

Pure/refusal controls are authored for closed requests, explicit audio wire shape, changed source, operation pin/finite bounds, decoded identity mismatch, finite color/rotation/precision admission and CLI required arguments. Controls, compiler, format, schema engines and native media are NOT RUN. Real conversion identity, codec/clock/audio/metadata, Mac/playback, disk/cancellation/recovery and all original final-sweep gates remain deferred in Flow#88. This checkpoint does not close Flow#171 or Aniflow#302.
