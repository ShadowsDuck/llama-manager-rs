# 01: Unified stream on the central log store

**What to build:** One full-height Console Logs stream merging app messages and lines from every server instance in receive-time order, backed by a central log store: each log line carries its receive timestamp, source (app, or a server instance snapshot with id, model/profile name, and port), level and category parsed once at append, and its raw text verbatim. App producers keep their existing call shape; server reader threads forward lines with their instance identity. Rows show time, source label, WARN/ERROR chips, muted category, and wrapped message. Segments (All/App/Server) show retained-line counts, the footer shows shown versus total, and empty states explain themselves, including a path to Overview when no server has produced output. VRAM parsing reads raw lines from the store per instance with unchanged results.

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] App lines and lines from every server instance appear in one stream ordered by receive time, each row showing HH:MM:SS time, source label, optional WARN/ERROR chip, muted category, and fully wrapped message
- [x] Server source label always shows the short model name from the snapshot (first three dash-separated parts of the stored short name, falling back to the port when the name is empty), never the word Server; App lines read App; the source column is a fixed 100px with ellipsis truncation and the tooltip carries port, full snapshot name and instance id. The segment filter still reads Server
- [x] Stopping a server instance does not delete its log lines; its lines remain identifiable from the snapshot
- [x] Tag parsing happens once at append: level-first tag with optional second category tag, category-first tag at level info, no tag at level info with no category, debug below info; level is never inferred from message wording. Server lines also parse the llama-server prefix <uptime> <I|W|E|D|V> <tag> <message> at append (I/D/V info, W warn, E error, tag as category, uptime and letter stripped from the displayed message, raw kept whole, trailing colon trimmed from the server tag (load: becomes load)); non-matching server lines stay info
- [x] Caps hold per buffer (600 per server instance, 1,000 app lines) evicting only that buffer's oldest line
- [x] Segment counts show retained store totals ignoring active filters; footer shows shown versus total retained lines
- [x] Server segment with zero server lines shows the no-server message with a call to action to Overview; a filter matching nothing shows a no-lines-match message; the app segment with no lines shows its no-messages message
- [x] VRAM LogMemory derived from the store raw lines filtered by instance id matches the pre-change results for the same raw input (regression coverage at the existing seams)
- [x] Store seam tests cover the parse matrix, merged ordering across app and two instances, and per-buffer cap eviction
- [ ] User verified in the app: start and stop an instance, read the merged stream and labels, long lines wrap readably, stopped instance lines remain
