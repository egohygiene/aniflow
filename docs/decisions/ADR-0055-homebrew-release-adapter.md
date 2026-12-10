# ADR-0055: Derive Homebrew adapters from exact verified native release assets

- Status: Proposed
- Date: 2026-12-10
- Approval: null
- Owner: aniflow
- Related: #302, Flow #71/#78, ADR-0054

## Context

The desired Homebrew journey needs real target assets and checksums while the
product version still comes only from Cargo. Existing native archives already
contain the executable, compiled release descriptor and contracts. A formula
must not silently substitute moving FFmpeg/model dependencies or imply native
qualification.

## Proposed decision

Keep a repository-owned adapter under the existing release tooling. It first
uses the existing verified signed bundle gate, then rechecks every selected
archive, build/source identity, executable, descriptor and member inventory.
It generates a target-specific formula and a separate exact adapter record.
Output is new and outside the checkout; the original signed bundle is not
modified or resealed. Native targets are explicit, unique and nonempty.

The formula installs only the archive and retained contracts. It performs no
post-install acquisition or user-cache cleanup. Media still needs exact
FFmpeg/ffprobe8.0.1 and selected tool/model/runtime qualification. Optional
Homebrew contract tests examine the compiled descriptor; those tests do not
process media or fetch models.

## Consequences

A future tap PR has actual reviewable URLs and checksums without guessed assets,
second version authority, private keys or embedded user state. Publication and
Homebrew/native checks remain separate. Installing one keg does not grant
Flow's media approval or protect an external Homebrew version from cleanup;
current suite registration/readback must bind exact retained provider bytes.

Source-only placeholder formulas, moving runtime dependencies and automatic
model downloads during installation are rejected alternatives. This proposal
and all executable checks remain unratified/deferred until reviewed.
