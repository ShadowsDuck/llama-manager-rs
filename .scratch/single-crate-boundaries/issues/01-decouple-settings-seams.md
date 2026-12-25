# 01: Decouple settings from hardware and release structs

**What to build:** Remove the unnecessary dependencies from application settings on hardware placeholder detection and the release module's full installed-version record. Settings should derive its default backend configuration independently of hardware probing, and version activation should accept only the identifier and variant it actually stores, with all existing persistence and activation behavior preserved.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Application settings no longer imports or calls hardware detection helpers to construct default settings
- [ ] Version activation on application settings accepts only the version identifier and variant rather than the full release installed-version record
- [ ] Existing callers compile cleanly against the narrowed settings interface without widening visibility for tests
- [ ] In-module unit tests cover default settings creation and version activation (matching and missing version ids) without requiring hardware probing or release records
- [ ] Offline verification (`cargo test --offline`, `cargo clippy --offline --all-targets`, `cargo fmt --check`) matches or improves on baseline with no new warnings
