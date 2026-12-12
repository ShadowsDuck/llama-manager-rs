# Console Logs redesign: unified log stream

Status: ready-for-agent

## Problem Statement

As a user running one or more llama-server instances, my only view into what the app and the servers are doing is the Console Logs page, and today it is the weakest screen for that job. The app's own messages and each server's output live in two stacked panes that must be read separately, so the story of a failed start — what the app decided, then what the server said — is split across two places. Server output is tied to whichever instance happens to be selected elsewhere in the app, and stopping an instance deletes its output entirely, so the evidence of a crash disappears at exactly the moment I want to read it. Lines are bare strings with no receive time, no level, and no category, so in a merged view I could not tell when something happened, how serious it was, or which server said it. The app log buffer also grows without bound for the whole session. There is no search, no way to filter down to warnings and errors, no way to save the output for a bug report, and no follow behavior: new lines simply appear wherever the scroll position happens to be.

## Solution

Replace the two panes with one full-height unified stream, in the spirit of the reference demo used during grilling but with this project's design tokens winning every conflict. App messages and lines from every server instance are merged and ordered by the time the app received them. Every log line carries the metadata needed to read it stand-alone: receive time, source (the app, or a snapshot of the server instance that produced it), level and category parsed once when the line is received, and the raw text kept verbatim for copy/save and for VRAM log parsing. A toolbar segments All/App/Server with retained-line counts, searches the displayed category and message with highlighting, and filters by level; the footer reports shown versus total lines. Copy and Save export exactly the filtered view as raw text. The view follows new lines only while pinned to the bottom, with a Jump to latest affordance when scrolled away. Lines are retained per buffer under caps and survive their instance being stopped. The topbar status pill and Stop all are unchanged. Decided during grilling and recorded in ADR 0002; glossary terms (log line, level, category, source, server instance) are used as defined there.

## User Stories

1. As a user monitoring running servers, I want app messages and server output in one chronological stream, so that I can follow one continuous story of what happened instead of cross-reading two panes
2. As a user with several server instances running, I want every instance's lines merged into the stream, so that I can check any instance's output without first changing the selected instance on another page
3. As a user whose server crashed, I want a stopped instance's log lines to remain after it stops, so that I can read the failure evidence instead of having it deleted with the instance
4. As a user reading a stopped instance's lines, I want each line to carry a snapshot of its instance (model/profile name and port), so that the lines still identify their origin after the instance is gone
5. As a user scanning a merged stream, I want a source label on every line, so that I can tell app output from server output and one server from another at a glance
6. As a user running a single server, I want its lines labeled simply "Server", so that the common case stays uncluttered
7. As a user running several instances over a session, I want the label to switch to the port plus short model name, so that lines from different instances are distinguishable even when a port is reused later
8. As a user reconstructing a sequence of events, I want a receive-time column on every line, so that I can order app decisions against server output and tell apart events from different runs
9. As a user looking for trouble, I want warning and error lines marked with a WARN or ERROR chip, so that severity is visible without relying on color alone
10. As a user reading app messages, I want info lines to carry no chip and their category shown muted before the message, so that routine lines stay quiet and scannable
11. As a user hunting a specific event, I want to search the displayed category and message with the matches highlighted, so that I can find every line mentioning e.g. a model or an error without reading the whole stream
12. As a user searching, I want literal case-insensitive substring matching, so that what I type is what I find, with no patterns to break
13. As a user triaging a failure, I want a level filter with All levels, Warnings and errors, and Errors only, so that I can isolate serious lines in one step
14. As a user who filtered by level, I want the filter to apply exactly to the parsed level of each line, so that server output recorded as info does not silently leak into a warnings view
15. As a user looking only at server output, I want App/Server/All segments with retained-line counts, so that I can scope the stream and see at a glance how much each side produced
16. As a user seeing a filtered view, I want the footer to show shown versus total lines, so that I always know whether I am looking at everything or a filtered subset
17. As a user watching a server start, I want the view to follow new lines automatically while I am at the bottom, so that startup output streams in without manual scrolling
18. As a user reading older lines while a server logs heavily, I want scrolling up to stop the follow behavior and offer Jump to latest, so that new output never yanks me away from what I am reading
19. As a user preparing a bug report, I want Copy to put exactly the currently filtered lines (verbatim raw text) on the clipboard, so that the report contains the evidence I was looking at and nothing else
20. As a user preparing a bug report, I want Save to write that same filtered raw text to a file through a native save dialog, so that log evidence survives the session in a shareable file
21. As a user tidying the view, I want Clear to act on the current segment scope, so that I can discard app noise, or server output, without touching the other side
22. As a user clearing server output before the instance filter ships, I want a confirmation when the server scope covers all instances, so that I cannot wipe every instance's evidence with one misclick
23. As a user who cleared or filtered everything out, I want a clear empty message, and a path to Overview when no server has produced output yet, so that I am never staring at a blank page wondering what to do
24. As a user running a chatty server, I want per-buffer caps (600 lines per server instance, 1,000 app lines, oldest evicted first), so that session memory stays bounded and one instance cannot bury the others
25. As a user reading long server lines, I want lines to wrap fully in the row, so that no output is hidden behind truncation
26. As a user checking GPU memory on Overview, I want the VRAM figures derived from server log lines to keep working after this redesign, so that measured values do not silently fall back to estimates just because storage moved
27. As a user with servers running, I want Stop all and the running-state pill in the topbar to behave exactly as before, so that this redesign changes only the logs page

