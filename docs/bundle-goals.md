# Selected bundle audio and destination goals

The explicit goal-bundle profile records current final-file audio comparisons
and supplied dated destination requirements alongside selected accepted media.
It does not measure, normalize, encode, replace media, approve a song or post.

Use a valid existing v1 variants request or v2 archive request inside bundle.
Each goal selects one of that request's current variant IDs and an explicit
audio policy, destination profile, or both. Duplicate/unselected IDs refuse.
The source selection remains valid under its own version and retains every
existing native/review/QC gate. A stale base receipt cannot be bypassed by a
new goal receipt.

The four v3 contracts and `video bundle goals` commands are additive. Existing
v1/v2 contracts, identity tags, command routing and current packet readers stay
unchanged. The new packet keeps the same fixed selected media slots with empty
archive/sidecar directories when unused.

## Select current whole-file QC

goals[].final_audio_qc is a separate explicit directory/digest selection.
It does not replace, alter or implicitly borrow bundle.request.final_audio_qc.
Leave the old array empty when only the new goal observation is wanted.
Its existing final-QC owner must reproduce the exact current native child,
completion, artifact, complete audio/clock and measurement configuration.
Only the mapped-copy locator is normalized in the subject join; media hash/
bytes, native acceptance, profile, audio packets and all clocks remain exact.

Audio-policy assessment admits either:

- complete decoded audio with no nonpresented decoded AAC tail; or
- the existing owner-validated ExactPresentedAudio view of the entire accepted
  presented interval, with its current PCM/sample/temporal/tool evidence.

This profile creates neither view nor receipt. Prepare needed final QC through
the existing [final audio QC](final-video-audio-qc.md) owner first. An arbitrary
excerpt, guessed duration, earlier source/master meter or matching loose file
does not qualify. A decoded meter containing nonpresented tail samples remains
unavailable for audio goals unless the exact full presented view was selected.

A missing goal receipt leaves the selected audio policy pending. An accepted
silent subject is explicitly unavailable for audio comparison; silence is not
invented loudness. Supplied missing/stale/invalid receipts refuse the operation
rather than becoming pending success.

## Inspect goal results

The existing audio-policy owner compares measured or reason-coded unavailable
LUFS/true-peak quantities with the selected explicit goal and tolerance. Values
are not defaulted or changed. The existing destination owner evaluates current
accepted media and supplied dated requirements, using selected final QC when
available. No network lookup establishes current platform policy.

The public goals list distinguishes pending, matches, outside_target and
unavailable. Individual audio checks retain units, measured/unavailable values,
bounds and exact existing-owner states. Destination results retain their actual
disposition/check IDs/states and explicit evaluation date. Policy/requirement/
assessment/QC configuration digests bind the result without publishing private
purpose/checker text, input paths, full native records or unselected details.

The source_bundle_plan is the unchanged selection owner's projection. Its
legacy QC/goal fields describe only that input owner's selection; the separate
v3 goals list owns these new comparisons. Archival-master/SRT members retain
their existing pending goals/review scope. Per-variant matches do not qualify a
master, every required output, meter accuracy, musical quality or publication.

## Run the explicit profile

Start with the [synthetic request](contracts/examples/media-bundle-request-v3.example.json).
Its numbers/dates are examples, not recommended platform defaults or current
requirements. Supply actual current native paths/receipt pins and chosen goals.

```sh
aniflow --json video bundle goals plan --request bundle-goals.json
aniflow video bundle goals create --request bundle-goals.json --bundle-directory /absolute/new/goal-bundle
aniflow --json video bundle goals status --bundle-directory /absolute/existing/goal-bundle
```

The root must be fresh and disjoint from all source/native/manual/QC inputs.
Keep the complete root private; share only validated public/. Explicitly
selected SRT words and supplied public metadata retain their existing scope.
Goal configuration, private checker/purpose text and receipt locators stay in
private/request.json.

Current source/goal/QC authority is reobserved before the final marker and on
completed status. Changed media, review/receipt/configuration, goal selection,
supplied requirements or file membership invalidate affected current integrity.
Logical storage includes actual selected bytes, actual private request and a
bounded manifest allowance, without adding source-plan allowances again.

The completion marker establishes exact selected media plus current goal
observations, even when a goal is pending, outside or unavailable. These
inspectable results never set publication_ready or native_qualified true.
The stricter existing posting package still requires its own matching preflight,
metadata scope and genuine exact-subject declaration. No posting gate is weakened.

See the [request](contracts/media-bundle-request-v3.schema.json),
[plan](contracts/media-bundle-plan-v3.schema.json),
[manifest](contracts/media-bundle-manifest-v3.schema.json),
[status](contracts/media-bundle-status-v3.schema.json) and
[validation limits](validation/aniflow-255-selected-final-audio-goals.md).
Native/Mac/media/operator, model, CI, compiler/tests/schema and release checks
remain NOT RUN under the implementation-first deferral.
