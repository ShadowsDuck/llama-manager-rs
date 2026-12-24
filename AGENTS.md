# AGENTS.md

## Project

Llama Manager — desktop app for managing `llama.cpp` backends and `.gguf` models.

- Active: Rust crate at repo root (`Cargo.toml`, `src/`) (Rust 2024 + GPUI Kit). Primary target: Windows x64 (Linux/macOS incomplete).
- Read only what the task needs. For architecture/behavior, trust the code and the relevant `.scratch/<feature>/issues/` tickets over docs. Report doc drift to the user.

## Hard Constraints

- Chat was removed; WebUI serves it. Do not recreate or port chat features (Playground, sessions, branching, edit/regenerate, attachments, model selector). If backlog or tickets list them, tell the user instead.
- Never guess llama.cpp CLI flags or values. Locate the installed backend via app settings (`app_data_dir`) and verify with `llama-server --help`. If you can't, ask.

## Safety

The app spawns `llama-server`; other instances may belong to LM Studio, Ollama, or other apps.

- Never kill by process name (`taskkill /IM`, `Stop-Process -Name`, etc.), and never infer ownership from name, exe, or port alone.
- Stop a process only by a PID verified as this app's or your own test run (check PID, exe path, command line, parent PID, creation time), or with explicit user approval for that process. Prefer asking the user to press Stop in the app.
- The user's models directory and `app_data_dir` are read-only by default (listing/reading and `llama-server --help` are fine). Don't write, move, or delete there, or anywhere outside the repo, without task-specific scope and user approval.

## Commands and verification

Run from the repo root.

```
cargo test --offline
cargo clippy --offline --all-targets
cargo fmt --check
cargo build --offline
```

- `--offline` is mandatory. If a crate is missing from the local cache, stop and ask.
- Clippy also reports compile errors, so a separate `cargo check` is not needed.
- **Docs-only changes** (Markdown and `.scratch/` files that the build does not include): run no cargo commands.
- **All other changes** (code, `Cargo.toml`, assets, build config): run test, clippy, and fmt before editing (baseline) and again after, then compare. Keep the baseline results, including existing Clippy warnings, for the final report; don't write them to a file. If the baseline fails, stop and report before changing anything.
- Don't add new Clippy warnings or fix unrelated ones. Use `-D warnings` only when the baseline is clean.

### Build and launch

Always build before handing the user a manual check; otherwise build only when the user asks (add `--release` only when needed). This section applies to `cargo build`, not test, clippy, or fmt. Debug exe: `target/debug/llama-manager-rs.exe`.

- Windows locks the running `.exe`. Before building, run `Get-Process llama-manager-rs -ErrorAction SilentlyContinue`.
- Stop that instance yourself only if you started its PID (verify per Safety) and it has no `llama-server` child (`Get-CimInstance Win32_Process -Filter "ParentProcessId=<PID>"`). Otherwise ask the user to press Stop and close the app.
- After a successful build, start the built executable matching the build profile without waiting for a request, leave it open, and report the new PID. Skip launching when the user explicitly asks not to launch.

### Codegraph

The index lives in `.codegraph/`; a worktree is a separate checkout and never inherits the main repo's index.

- Before investigating cross-file symbol usage, dependencies, call relationships, or architectural impact, use the `codegraph_explore` MCP tool first when available.
- Use Read/Grep/Glob for exact source inspection, implementation details, and verification. Fall back to them when CodeGraph is unavailable, its index is missing or outdated, or its results are insufficient.
- Never claim CodeGraph was used unless `codegraph_explore` was actually invoked successfully.
- From a worktree, query the main repo by passing its path as `projectPath` (find it with `git worktree list`), only when both checkouts are clean and on the same commit.
- Never run `codegraph init` or index yourself; indexing is the user's decision.

## Code Comments (source code only, not docs)

- Don't add comments that explain code or its implementation. Prefer self-explanatory code: meaningful names, clear structure.
- Allowed only for BDD conventions, compiler/linter directives, and shebangs.
- No TODO, FIXME, JSDoc, docstrings, license headers, or commented-out code unless explicitly requested.

## UI tests

Headless UI integration tests use `gpui_kit::test` through the `test-support` dev-dependency.

- **Required for UI changes:** When adding or changing UI interaction behavior, add or update headless UI tests for the affected flow before asking the user to verify. Do not wait for the user to ask for tests.
- Only flows that cross a manual boundary (native dialogs, browser or folder opening, real server start/stop, network, OS drag-drop, pixels or layout) may skip headless tests; name those manual checks in the report or ticket.
- Tests live in `src/ui_tests/` (declared as `#[cfg(test)] mod ui_tests;` in `src/main.rs`), split by feature with shared setup in `src/ui_tests/harness.rs` and a thin `src/ui_tests/mod.rs`. Run them with `cargo test --offline ui_tests`.
- Keep domain unit tests in-module inside the owning backend module (`#[cfg(test)] mod tests` at the bottom of the file, or `#[cfg(test)] #[path = "..."] mod tests;` if a file grows too large). Keep the crate binary-only with no `src/lib.rs` or root `tests/` added for tests, and never widen production visibility just for tests.
- Build the app through the `ui_tests` harness (`TestDirs` + `open_test_app`) in tests. Never call `new` from a test: it reads real settings, starts the hardware monitor thread, and launches disk and network tasks.
- Open a test window with `TestAppContext::open_window`, wrap the app in `gpui_kit::base::Root`, and call `gpui_kit::init(cx)` and `cx.set_reduce_motion(true)` first.
- Custom elements need `.id(...)`, `.role(...)`, `.aria_label(...)`, and `.test_support()` to be queryable. Place `.test_support()` before `.track_focus(...)`. GPUI Kit components already expose these.
- Add only the hooks the test uses; never add test-only state or props. Assert native accessibility properties and the app result.
- Add one flow at a time. On Windows there is no headless renderer, so pixels, appearance, and real window behavior still need user verification.

