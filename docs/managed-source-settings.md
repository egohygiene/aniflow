# Managed source settings

For source preparation, the same settings work on `resolve`, `plan` and
`run`. Resolution uses managed defaults, an explicitly named user options
file, project settings in the request, then explicit flags. Each dependency
role resolves independently through the existing managed owner. A selected
higher-level model directory clears inherited explicit parameter/weight paths.
Offline and no-download restrictions accumulate; a later layer cannot clear
them.

```sh
aniflow --output json video prepare-source resolve --request request.json --managed-user-configuration user-options.json --output-scale 2 --offline
aniflow --output json video prepare-source plan --request request.json --managed-user-configuration user-options.json --output-scale 2 --offline
aniflow --output json video prepare-source run --request request.json --managed-user-configuration user-options.json --output-scale 2 --offline --output-directory /absolute/private/prepared
```

`resolve` returns a complete preparation request under the normal machine
envelope's `result` field. It reads only the supplied request and optional
user defaults. Paths must already satisfy the preparation contract's normalized
absolute-path rules. It does not read the video, contact a service, examine
models, create cache/run state, probe native programs or establish readiness.
Its output can be reviewed or supplied directly to the preparation SDK.

`plan` adds existing read-only file/dependency observations. `run` explicitly
creates a fresh private preparation packet. Network acquisition still requires
`allow_download: true` in the request and is refused by any selected offline
or no-download restriction. These flags never enable interpolation: RIFE needs
an explicit interpolation selection and observed host-memory settings.

`status` and `lifecycle` accept only the retained packet and exact marker.
They never merge today's user settings or flags into a previously frozen run.

The commands and controls are authored source, **NOT RUN**. Compilation,
CLI execution, model/native/Mac qualification and releases remain deferred.
See [preparation](managed-source-preparation.md) and
[managed commands](managed-tool-commands.md).

## Explicit pixel and file limits

`--maximum-output-pixels` now overrides the existing project setting through
`resolve`, `plan`, `run` and the managed source-entry flags. Its supported range
is 1 through 134,217,728 pixels per requested frame. It is separate from
`--maximum-output-frame-bytes`, `--maximum-video-output-bytes`,
`--maximum-total-frame-bytes` and `--maximum-working-bytes`. None is a storage
reservation or GPU capability observation. The video-output default is
536,870,912 bytes per generated video; long lossless masters may exceed it.

The default 4x scale multiplies width and height, producing 16x the input pixel
count. Select `--output-scale 2` explicitly for 2x dimensions. No limit flag
silently changes that scale, the model, quality or audio. Resume keeps the
exact retained configuration and refuses a changed pixel policy. The authored
precedence/boundary controls remain NOT RUN under the final sweep deferral.
