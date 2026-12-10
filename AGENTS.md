# AGENTS.md

## Project

Llama Manager — desktop app for managing `llama.cpp` backends and `.gguf` models.

- Active project: `llama-manager-rs/` (Rust 2024 + GPUI Kit)
- Legacy project: Go/MyGo files at repo root (`*.go`, `index.html`, `src/*.ts`) — reference only.
- Primary target: Windows x64. Linux/macOS are incomplete.

## Commands

Run from `llama-manager-rs/`:

```
cargo check --offline --all-targets
cargo test --offline
cargo clippy --offline --all-targets
cargo fmt --check
cargo build --offline
cargo build --release --offline
```

- `cargo check` and `cargo test` do not produce a runnable executable. Build before runtime/UI verification.
- Debug executable: `target/debug/llama-manager-rs.exe`.
- Close the app before `cargo build` (Windows locks the running `.exe`). Check with `Get-Process llama-manager-rs -ErrorAction SilentlyContinue`.
  - If the agent started the process for this task, stop it by that exact PID.
  - If the process belongs to the user, ask before stopping it. Never kill by process name.
  - **Required:** after a successful `cargo build --offline`, restart the app for the user without waiting for a request. Verify that the running instance is this repo's debug exe (`Get-CimInstance Win32_Process` → `ExecutablePath`), stop it by that exact PID, then start `target/debug/llama-manager-rs.exe` and record the new PID. If an instance cannot be proven to be this repo's build, ask before stopping it; if none is running, just start one.
  - Leave the restarted app open for the user, and report the new PID. Do not stop it when the task ends.
  - The agent cannot see or click the GUI; GUI checks still need the user.
  This applies to builds only, not to `check`, `test`, `clippy`, or `fmt`.
- `--offline` is mandatory. If a command fails because a crate is missing from the local cache, stop and ask the user. Never drop `--offline` on your own.
- Record existing Clippy warnings before changes. Do not introduce new warnings or fix unrelated baseline warnings. Use `-D warnings` only after the baseline is clean.

## Documentation

Read only what the task requires:

| Task | Documentation |
|---|---|
| Architecture, modules, data flow | `docs/OVERVIEW.md` |
| Bugs, priorities, acceptance criteria | `docs/BACKLOG.md` |
| Tests and manual verification | `docs/TESTING.md` |
| Legacy cleanup | `docs/CLEANUP_PLAN.md` |
| Historical UI decisions (CR-01..04) | `docs/archive/CHANGE_REQUESTS.md` |

Paths are relative to `llama-manager-rs/`.

`BACKLOG.md` is the single source of truth for remaining work, status, and priority. If documents disagree on those, trust `BACKLOG.md`. For architecture and behavior, trust `OVERVIEW.md` and the actual code, and report the doc drift to the user. Do not add summary counts; the tables are the data.

## Hard Constraints

- Do not recreate the Playground page or in-app chat. They were intentionally removed (CR-03). Chat is served by llama.cpp WebUI through the `Open WebUI` button.
- Do not port chat-only Go features back, including chat tree/branching, sessions, edit/regenerate, image attachment, stop stream, chat model selector, or vision badge. If these appear as incomplete backlog items, inform the user instead of implementing them.
- Never guess llama.cpp CLI flags or values. Before adding or changing a flag, locate the installed backend through app settings (`app_data_dir`) and verify it using `llama-server --help`. If the backend cannot be located or verified, ask the user.
- Search code by symbol/function name, not line number.
- Keep legacy Go code while its feature is ❌/⚠️ in `BACKLOG.md`. Move/delete it only after `CLEANUP_PLAN.md` preconditions are met and the user approves.
- Do not combine large refactors with bug fixes. Separate commits.

## Safety

The app spawns `llama-server`; other instances may belong to LM Studio, Ollama, or other applications.

- Never kill by process name. No `taskkill /IM`, `Stop-Process -Name`, or equivalent name-based termination.
- Stop a process only by a PID confirmed to belong to this app or your own test run, or after explicit user approval for that specific process.
- Before stopping, verify PID, executable path, command line, and ownership. Check parent PID and process creation details where available.
- Never infer ownership from process name, executable name, or port alone.
- Prefer asking the user to press Stop in the app.
- Never modify/delete files outside the repository without task-specific scope and user approval.
- The user's models directory and `app_data_dir` are read-only by default: you may list/read them and run `llama-server --help` from the installed backend to verify flags. Never write, modify, move, or delete anything there without task-specific scope and user approval.

