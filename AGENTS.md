# AGENTS.md

## Project

Llama Manager — desktop app for managing `llama.cpp` backends and `.gguf` models.

- Active: `llama-manager-rs/` (Rust 2024 + GPUI Kit). Primary target: Windows x64 (Linux/macOS incomplete).
- Legacy: Go/MyGo files at repo root (`*.go`, `index.html`, `src/*.ts`) — reference only.

## Commands

Run from `llama-manager-rs/`. `--offline` is mandatory.

```
cargo check --offline --all-targets
cargo test --offline
cargo clippy --offline --all-targets
cargo fmt --check
cargo build --offline            # add --release only when needed
```

- `check`/`test` produce no executable. Build before runtime/UI verification. Debug exe: `target/debug/llama-manager-rs.exe`.
- If a crate is missing from the local cache, stop and ask. Never drop `--offline` on your own.
- Record baseline Clippy warnings. Don't add new ones or fix unrelated ones. Use `-D warnings` only when the baseline is clean.

### Build and restart (builds only, not check/test/clippy/fmt)

- Windows locks the running `.exe`, so close the app before `cargo build`. Check with `Get-Process llama-manager-rs -ErrorAction SilentlyContinue`.
- Stop an instance only by exact PID, after confirming it is this repo's debug exe (`Get-CimInstance Win32_Process` → `ExecutablePath`) or that you started it. If ownership can't be proven, ask first.
- After a successful build, start `target/debug/llama-manager-rs.exe` without waiting for a request, record the new PID, and leave it open. Report the PID.

## Documentation

Read only what the task needs. Paths are relative to `llama-manager-rs/`.

| Task | Doc |
|---|---|
| Architecture, modules, data flow | `docs/OVERVIEW.md` |
| Finished-work archive + Go→Rust parity inventory; active work lives in `.scratch/<feature>/issues/` | `docs/BACKLOG.md` |
| Tests and manual verification | `docs/TESTING.md` |
| Legacy cleanup | `docs/CLEANUP_PLAN.md` |
| Plans for upcoming features/redesigns | `docs/plan/*.md` |

- Active work lives in `.scratch/<feature>/issues/` (Matt local tracker, see `docs/agents/issue-tracker.md`); `BACKLOG.md` is archive only (finished work + parity inventory) — do not add active work there. For architecture/behavior, trust `OVERVIEW.md` and the code. Report doc drift to the user.
- Don't add summary counts; the tables are the data.

## Hard Constraints

- Do not recreate the Playground page or in-app chat (removed in CR-03). Chat is served by llama.cpp WebUI via the `Open WebUI` button.
- Do not port chat-only Go features (chat tree/branching, sessions, edit/regenerate, image attachment, stop stream, chat model selector, vision badge). If they show up as incomplete backlog items, tell the user instead of implementing.
- Never guess llama.cpp CLI flags or values. Locate the installed backend via app settings (`app_data_dir`) and verify with `llama-server --help`. If you can't, ask.
- Search code by symbol/function name, not line number.
- Keep legacy Go code while its feature is ❌/⚠️ in the `BACKLOG.md` parity table (archive) and its `.scratch` ticket is unfinished. Move/delete only after `CLEANUP_PLAN.md` preconditions are met and the user approves.
- Don't combine large refactors with bug fixes. Use separate commits.

## Safety

The app spawns `llama-server`; other instances may belong to LM Studio, Ollama, or other apps.

- Never kill by process name (`taskkill /IM`, `Stop-Process -Name`, etc.), and never infer ownership from name, exe, or port alone.
- Stop a process only by a PID verified as this app's or your own test run (check PID, exe path, command line, parent PID, creation time), or with explicit user approval for that process. Prefer asking the user to press Stop in the app.
- The user's models directory and `app_data_dir` are read-only by default (listing/reading and `llama-server --help` are fine). Don't write, move, or delete there, or anywhere outside the repo, without task-specific scope and user approval.

## Division of Labor

