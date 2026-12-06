# #251 finite finishing variant planning checkpoint

Prepared against current main `c6ec54f2c9028886b0440b4ab91b61e57ccd3ada`
after PRs #264–266 merged. Those managed RIFE/Upscayl/resource changes remain
unchanged. This is a source checkpoint under #251, not complete issue acceptance.

The existing finishing library owns one bounded read-only variant request and
private plan, with thin `video finishing plan-variants --request` delivery.
Current native final-video observation supplies the original and independent
clean archival master. Exact selected combinations, safe separate mappings,
per-media/output identities, compatible encode-intent grouping, ordered
owner/review requirements and exclusive share bounds are represented.

Twenty-two meaningful Rust unit cases and one CLI parser case are authored:
finite subsets and independent roles, source/master isolation, closed/limited
requests, unsafe/colliding paths, selective configuration and parent
invalidation, output/encode grouping, identical two-pass filter intent,
exclusive bounds, audio preservation and absence of earned output/review state.
The pure resolver's fixtures are explicitly synthetic. A public-path refusal
case uses short non-media placeholder bytes and verifies no state is created.

The managed execution environment failed to start. No local tests, compiler,
formatter, Clippy, schema check, native tool, media/model, GPU or operator
workflow has run for this checkpoint. Existing hosted-CI guards are preserved;
the first source head's Workflow expressions check passed and canonical CI was
skipped by its opt-in guard. This supplies no compiler/test qualification.
The explicit #64 deferral is retained; no manual qualification was dispatched. Qualification must be reported
from actual later check results rather than inferred from authored tests.

## Retained acceptance

- #251 still needs the native per-variant coordinator, fixed child evidence,
  cancellation/resume, compatible accepted reuse, required-failure aggregation,
  and actual variant-specific complete-file/hash/byte/review acceptance.
- #252/#254 retain typed branding/share implementation and exact composed argv;
  their declared configuration digests are explicitly unadmitted here.
- Existing captions do not yet supply fused finishing from a clean master;
  no extra intermediate lossy encode is silently introduced.
- Original/clean-master preservation is required. An independently admitted
  exported-video entry and broader finishing policies remain future work.
- Peak scratch/candidate/retry space and free-space admission remain pending
  native resource owners; retained-output caps are not measured peak disk.
- Existing #64, native/consumer/flow acceptance and known alignment
  cancellation/start-marker failure remain open. No real media, provider/model
  acquisition, license/key choice, operator review, signing, upload or release
  is performed or inferred. ADR-0025 remains proposed.
