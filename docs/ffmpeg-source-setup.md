# Exact FFmpeg source setup

```sh
aniflow --output json video prepare-source ffmpeg-plan
aniflow --output json video prepare-source ffmpeg-setup --output-directory /absolute/private/ffmpeg-setup
```

The public `toolchain::ffmpeg_source_setup` owner embeds the source recipe in
the independently installed Aniflow binary. Planning performs no I/O/native
invocation. Setup writes only a fresh private recipe packet, with receipt last;
existing/partial folders are never adopted or overwritten. It never downloads,
builds, invokes brew, installs or registers a tool.

See the packaged [operator guide](../packaging/homebrew/FFMPEG-SOURCE-SETUP.md)
and [source manifest](../packaging/homebrew/ffmpeg-8.0.1-source.json) for verified
upstream Git pins, the selected GPL codec-build license, retained notices,
compiler/system-input limits and the later explicit Homebrew build/doctor path.
No binary digest is claimed until an actual build produces those bytes.
The recipe is a macOS source profile, not a published tap or qualified installer.

All source/build/native/Homebrew controls are authored, **NOT RUN**. The existing
Aniflow302 / Flow71/72/88 final acceptance and publication order is unchanged.

Current source packet v2 adds pinned FreeType/HarfBuzz/zimg for the selected
finite finishing filters and retains all earlier no-effects boundaries. After
an explicitly selected local-tap build, [bind the actual tools](ffmpeg-tool-binding.md)
into a fresh private request with expected byte pins. Actual Homebrew/build/
filter/media/host qualification remains deferred; no source formula is a release.
