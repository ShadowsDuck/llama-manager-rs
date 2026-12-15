# 02: Check for updates

**What to build:** The Updates card gains its one primary action, Check for updates. Pressing it queries the latest stable GitHub release of the app, compares the tag with the running version, and selects the Windows x64 executable asset. The card reports each outcome: checking, up to date, a newer version with a Download action, or an error with the release page link. Update activity appears in Console Logs under an update category. Only one check runs at a time.

**Blocked by:** 01 (Updates card, version, and auto-update preference)

**Status:** ready-for-human

- [ ] The primary button reads Check for updates and is disabled while a check is in flight
- [ ] The check requests the latest stable release for the app's GitHub repository with a User-Agent and ignores prereleases
- [ ] A strictly newer tag offers Download vX.Y.Z; equal or older tags report up to date
- [ ] Tags with or without a leading v compare correctly; a non-semver tag is treated as no update
- [ ] The asset must be exactly llama-manager-rs.exe; a missing or differently named asset is an error with an Open release page action, not up to date
- [ ] A network failure leaves the app usable and shows the error state with the release page link
- [x] The primary action mapping for every update phase lives in the updater module, not the render code
- [ ] Update activity is logged under the update category
- [x] Tests cover version comparison, tag parsing, asset selection, digest parsing, and primary-action mapping
- [x] A local HTTP server test covers the latest-release request
