# 04: Instance filter dropdown (ADR 0002 phase 2)

**What to build:** Add the instance filter dropdown to the Console Logs toolbar backed by `instance_id` in `LogStore`, along with a single-lock `LogViewSnapshot` (delivering architecture-deepening ticket 08 together). Users can inspect logs for `All instances` or a single retained server instance (including stopped instances), combined conjunctively with segment, level floor, and search.

**Blocked by:** None (design settled via `grill-with-docs`)

**Spec:** [spec.md](../spec.md), [ADR 0002](../../../docs/adr/0002-central-log-store-with-parsed-metadata.md)

**Status:** ready-for-human

- [x] `LogQuery` accepts `instance_id: Option<u64>`; on `All`, a selected instance keeps App lines plus that instance's server lines; on `Server`, only that instance's lines; on `App`, the dropdown stays visible and disabled while remembering the selected `instance_id`
- [x] `LogStore` exposes a single-lock view snapshot returning retained counts, filtered lines, retained instance snapshots (ordered by port ascending, newest-first on port ties), and clearability consistently
- [x] Dropdown always renders in the Console Logs toolbar (disabled when 0 server instances have retained lines), showing `All instances` first and each retained instance as `:<port> <short model name>` with `(stopped)` when not running and `#<id>` only when labels collide
- [x] Selected `instance_id` resets to `All instances` automatically when that instance no longer has retained lines in `LogStore`
- [x] Clear scopes to the active segment + instance filter: `Server` + single instance clears only that instance immediately (no confirm); `All` + single instance clears App + that instance immediately; `Server` + `All instances` keeps its confirmation dialog
- [x] Segment badge counts stay retained store totals (ignoring active filters) and the footer shows `shown / total` reflecting all active filters including instance filter
- [x] `log_parse` stays a top-level backend module (not nested under `log_store`)
- [x] In-module unit tests in `log_store.rs` cover `instance_id` filtering, snapshot consistency, retained instance ordering, and clear scopes
- [x] Headless UI tests in `src/ui_tests/logs.rs` cover instance dropdown filtering, disabled state on empty/`App`, stopped instance labeling, duplicate label `#<id>` disambiguation, auto-reset after clear, and single-instance vs all-instances clear confirmation
- [x] `cargo fmt --check`, `cargo clippy --offline --all-targets -- -D warnings`, `cargo test --offline ui_tests`, and `cargo test --offline` pass
- [ ] Manual GUI verification of dropdown appearance, wrapping, and real multi-instance switching (pending user verify)
