# Bind exact installed FFmpeg tools once

After the separately selected source build or reviewed local installation, use
the actual tool paths once:

```sh
aniflow --output json video prepare-source ffmpeg-bind --request preparation.json --ffmpeg-executable /absolute/prefix/bin/ffmpeg --ffprobe-executable /absolute/prefix/bin/ffprobe --output-directory /absolute/project/.cache/aniflow/ffmpeg-binding
aniflow --output json video prepare-source doctor --request /absolute/project/.cache/aniflow/ffmpeg-binding/preparation-request.json
```

The command resolves the selected paths to actual canonical files, reuses the
existing bounded30second/65KiB prerequisite observer for both exact8.0.1
banners, rehashes those files and writes a fresh private two-file packet.
It retains every other request setting and does not read/probe source media,
acquire a model, install or build anything. The request can go directly to the
existing preparation/compatibility/resources/native journey.

Optional `configuration.tool_pins` records both exact expected tool identities.
It is omitted from legacy/default serialization. Doctor refuses changed bound
bytes before launching that changed executable; native lowering/preparation
recheck the pins as well. Receipt presence and banner text grant no media, codec,
filter, GPU, publisher or native qualification.

An already-bound request keeps its expectation unless you explicitly choose
`ffmpeg-bind --replace-pins` after reviewing the new build. An ordinary path
override cannot silently replace a byte binding. The deliberate
`--clear-ffmpeg-pins` settings flag removes the expectation for a new selection;
exact-version/native checks still apply, and it counts as a changed resume
configuration. A JSON null explicitly selects no expected-pin guard.

Packet/output roots must be fresh and disjoint from source/tools. Existing or
partial packets are not adopted or overwritten. Private receipts stay out of
public release/media manifests. All new controls/compiler/schema/native/Mac/
Homebrew execution remain NOT RUN under the final-sweep deferral.
