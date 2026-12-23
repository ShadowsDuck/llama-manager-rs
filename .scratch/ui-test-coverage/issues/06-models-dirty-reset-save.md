# 06: Models dirty tracking, Reset, and Save

**What to build:** Configuration editing on the Models page: Reset and Save enable only when the form is dirty, Reset restores the saved per-model profile values, and Save writes the per-model profile under the temporary App data directory while updating the saved indicator and toast.

**Blocked by:** 01 (Persistence test harness), 05 (Models browse, selection, and configuration panel)

**Status:** ready-for-agent

- [ ] Reset and Save are disabled while the form matches the saved values and enabled once it is dirty
- [ ] Reset restores the saved per-model profile values
- [ ] Save writes the Per-model profile under the temporary App data directory
- [ ] Saved indicator and toast update after Save, and the form becomes clean again
