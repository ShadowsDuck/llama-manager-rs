# 06: Split overview view into focused UI submodules

**What to build:** Break the monolithic overview view into cohesive UI submodules inside a directory module without changing any visual appearance, layout, accessibility properties, or interaction behavior. Group code by visual responsibility: overview framing with instance tabs and launcher controls, instance detail header and stats strip, chart and memory card visualizations, and the recent logs panel.

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] The overview view is organized as a directory module with cohesive visual submodules rather than a single multi-thousand-line file
- [x] Each submodule owns one clear visual area (overview framing/tabs/launcher, detail and stats strip, chart and memory card, recent logs)
- [x] Module visibility stays as narrow as possible and no visual, layout, copy, or accessibility properties change
- [x] Existing unit tests move alongside the helpers they test and all overview headless UI integration tests pass unchanged
- [x] Offline verification (`cargo test --offline`, `cargo clippy --offline --all-targets`, `cargo fmt --check`) matches or improves on baseline with no new warnings
