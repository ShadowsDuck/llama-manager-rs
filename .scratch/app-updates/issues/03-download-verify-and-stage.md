# 03: Download, verify, and stage

**What to build:** Download vX.Y.Z downloads the release executable next to the running one with a percentage in the button. A published SHA-256 digest is always verified, and a digest or size mismatch aborts without touching the installed executable. Without a published digest the card says the file cannot be verified, and a manual download may proceed. On success the running executable is renamed to an .old sibling and the verified download takes its place, so quitting and launching again runs the new version. Any failure restores the original name and reports the error. Nothing outside the executable is written: **App settings**, the **App data directory**, models, backends, **Per-model profiles**, and logs are untouched.

**Blocked by:** 02 (Check for updates)

**Status:** resolved

- [x] Download shows progress as a percentage and cannot be started twice
- [x] The download is written beside the executable and reuses the existing download helper's timeouts, retries, and partial-file handling
- [x] A published digest is verified; mismatch or malformed digest aborts and never stages
- [x] A size mismatch aborts
- [x] Without a published digest the card warns that the file cannot be verified and logs the absence; manual install still proceeds
- [x] A read-only or protected folder fails with a clear message and leaves the executable unchanged
- [x] Staging renames the running executable to .old and moves the verified download into place
- [x] A staging failure restores the original executable name before reporting the error
- [x] Quitting and relaunching after staging runs the new version
- [x] Only the executable and its .old sibling are written
- [x] Tests cover digest match, mismatch, malformed, and absence, size mismatch, stage success, rollback, and replacing an existing .old
