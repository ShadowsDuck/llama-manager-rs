# 07: Right-size UI tests and shrink main entry

**What to build:** After the deep backend modules exist, keep non-visual domain tests as in-module tests inside each deep module (`profiles`, `server`, `release`, `updater`) — inline for small/moderate modules, split with `#[cfg(test)] #[path = "..."] mod tests;` only when a file grows large — and move `mod ui_tests` out of `src/main.rs` into `src/ui_tests/` split by feature (`mod.rs`, `harness.rs`, `shell.rs`, `overview.rs`, `models.rs`, `releases.rs`, `logs.rs`, `settings.rs`) with `AGENTS.md` updated in the same change. Preserve test names, assertions, and behavior without changing production code or visibility. Keep the repository a binary-only crate (no `src/lib.rs` or root `tests/` added solely for tests).

**Blocked by:** 02: Per-model profile session and unified save, 04: Server instance supervisor, 05: Decouple app self-updater from download poller, 06: Backend release archive seam and unified reconciliation

**Spec:** [spec.md](../spec.md)

**Status:** resolved

- [x] `AGENTS.md` test location rules are updated to match `src/ui_tests/` and the Hybrid testing strategy
- [x] Non-visual domain assertions are covered directly by in-module tests in `profiles`, `server`, `release`, and `updater` without opening a desktop window
- [x] `mod ui_tests` is moved out of `src/main.rs` into `src/ui_tests/` (`mod.rs`, `harness.rs`, and feature files) preserving test names, assertions, and behavior
- [x] No production code or production visibility is changed to support moving UI tests (test helpers in `harness.rs` may use `pub(super)`)
- [x] The repository remains a binary-only crate with no `src/lib.rs` or root `tests/` added solely for tests
- [x] `cargo test --offline ui_tests`, `cargo test --offline`, `cargo clippy --offline --all-targets -- -D warnings`, and `cargo fmt --check` pass
- [x] `git diff` confirms the change is strictly test reorganization and documentation updates
