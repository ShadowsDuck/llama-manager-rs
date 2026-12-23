# 02: Shell topbar states and toast feedback

**What to build:** Shell-level presentation: the topbar title for every tab, the status pill in idle, running, and loading states, Stop all disabled and enabled behavior, the Models-tab topbar action label and disabled conditions, download progress toast cancellation, and staged-update toast dismissal.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Topbar title is asserted for every active tab
- [ ] With no Server instance, the status pill shows the idle state and Stop all is disabled
- [ ] With seeded running and loading instances, the pill shows running and loading counts and Stop all is enabled
- [ ] Stop all clears seeded instances through the existing app action without touching real processes
- [ ] Models-tab topbar action shows Start, Stop, or Loading according to seeded selected model and runtime state, and is disabled with no selected model or during a Model scan
- [ ] Download progress toast appears and its cancel control sets the cancellation flag
- [ ] Staged-update toast appears and Not now dismisses it, setting the dismissed state
