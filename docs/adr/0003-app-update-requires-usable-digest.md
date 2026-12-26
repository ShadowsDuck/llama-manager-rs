# An app update without a usable SHA-256 digest cannot be installed from inside the app

The app replaces and then runs its own executable, so installing an update it cannot verify is a risk worth refusing even though a release without a published digest is rare. We decided that a release without a usable `sha256:` digest (absent or malformed) cannot be downloaded or installed from the app: the Updates card shows only a verification message and an Open release page action. This replaces the earlier decision that a manual download could proceed after a visible warning.

## Considered Options

- Keep the manual unverified install path with a warning, and only fix the malformed-digest UX: rejected because it adds code and a second UI state for a case that should almost never happen, while still letting the app overwrite itself with an unverified file.
- Separate messages for absent versus malformed digest: rejected; one message covers both.

## Consequences

- `has_usable_digest() == false` means no Download and no Install anywhere in the app.
- Auto-update already required a usable digest; manual install now follows the same rule.
- The unverified install path and its warning text are removed.
- The `.scratch/app-updates/spec.md` decision that manual download may proceed without a digest is updated to match.
