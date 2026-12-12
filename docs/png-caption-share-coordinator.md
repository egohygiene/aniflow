# Select PNG-caption full/share variants and package them

Coordinator request v9 / project v8 selects `watermarked_captioned_share`
and optional `watermarked_captioned`, `watermarked_share`, `watermarked`,
`clean`, `clean_share` siblings. Each requested ID/path is explicit.
One genuine PNG-caption preview/review binds only that same compositor family.
Plain caption outputs require their own family/review. No Cartesian outputs,
automatic approvals, text-size changes or hidden intermediate recompression occur.

The combined share uses [share v4](png-caption-share-video.md); PNG-share stays
share v3, full PNG captions stay caption v4, and clean/PNG-only siblings retain
their existing native owners and independent request identities. All encodes
read the accepted clean master directly. A clean H264 sibling requires its
explicit existing clean-delivery configuration. Exact share cap is applied
after selected rendering/muxing: the final file is below105000000 decimal bytes.

Use existing `video variants plan/run/status/resume` with
[the closed synthetic request](contracts/examples/finishing-coordinator-request-v9.example.json).
Example paths/review/owner digests are synthetic placeholders; derive real owner
hashes from selected settings or use
[accepted-export request preparation](finishing-from-export.md) with explicit
coordinator schema v9. No example declaration is a real approval.

The existing `media_bundle` selected-member owner consumes opaque current
`coordinator::accepted` variants, rechecks native owner/source/final-byte pins
and copies exactly those bytes. It already supports these declared roles;
no parallel bundle engine or looser source import is added. Bundle v2 can
independently select retained archival master/reviewed SRT; bundle v3 joins
current final-file QC/destination goals/proof sidecars through its existing
subject checks. Signatures/OTS follow final rendering/remux/QC/size/hash.
Private requests, local paths, fonts/models/keys and approval records do not
become public package members. Current copies preserve the native cap; no later
media mutation may silently inherit the old QC/proof identity.

Source/contracts and synthetic controls are authored, NOT RUN. Accepted media,
full audio/creative review, optional proof trust, Mac/platform qualification
and coordinated releases remain the final pass. These schemas declare no green
release matrix or publication authority.