## Division of Labor

The app is GUI-only: `main.rs` opens a window immediately and has no headless mode.

- Agent: Edit code; run checks/builds; inspect processes, ports, and files using PowerShell (`Get-Process`, `Get-NetTCPConnection`, `Get-CimInstance Win32_Process`); update `BACKLOG.md` and `TESTING.md`.
- User: Perform GUI actions such as Start/Stop/Restart, read in-app logs, close the window, and judge UI appearance.

For GUI or process/filesystem changes requiring user interaction:

1. Give the user exact steps and explain what will be checked.
2. Ask the user to perform the required actions.
3. Verify resulting processes, ports, and files yourself where possible.
4. Record user observations as "reported by user".

Never claim GUI verification based only on compilation, automated tests, or instructions. Never mark a manual test "DONE" without actual verification.

## Workflow

1. **Inspect Git:** Run `git status` first. If dirty, preserve all existing changes. Continue when changes are unrelated. If user changes overlap files you need to edit, ask once whether to commit, stash, or continue as-is. Never overwrite or discard user changes.

2. **Identify the task:** Follow the user's explicit request. Only select the highest-priority `P0` from `BACKLOG.md` when the user asks to continue development without specifying a task. Review, audit, explanation, and investigation requests are explicit tasks.

3. **Baseline:** Required only for tasks that will edit repository files. Skip it for read-only tasks (review, audit, explanation, investigation); run only the commands the task actually needs. Before editing, run and record:

   - `cargo check --offline --all-targets`
   - `cargo test --offline`
   - `cargo clippy --offline --all-targets`
   - `cargo fmt --check`

   Keep the baseline results (including existing Clippy warnings) for the final report; do not write them to a file. If the baseline itself fails (compile error or failing tests), stop and report it before changing anything.

4. **Implement:** Make small, focused changes. Re-run all baseline checks after editing, compare against baseline, then run `cargo build --offline`. Run release builds only when needed.

5. **Verify:** Perform agent-accessible checks and hand off GUI-only verification to the user. Do not claim unobserved behavior works.

6. **Update documentation:** Update matching `BACKLOG.md` and `TESTING.md` entries only for verified work. Items awaiting GUI checks remain "pending user verify".

7. **Commit:** Do not stage or commit on your own. Wait for an explicit commit instruction from the user in that turn (for example, "commit" or "commit ได้เลย"); only then commit the agent's changes for the current/last task. Until then, leave changes unstaged in the working tree and report "No commit — awaiting your commit instruction." When the user gives that instruction:

   - Use one conventional commit per task (`fix:`, `feat:`, `chore:`, etc.) in English via the `git-commit` skill.
   - Stage only your changes. Never use `git add .` or `git add -A`.
   - If a file contains both user changes and your changes, stage only your hunks. `git add -p` is interactive and may not work for you; instead, build a patch containing only your hunks and apply it with `git apply --cached <patch>`. Never stage the entire file in this case.
   - Inspect `git diff --cached` before committing.
   - If changes cannot be reliably isolated, do not commit. Explain and ask how to proceed.
   - If anything about the commit is in doubt (scope, message, overlapping user changes, or failing checks), ask the user before staging or committing.
   - Never commit pre-existing user changes. Never push, amend, or rebase.
   - A commit is not equivalent to "DONE". Mention pending GUI verification in the commit body and keep the backlog status "pending user verify".
   - Do not create empty commits for review/investigation tasks. Report "No commit" when no repository changes were made.

## Reporting

Report in Thai; keep technical terms in English. Commit messages must be in English and follow conventional-commit style.

**Tasks that changed the repository** — end with:

- Changed files and brief descriptions.
- Commit hash, or "No commit" with reason (for example, "No commit — awaiting your commit instruction").
- Commands run and results (including baseline vs. after comparison).
- Verification performed directly by the agent.
- Remaining user actions and GUI results ("reported by user").
- Risks, limitations, or surprises.

**Read-only tasks (review, audit, explanation, investigation)** — short form:

- Findings.
- "No commit" (no repository changes).
- Commands run, if any.
- Risks, limitations, or surprises.
