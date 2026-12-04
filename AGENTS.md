# AGENTS.md

## Project

Llama Manager — desktop app for managing `llama.cpp` backends and `.gguf` models.

- **Active project:** `llama-manager-rs/` (Rust 2024 + GPUI Kit)
- **Legacy project (reference only):** Go/MyGo files at repo root (`*.go`, `index.html`, `src/*.ts`)
- Primary target: Windows x64. Linux/macOS are incomplete.

## Docs routing (read only what the task needs)

| Task | Read |
|---|---|
| Understand architecture, modules, data flow | `llama-manager-rs/docs/OVERVIEW.md` |
| Bugs, feature gaps, priorities, acceptance criteria | `llama-manager-rs/docs/BACKLOG.md` |
| Run/verify tests, manual matrix | `llama-manager-rs/docs/TESTING.md` |
| Move/delete legacy Go/MyGo files | `llama-manager-rs/docs/CLEANUP_PLAN.md` |
| Past UI change decisions (CR-01..04) | `llama-manager-rs/docs/archive/CHANGE_REQUESTS.md` |

`BACKLOG.md` is the **single source of truth** for remaining work. If another doc disagrees, trust `BACKLOG.md`. Do not add summary counts anywhere — the tables are the data.

## Commands

Run from `llama-manager-rs/`:

```powershell
cargo check --offline --all-targets
cargo test --offline
cargo clippy --offline --all-targets      # see "Clippy baseline" below
cargo fmt --check
cargo build --offline                     # debug exe: target/debug/llama-manager-rs.exe
cargo build --release --offline           # release exe
```

- `cargo check` and `cargo test` **do not produce a runnable exe.** For any runtime/UI verification, run `cargo build --offline` first.
- **Close the app before building.** On Windows a running exe is locked and the link step fails. Check with `Get-Process llama-manager-rs -ErrorAction SilentlyContinue`; if it is running, ask the user to close it. Do not kill it yourself.
- **Clippy baseline:** record the warnings before you change anything. Do not add new warnings. Use `-D warnings` as the gate only once the existing baseline warnings (e.g. `dead_code`) are cleared; do not "fix" unrelated warnings as part of another task.

## Hard constraints

- **Do not recreate the Playground page or in-app chat** (removed on purpose, CR-03). Chat is served by the llama.cpp WebUI via the `Open WebUI` button. This also rules out porting chat-only Go features back (chat tree/branching, chat sessions, edit/regenerate, attach image, stop stream, router model selector in chat, vision badge), even if the Go code or a `BACKLOG.md` row still shows them as ❌. If you find such a row, tell the user instead of implementing it.
- **Verify CLI flags against the real backend. Never guess flag names or values.** Run `llama-server --help` from the installed backend and read it before adding or changing any flag. Find the install location from the app's settings (`app_data_dir`) — do not assume a path; if you cannot find it, ask the user.

  | Flag | Verified values | llama.cpp build |
  |---|---|---|
  | `--reasoning` | `on` / `off` / `auto` | TODO: fill in build number |

  If the installed build differs from the one in this table, re-verify before relying on a flag.
- Search code by **symbol/function name**, not line number.
- Keep the Go implementation while its feature is still ❌/⚠️ in `BACKLOG.md`. Delete or move legacy files only after the preconditions in `CLEANUP_PLAN.md` are met **and** the user approves.
- Do not combine a large refactor with a bug fix — separate commits.

## Safety: processes and files

The app spawns `llama-server`, and the user may have other `llama-server` instances running that this app did not start.

- **Never kill by name.** No `taskkill /IM ...`, no `Stop-Process -Name ...`, no piping `Get-Process llama-server` into a kill.
- Stop a process only by **PID that you have confirmed** was started by the app or by your own test run (check the parent PID / command line), or after the user explicitly says so. Prefer asking the user to press Stop in the app.
- Do not delete or modify anything outside the repository, and never touch the user's models directory or app data directory unless the task is specifically about them and the user agreed.

## Division of labor (agent vs user)

The app is **GUI-only**: `main.rs` parses no CLI arguments and opens a window immediately. There is no headless mode, so the agent cannot drive the UI.

**Agent does:** edit code; run `cargo check` / `test` / `build` / `clippy` / `fmt`; inspect processes, ports and files via PowerShell (`Get-Process`, `Get-NetTCPConnection`, `Get-CimInstance Win32_Process` for parent PID/command line); update `BACKLOG.md` / `TESTING.md`.

**User does:** anything that needs the window — pressing Start/Stop/Restart, reading in-app logs, closing the window, judging whether the UI looks right.

Rules:

- **Process/filesystem changes need a manual Windows check, done as a handoff:** the agent lists the exact clicks and what it will observe, the user performs only the clicks, then the agent verifies the resulting processes, ports and files itself.
- **Never tick a manual-matrix row or mark an item `DONE` for GUI behavior you did not observe.** Ask the user for the result and record it as "reported by user".

## Workflow

1. `git status`. If the tree is clean, continue. If it is dirty with changes you did not make, **do not commit them**. Continue if they are unrelated to the task; if they touch files you need to edit, stop and ask once (commit, stash, or continue as-is).
2. Task = what the user asked for. If they did not specify one, take the highest-priority `P0` item in `BACKLOG.md`.
3. Run `cargo check`, `cargo test` and `cargo clippy` first and note the baseline.
4. Make the change (small, focused). Re-run the same commands after the change, plus `cargo build --offline`.
5. Verify as described in **Division of labor**.
6. Update the matching row/status in `BACKLOG.md` (and `TESTING.md` if a matrix row applies), only for what was actually verified.
7. When the task passes check/test/clippy/fmt, **commit your own changes without asking**:
   - stage only the files you changed (`git add <paths>`, never `git add .` or `-A`)
   - one commit per task, conventional-commit message in English, via the `git-commit` skill
   - never push, amend or rebase; never commit the user's pre-existing changes
   - a commit is not `DONE`: items waiting on the user's GUI check stay "pending user verify" in `BACKLOG.md`, and the commit message body says so

## Reporting and language

- Report to the user in Thai (keep technical terms in English). Commit messages in English, conventional-commit style (`fix:`, `feat:`, `chore:` ...).
- End each task with: what changed (files), the commit hash, commands run and their results, what you verified yourself, what is still waiting on the user, and any risks or surprises.
