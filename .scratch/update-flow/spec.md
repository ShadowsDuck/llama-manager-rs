# Update flow: clearer states, post-update toast, rate-limit-aware checks, digest gate

Status: ready-for-agent

## Problem Statement

The Updates card uses awkward labels: after a check the subtitle says "You are up to date." while the button still says "Check for updates", and the card never tells the user what changed after an update. Rapidly pressing Check for updates hits GitHub's rate limit (403), after which the card keeps failing for up to an hour even across restarts and reinstalls because the limit is per IP and the app has no cache or cooldown. A release without a usable SHA-256 digest can currently be downloaded and installed manually without verification.

## Solution

The Updates card shows state in its subtitle and button: Up to Date can be pressed to check again, a newer version shows Update available. with Download, downloading shows Downloading..., and a staged update shows Install. A release without a usable digest shows only a verification message and Open release page. After the app has actually updated, one toast says Updated to vX.Y.Z with a What's new button that opens that release's page. Update checks try the cheap GitHub release redirect first, cache successful results in a bootstrap-directory state file for 5 minutes, and honor GitHub's rate-limit headers before calling the API again. Nothing from item 4 (executable size) is part of this work.

## Implementation Decisions

### Updates card labels and subtitles

- Primary button by phase:
  - Idle and Error: `Check for updates` (enabled unless updates are unsupported on this platform/build)
  - Checking: `Checking…`, disabled
  - UpToDate: `Up to Date`, enabled; pressing it checks again (`Checking…`, then back to `Up to Date` if still current)
  - Available with a usable digest: `Download` (no version, enabled)
  - Available without a usable digest: no primary button; only `Open release page`
  - Downloading: `Downloading...`, disabled; percentage stays in the download toast only
  - Staged: `Install`
- Subtitle by phase:
  - Idle, Checking, UpToDate: `Current version of the application.`
  - Available with a usable digest, Downloading, Staged: `Update available.`
  - Available without a usable digest: `This update can't be verified. Download it from the release page.`
  - Error: the error message replaces the subtitle as before; the Open release page button remains
- Auto-update with a usable digest still moves from Available straight to Downloading; without a usable digest it logs the skip and leaves the card at the verification message with only Open release page.

### Digest gate

- Per ADR 0003, `has_usable_digest() == false` (absent or malformed digest) means no Download and no Install from inside the app. The old unverified manual install path and its warning texts are removed; the download/stage functions also reject a missing or malformed digest.
- A size mismatch or wrong hash still aborts without touching the executable, as before.

### Install wording

- Staged primary button: `Install`.
- Confirmation dialog when a server is running: title `Install update`, description keeps the running-server count and says installing stops it and applies the update, confirm button `Install`.
- Staged toast: title `Update vX.Y.Z is ready`, subtitle `Install to apply it.`, buttons `Not now` and `Install` (no release-page button in this toast).
- Restart failure toast title becomes `Install Failed`.

### Post-update toast and `last_run_version`

- The updater owns a state file in the bootstrap directory beside `settings.json`, written atomically via a temp file and rename. Missing or corrupt file is treated as empty and rewritten on the next save.
- `last_run_version` is stored in that state file, not in `AppSettings`.
- At startup, before the 30-second `.old` cleanup starts, and only when `updates_supported()` is true, compare the running crate version with `last_run_version` using the existing version comparison:

| Case | Action |
| --- | --- |
| Current is newer | Mark the post-update toast pending, record current version |
| Equal | Nothing |
| Current is older (downgrade) | Record current version quietly, no toast |
| No stored value and `.old` exists | Mark the post-update toast pending, record current version |
| No stored value and no `.old` | Record current version quietly |

- The toast shows once per launch until dismissed: title `Updated to vX.Y.Z`, subtitle `See what changed in this release.`, buttons `Dismiss` and `What's new`.
- `What's new` opens `https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/v{current_version}` in the browser through the existing URL opener and logs the outcome. The URL is built from the running version, not stored.
- The app uses its in-app GPUI toast stack, not Windows native toast protocol activation.

### Update check flow, cache, and rate limit

- The same bootstrap-directory state file holds the update check cache: latest release data (tag, release URL, asset download URL, size, digest), `checked_at`, and `retry_at`. The cache never stores an UpToDate/Available phase; each read compares the cached release against the running version so an update is never reported after the app has already updated. Existing state files that still contain a removed `etag` field must load normally.
- Only successful checks are cached. Clicking Check again within 5 minutes reuses the cached result without a network call. A failed download or failed digest verification clears the cached release so the next check fetches fresh data.
- Redirect-first check: request `https://github.com/ShadowsDuck/llama-manager-rs/releases/latest` without following redirects and read the tag from `Location`. Tag equal to or older than current is UpToDate without calling the API. Newer tag needs the API for asset details (digest, size, download URL).
- If the redirect cannot provide a parseable tag, fall back to the API.
- API request sends `User-Agent` and GitHub JSON `Accept`; a successful `200` response stores the release data and check time. No `If-None-Match` or `304` handling is used.
- `retry_at` blocks only API calls, never the redirect check. Before `retry_at`, the redirect check still runs; a newer version that still needs the API is shown as the rate-limit error with Open release page.
- Rate limit responses (`403`/`429` that indicate a rate or abuse limit):
  - With `retry-after`: `retry_at` = now + that duration.
  - Without it, when `x-ratelimit-remaining` is `0`: `retry_at` = `x-ratelimit-reset` timestamp.
  - Otherwise: `retry_at` = now + at least 1 minute.
- A `403` that is not a rate limit is shown as a normal error. Normal errors keep the existing `Update check failed: ...` message and Open release page link.
- Rate-limit subtitle: `GitHub is temporarily limiting update checks. Try again later.` No countdown. The button is disabled only while a check is in flight.

## Testing Decisions

- Unit tests on the updater own: primary label/disabled/subtitle mapping for every phase and digest state; unavailable-digest hiding Download/Install and offering only Open release page; download/stage rejecting absent and malformed digest; `last_run_version` comparison table including missing and corrupt state files; state file atomic write; redirect `Location` tag parsing; cache reuse within 5 minutes and stale behavior; rate-limit header parsing (`retry-after`, `x-ratelimit-reset`, neither, non-rate-limit 403); cache not reused when `checked_at` is in the future; legacy state files with an `etag` field still loading; cache clearing after download or digest failure.
- Headless UI tests cover the Settings updates card states and button labels, the post-update toast buttons existing and Dismiss hiding it, and the staged toast showing Not now and Install.
- Opening the real release page in a browser and a real GitHub redirect/update/restart are manual checks.

## Out of Scope

- Reducing the executable size (item 4).
- In-app release notes; the toast opens the GitHub release page instead.
- Native Windows toast notifications and protocol activation.
- A countdown or exact retry time in rate-limit messages.
- Changing auto-update intervals or the auto-update preference.

## Further Notes

- Grilling decisions: Q10–Q16 in the session; ADR 0003 records the digest policy change and updates `.scratch/app-updates/spec.md`.
- Existing `.scratch/app-updates` tickets stay as history; this spec supersedes the affected card labels, check policy, and update-check flow.
