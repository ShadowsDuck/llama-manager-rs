# 12: Releases installed versions

**What to build:** The Releases page installed-versions section: the empty state with no installed backends, the seeded installed list with active marking and Set Active, per-row trash confirmation with cancel and confirm against temporary backend directories, Uninstall All confirmation, and Refresh reloading installed versions from the temporary App data directory.

**Blocked by:** 01 (Persistence test harness)

**Status:** resolved

- [x] With no installed backends, the empty installed-versions state shows
- [x] Seeded installed backends are listed with active marking, and Set Active updates the active backend
- [x] Per-row trash shows a confirmation dialog and cancel preserves the backend
- [x] Confirming removal deletes only that temporary backend directory
- [x] Uninstall All shows a confirmation dialog and removes only confirmed temporary backends
- [x] Refresh reloads installed versions from the temporary App data directory
