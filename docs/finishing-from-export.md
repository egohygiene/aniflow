# Finish an existing accepted export

The explicit `video variants from-export-plan` and `from-export-prepare`
commands navigate a current accepted native export back to its retained clean
master, then generate an ordinary finite finishing request. They launch no media,
extract no frames, acquire no models and request no upscale. Subsequent
`video variants plan/run/status/resume` keep all existing native acceptance.

Supported roots are current accepted assembly/source recipes and native
[source-video imports](source-video-import.md) with one clean master, and fixed native destination-video, share, text/PNG branding or caption
delivery children with their exact accepted parent references. Navigation is
limited to eight owners and rechecks every current completion/plan. Select the
actual exported artifact ID and original source-lineage ID; ambiguity refuses.
An arbitrary MP4 file, loose media or saved success-looking JSON is not accepted
evidence. Metadata-only remux/gain and foreign exports without the retained
native clean parent remain outside this initial navigation profile.

The closed request `aniflow.finishing-from-export-request/v1` carries
`exported_run_directory`, `exported_artifact_id`, `original_source_id`
and `settings`. Settings select an existing explicit coordinator schema,
delivery/tools, output root, provider executable, individual variant rows and
the applicable optional creator/caption/share/clean-delivery settings/review.
The source root, exact master and owner hashes are derived from current native
evidence; no caller path may manufacture those subjects.

```sh
aniflow --output json video variants from-export-plan --request from-export.json
aniflow --output json video variants from-export-prepare --request from-export.json --output-directory /absolute/private/new-finishing-packet
aniflow --output json video variants plan --request /absolute/private/new-finishing-packet/finishing-request.json
aniflow --output json video variants run --request /absolute/private/new-finishing-packet/finishing-request.json --run-directory /absolute/private/new-variants-run
```

Preparation writes only two fresh private files, with receipt last. Existing or
partial packets are not overwritten/adopted. All sources/assets/tools/output
roots stay disjoint. Captioned settings require the genuine preview/declaration
for that same retained master/compositor; the command creates no approval.
The final variants are encoded directly from the retained master and preserve
their native exact clock/audio/QC/byte-cap requirements.

Source and refusal controls are authored; compiler/tests/schema/native/media/
Mac execution are NOT RUN. This is accepted-export navigation. Foreign MP4 files first need the separate
native import owner; navigation grants no creative review, publication or
release qualification.
