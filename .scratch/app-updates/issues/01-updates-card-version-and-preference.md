# 01: Updates card, version, and auto-update preference

**What to build:** The Settings page gains a third card after the existing two. It names the running version ("Llama Manager RS 0.1.0") and offers an auto-update toggle that defaults on, saves immediately, and survives a restart. Older settings files without the new preference load with it on. The two existing cards, their fields, and their labels stay exactly as they are. On non-Windows platforms the card shows the version with a note that app updates are Windows-only, and debug builds show the version with a note that installation is disabled. This ticket makes no network request.

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] Settings shows an Updates card after the existing two cards, with both existing cards unchanged
- [ ] The card shows the running version taken from the crate version as "Llama Manager RS 0.1.0"
- [ ] The auto-update toggle is on by default and persists across restarts through the normal **App settings** save path
- [ ] A settings file without the auto-update field loads with it on
- [ ] A helper line explains in one sentence what auto-update does
- [ ] Non-Windows shows the version and a Windows-only note
- [ ] Debug builds show the version and a note that installation is disabled
- [x] Settings round-trip test covers the missing field default and save/load
