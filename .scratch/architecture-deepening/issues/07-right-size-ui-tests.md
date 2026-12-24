# 07: Right-size UI tests and shrink main entry

**What to build:** After the deep backend modules exist, ensure non-visual domain tests live inside each deep module (`profiles`, `server`, `release`, `updater`) and keep `ui_tests` focused strictly on UI wiring and user interaction flows. Keep the repository a binary-only crate (no `src/lib.rs` or root `tests/` added solely for tests). Only move `mod ui_tests` out of the main binary file if the UI test location rule in `AGENTS.md` is updated as part of this ticket.

**Blocked by:** 02: Per-model profile session and unified save, 04: Server instance supervisor, 05: Decouple app self-updater from download poller, 06: Backend release archive seam and unified reconciliation

**Spec:** [spec.md](../spec.md)

**Status:** ready-for-agent

- [ ] Non-visual domain assertions are covered directly by in-module tests in `profiles`, `server`, `release`, and `updater` without opening a desktop window
- [ ] `ui_tests` covers UI wiring and interaction flows without duplicating pure domain rule tests
- [ ] The repository remains a binary-only crate with no `src/lib.rs` added solely for tests
- [ ] If `mod ui_tests` is moved into a dedicated `ui_tests` directory, `AGENTS.md` is updated in the same change to match
- [ ] `cargo test --offline`, `cargo test --offline ui_tests`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` pass with no regressions vs baseline
