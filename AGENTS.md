# AGENTS.md

## Project

Llama Manager — desktop app for managing `llama.cpp` backends and `.gguf` models.

- **Active project:** `llama-manager-rs/` (Rust 2024 + GPUI Kit)
- **Legacy project (reference only):** Go/MyGo files at repo root (`*.go`, `index.html`, `src/*.ts`) — do **not** delete until the cleanup preconditions in `llama-manager-rs/docs/CLEANUP_PLAN.md` are met.
- Primary target: Windows x64. Linux/macOS are incomplete.

## Commands

Run from `llama-manager-rs/`:

```powershell
cargo check --offline --all-targets
cargo test --offline
cargo build --offline
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
```

> `cargo check` และ `cargo test` **ไม่ได้สร้าง exe สำหรับเปิดใช้งาน** — ถ้าต้อง manual verify ให้รัน `cargo build --offline` แล้วเปิด `target/debug/llama-manager-rs.exe` (หรือ `cargo build --release --offline` สำหรับไฟล์จริง)

## Docs routing (read only what the task needs)

| Task | Read |
|---|---|
| Understand architecture, modules, data flow | `llama-manager-rs/docs/OVERVIEW.md` |
| Bugs, feature gaps, priorities, acceptance criteria | `llama-manager-rs/docs/BACKLOG.md` |
| Run/verify tests, manual matrix | `llama-manager-rs/docs/TESTING.md` |
| Move/delete legacy Go/MyGo files | `llama-manager-rs/docs/CLEANUP_PLAN.md` |
| Past UI change decisions (CR-01..04) | `llama-manager-rs/docs/archive/CHANGE_REQUESTS.md` |

`BACKLOG.md` is the **single source of truth** for remaining work. If another doc disagrees, trust `BACKLOG.md`. Do not add summary counts anywhere — the tables are the data.

## Hard constraints

- **Do not recreate the Playground page or in-app chat.** It was intentionally removed (CR-03). Chat is served by the llama.cpp WebUI via the `Open WebUI` button.
- **Verify `llama-server --help` against the real installed backend before adding/changing CLI flags.** Do not guess flag names or values. `--reasoning [on|off|auto]` is verified.
- Search code by **symbol/function name**, not line number.
- Keep the Go implementation as reference while its feature is still ❌/⚠️ in `BACKLOG.md`.
- Do not combine a large refactor with a bug fix — separate commits.

## Workflow

1. `git status` — confirm clean state; commit before starting.
2. Pick the highest-priority `P0` item from `BACKLOG.md`.
3. Run baseline commands before and after the change.
4. After changing code, run `cargo build --offline` — `check`/`test` do not produce a runnable exe. Open `target/debug/llama-manager-rs.exe` for UI/runtime checks.
5. Update the matching row/status in `BACKLOG.md` when the change is done.
6. For process/filesystem changes, also verify manually on Windows.