## Implementation Decisions

- One central log store in app state replaces the app log vector and the per-instance runtime log buffers as the storage of record. A log line stores: receive timestamp, source bound to the buffer it was pushed to, level, category, raw text verbatim, and — for server lines — an instance snapshot (instance id, model/profile display name, port). ordering is by receive timestamp with append order breaking ties.
- Timestamps are assigned at the central append/push point (the time the app received the line, explicitly not the producing process's write time). Existing app-side push callers are unchanged. Server-side appending gains the instance identity: the server reader threads are the only server call sites that change, and they forward into the same central append.
- Level and category are parsed once at append from leading bracket tags in the raw text, never inferred from message content, and never re-parsed at render. Parse rules: if the first tag is error/warn/warning/info/debug it is the level and a second tag, if present, is the category; any other first tag (e.g. config, hw, gpu, init) is the category with level info; no tag means level info and no category. Level ordering is debug < info < warn < error.
- Displayed text is the raw text minus the consumed leading tag(s); the category is shown separately. Raw text is retained complete and is the input to Copy/Save and to VRAM log parsing.
- Retention: lines outlive their server instance (stopping/removing an instance never deletes its lines). Caps apply per buffer — 600 lines per server instance, 1,000 app lines — evicting the oldest line of that buffer only. The store is session-only in memory; nothing persists across restarts except an explicit Save export.
- The merged view query is conjunctive: segment (All/App/Server) AND level floor (All levels / Warnings and errors / Errors only) AND search text AND instance filter (phase 2). Search is literal, case-insensitive substring matching over the displayed category and message, with matches highlighted in the display. Segment counts show retained store totals per source ignoring the active filters; the footer shows shown lines versus total retained lines.
- Source labels: app lines are labeled App. Server lines are labeled Server when exactly one distinct instance has retained lines in the store; otherwise the label is the snapshot port plus short model name (e.g. :8081 with the model name). Two eras reusing one port are separated by receive time and content; the snapshot instance id exists for the phase-2 filter.
- Severity display: WARN and ERROR chips on warning/error lines, message text in the normal color; the demo's leading-edge bar and full-line coloring are not used. Rows are mono xs: receive time (HH:MM:SS), source label, optional chip, muted category, message.
- Follow behavior: the view auto-scrolls to the newest line only while pinned to the bottom. Scrolling away unpins and surfaces Jump to latest; jumping re-pins. New lines arriving while unpinned never move the viewport.
- Copy and Save export the current filtered view only, as raw text lines verbatim with no timestamp/source prefix. Save uses the app's existing native save-dialog mechanism.
- Clear scopes by segment: All clears app and server lines; App clears app lines; Server clears server lines matching the instance filter (phase 1: all instances, guarded by a confirmation dialog; per-instance clearing comes with the phase-2 filter). Clearing server lines removes that input from VRAM parsing, so measured VRAM may fall back to estimates until new lines arrive.
- Empty states: the Server segment with zero server lines in the store shows a no-server message with a call to action to Overview (where Start server lives); a filter that matches nothing shows a no-lines-match message. The app segment with no lines shows its no-messages message.
- VRAM log parsing reads raw lines from the store filtered by instance id, preserving current results for the same raw input.
- Control styling follows DESIGN.md over the reference demo wherever they conflict (field fills and borders, radii, button wrappers, Consolas mono, platform sans, focus treatment, no green selection/focus). The app shell (sidebar, topbar pill, Stop all) is unchanged; the demo's shell is reference only.
- Long lines wrap in-row. Rendering attempts a variable-height virtualized list; if the framework cannot support it, rendering all retained lines under the caps is the accepted fallback (decided at implementation start, see Further Notes).
- Whether real llama-server output carries warn/error prefixes is verified against actual output at implementation start. If it does not, server lines are level info as parsed today; level is never guessed from wording.

## Testing Decisions

- A good test here exercises external behavior of the log store — append a line, then observe the stored line, a query result, a clear scope, or an eviction — not GPUI render trees or widget internals.
- Primary seam (confirmed with the user): the central log store API — append (source, instance snapshot, raw text), the filtered-view query, clear scopes, and cap eviction — unit-tested directly, following the prior art of the existing plain unit tests beside the log-parsing module (no GUI harness).
- Secondary seam (existing, must not regress): raw-text compatibility. The same raw server lines must produce the same VRAM `LogMemory` results through the store as through the old per-instance buffers, and the existing append/clear/sequence behavior covered by the server runtime tests is preserved through the new instance-tagged append path.
- Cases that must be covered at the primary seam: the tag-parse matrix (level-first with and without a second tag, category-first, no tag, debug), merged ordering across app and two instances by receive time, per-buffer cap eviction that leaves other buffers untouched, literal case-insensitive search over category+message, the three level floors including server lines parsed as info, segment counts and shown/total footer numbers under filters, clear scopes (including phase-1 all-instances server clear), and copy/save content equal to the filtered raw lines.
- Rendering (rows, chips, highlight, wrap, follow/Jump, virtualization fallback) has no automated seam: the repo has no UI-test precedent, and GUI verification is by the user in the app per the project's division of labor.

## Out of Scope

- The instance filter dropdown UI (All instances / per instance, including stopped ones) — phase 2. The data model supports it from the start, but no control ships in this round.
- Structured log lines supplied by callers (level/category passed in at push time) — rejected for now; the stored shape keeps that migration open if a source ever emits levels itself.
- Guessing a server line's level from its wording, or adding llama-server flags to force levels.
- Persisting or restoring the log store across app restarts, or writing log files other than through Save.
- Any change to the app shell: sidebar, topbar status pill, Stop all, navigation. The reference demo's shell is not part of this work.
- In-app chat or playground surfaces of any kind.
- Departures from DESIGN.md tokens toward the demo's (fonts, radii, green focus/selection, field styling) — DESIGN.md wins by decision.

## Further Notes

- Decisions were made over three grilling rounds and are recorded in ADR 0002 (central store, parse-once metadata, rejected alternatives) with domain terms defined in the glossary. The reference demo informed layout and interactions only.
- DESIGN.md's log viewer row already describes this target design; it becomes true when this ships, and the implementing change should confirm it still matches.
- Two implementation-start verifications are owed, with fallbacks already decided: (1) inspect real llama-server output lines for warn/error prefixes before finalizing the server parse path — absent prefixes mean info for all server lines; (2) check whether the UI framework's virtualized list supports variable row heights for wrapped lines — if not, render all retained lines (bounded by the caps).
- One interpretation from grilling to recheck during implementation: the multi-instance source label switches on the count of distinct instances with retained lines in the store (not merely currently running ones).
- Process note for whoever implements: gui-only behaviors (follow pinning, highlight readability, wrap performance, empty-state copy in context) are verified by the user in the running app; the ticket should not be marked resolved on a green build alone.