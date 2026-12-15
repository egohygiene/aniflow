# Explicit managed configuration capture

Source reconciliation under Flow88, retaining Aniflow302/Flow171 managed setup
and stale-input/refusal scope. Baseline: 6a49029acdb443e3746c143c50e4db9ecd860db8.

The former loader checked path metadata, then used an ordinary File::open and
parsed its later bytes without descriptor/final identity comparison. A regular
file could be replaced between those operations; a FIFO substitution could
block before the bounded read. The selected explicit settings were not frozen
by the loader's existing length check.

The same owning resolver now captures one bounded stable descriptor with Unix
NOFOLLOW/NONBLOCK/CLOEXEC admission and pre/open/post identity/length comparison.
No automatic fallback, installation, native execution or configuration
discovery is added. Four authored controls cover exact Unicode-path bytes,
pre-open oversize refusal, same-size replacement, symlink and FIFO substitutions.

Source and Git/file inspection only. Compiler/build/tests/fmt/lint/schema
engines/native/media/model/host/dependency/download/install/CI/release are
**NOT RUN/deferred**. These controls must be run in the final session. Existing
broader managed/runtime/quality/platform/release acceptance remains open.
