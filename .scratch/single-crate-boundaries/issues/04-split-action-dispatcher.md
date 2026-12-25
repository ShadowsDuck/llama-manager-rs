# 04: Split action dispatcher into feature modules

**What to build:** Break the monolithic action dispatcher into cohesive feature submodules inside a directory module while preserving all app behavior identically. Group methods by responsibility: shared helpers and state accessors, server lifecycle and instance controls, model scanning/selection/import/deletion, profile CRUD and dialogs, server config collection/apply/load/save/reset, backend release management and download polling, and app self-update workflows.

**Blocked by:** 01: Decouple settings from hardware and release structs, 02: Extract OS file identity and symlink helpers from models manager, 03: Narrow download transport boundary for app self-updater

**Status:** ready-for-human

- [x] The action dispatcher is organized as a directory module with cohesive feature submodules rather than a single multi-thousand-line file
- [x] Each submodule owns one clear feature area (shared helpers, server, models, profiles, config, releases, updater) with no unnecessary tiny pass-through files
- [x] Module visibility stays as narrow as possible and no production visibility is widened solely for tests
- [x] Existing in-module unit tests move alongside the feature helpers they test and all existing unit and headless UI integration tests pass without behavioral change
- [x] Offline verification (`cargo test --offline`, `cargo clippy --offline --all-targets`, `cargo fmt --check`) matches or improves on baseline with no new warnings
