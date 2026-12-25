# 05: Split models view into focused UI submodules

**What to build:** Break the monolithic models view into cohesive UI submodules inside a directory module without changing any visual appearance, layout, accessibility properties, or interaction behavior. Group code by visual responsibility: page framing and command bar, sortable table delegates and row/action cell builders for models and profiles, profiles card rendering, and the model settings panel (including VRAM/context fitting helpers and form groups).

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] The models view is organized as a directory module with cohesive visual submodules rather than a single multi-thousand-line file
- [x] Each submodule owns one clear visual area (page framing/command bar, table delegates and action cells, profiles card, model settings panel)
- [x] Module visibility stays as narrow as possible and no visual, layout, copy, or accessibility properties change
- [x] Existing unit tests move alongside the helpers they test and all models headless UI integration tests pass unchanged
- [x] Offline verification (`cargo test --offline`, `cargo clippy --offline --all-targets`, `cargo fmt --check`) matches or improves on baseline with no new warnings
