# Log lines live in one central store, with level and category parsed beside the raw text

The Console Logs redesign shows app messages and lines from every llama-server instance as one stream ordered by receive time, but server lines previously lived in per-instance runtime buffers that died when the instance stopped, and lines were raw strings carrying no receive time, level, or category. We decided to keep every log line in one central store in app state — stamped with the time the app received it, bound to the buffer it was pushed to (app, or a server instance snapshot holding its id, model/profile name, and port), with level and category parsed once at append from the leading [..] tags and the raw text kept verbatim — because merged ordering needs a receive timestamp no render-time parse can recover, and stopped instances must stay identifiable in the stream.

## Considered Options

- Structured log lines from the origin (callers pass level and category): rejected because it means touching every push_log caller and most sources cannot supply a level today. The stored shape leaves room to move there later if a source starts emitting levels itself.
- Parse tags on every render: rejected because the log can be long, repeated parsing is wasteful, and receive times would still be missing for ordering the merged stream.
- Keep per-runtime buffers and merge at render: rejected because stopping removes the instance and its buffer, which breaks both the merged stream and showing logs of stopped instances.

## Consequences

- Log lines outlive their instance; a stopped instance's lines remain readable from the snapshot. Two instances reusing one port look alike in the source label and are separated only by time and content unless the phase-2 instance filter disambiguates.
- Caps are per buffer (600 lines per server instance, 1,000 app lines, oldest evicted first), so one chatty instance cannot bury the others. Segment and footer counts show retained lines.
- The raw text remains the input to VRAM log parsing (filtered by instance id) and to Copy/Save (current filtered view, verbatim). Clearing server lines can drop measured VRAM back to estimates.
- Level is never guessed from message content. Whether real llama-server output carries warn/error prefixes must be verified when implementing; until then server lines are level info, and "Warnings and errors" hides them by design.
- The instance filter dropdown is phase 2; the data model supports it now. Until it ships, the filter is "All instances" and Clear on the Server segment clears every instance, behind a confirmation dialog.