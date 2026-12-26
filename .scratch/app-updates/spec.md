# App updates: in-app check, download, and staged install

Status: ready-for-agent

## Problem Statement

People get Llama Manager RS by downloading the executable from GitHub. The app shows no version, never tells them a newer release exists, and updating means finding the release page, downloading the file, closing the app, and replacing the executable by hand. That manual step risks replacing the wrong file, leaves users on old releases without knowing it, and gives no safe way to keep the rest of their setup intact. The Settings page has no place for the app's own version or update state.

## Solution

Add an Updates card to Settings that shows the running version ("Llama Manager RS 0.1.0"), an auto-update toggle (default on), and one primary action whose label follows the update state: Check for updates, Download vX.Y.Z, Downloading N%, or Restart to update. Checking queries the latest stable GitHub release of the app. When a newer release exists, the app downloads the Windows x64 executable asset and stages it by swapping the executable on disk while the app keeps running. An app update can be installed from inside the app only when the release publishes a usable SHA-256 digest; without one, auto-update skips it and the card offers only the release page. A published digest is always verified. Once an update is staged, the app stops checking until the next launch, so a newer release never replaces the staged one. Nothing else is touched: **App settings**, the **App data directory**, models, backends, **Per-model profiles**, and logs stay as they are. The new version takes effect on the next launch, or immediately when the user presses Restart to update. Auto-update only automates the check, download, and stage; it never restarts the app. With auto-update off, no automatic checks happen and the user drives every step. If a **Server instance** is running, Restart to update asks for confirmation because restarting stops it.

## User Stories

1. As a user opening Settings, I want to see which version of Llama Manager RS I am running, so that I can report bugs and know whether I am current
2. As a user, I want a Check for updates action, so that I can ask for the latest release on demand
3. As a user checking while current, I want clear "up to date" feedback, so that I know there is nothing to do
4. As a user checking while a newer release exists, I want to see its version number and a Download action, so that I can decide to update
5. As a user downloading, I want progress, so that I know the app is working and how long it may take
6. As a user who downloaded an update, I want a Restart to update action, so that I can apply it when it suits me
7. As a user who ignores the restart action, I want the next launch to run the new version automatically, so that I do not have to remember
8. As a user with auto-update on, I want the app to check on launch and every 24 hours while it runs, so that fixes arrive without manual checks
9. As a user with auto-update on, I want the update downloaded and staged without clicks, so that only the restart remains
10. As a user with auto-update on, I want a visible notification and a persistent Restart to update action when staging completes, so that I know the update is ready
11. As a user with auto-update off, I want no automatic network checks, so that the app only contacts GitHub when I ask
12. As a user with auto-update off, I want the primary action to become Download when a newer release exists, so that the flow is one obvious button
13. As a user with a running server instance, I want a confirmation before Restart to update, so that I do not stop a server by accident
14. As a user updating, I want my settings, data directory, models, backends, per-model profiles, and logs untouched, so that an update never costs me configuration or data
15. As a user with a portable installation, I want the update to replace only the executable in that folder, so that the portable data stays portable
16. As a user on a slow or offline connection, I want the app to open normally and fail the check quietly when auto-update is on, so that startup is never blocked by the network
17. As a user whose check, download, or stage fails, I want a clear error and a link to the release page, so that I can finish the update manually
18. As a user in a read-only or protected folder, I want the stage to fail with a clear message instead of a half-replaced app, so that I can move the app or update manually
19. As a user, I want the updater to use only the Windows x64 executable asset, so that it never downloads an archive or a wrong build
20. As a user, I want a published SHA-256 verified and a mismatch rejected, so that a corrupted or tampered download never installs
21. As a user, I want the app to ignore prereleases and older tags, so that I am never offered a downgrade or an unstable build
22. As a user, I want to see update activity in Console Logs under an update category, so that I can diagnose failures
23. As a user, I want the auto-update preference to persist across restarts, so that I set it once
24. As a user upgrading from an older settings file, I want auto-update to default on, so that the new behavior works without editing anything
25. As a user on Linux or macOS, I want the version shown but no Windows executable offered, so that the app never downloads the wrong platform
26. As a developer running a debug build, I want update installation disabled, so that the dev executable is never replaced
27. As a user, I want the old executable cleaned up only after the new version has run for a short while, so that the install folder does not collect stale files while a failed start still has a backup
28. As a user, I want only one check or download in flight at a time, so that double clicks cannot corrupt the staged file
29. As a user who restarts to update, I want the new process to start reliably despite the single-instance guard, so that the app does not tell me it is already running
30. As a user, I want the Updates card to sit after the existing Settings cards without changing them, so that my current configuration remains where it is
31. As a user, I want the app to download or stage only releases that publish a usable SHA-256 digest, so that installs are never unverifiable
32. As a user with no usable SHA-256 digest, I want no in-app Download or Install and only the release page, so that I cannot run an unverified file
33. As a user whose new version fails during startup, I want the previous executable kept, so that I can recover manually
34. As a user with a staged update, I want the app to stop checking until I restart, so that it does not download a different version over the one waiting
35. As a user with a staged update, I want a clear message telling me to restart, so that I know why there is no Check action

