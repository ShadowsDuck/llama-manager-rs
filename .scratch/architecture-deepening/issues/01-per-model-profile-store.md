# 01: Per-model profile store module

**What to build:** Separate per-model profile persistence and domain rules out of server management into a dedicated GPUI-free `profiles` module with a thin public entry point (declarations and re-exports only) and a `store` submodule. Keep every ADR 0001 invariant intact: filename-keyed profile wrappers in the app data directory's configs folder, legacy single-config and sidecar seeding precedence, immutable Default profile, atomic writes, corrupt-file `.bak` backup before overwrite, never deleting profiles when a model is removed, and complete CRUD name validation.

**Blocked by:** None (can start immediately)

**Spec:** [spec.md](../spec.md)

**Status:** ready-for-agent

- [ ] A thin `profiles` entry point declares submodules and re-exports the public interface without holding implementation logic
- [ ] The `profiles` module has no GPUI dependency
- [ ] Filename-keyed storage, legacy single-config seeding, sidecar fallback precedence, and keeping profile files when a model is deleted are preserved (ADR 0001)
- [ ] Corrupt primary profile files fall back to Default in memory and write a `.bak` backup without overwriting an existing backup
- [ ] Normalization ensures an immutable Default profile exists, the active pointer is valid, and every profile matches the requested model path
- [ ] Profile name validation enforces non-empty, no control characters, reserved Default name, and case-insensitive uniqueness; Default cannot be renamed or deleted, and deleting the active profile falls back to Default
- [ ] In-module temp-directory tests exercise all persistence, seeding, backup, normalization, and CRUD validation rules without opening a desktop window
- [ ] Existing app and headless UI tests pass unchanged; `cargo test --offline`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` show no regressions vs baseline
