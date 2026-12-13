# CPU target policy

The CPU target helper uses the established exact/minimum geometry decision and
same-aspect original-frame identity. An execute decision must equal the explicitly
selected native model scale2 or4. It never resizes, crops or chooses another model.

A minimum target that resolves to2x cannot silently use a selected4x model;
select the2x model or a different explicit policy. Forced already/above-target
1x/downscale remains refused. Already/above-target decisions preserve exact input
and do not inspect CPU runtime/checkpoint bytes. The explicit cpu_target_resolution recipe mode now binds initial and accepted
prepared-frame decisions, checks unchanged operation and skips neural component
observation on bypass. A changed execute operation refuses instead of fallback.
Managed source integration follows in the dependent checkpoint.

The pure geometry/resource controls are authored, not executed. No working model,
native ABI/quality, install or release is established. Proposed ADR0061 is null.

## Managed source selection

Managed settings may now combine explicit CPU selection and upscale_target.
Nonlaunching plans leave geometry/dependencies conditional and do not read
absent CPU prefix/model/catalog bytes. Explicit preparation observes the source
before neural acquisition. Already/above-target uses the existing source-bound
bypass packet and ordinary policy-only recipe; no CPU dependency is resolved.
Execute must match the selected native model factor before acquisition.

Explicit resource review uses the CPU observer schema and the same target
geometry policy. Bypass needs no CPU cache/acquisition demand; extraction,
mandatory tools, assembly and validator costs remain. This is source wiring,
not executed native/host/quality or installation qualification.
