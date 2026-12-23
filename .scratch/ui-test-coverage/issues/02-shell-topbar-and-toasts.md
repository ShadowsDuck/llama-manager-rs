# 02: Shell topbar states and toast feedback

**What to build:** Shell-level presentation: the topbar title for every tab, the status pill in idle, running, and loading states, Stop all disabled and enabled behavior, the Models-tab topbar action label and disabled conditions, download progress toast cancellation, and staged-update toast dismissal.

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] Topbar title is asserted for every active tab (`sidebar_nav_switches_all_tabs`, plus the Models assertion in `models_topbar_action_reflects_selection_and_runtime`)
- [x] With no Server instance, the status pill shows the idle state and Stop all is disabled (`topbar_idle_pill_disables_stop_all`)
- [x] With seeded running and loading instances, the pill shows running and loading counts and Stop all is enabled (`topbar_pill_counts_instances_and_stop_all_clears_them`)
- [x] Stop all clears seeded instances through the existing app action without touching real processes (same test, instances have no child process)
- [x] Models-tab topbar action shows Start, Stop, or Loading according to seeded selected model and runtime state, and is disabled with no selected model or during a Model scan (`models_topbar_action_reflects_selection_and_runtime`)
- [x] Download progress toast appears and its cancel control sets the cancellation flag (`download_toast_cancel_sets_cancellation`)
- [x] Staged-update toast appears and Not now dismisses it, setting the dismissed state (`staged_update_toast_not_now_dismisses_it`)
