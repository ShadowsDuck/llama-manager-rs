# 02: Extract OS file identity and symlink helpers from models manager

**What to build:** Separate platform-specific file identity comparison and symlink helpers out of the models manager into a dedicated backend OS file-operations helper module. The models manager keeps catalog scanning, validation, registration, and deduplication logic with identical external behavior on Windows and fallback platforms.

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] Platform-specific file identity lookup and equality comparison live in a dedicated backend OS file-operations helper module rather than inside the models manager
- [x] Any symlink helper operations used by model registration/management live alongside the OS file-operations helper
- [x] The models manager retains catalog scanning, validation, and registration rules without containing raw Windows file-handle API calls
- [x] External model deduplication, registration, and validation behavior remains identical and covered by in-module unit tests
- [x] Offline verification (`cargo test --offline`, `cargo clippy --offline --all-targets`, `cargo fmt --check`) matches or improves on baseline with no new warnings
