# 02: Per-model profile session and unified save

**What to build:** Add a GPUI-free `session` submodule under `profiles` that owns the active model path, loaded profile set, baseline server configuration snapshot, dirty-state check, and monotonic async load generation guard. Route loading, dirty checking, saving, resetting, profile CRUD, and server-start saving through one consistent interface so save errors are always propagated instead of silently discarded and in-memory snapshots never drift from disk. Resolve the double-snapshot workaround by normalizing values on load where possible (or funneling any unavoidable post-UI-apply baseline alignment through one explicit session method).

**Blocked by:** 01: Per-model profile store module

**Spec:** [spec.md](../spec.md)

**Status:** ready-for-agent

- [ ] Starting a model load advances and returns a generation token, and completing a load with a stale token is ignored
- [ ] Dirty state compares active configuration against the session baseline accurately after load, edit, save, reset, and profile switch
- [ ] Switching models while dirty remains blocked so unsaved edits are never discarded silently
- [ ] The double-snapshot workaround is eliminated via load-time normalization (or explicitly funneled through one documented session method if a UI control forces transformation)
- [ ] Saving executes disk persistence, active profile update, and baseline refresh as one operation returning a `Result`; server start uses this same operation and surfaces write errors instead of swallowing them
- [ ] Reset restores the active profile's last saved baseline without affecting other named profiles
- [ ] Profile create, rename, delete, and switch update the session active pointer and baseline together
- [ ] In-module tests cover generation guarding, dirty tracking, reset, unified save error propagation, and profile switching without opening a desktop window
- [ ] Existing headless UI tests for Models dirty/reset/save, named profiles, and launcher remain green; `cargo test --offline`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` show no regressions vs baseline
