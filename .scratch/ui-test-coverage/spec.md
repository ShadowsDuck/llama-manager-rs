# UI test coverage for remaining interaction flows

Status: ready-for-agent

## Problem Statement

Most Llama Manager interaction behavior is still verified by a person opening the Windows app and clicking through each page. Only one headless UI test exists, covering sidebar tab navigation, so changes to the topbar, Overview, Models, Console Logs, Releases, and Settings can regress without any automated signal. Every small UI change therefore needs a manual pass over flows that are deterministic and could be checked automatically.

The remaining flows include disabled and enabled states, search and sorting, dialogs and confirmations, profile management, settings persistence, update-state presentation, empty states, toast behavior, and clipboard export. Leaving them untested keeps manual verification as the default even for behavior that does not need a real process, network, or native dialog.

## Solution

Grow the existing headless UI integration suite incrementally, one user flow at a time, until the deterministic interaction behavior of every page is covered. Tests use the existing in-crate headless harness and environment injection point, seed the state a flow needs without real I/O, drive the UI through native accessibility hooks and synthetic clicks or keystrokes, and assert observable UI state: labels, enabled and disabled states, active tabs, dialogs, toasts, filtered rows, saved files in temporary directories, and clipboard contents.

Work that depends on native Windows dialogs, opening folders or browsers, real `llama-server` processes, network access, OS drag-and-drop, or actual pixels remains manual. The goal is that a normal UI change only needs human inspection for appearance and real-system effects, while interaction logic is caught by `cargo test`.

## User Stories

