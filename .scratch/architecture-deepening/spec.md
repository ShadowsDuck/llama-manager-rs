# Architecture deepening roadmap (C01–C07)

Status: resolved

## Problem Statement

As `llama-manager-rs` has grown, core domain behavior and state have concentrated in a few oversized files and leaked across module seams, causing bugs, fragile workarounds, and high change cost:

1. **Per-model profile state is scattered (C01):** Profile persistence, dirty-state baselines, async load generation guards, and UI form fields are spread across app state, action dispatchers, and server management code. This forces a double-snapshot workaround when loading models and lets server start silently discard save errors while updating snapshots separately.
2. **Server instance lifecycle leaks internal state (C02):** Fleet state mutations, launch validation, persistence, process spawning, polling ticks, and toast notifications are mixed together, with helpers like `connect_host` and `format_bytes` duplicated across modules.
3. **Download polling leaks across features (C03):** The shared download poller unconditionally mutates app self-update state even during a backend release install, and the settings view duplicates update status and digest-warning branching.
4. **Server management mixes three unrelated axes of change (C04):** JSON profile persistence, pure CLI flag translation, and OS process spawning live in one large module, pulling OS dependencies into unrelated callers.
5. **Backend release policy and archive parsing are tangled (C05):** Roughly 600 lines of tar/zip extraction sit beside release policy, installed-flag reconciliation is duplicated, and settings save errors can be dropped silently.
6. **Non-visual rules are trapped inside full-window UI tests (C06):** Most of the main binary file is `ui_tests`, forcing full window setup even to check pure configuration or persistence rules.
7. **Log view queries lock `LogStore` multiple times (C07):** Separate locks fetch counts, lines, and export data while duplicating clearability checks.

## Solution

Incrementally deepen the codebase into focused, testable backend modules inside the existing **binary-only single crate**, keeping views thin and preserving every existing ADR (`ADR 0001` for filename-keyed per-model profiles, `ADR 0002` for the central `LogStore`).

Instead of a big-bang rewrite, apply seven scoped refactors (**C01–C07**) one candidate at a time, verifying tests after each step, converging on the agreed target folder structure below.

### Agreed Target Folder Structure

```text
src/
├── main.rs                      # [C06] App state + bootstrap (shrinking as modules deepen)
├── backend_actions.rs           # Progressively shrinks to thin async dispatch + toast glue
├── models.rs                    # Kept as UI-facing view types (gpui_kit-coupled)
│
├── backend/
│   ├── mod.rs
│   │
│   ├── profiles/                # [C01 + C04] Per-model profile module (GPUI-free)
│   │   ├── mod.rs               #   Thin module declarations + public re-exports only
│   │   ├── session.rs           #   Active config, baseline, dirty state, generation guard
│   │   └── store.rs             #   configs/<basename>.json + .bak (ADR 0001)
│   │
│   ├── server/                  # [C02 + C04] Server instance supervisor
│   │   ├── mod.rs               #   Thin module declarations + public re-exports only
│   │   ├── supervisor.rs        #   Preflight/plan, start, stop, tick, fleet state, PID
│   │   ├── launch_args.rs       #   Pure CLI flag builder & --help filter (no OS)
│   │   ├── runtime.rs           #   OS spawn/teardown seam (ServerRuntime + fake adapter)
│   │   ├── instance.rs          #   Encapsulated ServerInstance + single connect_host
│   │   └── metrics.rs           #   Health/metrics probing (calls instance::connect_host)
│   │
│   ├── release/                 # [C05] Backend release module
│   │   ├── mod.rs               #   Thin module declarations + public re-exports only
│   │   ├── manager.rs           #   Release policy + single reconcile path (propagates errors)
│   │   └── archive.rs           #   tar/zip extraction hidden behind extract_archive seam
│   │
│   ├── updater.rs               # [C03] Deepened UpdateState (transitions + status summary)
│   ├── download.rs              # [C03] Typed progress sink (no cross-feature mutation)
│   ├── log_store.rs             # [C07] Kept intact (ADR 0002), phase-2 view snapshot later
│   ├── log_parse.rs             # Kept top-level (shared by instance, log_store, models, overview)
│   │
│   ├── settings.rs              # Unchanged — App settings
│   ├── models_mgr.rs            # Unchanged — Model scan
│   ├── gguf_parser.rs           # Unchanged
│   ├── hardware.rs              # Unchanged
│   ├── hardware_monitor.rs      # Unchanged
│   ├── gpu_monitor.rs           # Unchanged (Windows)
│   ├── instance_lock.rs         # Unchanged
│   ├── job_object.rs            # Unchanged (Windows)
│   ├── cmd_exec.rs              # Unchanged
│   └── atomic_write.rs          # Unchanged
│
├── ui/                          # Unchanged layout — views become thinner callers
│   ├── mod.rs
│   ├── overview.rs
│   ├── models.rs
│   ├── logs.rs
│   ├── releases.rs
│   ├── settings.rs              # [C03] Reads UpdateState status summary directly
│   └── theme.rs
│
└── ui_tests/                    # [C06] Feature-split UI tests (AGENTS.md updated)
    ├── mod.rs                   #   Thin module declarations only
    ├── harness.rs               #   TestDirs + open_test_app
    ├── logs.rs                  #   Console Logs interaction tests
    ├── models.rs                #   Models panel & profile interaction tests
    ├── overview.rs              #   Overview launcher & stats tests
    ├── releases.rs              #   Releases table & install tests
    ├── settings.rs              #   Settings & updater tests
    └── shell.rs                 #   Navigation, topbar & toast tests
```

