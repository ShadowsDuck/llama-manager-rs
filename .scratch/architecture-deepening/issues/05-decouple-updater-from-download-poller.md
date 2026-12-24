# 05: Decouple app self-updater from download poller

**What to build:** Stop the shared download poller from unconditionally mutating app self-update state during unrelated backend release installs by giving download polling a typed progress target/sink. Deepen `UpdateState` so it owns phase transitions and computes the status summary and digest warning text in one place, allowing the Settings UI to render that projection directly without duplicating branching logic.

**Blocked by:** None (can start immediately)

**Spec:** [spec.md](../spec.md)

**Status:** ready-for-human

- [x] Download polling writes progress only to its caller-supplied target/sink; installing a backend release never mutates app self-update state
- [x] `UpdateState` owns update phase transitions and exposes a single status summary projection covering normal states and digest warnings
- [x] The Settings UI renders `UpdateState`'s projection directly with duplicated status and digest-warning branching removed
- [x] Unit tests verify download progress isolation across release vs app-update targets and verify `UpdateState` summary outputs for each phase and digest warning
- [x] Existing headless UI tests for Settings updates and Releases remain green; `cargo test --offline`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` show no regressions vs baseline
