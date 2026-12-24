# 03: Split server launch args and runtime seam

**What to build:** Finish splitting server management into a dedicated `server` module with a thin public entry point (declarations and re-exports only): extract pure CLI flag construction and `--help` capability filtering into `launch_args` with no OS dependency, isolate OS process spawn and teardown behind a `runtime` seam with a fake adapter for tests, and bring `instance` and `metrics` under `server`. Deduplicate `connect_host` into one single implementation inside `instance` (re-exported cleanly without a wrapper copy) and have `metrics` and UI callers use it.

**Blocked by:** 01: Per-model profile store module

**Spec:** [spec.md](../spec.md)

**Status:** resolved

- [x] A thin `server` entry point declares submodules and re-exports the public interface without holding implementation logic
- [x] `launch_args` builds CLI arguments and applies `--help` capability filtering with zero OS or process-spawning dependency
- [x] `runtime` encapsulates OS process spawn and teardown behind a seam that supports a fake adapter in tests
- [x] `instance` and `metrics` live under `server` with unchanged behavior
- [x] Exactly one `connect_host` implementation exists (in `instance`), re-exported without duplication, and used by `metrics` and UI callers
- [x] In-module unit tests cover `launch_args` flag translation, `--help` filtering, and `connect_host` normalization without launching a real backend
- [x] Existing app and headless UI tests pass unchanged; `cargo test --offline`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` show no regressions vs baseline
