# Single-crate boundary cleanup & file right-sizing

Status: ready-for-agent

## Problem Statement

Although the earlier architecture deepening roadmap resolved the major backend module extractions (per-model profiles, server supervisor and runtime adapter, updater state projection, release archive seam, UI test extraction, and log store snapshots), three concrete maintenance problems remain in the repository:

1. **Three backend dependency seams still leak across boundaries.**
   - Application settings depend on hardware detection for default backend naming and on the release module's full installed-version record solely to read version identifier and variant.
   - Model catalog management mixes pure catalog/validation logic with platform-specific file identity and symlink operations.
   - The app self-updater receives a concrete HTTP client directly from the shared download transport module and reads its version from the crate package macro, which would silently drift if moved to a separate crate later.
2. **Three oversized files mix multiple unrelated responsibilities.**
   - The action dispatch module combines server lifecycle, model scanning/import/delete, profile CRUD and dialogs, server config synchronization, backend release installs, download polling, and app self-updating in over 3,100 lines.
   - The models view mixes page framing, command bar, two sortable table delegates, profiles card, and the full model settings panel in over 3,300 lines.
   - The overview view mixes instance tabs, launcher controls, detail/stats strip, chart/memory visualizations, and recent logs in nearly 1,800 lines.
3. **Oversized files raise AI and human change cost.** Working on one feature forces loading unrelated code across multi-thousand-line files, increasing context noise, token cost, and review overhead. Splitting prematurely into a multi-crate Cargo workspace would add public API surface, dependency injection boilerplate, and multiple manifests without shrinking those files or serving a second consumer.

## Solution

Keep the repository as a **single binary crate** (no Cargo workspace, no library crate, matching repository policy) while cleaning up the three remaining backend dependency seams and splitting the three oversized files along real feature and responsibility boundaries.

This delivers immediate readability, reviewability, and AI context efficiency while organizing responsibilities so that future promotion to a three-crate layout (`core`, `platform`, `shell`) requires moving modules rather than redesigning ownership.

## User Stories

1. As a maintainer, I want the repository to remain a single binary crate, so that I avoid multi-crate manifest, visibility, and dependency-injection overhead while there is only one desktop consumer.
2. As a maintainer, I want application settings to stop depending on hardware detection for its default value, so that settings logic can be understood and tested without pulling in hardware code.
3. As a maintainer, I want application settings to stop depending on the release module's full installed-version struct, so that activating a version only passes the identifier and variant data settings actually stores.
4. As a maintainer, I want platform-specific file identity and symlink helpers isolated from model catalog and validation logic, so that model management stays focused on domain rules and can eventually live in a platform-free core.
5. As a maintainer, I want the app self-updater to stop consuming a concrete HTTP client directly from the shared download transport, so that update workflow policy is decoupled from HTTP client internals.
6. As a maintainer, I want the app self-updater's version source explicitly accounted for, so that a future move out of the binary crate cannot silently report the wrong package version.
7. As a maintainer, I want the existing server runtime adapter seam preserved as-is, so that we do not duplicate an abstraction already used in both production and tests.
8. As a maintainer, I want the existing backend module folders (profiles, server, release, log store, and others) left in place without gratuitous folder moves, so that diffs stay small and focused on real improvements.
9. As a maintainer, I want the monolithic action dispatcher split by feature responsibility (shared helpers, server lifecycle, models and import, profiles, config synchronization, releases, and updater), so that changing one flow only loads and touches that flow's code.
10. As a maintainer, I want the monolithic models view split by visual responsibility (page framing and command bar, table delegates and action cells, profiles card, and model settings panel), so that UI edits stay scoped and reviewable.
11. As a maintainer, I want the monolithic overview view split by visual responsibility (overview framing with instance tabs and launcher, detail and stats strip, chart and memory card, and recent logs), so that overview changes are easy to locate and verify.
12. As a developer using AI coding tools, I want cohesive files sized around 200–600 lines by responsibility rather than 1,800–3,300 lines, so that agents read only the relevant slice with fewer tool round-trips and lower token waste.
13. As a developer using AI coding tools, I want to avoid over-fragmenting into dozens of tiny files, so that understanding a flow does not require chasing excessive imports and re-exports.
14. As a user of Llama Manager, I want all existing app behaviors—server start/stop/restart, model scan/import/delete, profile switching and editing, backend release installs, self-updates, and logs—to behave identically after the refactor.
15. As a maintainer evaluating future architecture, I want clear graduation criteria documenting when it becomes worthwhile to split into three crates (`core`, `platform`, `shell`), so that any future workspace migration is driven by evidence from the code rather than aesthetics.

## Implementation Decisions

### Single-crate boundary decision

- Retain the single binary crate layout with no workspace, no `crates/` directory, and no library crate target.
- Keep existing well-scoped backend subdirectories and files in their current locations to minimize churn.
- Treat the split between domain/application logic and OS/IO/HTTP adapters as a module ownership convention inside the backend layer, ready for future crate promotion without forcing Cargo boundaries prematurely.

