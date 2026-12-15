# 04: Restart to update and cleanup

**What to build:** Once an update is staged, the primary action becomes Restart to update. Pressing it starts the new executable and exits the current process; the new process starts reliably even though the single-instance guard is still held while the old one exits. If a **Server instance** is running, a confirmation appears first because restarting stops it. The previous executable is kept for about 30 seconds after the new process has a window, then deleted; a failed delete is logged and ignored, and a process that exits before the delay leaves the cleanup for the next launch. There is no in-app rollback; the .old file is the manual recovery path.

**Blocked by:** 03 (Download, verify, and stage)

**Status:** ready-for-agent

- [ ] After staging, the primary action reads Restart to update
- [ ] With no server running, pressing it starts the new executable and exits the current process
- [ ] With a **Server instance** running, a confirmation dialog appears first
- [ ] The new process starts without reporting that the app is already running
- [ ] The .old executable is deleted about 30 seconds after the window opens
- [ ] A failed delete is logged and ignored, and the next launch retries it
- [ ] The .old path is logged while the file exists
- [ ] Temp-directory tests cover cleanup and the retry on the next launch
- [ ] The instance-lock retry is covered if practical, otherwise the user verifies a restart from a staged update