The app is GUI-only (no headless mode). The agent can't see or click the GUI.

- **Agent:** edit code; run checks/builds; inspect processes, ports, files via PowerShell (`Get-Process`, `Get-NetTCPConnection`, `Get-CimInstance Win32_Process`); update the `.scratch` ticket's `Status:` and `TESTING.md`.
- **User:** GUI actions (Start/Stop/Restart), read in-app logs, close the window, judge UI appearance.

For GUI/process/filesystem changes: give exact steps and what will be checked → user performs them → verify processes/ports/files yourself → record user observations as "reported by user". Never claim GUI verification from compilation, tests, or instructions alone, and never mark a manual test DONE without actual verification.

## Asking the user

When you need a decision, approval, or clarification (missing crate, unverifiable backend, stopping a user-owned process, overlapping git changes, ambiguous scope, commit doubts), use the **Questions** tool (e.g. `AskUserQuestion`) instead of a free-text question.

- 2–4 short, mutually exclusive options. Put the recommended one first, labeled "(Recommended)". The user can still type their own answer.
- One decision per question. Batch independent questions in a single call.
- Write questions in Thai, keeping technical terms in English.
- Don't ask what code, docs, git, or `--help` can answer.
- Use plain text only if the Questions tool is unavailable.

## Workflow

1. **Git:** Run `git status` first. Preserve all existing changes. If user changes overlap files you must edit, ask (commit / stash / continue as-is). Never overwrite or discard them.
2. **Task:** Follow the user's explicit request (review, audit, explanation, and investigation count). Pick the top ready ticket (blockers done, lowest number first) from `.scratch/<feature>/issues/` only when asked to continue development with no task given.
3. **Baseline** (only for tasks that edit files; skip for read-only): run check, test, clippy, fmt. Keep results (including existing Clippy warnings) for the final report; don't write them to a file. If the baseline fails, stop and report before changing anything.
4. **Implement:** Small, focused changes. Re-run all baseline checks, compare, then `cargo build --offline`.
5. **Verify:** Do agent-accessible checks; hand off GUI-only checks to the user. Don't claim unobserved behavior works.
6. **Docs:** Update the `.scratch` ticket `Status:` and `TESTING.md` only for verified work. Items awaiting GUI checks stay "pending user verify".
7. **Commit:** Only on an explicit instruction from the user in that turn (e.g. "commit", "commit ได้เลย"). Otherwise leave changes unstaged and report "No commit — awaiting your commit instruction." Exception: when running Matt's `/implement` on a `.scratch` ticket, the skill's per-ticket auto-commit applies (commit that ticket's work when done and verified) — see `docs/agents/issue-tracker.md`.
   - One conventional commit per task (`fix:`, `feat:`, `chore:`), in English, via the `git-commit` skill. Note pending GUI verification in the body. A commit is not "DONE".
   - Stage only your changes — never `git add .` or `-A`. For files with mixed user/agent changes, build a patch of your hunks and `git apply --cached <patch>`. Inspect `git diff --cached` before committing.
   - If changes can't be isolated or anything is in doubt (scope, message, overlap, failing checks), ask before staging.
   - Never commit pre-existing user changes. Never push, amend, or rebase. No empty commits for read-only tasks.

## Reporting

Report in Thai, keeping technical terms in English. Commit messages are English, conventional-commit style.

- **Repo changed:** changed files + brief descriptions; commit hash or "No commit" with reason; commands run and results (baseline vs after); agent-verified checks; remaining user actions and GUI results ("reported by user"); risks/limitations/surprises.
- **Read-only task:** findings; "No commit"; commands run (if any); risks/limitations/surprises.

## Agent skills

### Issue tracker

Local markdown issues live under `.scratch/<feature>/` (active work); `llama-manager-rs/docs/BACKLOG.md` is archive only. See `docs/agents/issue-tracker.md`.

### Triage labels

Default triage label vocabulary (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context domain docs. See `docs/agents/domain.md`.