### Backend dependency seam cleanups

- **Seam 1 — Settings and release/hardware:** Remove the direct dependency from settings on hardware placeholder detection by keeping default configuration independent of hardware probing. Change version activation on settings to accept only the identifier and variant it needs rather than the full release installed-version record.
- **Seam 2 — Server supervisor and runtime (already complete):** Reuse the existing runtime adapter trait that already backs both the production runtime and the test fake; do not introduce a replacement trait.
- **Seam 3 — Models manager and OS file operations:** Extract only the platform-specific file identity comparison and symlink helpers into a dedicated OS file-operations helper module inside the backend layer. Keep catalog scanning, registration rules, validation, and model management logic in the models manager module.
- **Seam 4 — Updater and download transport:** Stop exposing the concrete HTTP client constructor from the download transport module to the updater. Expose only the narrow fetch/download operations the updater actually needs (such as fetching release metadata and downloading an asset with cancellation/progress). Keep update state transitions, digest verification, and workflow orchestration in the updater. Clarify how the application version is provided so future crate extraction cannot silently misreport the binary version.

### Splitting the three oversized files

- Split each oversized file strictly by responsibility (not arbitrary line counts), keeping pure file moves and clean module boundaries separate from behavioral changes:
  - **Action dispatcher** into a directory module with cohesive submodules for: shared helpers and state accessors, server lifecycle and instance controls (including GPU load and LAN confirmation), model scanning/selection/import/drop/deletion, profile CRUD and profile dialogs, server config collection/apply/load/save/reset, backend release fetch/install/activate/uninstall and download polling, and app self-update workflows.
  - **Models view** into a directory module with cohesive submodules for: page framing and command bar, sortable table delegates and row/action cell builders for models and profiles, profiles card rendering, and the model settings panel (including VRAM/context fitting helpers and form groups).
  - **Overview view** into a directory module with cohesive submodules for: page framing with instance tabs and launcher controls, instance detail header and stats strip, chart and memory card visualizations, and recent logs panel.
- Keep module visibility as narrow as possible (`pub(super)` or `pub(crate)`), never widening production visibility solely for tests.
- Avoid introducing shallow pass-through wrappers or extra indirection layers solely to prepare for future crates.
- Keep source code self-explanatory with meaningful names and no explanatory comments, following repository conventions.

### Execution order

1. Clean up backend seams (Seam 1, Seam 3, Seam 4) one small ticket at a time so each change stays isolated and verifiable.
2. Split the action dispatcher by feature responsibility without altering behavior.
3. Split the models view and overview view by visual responsibility without altering behavior.
4. Re-evaluate whether the single crate now satisfies the criteria for a future three-crate workspace only after steps 1–3 are complete.

## Testing Decisions

- **What makes a good test:** Assert external behavior and observable state outcomes (persisted settings values, model registration/deduplication results, update state transitions and fetched metadata outcomes, UI accessibility properties and rendered results), not internal helper wiring or private struct layouts.
- **Backend seam tests:**
  - Keep domain unit tests in-module inside the owning backend module (existing repository convention).
  - Verify settings default and version activation behavior without requiring hardware detection or full release structs.
  - Verify model registration deduplication and validation through the models manager after extracting OS file identity/symlink helpers.
  - Verify updater metadata fetch and download error/progress handling through the narrowed download transport boundary without requiring a concrete HTTP client type in updater tests.
- **File split verification:**
  - Pure splits must keep all existing unit tests and headless UI integration tests passing unchanged (relocating only module-internal unit tests alongside the code they test if a file becomes a directory module).
  - Run the standard offline verification suite (`test`, `clippy`, `fmt`) before and after each change, comparing against baseline without introducing new warnings.
- **Prior art:**
  - Existing backend in-module tests (including the server runtime adapter fake used in production and test paths).
  - Existing headless UI integration tests organized by feature with shared harness setup.

## Out of Scope

- Creating a Cargo workspace or splitting into `core`, `platform`, `shell`, or `backend` crates.
- Adding a library crate target or moving tests out of the binary crate.
- Changing or re-running the already resolved architecture deepening tickets (profiles, server supervisor, updater state projection, release archive seam, UI test extraction, log store snapshot).
- Replacing the existing server runtime adapter trait.
- Changing visible UI design, layout, colors, copy, or user workflows.
- Rewriting or relocating backend modules that are already small and well-scoped.
- Adding new CLI, daemon, or headless runtime consumers.
- Recreating any removed chat features.

## Further Notes

### Criteria for re-evaluating a three-crate split (`core`, `platform`, `shell`) later

Revisit a Cargo workspace only when all of the following are true:

1. Domain/application modules inside the backend layer do not depend on GPUI or OS-specific APIs directly.
2. Platform adapter modules cleanly implement the narrow contracts the domain/application modules require.
3. The shell layer acts as composition root and thin UI without carrying domain business logic.
4. The module dependency graph is acyclic.
5. Compiler-enforced crate boundaries deliver more value than the added manifest, public API, and dependency-injection maintenance cost.
