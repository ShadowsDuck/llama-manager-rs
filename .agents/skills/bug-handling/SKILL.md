---
name: bug-handling
description: Handle a bug found during or after an /implement run, in this repo's ticket flow. Use whenever the user reports a bug, says something is broken, reports a defect after implementation, or asks whether to fix it in the current ticket or open a new one. Classifies the bug by the ticket's Status and acceptance criteria, then routes it to a fix with a regression test.
---

# Bug Handling

A bug is new work, not an exception to the flow. The spec stays fixed; tickets grow. Classify before touching code.

## Language

Talk to the user in the language they write in: questions, classification, GUI steps, and the final report. Do not assume a default language.

Keep these in English no matter what language the conversation is in, because the flow and its tooling read them literally:

- ticket fields and values (`Status: ready-for-agent`, `Blocked by:`), file names and slugs (ASCII kebab-case)
- the commit prefix `fix:`
- the checklist marker "pending user verify" and the report label "reported by user"

Free text written for people (commit body, the **What to build:** prose, finding notes) follows the language the repo's existing tickets already use. If there are no tickets yet, use the user's language.

## 0. Read the repo's flow config

Follow the pointers in the `## Agent skills` section of `AGENTS.md` (or `CLAUDE.md`): the issue tracker doc for where tickets live, the bug ticket path and what each `Status:` means, and the triage labels doc for the status words. Where this skill and those files differ on a path or a status word, the files win. Copy the shape of an existing ticket in the same feature instead of inventing fields.

The repo's `AGENTS.md` also owns the rules for commits, GUI work and process safety. Follow them; this skill does not repeat them.

## 1. Classify

Read the ticket's **What to build:** and acceptance criteria. The criteria are the boundary, not your judgement of how big the fix feels. Then go by the ticket's `Status:`:

- **Not `resolved`** (open, `ready-for-agent`, or `ready-for-human`) — the bug belongs to this ticket. Stay in it, no new file. If it was `ready-for-human`, set it back to `ready-for-agent`: the work is not done.
- **`resolved`** (including after the user's GUI verification):
  - **Trivial** — a single site, one file, no investigation: fix inline, no ticket.
  - **Anything else** — new bug ticket at `.scratch/<feature>/issues/<NN>-bug-<slug>.md`, numbered after the highest existing ticket, `Blocked by: None (can start immediately)`, `Status: ready-for-agent`. In **What to build:** name the ticket it came from. Make it one thin slice: the first acceptance criterion is the repro written as a failing test, so `tdd` has a seam. Write any criterion only a human can check in the GUI as "pending user verify" from the start.

If unsure whether a fix is trivial, it is not: open a ticket. When the acceptance criteria are too vague to say whether the bug is in scope, ask the user instead of guessing.

State the classification and its reason in one line. Ask with the Questions tool, in the user's language, before creating a bug ticket or changing a ticket's `Status:`.

## 2. Never re-spec a bug

Do not run `/grill-with-docs` or `/to-spec` again. Go straight to the fix. If diagnosing shows that `CONTEXT.md` or an ADR is wrong, record it as a finding and ask the user. Do not edit those docs silently.

## 3. Find the cause

- **Cause is obvious** — go to step 4.
- **Cause unknown, flaky, or a regression** — run `/diagnosing-bugs` first and use its loop. Do not hypothesise without a loop that goes red. Put the confirmed cause in the ticket.

## 4. Hand off to the fix

- **New bug ticket** — stop after writing the ticket. `/implement` can only be run by the user, so give them the ticket path and tell them to run `/implement <path>` in a fresh context. That gives the fix `tdd` and `code-review`. Do not fix it inline.
- **Same ticket, or a trivial inline fix** — fix it here, matching `/implement`'s bar: call the Skill tool with "tdd" (failing test first), run typecheck and the single test file as you go, and the full suite once at the end. Commit `fix:`, then call the Skill tool with "code-review" and commit any fixes on top.

## 5. Things you cannot observe yourself

If the repo says you cannot run or see the app (AGENTS.md does for GUI-only apps), follow its rules for who does what. For a bug, also:

- Ask the user for the exact repro steps. When `/diagnosing-bugs` needs a feedback loop, ask for those steps and read what you can reach yourself (processes, ports, logs, files).
- Mark every criterion only a human can check as "pending user verify".
- Report what the user sees as "reported by user". Never claim verification from a build, a test, or reading code.

If you can run and observe the app yourself, verify there and say how.

## 6. Close it out

- Commit one `fix:` per bug. Note pending GUI verification in the body. When `/diagnosing-bugs` found the cause, state the confirmed hypothesis in the body.
- Update the ticket's acceptance checklist only for verified work.
- When the fix is code-complete and waits on a GUI check, set `Status: ready-for-human`. Set `resolved` only once every criterion is verified, the GUI ones by the user's report.
- The same bug appearing twice means the missing guardrail is the finding: tell the user to run `/retro` (Claude cannot run it), which decides whether the fix is a check or a standard.
