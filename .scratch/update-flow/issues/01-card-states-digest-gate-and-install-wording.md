# 01: Updates card states, digest gate, and Install wording

**What to build:** The Updates card tells the user the current state in its subtitle and primary button. Idle, checking, and up to date show "Current version of the application."; an up-to-date check shows an enabled "Up to Date" button that checks again. A newer release with a usable SHA-256 digest shows "Update available." with "Download", then "Downloading..." disabled, then "Install" once staged. A newer release with no usable digest shows only "This update can't be verified. Download it from the release page." and Open release page, with no Download or Install anywhere, and the unverified manual install path is removed. Staged toast, confirmation dialog, and restart failure toast use Install wording.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Subtitle is "Current version of the application." in Idle, Checking, and UpToDate, and "Update available." in Available with a usable digest, Downloading, and Staged
- [ ] Primary button is "Check for updates" in Idle and Error, "Checking…" disabled while checking, "Up to Date" enabled in UpToDate and re-checks when pressed, "Download" in Available with a usable digest, "Downloading..." disabled while downloading, and "Install" once staged
- [ ] When the available release has no usable SHA-256 digest, the card shows the verification message and only Open release page, with no Download or Install action
- [ ] Auto-update skips a release without a usable digest, logs the reason, and leaves the card at the verification message with only Open release page
- [ ] Download and stage reject a missing or malformed digest; the old unverified manual install path and warning texts are gone
- [ ] A size mismatch or wrong hash still aborts without touching the executable and never stages
- [ ] Staged toast uses title "Update vX.Y.Z is ready", subtitle "Install to apply it.", and buttons Not now and Install, with no What's new button
- [ ] Running-server confirmation dialog uses title "Install update" and confirm button "Install"; restart failure toast title is "Install Failed"
- [ ] Unit tests cover label, disabled, and subtitle mapping for every phase and digest state, digest-gate rejection, and verify failures; headless UI tests cover the Settings updates card states and the staged toast buttons
