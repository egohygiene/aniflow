# Homebrew adapter handoff

The authored generator consumes a real final signed native bundle and preserves
Cargo's version, exact tag/source, supported target set, archive SHA256,
executable SHA256, compiled descriptor SHA256 and member inventory. Existing
bundle/signature verification is mandatory before it creates output. A formula
or self-declared JSON field cannot bypass that owner.

Generated files are a reviewable aniflow.rb and
aniflow.homebrew-adapter/v1 record. URLs are constructed from the repository's
actual vMAJOR.MINOR.PATCH native archive names, never supplied Ruby fragments.
Target selection refuses duplicates, unsupported targets and missing assets.
The generator changes no bundle/source/tag/asset, performs no network download
or Homebrew command and publishes nothing. The existing signature verifier may
run as part of the explicit future adapter command.

The formula keeps the executable and all contracts in libexec, links the
executable into bin and exposes contracts through pkgshare. Its authored test
uses direct argv to read the compiled release contract only. No model, native
media probe or certificate is acquired. It does not run post-install setup,
silently select FFmpeg or remove external caches/runs during uninstall.

The native pipeline still requires exact FFmpeg/ffprobe8.0.1. Current curated
Upscayl requires real supported GPU/runtime qualification; plain source upscale
does not need RIFE. Aniflow's selected managed preparation can acquire exact
model/tool/license closures after explicit selection/approval, and manual
executable/model overrides remain supported.

The Homebrew channel remains unavailable until actual release assets and a tap
are published and checked. The suite owner must separately register/reobserve
exact current provider bytes, contracts and cohort, and bind media approval.
Homebrew opt symlinks can change on upgrade and cleanup can delete an older keg;
never equate an opt path with immutable retention. Prefer Flow-owned registered
copies when retaining long-running plans and review a changed registration.

Authored controls in scripts/test_homebrew_adapter.py cover target/contract
retention, absence of floating FFmpeg/post-install downloads, identity/duplicate
refusal and failure before output for an unsigned bundle. All compiler,
Python/Ruby/schema/test/release/signature/Homebrew/native/CI execution is
**NOT RUN** under the current deferral.
