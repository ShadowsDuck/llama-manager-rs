# 08: LogStore single-lock view snapshot

**What to build:** Once ADR 0002 phase 2 (the instance filter dropdown) ships, add a single-lock view snapshot method to `LogStore` returning segment counts, filtered lines, and clearability together so the Console Logs view cannot observe mismatched counts and rows across separate locks. Keep `log_parse` at the top level of `backend` because multiple modules share it.

**Blocked by:** None — bundled with [04-instance-filter-dropdown.md](../../console-logs-redesign/issues/04-instance-filter-dropdown.md) (ADR 0002 phase 2 design settled via `grill-with-docs`)

**Spec:** [spec.md](../spec.md)

**Status:** ready-for-agent

- [ ] `LogStore` exposes a single-lock view snapshot returning counts, filtered lines, and clearability consistently
- [ ] Console Logs renders from that snapshot instead of acquiring separate locks and duplicating clearability checks
- [ ] `log_parse` remains a top-level backend module (not nested under `log_store`)
- [ ] All ADR 0002 invariants (receive-time ordering, per-buffer caps, verbatim raw text, stopped instance retention) remain intact
- [ ] In-module unit tests verify snapshot consistency and clearability across segments and filters
- [ ] Existing headless UI tests for Console Logs remain green; `cargo test --offline`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` show no regressions vs baseline