### Agreed Migration Order

1. **C01 + C04 (`profiles/`):** Per-model profile store and session (highest hotspot; unblocks C02).
2. **C02 + C04 (`server/`):** Server instance supervisor, `launch_args`, `runtime`, encapsulated `instance`, and `metrics` with single `connect_host`.
3. **C03 (`updater.rs` + `download.rs`):** Decouple self-updater from the shared download poller and centralize update status summary. *(May be moved ahead as a standalone bugfix if the live cross-feature download-state leak impacts daily use.)*
4. **C05 (`release/`):** Isolate archive extraction behind `extract_archive` and unify installed-flag reconciliation with error propagation.
5. **C06 (`ui_tests/` & `main.rs`):** Move domain tests into deep modules; keep `ui_tests` focused on UI wiring (update `AGENTS.md` before moving `mod ui_tests` out of `main.rs`).
6. **C07 (`log_store.rs`):** Single-lock view snapshot when `ADR 0002` phase 2 (instance filter dropdown) ships.

## User Stories

### C01 — Per-model profiles & config session
1. As a user configuring a model, I want per-model profile settings keyed by model filename, so that moving a model file between folders keeps its settings (ADR 0001).
2. As a user with an existing legacy single-config file, I want it to seed the immutable Default per-model profile, so that I do not lose previous settings.
3. As a user loading a model with no basename config file, I want a sidecar config file next to the model to seed Default, so that existing load precedence is preserved.
4. As a user whose per-model profile file is corrupted, I want the app to fall back to Default in memory and save a `.bak` backup before overwriting, so that damaged data can be recovered.
5. As a user who deletes a model from the app, I want its per-model profiles file preserved on disk, so that re-adding the model restores its settings.
6. As a user switching models with unsaved edits, I want switching blocked until I save or reset, so that edits are never discarded silently.
7. As a user switching models rapidly, I want stale background config loads ignored, so that late results never overwrite the currently selected model.
8. As a user editing model settings, I want dirty state to reflect real differences from the loaded/saved baseline without spurious dirty flags from normalization, so that Save and Reset behave predictably.
9. As a user clicking Save or pressing Start for a server instance, I want persistence, active profile update, and baseline refresh to execute as one operation returning errors clearly, so that write failures are never swallowed and disk never drifts from UI state.
10. As a user clicking Reset, I want the form restored to the active profile's last saved baseline without affecting other named profiles.
11. As a user creating, renaming, deleting, or switching named per-model profiles, I want consistent validation (non-empty, no control characters, reserved Default name, case-insensitive uniqueness, Default protected from rename/delete, deleting active falls back to Default).

### C02 & C04 — Server instance supervisor, CLI args & runtime seam
12. As a user starting a server instance, I want launch validation/preflight to check configuration and return structured results (rather than mixing validation, persistence, spawning, and UI toasts in one method), so that start failures are clear and predictable.
13. As a user running multiple server instances, I want lifecycle transitions (start, stop, polling ticks, PID tracking, health/VRAM updates) owned by one supervisor, so that instance state cannot drift from partial mutations.
14. As a user inspecting server endpoints and memory estimates, I want a single `connect_host` and `format_bytes` implementation, so that address normalization and formatting stay consistent across Overview, Metrics, and launcher flows.
15. As a maintainer changing llama.cpp CLI flags, I want pure flag construction and `--help` capability filtering separated from OS process spawning, so that launch argument logic stays fast to inspect and test without launching a backend.
16. As a maintainer testing server lifecycle transitions, I want a real runtime seam (`ServerRuntime` and fake adapter), so that supervisor behavior can be verified without spawning real `llama-server` processes.