## Division of Labor

The app is GUI-only (no headless runtime mode); the agent can't see or click it. Headless UI tests cover interaction behavior.

- **Agent:** inspect processes, ports, and files via PowerShell (`Get-Process`, `Get-NetTCPConnection`, `Get-CimInstance Win32_Process`); update the `.scratch` ticket's `Status:` and acceptance checklist.
- **User:** GUI actions (Start/Stop/Restart), in-app logs, judging UI appearance.
- For GUI/process/filesystem changes: give exact steps and what will be checked → user performs them → verify processes/ports/files yourself. Don't claim unobserved behavior works.

## Asking the user

When you need a decision, approval, or clarification (missing crate, unverifiable backend, stopping a user-owned process, overlapping git changes, ambiguous scope, commit doubts), use the **Questions** tool (e.g. `AskUserQuestion`), in Thai, instead of a free-text question.

- 2–4 short, mutually exclusive options. Put the recommended one first, labeled "(Recommended)". The user can still type their own answer.
- One decision per question; batch independent questions in a single call.
- Don't ask what code, docs, git, or `--help` can answer. Use plain text only if the Questions tool is unavailable.

## Workflow

1. **Git:** Run `git status` first. Preserve all existing changes. If user changes overlap files you must edit, ask (commit / stash / continue as-is). Never overwrite or discard them.
2. **Task:** Follow the user's explicit request (review, audit, explanation, and investigation count). Only when asked to continue development with no task given, pick the top ready ticket (blockers done, lowest number first) from `.scratch/<feature>/issues/`. If more than one feature has a ready ticket, ask which feature.
3. **Implement & verify:** Small, focused changes, checked as described in Commands and verification.
4. **Docs:** Update the `.scratch` ticket only for verified work: acceptance checked, and `Status: resolved` once every item is verified. Code-complete work waiting on a GUI check is `Status: ready-for-human`, and its GUI items stay "pending user verify".
5. **Commit:** Only on an explicit instruction from the user in that turn (e.g. "commit", "commit ได้เลย"). Otherwise leave changes unstaged and report "No commit — awaiting your commit instruction." Exception: Matt's `/implement` skill and the `bug-handling` skill own the commit for their ticket or bug fix and commit when the work is done, overriding this rule; note pending GUI verification in the body. The rules below apply either way.
   - One conventional commit per task or ticket (`fix:`, `feat:`, `chore:`), in English, via the `git-commit` skill. Note pending GUI verification in the body. A commit is not "DONE".
   - Stage only your changes — never `git add .` or `-A`. For files with mixed user/agent changes, build a patch of your hunks and `git apply --cached <patch>`. Inspect `git diff --cached` before committing.
   - If changes can't be isolated or anything is in doubt (scope, message, overlap, failing checks), ask before staging.
   - Never commit pre-existing user changes. Never push, amend, or rebase.

## Reporting

Report in Thai, short and plain, content only. Keep technical terms in English.

- **Quick questions:** answer directly in 1–3 short sentences. Don't use the report format.
- **Review, audit, investigation, explanation, or plan:** short bullets, as long as needed to cover the findings, then "No commit"; no แก้.
- **Work done:** use the list below. Each item is its own bullet, each label appears once, and items never run together in one paragraph.

```
- **ผล:** <one short sentence — done / blocked / needs your action>
- **แก้:** <only files you changed, grouped by folder, up to 3 lines>
- **Commit:** <hash message | No commit — reason> (one line per commit)
- **เช็ก:** <pass, or only what failed/changed vs baseline>
- **ต้องทำ:** <GUI steps for the user>
- **ความเสี่ยง:** <only real ones>
```

- Skip items with nothing to say. Max ~10 lines, one short sentence (~15 words) each. GUI steps may run longer so they stay exact.
- No reasons or justifications unless asked. No `/` chains, nested parentheses, or semicolon lists.
- เช็ก: leave out unchanged baseline details (old warning counts, passing test numbers) and tool trivia. If nothing changed, say "same as baseline".
- Don't narrate the process, repeat the task, or recount earlier turns. Put detail in the ticket or commit body; share it only if asked.
- User-observed results are "reported by user".

## Agent skills

Paths in this section are relative to the repo root.

### Issue tracker

Local markdown issues live under `.scratch/<feature>/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Default triage label vocabulary (`needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`). See `docs/agents/triage-labels.md`.

### Domain docs

Single-context domain docs. See `docs/agents/domain.md`.
