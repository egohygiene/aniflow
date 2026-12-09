# Share a genuinely reviewed caption program below 105 MB

The explicit share request v2 composes supplied reviewed captions directly from
the current accepted clean FFV1 master. It supports plain captions or the
existing combined top creator-text profile, without consuming an earlier H264
captioned/branded output. Every attempt starts from that same master.

The existing share owner still chooses the two-pass bitrate, copies accepted
AAC-LC packets or preserves actual silence, checks complete clocks and native
metadata/decode, and measures the actual final file. Success requires fewer
than 105,000,000 bytes, or a lower explicitly selected cap. The budget estimate
is not a size guarantee; exhausted retries or an impossible quality/audio
allowance fail while retaining private attempts.

## Prepare the exact request and genuine preview

Start from the [synthetic v2 field-shape example](contracts/examples/share-video-request-v2.example.json).
Replace its tool/source/font paths and digests with actual current local
evidence. Its dummy declaration and preview hashes grant no native acceptance.

The existing share configuration remains v1. Set its watermark to null because
the selected caption program owns any combined creator text. Its tools must
exactly equal captions.request.configuration.settings; combined creator tools
must match too. The v2 share cap may be lower than 105 MB but cannot exceed it.

captions.request uses existing native caption request v2 for plain master
burn-in, or v3 for combined creator text. Caption configuration stays v2.
For plain captions omit creator_text from the nested native request; its old
schema rejects that field even null. For combined captions retain the explicit
top_left/top_right selection and existing single-line/static-metric/16 px gap
limits. Bottom branding is not silently moved, and image overlays are not
supported by this profile.

Save the nested captions.request object as a separate caption-preview.json,
then use the ordinary caption preview commands:

~~~sh
aniflow --output json video captions preview-plan --request caption-preview.json
aniflow --output json video captions preview-run --request caption-preview.json --output-directory /canonical/private/previews
aniflow --output json video captions preview-status --run-directory /canonical/private/previews/ACTUAL_RUN
~~~

Inspect the actual rendered frames. Supply your genuine ManualReview for the
current preview context and subject, then set captions.preview_run_directory
and captions.declaration to that exact accepted run and declaration. The code
never creates an approval for you. Source, reviewed SRT, either font, text,
style, tools, renderer or preview changes invalidate incompatible evidence.
Words and timing remain the existing separate supplied-lyrics review owners.

## Plan, encode, resume and inspect

The existing thin share commands accept the explicit v2 request:

~~~sh
aniflow --output json video share plan --request reviewed-caption-share.json
aniflow --output json video share run --request reviewed-caption-share.json --max-mb 105 --output-directory /canonical/private/shares
aniflow --output json video share status --run-directory /canonical/private/shares/ACTUAL_RUN
aniflow --output json video share resume --request reviewed-caption-share.json --max-mb 105 --run-directory /canonical/private/shares/ACTUAL_RUN
~~~

Use the actual returned native run directory. Resume requires exact compatible
source, compositor, review, policy and native plan; it does not adopt arbitrary
old statistics. New attempts get new owned snapshots and statistics. The
exclusive decimal cap is measured after the complete MP4/faststart work; no
truncation, shortening, frame-rate change, silent audio drop or AAC reencoding
is used to force the file under it.

The identical existing selected_filter program is used in pass one, pass two
and every retry: master RGB/range conversion, optional selected creator text,
then supplied captions. SRT/font inputs are explicit and pinned; cue/font/text
snapshots are bounded, retained privately and checked around both passes.
Changing words or preview bindings changes the complete filter identity even
when filenames and filter grammar stay the same.

## Select finite project outputs

Coordinator v5 with project v4 can select captioned_share or
watermarked_captioned_share and same-family non-share captions. Exactly one
plain OR combined compositor family uses its genuine current caption_review.
A plain review is not reused for a combined program. Clean delivery and
ordinary creator/share siblings remain independent explicit selections.

The existing opaque accepted-variant handle and final-video observer retain
current native authority. The share report/status use their explicit v2 tags;
the report records actual attempts, complete bytes, current caption operation
and native media evidence. Saved JSON, a supplied declaration, a successful
process exit or a file alone never grants acceptance.

## Bounds, privacy and retained acceptance

Share requests stay bounded to 64 KiB. Only the explicit native share operation
v2 has a 2 MiB admission ceiling; legacy v1 stays at 256 KiB. Existing shared
provider configuration/invocation behavior is unchanged, and the finite
coordinator plan remains 2 MiB total. A large nested selection can therefore
refuse before any work. All attempts, font/cue/input copies, logs, reports and
selected reserve are budgeted through existing cooperative storage owners.

Native request/SRT/font paths, cue words, declarations, reports and retained
statistics are private local evidence. Public bundle projection stays with its
existing owner; no font redistribution, signing, proof or publication is added.
The inherited source-port/container declarations and Unix runtime remain
existing owner scope, not new format/platform qualification.

A genuine preview authorizes compositor candidate generation. It does not
approve low-bitrate text readability, complete-file musical/visual quality,
delivery-platform behavior or publication. Real native/runtime/recovery and
Mac checks remain open. Compiler, tests, formatting, Clippy, official schema
engines, native/media/model/CI and release execution are NOT RUN.

See the [source validation record](validation/aniflow-254-reviewed-caption-share.md)
and [proposed ADR0043](decisions/ADR-0043-reviewed-caption-share.md).
