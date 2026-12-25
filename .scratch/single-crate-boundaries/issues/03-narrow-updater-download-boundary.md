# 03: Narrow download transport boundary for app self-updater

**What to build:** Decouple the app self-updater from the shared download transport's concrete HTTP client type by exposing only the narrow operations the updater actually needs (such as fetching release metadata and downloading an asset with cancellation and progress). Also make the updater's current version source explicit so a future move out of the binary crate cannot silently report the wrong package version.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The shared download transport no longer exposes a concrete HTTP client constructor to the app self-updater
- [ ] The app self-updater performs metadata fetches and downloads through narrow transport operations without importing or naming the HTTP client library directly
- [ ] The updater's current application version source is explicitly documented or passed so future crate extraction cannot silently drift from the binary version
- [ ] Update state transitions, digest verification, error handling, and cancellation/progress behavior remain unchanged and covered by in-module unit tests
- [ ] Offline verification (`cargo test --offline`, `cargo clippy --offline --all-targets`, `cargo fmt --check`) matches or improves on baseline with no new warnings
