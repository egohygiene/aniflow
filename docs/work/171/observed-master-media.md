# Observed master media helpers

Source checkpoint for egohygiene/flow#171 A4. The existing master-finishing kernel now delegates fixed complete-video arguments and postflight to crate-private functions in the same native media owner. The current RGB frame-hash entry point delegates to an internal fixed-filter helper without changing its filter.

The master-finishing request, accepted clean-parent rule, operation schema, provider/runtime, artifact roles and native gates remain authoritative. No raw file becomes an accepted master through this refactor.

Controls: existing argument, framehash, metadata and temporal controls remain authored. No compiler, formatter, test, schema engine, native media, CI, installer or release execution was performed under the maintainer's deferred sweep agreement.