1. As a maintainer changing the app shell, I want the existing sidebar tab-switching test to keep passing, so that navigation regressions are caught immediately
2. As a maintainer, I want the topbar title to be asserted for every active tab, so that the shell and page content cannot drift apart
3. As a user with no Server instance running, I want the topbar status pill to show that no server is running and Stop all to be disabled, so that the shell reflects the idle state
4. As a user with one or more Server instances running, I want the topbar status pill to show the running and loading counts, so that I can see the current state at a glance
5. As a user with running Server instances, I want Stop all to be enabled and to clear all instances through the existing app action where test instances can be stopped safely, so that bulk stopping is covered
6. As a user on the Models page, I want the topbar Models action to show Start, Stop, or Loading according to the selected model and runtime state, so that the page header matches what the click will do
7. As a user on the Models page with no selected model or during a Model scan, I want the topbar action to be disabled, so that I cannot start an invalid launch
8. As a user with a running download, I want the download progress toast to appear and its cancel control to set cancellation, so that download cancellation feedback is covered without a real download
9. As a user with a Staged update, I want the update-ready toast to appear and Not now to dismiss it, so that a dismissed update reminder stays hidden
10. As a user with the Overview stats popover open, I want Escape to close it, so that keyboard dismissal is covered
11. As a user opening Overview with no model selected, I want the launcher Start server control to warn that no model is selected instead of launching, so that the empty-launch guard is covered
12. As a user launching with a LAN bind address, I want the first Start server click to show a LAN binding warning without starting, so that the two-step confirmation behavior is covered
13. As a user choosing a model on Overview, I want the launcher summary chips and edit-model action to reflect the active model and configuration, so that the launcher preview stays accurate
14. As a user selecting an instance card, I want Overview to switch from the launcher to that instance's detail view, so that instance selection is covered
15. As a user pressing the add-instance card, I want Overview to return to the launcher, so that starting another instance remains reachable
16. As a user viewing an instance, I want Edit in Model to open the Models page with that model selected, so that the cross-page edit flow is covered
17. As a user viewing an instance, I want Copy to copy the displayed endpoint and show the copied toast, so that endpoint sharing is verified
18. As a user viewing an instance, I want Send test request to be disabled until the instance is ready and to show its pending label when a request is pending, so that request controls reflect state without making a real HTTP call
19. As a user viewing an instance, I want Open console to switch to Console Logs, so that the cross-page navigation works
20. As a user viewing an instance, I want the Stats control to open and close the statistics popover and show seeded runtime values where constructible, so that the stats surface is covered
21. As a user on the Models page, I want search text to filter model rows and show the no-match state, so that model discovery stays correct
22. As a user on the Models page, I want column sorting to toggle ascending, descending, and default order, so that table sorting is covered
23. As a user selecting a model row, I want the configuration panel to open for that model and profiles to load for it, so that the selection flow is covered
24. As a user with no model selected, I want the empty configuration panel and profiles area to show their guidance text, so that empty states remain useful
25. As a user with a selected model, I want the launch command preview to appear and Copy to copy the command and show a toast, so that command sharing is covered
26. As a user with no command available or during a Model scan, I want Copy command to be disabled, so that invalid copy actions cannot run
27. As a user during a Model scan, I want scan-dependent Models controls to be disabled, so that actions do not race a scan
28. As a user selecting a model, I want the configuration panel to reflect seeded server settings, execution mode, GPU mode, toggles, sliders, selects, preset pills, and advanced options, so that form state is rendered correctly
29. As a user editing configuration values, I want Reset and Save to become enabled only when the form is dirty and Save to restore clean state, so that dirty tracking is covered
30. As a user pressing Reset, I want the form to return to the saved per-model profile values, so that discarded edits are covered
31. As a user pressing Save for a selected model, I want the Per-model profile to be written under the temporary App data directory and the saved indicator and toast to update, so that profile persistence is covered without touching real data
32. As a user searching within the configuration panel, I want non-matching settings hidden and the no-match state shown, so that panel filtering is covered
33. As a user with a selected model, I want Auto to detect seeded GGUF metadata and Fit to VRAM to lower context until it fits the seeded free VRAM, so that these context helpers are covered at the UI boundary
34. As a user with router mode enabled, I want the panel's Settings shortcut to switch to the Settings page, so that the cross-page shortcut is covered
35. As a user managing Per-model profiles, I want the profile list to show seeded profiles with the active one marked and switching to activate the clicked profile, so that profile switching is covered
36. As a user creating a profile, I want Save as new profile to open a dialog, validate the name, create the profile from current form values, and make it active, so that profile creation is covered
37. As a user renaming a profile, I want the rename dialog to save the new name and reject invalid names, so that profile renaming is covered
38. As a user deleting a profile, I want the delete confirmation dialog to cancel safely and delete only the confirmed profile, so that destructive profile actions are covered
39. As a user deleting a model from the Models table, I want the delete confirmation dialog to cancel safely and, when confirmed, remove only the selected model file and refresh the list, so that destructive model actions are covered using a temporary Models directory
40. As a user on Console Logs, I want the All, App, and Server segments to switch the visible Log lines and update counts and footer totals, so that segment filtering is covered
41. As a user on Console Logs, I want search text to filter Log lines case-insensitively and report zero matches, so that search behavior is covered
42. As a user on Console Logs, I want the Level filter to narrow visible lines and update the empty state, so that Level filtering is covered
43. As a user on Console Logs, I want empty states for no server output, no app messages, and no filter matches to show the correct message and Go to Overview action, so that guidance remains accurate
44. As a user on Console Logs, I want Go to Overview to switch tabs, so that the empty-state call to action works
45. As a user on Console Logs, I want Copy to copy the currently filtered raw lines and Save to remain present while native save stays manual, so that export content is verified through the test clipboard
46. As a user on Console Logs, I want Clear to be disabled when the current segment has no lines, clear App and All scopes directly, and ask for confirmation before clearing Server logs, so that clear scopes and confirmation behavior are covered
47. As a user reading Console Logs, I want a long launch command to expand with Show command and collapse with Hide command, so that collapsed command behavior is covered
48. As a user with no installed backends, I want Releases to show the empty installed-versions state, so that fresh-install guidance is covered
49. As a user with installed backends, I want Releases to list them with active marking, Set Active, and per-row removal, so that installed backend actions are covered against temporary backend directories
50. As a user, I want the installed backend trash action to show a confirmation dialog and preserve the backend on cancel, so that accidental removal is prevented
51. As a user, I want Uninstall All to show a confirmation dialog and remove only confirmed temporary backends, so that bulk removal is covered
52. As a user pressing Refresh, I want installed versions to reload from the temporary App data directory, so that disk state and rendered list stay in sync
53. As a user with seeded available Backend releases, I want the release table to show tags, titles, dates, variants, and Install or Set Current actions according to installed state, so that release rows render from state without network access
54. As a user switching a release's target acceleration variant, I want the selected variant to persist in the row state, so that variant selection is covered
55. As a user with no loaded releases, I want the release table to show the Check Releases guidance message, so that the empty release state is covered
56. As a user checking releases, I want the Check Releases button to show Checking and disable appropriately from seeded loading state, so that loading presentation is covered without network access
57. As a user installing from a release row, I want Install to be disabled when that row already has an active download, so that duplicate install clicks are prevented
58. As a user on Releases with a seeded installed backend, I want Set Current and Set Active to update the active backend in App settings under the temporary Bootstrap directory, so that activation persistence is covered
59. As a user opening Settings, I want the running app version and platform or debug-build notes to render, so that version presentation is covered
60. As a user with each seeded App update state, I want the Updates card to show the correct primary action label, disabled state, status text, and Open release page action when an error includes a release URL, so that all update phases are covered without networking
61. As a user toggling Auto-update, I want App settings to update and persist to the temporary Settings file, so that the preference save path is covered
62. As a user with a Default model selected, I want the Settings selector to show it and the missing-file warning to appear only when the Default model is absent from the seeded Models directory, so that stale default handling is covered
63. As a user with configured Models directory and App data directory values, I want Settings to display those paths and expose the Browse and Explorer controls with their expected enabled state, so that directory settings presentation is covered while native pickers and folder opening remain manual
64. As a developer adding each test, I want to add only the accessibility hooks that test uses, so that production UI code does not accumulate unused test scaffolding
65. As a developer, I want every test to seed state without reading or writing real user directories, running network calls, or launching real server processes, so that the suite stays fast, deterministic, and safe on a developer machine
66. As a developer, I want each flow added as a small focused test with the smallest hook change, so that coverage grows safely one ticket at a time

