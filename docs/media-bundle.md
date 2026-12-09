# Selected accepted media bundles

A media bundle copies an explicit subset of current accepted finishing variants
into a new private local root. It does not encode, measure, download, sign or
upload anything. Integrity completion applies to exactly the selected subset;
it does not establish that every project-required variant exists or that the
project is ready to publish.

Use the [request example](contracts/examples/media-bundle-request-v1.example.json)
with a current variant-coordinator run and 1..16 stable selected variant IDs.
Public metadata uses the existing explicit posting metadata fields. No caller
artifact path, accepted flag or supplied file digest can replace the coordinator's
opaque current acceptance view.

```sh
aniflow --json video bundle plan --request bundle.json
aniflow video bundle create --request bundle.json --bundle-directory /absolute/new/bundle
aniflow --json video bundle status --bundle-directory /absolute/existing/bundle
```

The new root must be absent, with an existing canonical parent. It must be
disjoint from the coordinator, accepted clean-parent run, native child runs,
selected mapped artifacts and any selected QC directories. The initial writer
uses the existing Unix local-storage backend. Keep the complete root private:

```text
bundle/
  private/
    request.json
  public/
    variants/
      branded.mp4
      clean-share.mp4
    bundle.json
```

**Share only the validated complete public/ folder.** private/request.json contains local input paths and QC
references and stays local. No native logs, private producer requests, keys,
fonts, models, logos or certificates are copied. Artwork/provenance URLs are
explicit supplied metadata; they are neither fetched nor verified proofs.

The initial bundle admits only current accepted H.264 MP4 variants exposed by
the coordinator, including its supported caption bridge. The clean archival
master remains in its original accepted parent and is not copied into this
packet. Sidecar captions, arbitrary media and full archival/proof packaging
remain separate work. The variant ID determines the fixed relative
variants/<id>.mp4 name, independently of private input locators.

Before copying, the owner reobserves the current native child and clean parent,
exact effective native binding, mapped-copy receipt, actual media hashes and
acceptance. Every selected member must be accepted; one missing, stale or
unsupported selection refuses. Exact parent binding must agree across members.
The manifest records stable IDs/roles, actual sizes/SHA-256, dimensions, exact
clocks, audio/metadata facts and acceptance/binding references. The accepted
native binding transitively includes exact owner request/configuration/provider
and resolved plan; its digest is not labeled a standalone configuration hash.

Optional final_audio_qc entries select existing pinned complete-final-file
audio receipts. Their current owner performs read-only verification, including
retained native signal acceptance and complete PCM/tool/source identities. The
bundle requires the exact native child completion and final media subject,
normalizing only the coordinator's mapped-copy locator. Selected subwindow
receipts and receipts for an earlier master or another encode refuse. The
public projection contains measurement units and measured-or-unavailable values
with receipt/configuration/intent digests. No decoder, meter or new QC child
runs. Missing QC stays pending for audio-bearing members; an actual silent
member records that accepted fact without inventing audio measurements.

Copying does not sanitize or rewrite encoded metadata. Each member retains its
native owner's public scope summary, including any explicit preserved or
unsupported scope. Destination/metadata requirements and later posting review
remain pending; the public/ name is an allowlisted packet projection, not a new
sanitation, credential or signal-absence claim.

Existing retained native media acceptance, exact file integrity, numeric audio
observations, destination goal checks and genuine creative/audio/visual review
are separate gates. This checkpoint performs no goal evaluation or human review.
publication_ready remains false, native_qualified remains false, and publication
authority remains none even when every selected copy is intact. Actual account
posting and any later release/upload need their separate explicit handoff.

Creation uses create-new files, regular nonsymlink source reads, private directory
permissions, exact pinned copies and actual destination-filesystem reserve
checks. The allowance is selected logical media bytes plus the actual private
request and a bounded 2 MiB manifest allowance; it is not allocated-block or COW
measurement. Copying preserves byte identity, so prior current QC remains bound
to the same final bytes.

public/bundle.json is the completion marker. It is fully written/synced in an
owned temporary file and published without clobber only after current owner/QC,
private selection, exact copied membership and hashes are rechecked. Media and
request files survive precommit failure; incomplete temporary marker bytes are
ephemeral metadata. Cancellation before commit prevents completion. A committed
marker can remain if cancellation is observed afterward; status determines the
current integrity state rather than inferring it from the command's exit alone.

A missing marker with permitted partial membership reports incomplete even when
media files look present. Unexpected members, including unreconciled temporary
metadata after a hard interruption, refuse observation for manual inspection. The
initial checkpoint does not adopt or resume a partial packet: retain it for
review and select a fresh disjoint root. A completed status rederives current
producer acceptance, verifies exact private/public membership and canonical
manifest bytes, then rehashes selected media. Tamper, extra files, symlinks,
changed source/configuration/QC, missing members or an unreconciled writer refuse
current completion. Losing originals does not delete bundle bytes, but current
producer readiness can no longer be asserted.

The public manifest has no self-hash member cycle. Its bundle ID binds its
reconstructed plan; status reports the actual canonical manifest digest outside
the document. These are integrity references, not signatures or authorship proof.

See [request](contracts/media-bundle-request-v1.schema.json),
[plan](contracts/media-bundle-plan-v1.schema.json),
[manifest](contracts/media-bundle-manifest-v1.schema.json),
[status](contracts/media-bundle-status-v1.schema.json) and
[validation limits](validation/aniflow-255-selected-media-bundle.md).
Compiler, tests, schema engines, native/operator and release qualification remain
NOT RUN in this source checkpoint.

## Explicit archival and reviewed sidecar profile

The separate [archive profile](archive-media-bundle.md) adds opt-in accepted
FFV1 master and already attached reviewed SRT copies through v2 contracts and
`video bundle archive plan|create|status`. Existing v1 inputs, outputs, member
scope and commands above remain unchanged. Both profiles keep current native
owner authority, exact selected integrity and publication approval separate.
