# Pinned FFmpeg 8.0.1 source setup

These inert assets define an isolated, keg-only macOS Homebrew source build.
They do not install or execute anything when Aniflow writes the packet.
The existing model/cache manager is unchanged. No prebuilt binary checksum or
published formula/tap is invented, and no moving `brew install ffmpeg`
dependency is treated as exact8.0.1.

The FFmpeg upstream annotated n8.0.1 tag object is
`d22ecc4f6f3fca77b3e71b18641ceddb25973e97`, pointing to commit
`894da5ca7d742e4429ffb2af534fcda0103ef593`. Its RELEASE file is8.0.1.
x264 is pinned to `31e19f92f00c7003fa115047ce50978bc98c3a0d`.
The formula supplies FFmpeg's documented VERSION-file release mechanism from
those exact sources. The tag's cryptographic signature was not verified.

The selected libx264/GPL build is **GPL-2.0-or-later**, separate from the Rust
project's MIT license. Formula installation retains FFmpeg LICENSE/COPYING
texts and x264 COPYING, plus exact source and actual binary identities in
`share/aniflow-ffmpeg@8.0.1/source-build.json`. Any later redistributed
codec bundle needs its own complete corresponding-source/notices/license
handoff under the existing package/release owner. A source recipe is not that
redistribution, a signed release, or publisher verification.

Compiler/pkgconf/nasm and macOS system-library versions remain actual build
inputs; Homebrew supplies them. Pinned project sources are a reproducible
provisioning path, not a bit-identical build or ABI/host qualification claim.
The formula disables optional autodetection and network protocols, statically
links the pinned x264, and intentionally covers the plain video profile.
Optional fonts/captions/OCIO and other selected workflows retain their own
capability requirements.

After reviewing the formula, an explicitly selected local Homebrew build can
use this absolute formula file in the later operator session:

```sh
brew install --build-from-source /absolute/private/ffmpeg-setup/aniflow-ffmpeg@8.0.1.rb
brew --prefix aniflow-ffmpeg@8.0.1
```

These are authored commands, **NOT RUN**. The build requires appropriate
network/dependency/toolchain access and may fail until native qualification;
there is no published Ego Hygiene tap yet. Do not run this from a copied old
binary/recipe without checking its reviewed source pins.

Use the actual returned prefix's `bin/ffmpeg` and `bin/ffprobe` as explicit
managed settings. The formula is keg-only, so it neither replaces another
FFmpeg nor rewrites PATH. Run the actual Aniflow prerequisite doctor, then the
existing capability probe/setup and source compatibility/storage inspection.
Exact banners and output hashes alone do not prove codecs/filters/media or GPU
acceptance. Actual builds, Homebrew/native tests and package publication remain
with the final Flow88 / Aniflow302 release pass. Model acquisition is separate.