### C03 — App self-updater & download poller decoupling
17. As a user installing a backend release, I want download progress updates routed only to the backend release install state, so that app self-update state is never mutated by an unrelated download.
18. As a user checking the Settings page during an app update, I want update status text and digest warnings computed in one place by `UpdateState`, so that displayed messages never contradict backend update phases.

### C05 — Backend release reconciliation & archive extraction
19. As a user installing, uninstalling, or activating a backend release, I want every path to reconcile installed flags and versions through one routine that propagates settings save errors, so that the Releases list never drifts from disk or hides failed writes.
20. As a maintainer modifying backend release policy, I want tar/zip extraction isolated behind an internal `extract_archive` seam, so that policy changes do not require wading through archive parsing code.

### C06 — Right-sized UI tests & slim binary entry
21. As a maintainer running tests, I want non-visual domain rules tested directly at each deep module's interface without opening a desktop window, so that tests are fast, deterministic, and easy to pinpoint when broken.
22. As a maintainer modifying UI interactions, I want `ui_tests` focused strictly on UI wiring and real user flows, so that `main.rs` stays readable and test intent stays clear.

### C07 — LogStore single-lock view snapshot
23. As a user reading Console Logs once the phase-2 instance filter ships, I want counts, filtered lines, and clearability read from one consistent lock snapshot, so that rendered counts and rows can never momentarily disagree.

### Cross-cutting architecture stories
24. As a maintainer navigating the repository, I want every package's `mod.rs` to contain only module declarations and public re-exports, so that the public interface of each deep module is immediately scannable.
25. As a maintainer executing this roadmap, I want each candidate delivered as a separate, verified change without refactoring unrelated modules simultaneously, so that regressions stay isolated and ADRs stay protected.

## Implementation Decisions

### Architectural principles & debate resolutions
- **Binary-only single crate:** Do not introduce a Cargo workspace, `core/` / `services/` / `common/` catch-all folders, or a `src/lib.rs` solely to enable root `tests/` imports. Integration tests under root `tests/` cannot `use` internal modules of a binary-only crate; in-module `#[cfg(test)] mod tests` plus `ui_tests` remain the right fit.
- **Thin `mod.rs` rule:** In every multi-file backend module (`profiles/`, `server/`, `release/`), `mod.rs` only declares submodules and re-exports the public interface — no business logic dumped into `mod.rs`.
- **Single-responsibility `profiles/` split:** `profiles/store.rs` handles disk persistence and ADR 0001 invariants; `profiles/session.rs` handles in-memory active config, baseline snapshot, dirty state, and generation guard. Both remain strictly GPUI-free.
- **Ownership of `log_parse`:** Keep `backend/log_parse.rs` at the top level of `backend/` rather than nesting it under `log_store/`. Caller analysis confirms `log_store` only uses `strip_ansi`, while `instance`, `ui/models`, `ui/overview`, and `backend_actions` call memory estimation, VRAM log parsing, and `format_bytes` directly.
- **Ownership of `models.rs`:** Keep `src/models.rs` as UI-facing view types for now. Its structs carry `gpui_kit` types (`SharedString` and `SelectState` entities), so moving them wholesale into backend modules would violate the GPUI-free backend rule. Only pure backend types (such as `RuntimePhase`, if later decoupled) belong in backend modules.
- **Single `connect_host` implementation:** Consolidate the duplicated `connect_host` helpers into one implementation in `server/instance.rs`. Re-export it from `server/mod.rs` without adding a wrapper copy, and have `server/metrics.rs` and UI callers call that single implementation.
- **Avoid shallow submodules:** Do not create `release/reconciliation.rs` yet — reconciliation belongs inside `release/manager.rs` until it has enough independent policy and test complexity to earn its own module.
- **Leave healthy small helpers in place:** Keep `settings.rs`, `models_mgr.rs`, `gguf_parser.rs`, `hardware.rs`, `hardware_monitor.rs`, `gpu_monitor.rs`, `instance_lock.rs`, `job_object.rs`, `cmd_exec.rs`, and `atomic_write.rs` where they are to avoid churn without leverage.