## Implementation Decisions

- A new backend updater module owns the update domain. Its public surface covers version comparison, latest-release parsing and asset selection, digest verification, download orchestration, staging and rollback, stale-file cleanup, and restart handoff. The UI consumes an update state and a pure primary-action mapping from this module; no update logic lives in the render code.
- **App settings** gains an `auto_update` flag. It defaults to true when the field is absent so existing settings files opt in, and it is written through the existing settings save path.
- The Settings page gains one Updates card after the two existing cards. The existing cards, fields, and labels are unchanged.
- App state gains the update phase (idle, checking, up to date, available, downloading, staged, error), the last check time, and the auto-check timer.
- Update source: the GitHub REST latest-release endpoint for `ShadowsDuck/llama-manager-rs`, unauthenticated, with a User-Agent. The latest endpoint excludes prereleases.
- The running version comes from the crate version. The latest version is parsed from the release tag with an optional `v` prefix and compared numerically by major, minor, and patch. A non-semver tag is ignored. Only a strictly newer version counts.
- Asset selection accepts exactly the asset named `llama-manager-rs.exe`. No archive and no other platform asset. A missing asset is an error state with the release page link, not "up to date".
- The release page URL returned by the API is used for the error state and the manual fallback.
- Downloads reuse the existing HTTP download helper and its timeouts, retry/backoff, and partial-file behavior. The file is written beside the executable so the final rename stays on one volume.
- A usable published SHA-256 digest is required for any in-app installation. When the API exposes no digest or a malformed `sha256:` digest, the card offers only the release page and logs why nothing can be installed; no Download or Install action appears. Auto-update stages a release only when the digest is usable. A present digest is always verified, and a digest or size mismatch aborts the download and never stages.
- Staging renames the running executable to an `.old` sibling and moves the verified download into its place. On any failure the original name is restored before the error is reported. The running process keeps running from the renamed file. The `.old` slot holds at most one previous executable; staging a later update replaces it.
- The next launch runs the new executable. The stale `.old` file is kept for 30 seconds after the new process has a window, then deleted, so a version that fails during startup leaves the previous executable available for manual recovery. If the process exits before the delay, the next launch retries. A failed delete is logged and ignored. The app offers no in-app rollback; the `.old` file is the manual recovery path.
- Restart to update spawns the new executable and exits the current process. The new process carries a restart marker so the single-instance guard retries for a bounded period instead of reporting "already running" while the old process exits.
- Staging and installing touch only the executable file. They never write to the app data directory, settings file, models directory, backend installs, per-model profiles, or logs. The auto-update preference itself is saved through the normal settings path when toggled.
- If any **Server instance** is running, Restart to update opens a confirmation dialog first, because quitting stops it through the existing job containment.
- The Updates card shows the running version as "Llama Manager RS <version>", the auto-update toggle, a helper line, and one primary button. The primary action follows the state and mode: idle or up to date → Check for updates; checking → Checking… disabled; available with a usable digest in manual mode → Download vX.Y.Z; downloading → Downloading N% disabled; staged → Restart to update; error → Check for updates with an error line and an Open release page action. When the available release has no usable SHA-256 digest, the card shows only the verification message and the Open release page action, with no Download or Install action.
- Auto-update on: a check runs after the window is ready and then every 24 hours while the app runs. A newer release is downloaded and staged without user input only when it has a usable SHA-256 digest; without one the card stays at the verification message with only Open release page and the reason is logged. When staging completes, a toast appears and Restart to update becomes the primary action. Auto-update never restarts the app.
- Auto-update off: no automatic checks or downloads. Only the button drives the flow.
- Once a **Staged update** exists, auto checks are suspended until the next launch. A newer release is not downloaded or staged over it, and the card shows "Update vX.Y.Z is staged. Restart to apply it." with Restart to update as the only primary action. After the restart, the new version checks again and may offer the newer release.
- A manual check is available in both modes while no **Staged update** exists and shows its own feedback: an up-to-date confirmation or an error.
- Only one check or download runs at a time; the primary button is disabled while one is in flight.
- Update activity is logged with the `[update]` category so it is visible in Console Logs.
- The card's display name is "Llama Manager RS". No other branding changes are part of this work.
- Update check and install are Windows-only. On other platforms the card shows the version and a note that app updates are Windows-only for now.
- Debug builds show the version but disable check and install, with a note, so the development executable is never replaced.
- Each release tag is `vX.Y.Z` and matches the crate version. The release must attach the Windows x64 release-build executable named exactly `llama-manager-rs.exe`, so the GitHub API exposes its digest and size.

