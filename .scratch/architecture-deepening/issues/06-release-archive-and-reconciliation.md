# 06: Backend release archive seam and unified reconciliation

**What to build:** Reorganize backend release management into a `release` module with a thin public entry point (declarations and re-exports only), an internal `archive` submodule isolating tar/zip extraction behind an `extract_archive` seam, and a `manager` submodule holding release policy and one unified reconciliation path for install, uninstall, and activate flows. Ensure settings save errors during reconciliation are propagated instead of silently dropped. Do not create a separate `reconciliation` file yet.

**Blocked by:** None (can start immediately)

**Spec:** [spec.md](../spec.md)

**Status:** ready-for-human

- [x] A thin `release` entry point declares submodules and re-exports the public interface without holding implementation logic
- [x] Archive extraction (tar/zip parsing) is isolated inside `archive` behind an internal `extract_archive` seam
- [x] Install, uninstall, and activate all run through one reconciliation routine in `manager` that keeps installed flags and versions consistent with disk
- [x] Settings save errors during reconciliation are returned and surfaced rather than ignored
- [x] No premature `reconciliation` submodule is added
- [x] In-module temp-directory tests cover archive extraction safety and unified reconciliation (including propagated save error behavior)
- [x] Existing headless UI tests for Releases remain green; `cargo test --offline`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` show no regressions vs baseline
