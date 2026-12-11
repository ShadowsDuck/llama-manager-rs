# Issue tracker: Local Markdown

Issues and specs for this repo live as markdown files in `.scratch/`.

## Conventions

- One feature per directory: `.scratch/<feature-slug>/`
- The spec is `.scratch/<feature-slug>/spec.md`
- Implementation issues are one file per ticket at `.scratch/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01`, never a single combined tickets file
- Triage state is recorded as a `Status:` line near the top of each issue file (see `triage-labels.md` for the role strings)
- Ticket files contain only the local-ticket template (title, **What to build:**, **Blocked by:**, **Status:**, acceptance checklist). Working history lives in git commits, not in the ticket file.

## When a skill says "publish to the issue tracker"

Create a new file under `.scratch/<feature-slug>/` (creating the directory if needed).

## When a skill says "fetch the relevant ticket"

Read the file at the referenced path. The user will normally pass the path or the issue number directly.

## Wayfinding operations

Used by `/wayfinder`. The **map** is a file with one **child** file per ticket.

- **Map**: `.scratch/<effort>/map.md` (the Notes / Decisions-so-far / Fog body).
- **Child ticket**: `.scratch/<effort>/issues/NN-<slug>.md`, numbered from `01`, with the question in the body. A `Type:` line records the ticket type (`research`/`prototype`/`grilling`/`task`); a `Status:` line records `claimed`/`resolved`.
- **Blocking**: a `Blocked by: NN, NN` line near the top. A ticket is unblocked when every file it lists is `resolved`.
- **Frontier**: scan `.scratch/<effort>/issues/` for files that are open, unblocked, and unclaimed; first by number wins.
- **Claim**: set `Status: claimed` and save before any work.
- **Resolve**: append the answer under an `## Answer` heading, set `Status: resolved`, then append a context pointer (gist + link) to the map's Decisions-so-far in `map.md`.

## Bugs

Use the `bug-handling` skill for any bug report. It owns classification and routing; this section only records what other skills need to know.

A bug found after a ticket is marked complete is new work, not an exception to the flow. Never reopen the spec to describe it. The spec stays fixed; tickets grow.

- A bug found while the ticket is not yet `resolved` stays inside that ticket and its `implement` run. No new file.
- A bug ticket lives at `.scratch/<feature-slug>/issues/<NN>-bug-<slug>.md`, numbered after the highest existing ticket. Name the ticket it came from in **What to build:**. `Blocked by:` is normally "None (can start immediately)".

## Finished work

- `Status:` uses the triage label vocabulary in `triage-labels.md`: fully specified work is `ready-for-agent`; code-complete work awaiting user verification is `ready-for-human`.
- `resolved` means the user has verified the work, GUI included. Never set it on a passing build alone.
- A finished ticket stays in place as the record: set `Status: resolved` and check off its acceptance criteria. The verification outcome (agent checks plus user-reported GUI results) is recorded in the commit that closed it. There is no separate archive file.
- Ticket filenames are `<NN>-<slug>.md` and headers follow the local-ticket template (**What to build:**, **Blocked by:**, **Status:**, acceptance checklist). Do not add migration metadata fields.