## Implementation Decisions

- Coverage is extended in the existing in-crate headless UI test module. One flow or tightly related group of states is added per change, with its required hooks; do not add all page hooks up front.
- Primary seam (confirmed with the user): use existing seams only. The headless UI harness and the existing environment-injection constructor are sufficient. Do not add an external-actions seam for native dialogs, browser opening, or process control.
- The test constructor must not read real settings, start hardware or background tasks, or touch user directories. For flows that persist data, build the test app through the existing environment injection point using temporary **Bootstrap directory**, **App data directory**, and **Models directory** paths under the repository build output, and clean them up per test.
- Add query hooks to custom elements only when a new test needs them. Custom elements expose native accessibility identity with an id, role, accessible label, and test-support opt-in placed before focus tracking. Existing GPUI Kit components and dialogs already expose hooks; do not duplicate them. Never add test-only state, props, or branches.
- Tests arrange state through the existing app state and existing constructors where possible: seeded local models and model metadata, **Backend release** rows and variant selects, installed-backend directories with dummy files in temporary paths, **App update** phases, **Log lines** in the central log store, download progress, staged-update state, and **Server instance** rows when constructible without real process handles. Do not perform a real model directory scan, network request, or process launch for arrangement.
- Drive interactions through synthetic clicks and keystrokes on accessible elements. Assert observable behavior: accessible labels and roles, enabled or disabled state, active tab, dialog visibility and dismissal, toast presentation, filtered row content or empty text, clipboard content through the GPUI test clipboard, persisted files in temporary directories, and the app state fields that directly drive the UI.
- App-level **App settings** saves in Settings and Releases write only to the temporary **Settings file**. Model and **Per-model profile** saves write only under the temporary **App data directory**. Destructive delete and uninstall tests use temporary dummy files and never point at real models or backends.
- **Log line** Copy uses the app's clipboard write path and is asserted with the GPUI test clipboard. Logs Save triggers a native save dialog and remains outside headless coverage.
- Toast behavior is covered where the toast content or control is rendered by the app: download cancellation toggles the existing cancellation flag, and dismissing a **Staged update** toast sets its dismissed state. Real download progress and restart behavior are not simulated.
- Overview Start server coverage focuses on guard states that return before spawning: no model selected shows a warning toast, and a LAN bind host shows the first-click warning toast without launching. Actual launch after confirmation is manual.
- Flow-level safety: instance Stop, Stop all, and Send test request may be asserted through changed app/UI state only when seeded instance rows can be stopped without touching real processes. Real process termination and HTTP requests stay out of scope.
- Settings and Releases controls that only open native dialogs or OS programs keep their surrounding display-state assertions. Do not click controls that would block on a native dialog or spawn a browser or Explorer window.
- Configuration helpers Fit to VRAM and Auto are tested through seeded model metadata and VRAM plan values; real GGUF parsing and hardware measurement remain backend responsibilities.

## Testing Decisions

