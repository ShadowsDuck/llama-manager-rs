# 04: Server instance supervisor

**What to build:** Introduce a `supervisor` submodule under `server` that owns fleet state, launch preflight and planning (returning structured values instead of directly firing UI toasts), start/stop/tick lifecycle transitions, PID tracking, and health/VRAM synchronization. Remove direct external mutation of internal `ServerInstance` fields so every transition goes through the supervisor, and deduplicate `format_bytes`. Preserve the central `LogStore` contract (ADR 0002) so stopping an instance keeps its log lines intact.

**Blocked by:** 02: Per-model profile session and unified save, 03: Split server launch args and runtime seam

**Spec:** [spec.md](../spec.md)

**Status:** ready-for-human

- [x] Preflight and launch planning return structured results/warnings instead of directly emitting UI toasts
- [x] Fleet state, start, stop, polling ticks, and PID tracking transition exclusively through the supervisor interface
- [x] Callers outside `server` no longer mutate internal `ServerInstance` fields directly
- [x] Server start uses the unified `profiles` session save operation from ticket 02
- [x] `format_bytes` has a single shared implementation with no duplicate helper left behind
- [x] Stopping a server instance leaves its retained log lines intact in the central `LogStore` (ADR 0002)
- [x] In-module tests exercise preflight, start, stop, tick, and PID lifecycle transitions using the fake runtime adapter with no real `llama-server` process
- [x] Existing headless UI tests for Overview, launcher, and server actions remain green; `cargo test --offline`, `cargo clippy --offline --all-targets`, and `cargo fmt --check` show no regressions vs baseline
- [ ] Real server Start/Stop/logs GUI verification (pending user verify)
