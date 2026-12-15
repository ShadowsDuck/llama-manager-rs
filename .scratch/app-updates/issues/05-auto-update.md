# 05: Auto-update

**What to build:** With auto-update on, the app checks for a newer release shortly after the window opens and then every 24 hours while it runs, downloads and stages automatically only when the release publishes a SHA-256 digest, and never restarts itself. When staging completes a toast appears and Restart to update becomes the primary action. Without a digest the card stops at Download vX.Y.Z and logs why nothing installed automatically. With auto-update off no automatic request happens and the user drives every step. Once a **Staged update** exists, checks are suspended until the next launch and the card says the update is staged. A manual check stays available in both modes while nothing is staged, and a slow or offline network never blocks startup.

**Blocked by:** 04 (Restart to update and cleanup)

**Status:** ready-for-agent

- [ ] With auto-update on, a check runs shortly after the window opens and every 24 hours thereafter
- [ ] Auto-update stages only releases that publish a well-formed SHA-256 digest
- [ ] Without a digest the card stays at Download vX.Y.Z and the reason is logged
- [ ] Auto-update never restarts the app
- [ ] A toast appears when staging completes
- [ ] With auto-update off no automatic network request happens
- [ ] With a **Staged update**, auto checks stop and the card shows "Update vX.Y.Z is staged. Restart to apply it." with Restart to update as the only primary action
- [ ] A manual check is available in both modes while nothing is staged
- [ ] An offline or slow network does not delay the window opening, and the failed check is quiet
- [ ] Primary-action mapping is tested for every phase in both modes
