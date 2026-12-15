# 03: Download, verify, and stage

**What to build:** Download vX.Y.Z downloads the release executable next to the running one with a percentage in the button. A published SHA-256 digest is always verified, and a digest or size mismatch aborts without touching the installed executable. Without a published digest the card says the file cannot be verified, and a manual download may proceed. On success the running executable is renamed to an .old sibling and the verified download takes its place, so quitting and launching again runs the new version. Any failure restores the original name and reports the error. Nothing outside the executable is written: **App settings**, the **App data directory**, models, backends, **Per-model profiles**, and logs are untouched.

**Blocked by:** 02 (Check for updates)

**Status:** ready-for-human

- [ ] Download shows progress as a percentage and cannot be started twice
- [ ] The download is written beside the executable and reuses the existing download helper's timeouts, retries, and partial-file handling
- [ ] A published digest is verified; mismatch or malformed digest aborts and never stages
- [ ] A size mismatch aborts
- [ ] Without a published digest the card warns that the file cannot be verified and logs the absence; manual install still proceeds
- [ ] A read-only or protected folder fails with a clear message and leaves the executable unchanged
- [ ] Staging renames the running executable to .old and moves the verified download into place
- [ ] A staging failure restores the original executable name before reporting the error
- [ ] Quitting and relaunching after staging runs the new version
- [ ] Only the executable and its .old sibling are written
- [x] Tests cover digest match, mismatch, malformed, and absence, size mismatch, stage success, rollback, and replacing an existing .old
