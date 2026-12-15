# Managed cache defaults — source reconciliation

Owner: Flow88; retained Aniflow302/Flow70/71 setup/configuration/install scope.
Starting main: 6a49029acdb443e3746c143c50e4db9ecd860db8. This follows the explicit configuration
capture checkpoint without altering its no-fallback behavior.

The previous default resolver required HOME before inspecting Linux XDG_CACHE_HOME
or Windows LOCALAPPDATA. It therefore failed with a valid independent platform
cache root and absent HOME. Empty/relative XDG values were also converted into
a working-directory-relative selection, contrary to the platform base-dir rule.

The private pure selector now evaluates valid platform roots first, uses HOME
only for a required absolute fallback, treats empty product override as unset,
and preserves explicit nonempty product-relative overrides and the Mac native
Library/Caches default. Config/CLI priority remains in the existing owner.
There is no directory creation, download, implicit repair or ready claim.

Six authored pure-selector controls avoid process-global environment mutation.
Compiler/build/tests/fmt/lint/schema/native/media/model/host/download/install/CI/
release remain **NOT RUN/deferred**. Pure path cases and source inspection are
not actual Mac, Windows, provider, installer or offline qualification.
