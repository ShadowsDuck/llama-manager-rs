# 02: Post-update toast with last_run_version

**What to build:** After the app starts a newer version than the one recorded last run, one in-app toast says "Updated to vX.Y.Z" with "See what changed in this release." and buttons Dismiss and What's new. What's new opens that version's GitHub release page in the browser. The last-run version lives in an updater state file in the bootstrap directory beside App settings, written atomically, and is compared at startup before stale-file cleanup.

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] The updater owns a bootstrap-directory state file written through a temp file and rename; a missing or corrupt file is treated as empty and rewritten on the next save
- [x] At startup, before the `.old` cleanup starts and only when app updates are supported, the running version is compared with the stored last-run version: newer marks the toast pending and records the running version; equal does nothing; older records the running version quietly with no toast; no stored value with `.old` present marks the toast pending and records the running version; no stored value without `.old` records the running version quietly
- [x] The post-update toast shows once per launch until dismissed, with title "Updated to vX.Y.Z", subtitle "See what changed in this release.", and buttons Dismiss and What's new
- [x] What's new opens `https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/v{current_version}` through the existing URL opener and logs the outcome
- [x] The toast uses the in-app GPUI toast stack, not Windows native toast protocol activation
- [x] Unit tests cover every last-run comparison case, missing and corrupt state files, and atomic state writes; headless UI tests cover the post-update toast showing Dismiss and What's new and Dismiss hiding it
- [x] Opening the real release page in a browser and observing the toast after a real update and restart are named as manual checks
- [x] User verifies the post-update toast and that What's new opens the release page (reported by user on a release build with a simulated last-run version)
