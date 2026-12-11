# Issue tracker: Local Markdown

Issues and specs for this repo live as markdown files in `.scratch/`.

## Conventions

- One feature per directory: `.scratch/<feature-slug>/`
- The spec is `.scratch/<feature-slug>/spec.md`
- Implementation issues are one file per ticket at `.scratch/<feature-slug>/issues/<NN>-<slug>.md`, numbered from `01`, never a single combined tickets file
- Triage state is recorded as a `Status:` line near the top of each issue file (see `triage-labels.md` for the role strings)
- Comments and conversation history append to the bottom of the file under a `## Comments` heading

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

## Archive and migration conventions (this repo)

- `llama-manager-rs/docs/BACKLOG.md` is an archive of finished work and the Go-to-Rust parity inventory only. Do not add active work there.
- Active work lives under `.scratch/<feature-slug>/issues/<NN>-<backlog-id>-<slug>.md`, one ticket per file, keeping the header fields `Status:`, `Blocked by:`, `Backlog ID:`, `Priority:`, and `Effort:`.
- `Status:` uses the triage label vocabulary in `triage-labels.md`: fully specified migrated work is `ready-for-agent`; code-complete work awaiting user verification is `ready-for-human`.
- Finished (DONE) work gets no ticket; it stays in the archive.
- When a ticket finishes, update its `Status:` line, and update the parity row in the archive only when the feature status actually changes.
- Exception to the commit rule in AGENTS.md: when Matt's `implement` skill runs on a `.scratch` ticket, its per-ticket auto-commit applies — commit that ticket's work when done and verified.
