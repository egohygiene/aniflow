# Pinned FFmpeg8.0.1 source setup with finite finishing libraries

Aniflow writes inert private formula/manifest/guide assets. No packet command
downloads, installs, compiles or invokes Homebrew. Formula source is unqualified
until the final native build/host/media pass; no published tap/binary digest exists.

The source pins are:

| Source | Revision | Selected license |
| --- | --- | --- |
| FFmpeg8.0.1 | 894da5ca7d742e4429ffb2af534fcda0103ef593 | GPL-2.0-or-later for this selected build |
| x264 | 31e19f92f00c7003fa115047ce50978bc98c3a0d | GPL-2.0-or-later |
| zimg3.0.6 | f819b14e8f39d1282400b0d9543e8ef73c1b2bbd | WTFPL2 |
| FreeType2.13.3 | 42608f77f20749dd6ddc9e0536788eaad70ea4b5 | GPL-2.0-or-later selected, not alternative FTL |
| HarfBuzz11.2.1 | 33a3f8de60dcad7535f14f07d6710144548853ac | upstream Old MIT and applicable individual notices |

FFmpeg annotated n8.0.1 tag object is
d22ecc4f6f3fca77b3e71b18641ceddb25973e97. Upstream tag signatures were not
verified. Manifest/recipe pin source Git bytes; actual binaries and system build
inputs remain separately observed. This is not a bit-identical build claim.

The previous core recipe lacked supplied-font drawtext and the PNG graph's
zscale dependency. The new source recipe adds pinned FreeType/HarfBuzz/zimg,
static vendoring, explicit font/shaper/filter build options and Meson nofallback.
It retains source notices and declares expected drawtext/zscale/overlay filters;
the actual build must observe them and later execute the native media controls.
Optional font fallback, WOFF/color glyph extras, OCIO and arbitrary plugins are
not selected. macOS SDK/zlib/compiler/Homebrew build tools remain actual host
inputs, not source-pinned binary outputs. Review the resulting library closure
and licenses during native qualification before redistribution.

Use a separately selected **local tap**, so installation does not depend on
Homebrew accepting a loose formula path. After reviewing the packet:

```sh
brew tap-new egohygiene/aniflow-local
brew --repository egohygiene/aniflow-local
```

Copy the exact reviewed `aniflow-ffmpeg@8.0.1.rb` into the returned tap's
`Formula/` directory with no replacement of an existing formula, then:

```sh
brew install --build-from-source egohygiene/aniflow-local/aniflow-ffmpeg@8.0.1
brew --prefix egohygiene/aniflow-local/aniflow-ffmpeg@8.0.1
```

If that local tap/formula already exists, inspect/reuse the exact reviewed one;
do not overwrite unrelated files or create a remote tap. These commands are
authored, NOT RUN. The formula is keg-only and does not replace PATH's FFmpeg.
Local tap creation/source build are explicit network/compiler/package-manager
operations for the later operator session, not effects of Aniflow's packet.

Use the returned prefix's actual `bin/ffmpeg` and `bin/ffprobe` with the new
`video prepare-source ffmpeg-bind` command to write a request with exact
expected paths/bytes. Then run doctor and source/resource/capability checks.
See the [binding guide](https://github.com/egohygiene/aniflow/blob/main/docs/ffmpeg-tool-binding.md).
A version/filter list is not codec, full-media, GPU, quality or OS qualification.

The compiled codec build is GPL-2.0-or-later, separately licensed from Aniflow's
MIT Rust source. Retain all notices and complete corresponding source under the
existing package/release owner before any redistribution. Actual Homebrew/native
builds, complete library closure, package/tap publication and coordinated
releases remain the final Flow88 / Aniflow302 pass. Model acquisition is separate.
