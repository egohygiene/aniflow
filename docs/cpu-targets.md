# CPU target policy

The CPU target helper uses the established exact/minimum geometry decision and
same-aspect original-frame identity. An execute decision must equal the explicitly
selected native model scale2 or4. It never resizes, crops or chooses another model.

A minimum target that resolves to2x cannot silently use a selected4x model;
select the2x model or a different explicit policy. Forced already/above-target
1x/downscale remains refused. Already/above-target decisions preserve exact input
and do not inspect CPU runtime/checkpoint bytes. Actual native recipe integration
and managed source selection follow in dependent checkpoints.

The pure geometry/resource controls are authored, not executed. No working model,
native ABI/quality, install or release is established. Proposed ADR0061 is null.