### Per-candidate decisions
- **C01 (`profiles/`):** Move profile types, normalization, legacy/sidecar seeding, atomic writes, and corrupt `.bak` backup from `server_mgr` into `profiles/store.rs`. Create `profiles/session.rs` owning active model path, profile set, baseline snapshot, dirty check, and generation counter. Resolve the double-snapshot workaround explicitly by normalizing on load where possible (or funneling any unavoidable post-UI-apply baseline alignment through one explicit session method). Route server-start saving through the unified session save operation so errors propagate instead of being discarded.
- **C02 & C04 (`server/`):** Move `instance.rs` and `runtime_metrics.rs` into `server/instance.rs` and `server/metrics.rs`; extract pure CLI flag building and `--help` filtering into `server/launch_args.rs` and OS process spawn/teardown into `server/runtime.rs`. Build `server/supervisor.rs` to own fleet state, preflight/plan (returning values, not toasts), start/stop/tick lifecycle, and PID tracking, eliminating direct field mutation of `ServerInstance` from outside. Deduplicate `connect_host` (in `instance.rs`) and `format_bytes`.
- **C03 (`updater.rs` + `download.rs`):** Add a typed progress target/sink to download polling so backend release installs never mutate `UpdateState`. Deepen `UpdateState` to own phase transitions and status/digest summary text projection; update Settings UI to render that projection directly.
- **C05 (`release/`):** Move tar/zip parsing into `release/archive.rs` hidden behind an internal `extract_archive` seam. Move release policy and all installed-flag/version reconciliation into one routine in `release/manager.rs` that propagates settings save errors.
- **C06 (`ui_tests` & `main.rs`):** As C01–C03 extract deep modules, relocate non-visual domain tests into each module's `#[cfg(test)] mod tests`. Keep `ui_tests` focused on UI wiring and real interactions. Do not move `mod ui_tests` out of `main.rs` until `AGENTS.md`'s UI test convention is updated to match.
- **C07 (`log_store.rs`):** Defer until `ADR 0002` phase 2 (instance filter dropdown). At that time, expose a single-lock view snapshot returning counts, filtered lines, and clearability together.

### Discipline during implementation
- Implement strictly **one candidate at a time** (do not refactor the entire folder structure in one pass).
- Do not mix unrelated candidates in the same change/commit (for example, C01 must not modify server supervisor, updater, release manager, or `models.rs`).
- Preserve all behavior and visual styling of existing UI pages; verify baseline and post-change `cargo test --offline`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` for every code candidate.

## Testing Decisions

- **Good tests verify behavior at the seam:** Assert observable outcomes (files on disk, returned errors, dirty booleans, generated CLI flags, phase transitions, UI accessibility state) rather than internal field layout or private helpers.
- **Test seams per candidate:**
  - **C01 (`profiles` public interface):** Temp-directory persistence tests for filename-keyed storage, legacy/sidecar seeding, corrupt `.bak` handling, normalization, stale-generation rejection, dirty tracking, unified save error propagation, and CRUD validation — zero window required.
  - **C02 & C04 (`server` public interface + `runtime` fake adapter):** Pure tests for `launch_args` CLI flag translation and `--help` filtering; `supervisor` tests using a fake runtime adapter covering preflight, start/stop/tick transitions, PID tracking, and `connect_host` normalization — zero real `llama-server` process required.
  - **C03 (`updater` & `download` interfaces):** Verify download progress routes only to its target sink (never mutating `UpdateState` during release install) and verify `UpdateState` status summary projections across phases and digest warnings.
  - **C05 (`release` interface + `extract_archive` internal seam):** Temp-directory tests for archive extraction safety and single reconciliation path ensuring installed flags match disk and save errors propagate.
  - **C06 (`ui_tests`):** Existing headless UI integration tests remain green across every candidate and focus strictly on UI wiring and interactions once domain tests live beside their deep modules.
  - **C07 (`log_store` interface):** Single-lock snapshot test when phase 2 ships.
- **Prior art:** Reuse the repo's existing temp-directory persistence test patterns and the headless `ui_tests` harness (`TestDirs` + `open_test_app`) documented in `AGENTS.md`.

## Out of Scope

- Changing the app into a Cargo workspace or adding `src/lib.rs` / root `tests/`.
- Creating catch-all `core/`, `services/`, or `common/` modules.
- Re-opening `ADR 0001` (filename-keyed per-model profiles) or `ADR 0002` (central `LogStore`).
- Recreating removed chat features.
- Changing any UI layout, theme tokens, or on-disk JSON schemas.
- Moving healthy small OS/utility files (`job_object.rs`, `instance_lock.rs`, `cmd_exec.rs`, `gpu_monitor.rs`, `atomic_write.rs`, etc.).
- Refactoring all seven candidates in a single pass.

## Further Notes

- Originating architecture review HTML report: generated outside the repo in the OS temp directory (`architecture-review-20261224-062622.html`).
- This spec consolidates the full architecture plan and debate resolutions for **C01–C07** into one single source of truth; individual implementation tickets can be carved out one candidate at a time starting with **C01** (or **C03** if the download-state bugfix is prioritized first).
- Update `AGENTS.md`'s UI test location rule only when actually executing **C06**.