## Testing Decisions

- A good test exercises observable behavior of the updater module: given a current version and a release response, what outcome follows; given a downloaded file and a fake executable path, what is on disk; given a digest, whether the file is accepted. Private helpers and GPUI render trees are not tested.
- Primary seam: the new updater module. Unit tests with fixture JSON cover version comparison, tag parsing, asset selection, digest verification, size mismatch, and primary-action mapping. Temp-directory tests cover staging, rollback, and stale-file cleanup. A local HTTP server test covers the latest-release request, following the prior art in the download module's tests.
- Secondary seam: **App settings** serde. A settings file without `auto_update` loads with it true, and save/load round-trips the value, following the existing settings tests that use temp directories.
- The existing download seam is reused rather than adding another HTTP harness; the updater composes the download helper, and the local-server test only covers the latest-release request.
- Cases that must be covered at the primary seam: newer, equal, and older tags with and without `v`; non-semver tags; missing or wrong-named asset; digest match, mismatch, malformed, and absence (absent or malformed means no Download or Install and only Open release page); size mismatch; stage success, stage failure with rollback, stale `.old` cleanup, and replacement of an existing `.old`; a staged update refusing to check or stage a newer release; primary-action mapping for manual and auto modes across every phase; the single-operation guard.
- No UI test harness exists and none is added. The card's visual states, progress, toast, confirmation dialog, and restart handoff are verified by the user in the running app, per the project's division of labor. The 30-second `.old` cleanup delay is also verified by the user; the cleanup function itself is unit-tested with temp directories.
- The restart handoff's single-instance retry is covered at the instance-lock seam if practical; otherwise the user verifies it by restarting from a staged update.

## Out of Scope

- System tray, minimize to tray, and start with Windows; deferred until GPUI-Kit exposes tray support.
- Changing the stop-server-on-close behavior; job containment stays as it is.
- Auto-restart after staging; the user always presses Restart to update.
- Updating before the window opens, splash screens, or startup-blocking checks.
- Delta updates, an in-app rollback action, beta or prerelease channels, and in-app release notes; the retained `.old` file is a manual recovery aid only.
- Code signing, installers (MSI or NSIS), and a release CI pipeline; the release asset is published manually.
- Updating llama.cpp backends; the Releases page owns **Backend release**s.
- The Settings File card, label renames, and any other Settings page redesign from the earlier discussion.
- Global branding changes beyond the Updates card's display name.
- Linux and macOS app updates.
- Telemetry, proxy configuration, mirrors, and download cancellation.
- Persisting update state across restarts.

## Further Notes

- Decisions from grilling: auto-update defaults on; it checks on launch and every 24 hours; it downloads and stages silently only when a SHA-256 digest is published and never restarts; the user restarts from the card. The manual flow is Check, then Download, then Restart. The release asset is a bare executable. The glossary terms **App update**, **Staged update**, and **Backend release** describe the domain and keep the app's own updates distinct from llama.cpp releases.
- The current Settings page has two cards, not three. This spec leaves both untouched and adds the Updates card.
- The 0.1.0 release must attach `llama-manager-rs.exe` before auto-update can find anything. A release without the asset produces the error state with the release page link.
- The executable is unsigned. Manual downloads may trigger SmartScreen, while updates fetched by the app do not carry the mark-of-the-web. Auto-update being on by default is accepted for this release. The GitHub digest is an integrity check from the same API response, not a signature; requiring it for any in-app install is a policy gate, not a substitute for code signing. After publishing the 0.1.0 asset, confirm the API returns a digest; if it does not, that release can only be downloaded from the release page.
- Future versions must keep **App settings** backward-compatible so old settings files keep loading; the new field uses a serde default.
- The previous executable is kept for 30 seconds after the window opens. A crash after that still loses the backup, and in-app rollback is out of scope; the log records the `.old` path while it exists.
- While a **Staged update** exists, no check runs and the user restarts first. This avoids staging over a downloaded file at the cost of waiting one restart to get an even newer release.
- GUI-only behaviors, including card layout, button labels, progress, toast, confirmation dialog, and restart handoff, are verified by the user in the app. The ticket must not be marked resolved on a green build alone.
