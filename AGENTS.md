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

- Windows locks the running `.exe`. Before `cargo build`, find the app with `Get-Process llama-manager-rs -ErrorAction SilentlyContinue` and stop it per Safety (exact, verified PID). If ownership can't be proven, ask first.
- After a successful build, start `target/debug/llama-manager-rs.exe` without waiting for a request, record the new PID, and leave it open. Report the PID.

## Documentation

Read only what the task needs. Paths are relative to `llama-manager-rs/`.

| Task | Doc |
|---|---|
| Manual verification checklists | `.scratch/<feature>/issues/` (per-feature checklist tickets) |
| Issue tickets | `.scratch/<feature>/issues/` |
| Agent workflow conventions | `../docs/agents/` |

- Active work lives in `.scratch/<feature>/issues/` (see `## Agent skills`).
- For architecture/behavior, trust the code and the relevant `.scratch/<feature>/issues/` tickets. Report doc drift to the user.

## Hard Constraints

- Do not recreate the Playground page or in-app chat (removed in CR-03). Chat is served by llama.cpp WebUI via the `Open WebUI` button.
- Do not port chat-only Go features (chat tree/branching, sessions, edit/regenerate, image attachment, stop stream, chat model selector, vision badge). If they show up as incomplete backlog items or tickets, tell the user instead of implementing.
- Never guess llama.cpp CLI flags or values. Locate the installed backend via app settings (`app_data_dir`) and verify with `llama-server --help`. If you can't, ask.
- Search code by symbol/function name, not line number.
- Keep legacy Go code while its `.scratch` ticket is unfinished. Move/delete only after that ticket's preconditions are met and the user approves.
- Don't combine large refactors with bug fixes. Use separate commits.

## Code Comments (source code only, not docs)

- Don't add comments that explain code or its implementation. Prefer self-explanatory code: meaningful names, clear structure.
- Allowed only for BDD conventions, compiler/linter directives, and shebangs.
- No TODO, FIXME, JSDoc, docstrings, license headers, or commented-out code unless explicitly requested.

## Safety

The app spawns `llama-server`; other instances may belong to LM Studio, Ollama, or other apps.

- Never kill by process name (`taskkill /IM`, `Stop-Process -Name`, etc.), and never infer ownership from name, exe, or port alone.
- Stop a process only by a PID verified as this app's or your own test run (check PID, exe path, command line, parent PID, creation time), or with explicit user approval for that process. Prefer asking the user to press Stop in the app.
- The user's models directory and `app_data_dir` are read-only by default (listing/reading and `llama-server --help` are fine). Don't write, move, or delete there, or anywhere outside the repo, without task-specific scope and user approval.

## Division of Labor

The app is GUI-only (no headless mode); the agent can't see or click it.

- **Agent:** inspect processes, ports, files via PowerShell (`Get-Process`, `Get-NetTCPConnection`, `Get-CimInstance Win32_Process`); update the `.scratch` ticket's `Status:` and acceptance checklist.
- **User:** GUI actions (Start/Stop/Restart), in-app logs, closing the window, judging UI appearance.

For GUI/process/filesystem changes: give exact steps and what will be checked → user performs them → verify processes/ports/files yourself → record user observations as "reported by user". Never claim GUI verification from compilation, tests, or instructions alone, and never mark a manual test DONE without actual verification.

## Asking the user

When you need a decision, approval, or clarification (missing crate, unverifiable backend, stopping a user-owned process, overlapping git changes, ambiguous scope, commit doubts), use the **Questions** tool (e.g. `AskUserQuestion`), in Thai, instead of a free-text question.

- 2–4 short, mutually exclusive options. Put the recommended one first, labeled "(Recommended)". The user can still type their own answer.
- One decision per question; batch independent questions in a single call.
- Don't ask what code, docs, git, or `--help` can answer. Use plain text only if the Questions tool is unavailable.

## Workflow

1. **Git:** Run `git status` first. Preserve all existing changes. If user changes overlap files you must edit, ask (commit / stash / continue as-is). Never overwrite or discard them.
2. **Task:** Follow the user's explicit request (review, audit, explanation, and investigation count). Pick the top ready ticket (blockers done, lowest number first) from `.scratch/<feature>/issues/` only when asked to continue development with no task given.
3. **Baseline** (only for tasks that edit files; skip for read-only): run check, test, clippy, fmt. Keep results (including existing Clippy warnings) for the final report; don't write them to a file. If the baseline fails, stop and report before changing anything.
4. **Implement & verify:** Small, focused changes. Re-run all baseline checks, compare, then `cargo build --offline`. Hand off GUI-only checks to the user; don't claim unobserved behavior works.
5. **Docs:** Update the `.scratch` ticket only for verified work: acceptance checked, and `Status: resolved` once every item is verified. Code-complete work waiting on a GUI check is `Status: ready-for-human`, and its GUI items stay "pending user verify".
6. **Commit:** Only on an explicit instruction from the user in that turn (e.g. "commit", "commit ได้เลย"). Otherwise leave changes unstaged and report "No commit — awaiting your commit instruction." Exception: Matt's `/implement` skill and the `bug-handling` skill own the commit for their ticket or bug fix and commit when the work is done, overriding this rule; note pending GUI verification in the body. The rules below apply either way.
   - One conventional commit per task or ticket (`fix:`, `feat:`, `chore:`), in English, via the `git-commit` skill. Note pending GUI verification in the body. A commit is not "DONE".
   - Stage only your changes — never `git add .` or `-A`. For files with mixed user/agent changes, build a patch of your hunks and `git apply --cached <patch>`. Inspect `git diff --cached` before committing.
   - If changes can't be isolated or anything is in doubt (scope, message, overlap, failing checks), ask before staging.
   - Never commit pre-existing user changes. Never push, amend, or rebase.

## Reporting

Report in Thai, short and plain, content only. Keep technical terms in English.

- **Questions or explanations:** answer directly in 1–3 short sentences. Don't use the report format.
- **Work done:** use the list below. Each item is its own bullet, each label appears once, and items never run together in one paragraph.

```
- **ผล:** <one short sentence — done / blocked / needs your action>
- **แก้:** <only files you changed, grouped by folder, max 3>
- **Commit:** <hash message | No commit — reason> (one line per commit)
- **เช็ก:** <pass, or only what failed/changed vs baseline>
- **ต้องทำ:** <GUI steps for the user>
- **ความเสี่ยง:** <only real ones>
```

- Skip items with nothing to say. Max ~10 lines, one short sentence (~15 words) each.
- No reasons or justifications unless asked. No `/` chains, nested parentheses, or semicolon lists.
- เช็ก: leave out unchanged baseline details (old warning counts, passing test numbers) and tool trivia. If nothing changed, say "same as baseline".
- Don't narrate the process, repeat the task, or recount earlier turns. Put detail in the ticket or commit body; share it only if asked.
- User-observed results are "reported by user". Read-only tasks: findings as short bullets, then "No commit"; no แก้.

## Agent skills

Paths in this section are relative to the repo root, except `.scratch/`, which lives under `llama-manager-rs/`.

### Issue tracker

Local markdown issues live under `.scratch/<feature>/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default triage label vocabulary (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context domain docs. See `docs/agents/domain.md`.