- A good test exercises a user-visible flow through the headless window and asserts external behavior: what the user sees, what controls are enabled, what changed after an interaction, and what was persisted or copied. It does not assert private render trees, widget internals, or implementation details.
- Primary seam (confirmed with the user): the existing in-crate headless UI test harness using the GPUI test context, a headless test window wrapped in the base root, the test app constructor, the existing environment-injection constructor, synthetic clicks and keystrokes, and native accessibility queries. Prior art is the existing sidebar navigation test that opens a headless window, renders frames, clicks each sidebar entry, and asserts both the topbar title and active tab.
- State seeding matrix: shell tests seed instance rows and download or staged-update fields; Overview tests seed local models, selected model, runtime snapshots, and instance rows where constructible; Models tests seed local models, metadata, profiles, and dirty/config inputs; Logs tests seed the central log store with app and server lines; Releases tests seed installed-backend files under temporary App data directories plus Backend release rows; Settings tests seed App settings, update phases, and default-model/Models-directory combinations. All persistence tests use fresh temporary directories under build output.
- Shell cases to cover: existing sidebar navigation regression; topbar title for each tab; status pill idle, running, and loading text; Stop all disabled/enabled state; Models-tab topbar Start, Stop, Loading labels and disabled conditions; download toast cancellation; Staged update toast dismissal; Escape closing the Overview stats popover.
- Overview cases to cover: launcher with no selected model warning; LAN bind first-click warning; launcher chips and edit-model navigation with seeded selected model; instance selection showing detail; add-instance returning to launcher; Edit in Model navigating to Models; Copy endpoint writing to the test clipboard and showing toast; Send test request disabled/pending presentation; Open console switching to Console Logs; Stats popover open and close with seeded values where constructible.
- Models cases to cover: search filtering and no-match state; sort column cycle across ascending, descending, and default; row selection opening the configuration panel; empty model panel and profiles guidance; command preview and Copy command clipboard plus disabled state; scan-disabled controls; seeded configuration field rendering; dirty tracking, Reset, and Save against a temporary App data directory; panel search filtering and no-match; Auto and Fit to VRAM using seeded metadata and VRAM; router-mode Settings shortcut; profile list switching; create, rename, and delete-profile dialogs including validation and cancel paths; delete-model dialog including cancel and confirm on a temporary Models directory.
- Logs cases to cover: All, App, and Server segment switching with counts and footer totals; search filtering and no-match; Level filter; the three empty-state messages and Go to Overview; Copy filtered raw lines to the test clipboard; disabled Copy/Clear states; Clear for App/All and the Server confirmation dialog with cancel and confirm; Show command and Hide command expansion.
- Releases cases to cover: empty installed versions; installed list with active state and Set Active; per-row confirmation cancel and confirm on temporary backends; Uninstall All confirmation cancel and confirm; Refresh reloading temporary disk state; seeded release rows with variant selection, Install/Set Current/Current presentation, and row-busy Install disabled; empty release guidance; seeded checking state; Set Current and Set Active updating the temporary Settings file.
- Settings cases to cover: version line and platform or debug notes; every seeded update phase's action label, disabled state, status text, and error release-page button; auto-update toggle saving to the temporary Settings file; Default model selector and missing-default warning; Models directory and App data directory display plus presence and enabled state of Browse and Explorer controls.
- Flows that stay manual because clicking them would cross a non-headless boundary: native file, folder, and save dialogs; Explorer and browser opening; real `llama-server` start, stop, restart, log streaming, and test requests; GitHub release checks and downloads; App update check, download, digest verification, staging, and restart; OS drag-and-drop import; actual OS clipboard; pixel, layout, scaling, and real-window behavior on Windows.

## Out of Scope

- Native file and folder pickers and save dialogs, including Models Choose folder, Add file, Link file, draft model browse, Settings Browse, and Logs Save.
- Opening Explorer folders, opening the WebUI in a browser, and opening the App update release page; only their button presence and state may be asserted.
- Real `llama-server` process lifecycle: starting, stopping, restarting, port reservation, port conflicts, job containment, live log streaming, HTTP test requests, hardware polling, and GPU device discovery.
- Network work: GitHub Backend release checks and downloads, App update checks, downloads, SHA-256 verification, staging, rollback, and process restart.
- OS drag-and-drop import of `.gguf` files.
- Actual OS clipboard synchronization; headless tests only verify what the app writes through the GPUI test clipboard.
- Real GGUF metadata parsing and real free-VRAM measurement beyond seeded values; these remain backend-tested.
- Visual appearance, pixels, fonts, spacing, scrolling performance, animations, scaling, IME, real window sizing, titlebar behavior, portable mode, single-instance lock, and Windows screenshots. Windows has no headless renderer, so these stay user-verified in the running app.
- Adding a new external-actions seam, refactoring side-effect handlers into injectable ports, or adding test-only state and props.
- Exhaustively covering every configuration field's visual layout; focus on interaction state, persistence, and validation behavior.

## Further Notes

- The existing sidebar navigation test is the prior art and must remain green. New work starts from the next small flow rather than replacing or duplicating it.
- The current test constructor uses placeholder relative paths suitable only for non-persisting tests. Persistence flow tests must construct the app with temporary directories under build output through the existing environment injection seam; the real user **Bootstrap directory**, **App data directory**, and **Models directory** must never be touched.
- Implement one flow per ticket or commit when practical. Add hooks only to elements that flow interacts with, and keep each test focused so a failure identifies the broken behavior quickly.
- If a flow needs a hook on a custom element, expose it as real accessibility identity rather than adding hidden test attributes or test-only branches. GPUI Kit dialogs, buttons, switches, selects, and notifications already provide queryable hooks.
- Human verification remains required for GUI-only behavior and anything crossing the boundaries listed under Out of Scope. A green headless suite is not proof that the Windows window renders or behaves correctly visually.
