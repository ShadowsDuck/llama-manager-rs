# 03: Follow, export, and safe clear on the stream

**What to build:** Acting on the filtered stream: the view follows new lines only while pinned to the bottom (scrolling back to the bottom re-pins); Copy and Save export exactly the currently filtered lines as verbatim raw text (Save through a native save dialog); Clear acts on the current segment scope, and while the server scope covers all instances (instance filter is phase 2) it requires a confirmation first.

**Blocked by:** 02

**Status:** ready-for-human

- [x] While pinned to the bottom, new lines auto-scroll into view; scrolling up unpins without the viewport being moved by incoming lines, and scrolling back to the bottom re-pins
- [x] Copy places exactly the filtered lines on the clipboard as raw text with no timestamp or source prefix; Save writes the same content to a chosen .log file via the native save dialog
- [x] Clear on All clears app and server lines, on App clears only app lines, and on Server clears server lines for every instance in phase 1 only after a confirmation dialog
- [x] Clearing server lines removes them as VRAM parsing input, so measured VRAM can fall back to estimates until new server lines arrive
- [x] Seam tests cover copy/save content equality with the filtered raw lines and each clear scope
- [ ] User verified in the app: follow pinning while a server logs heavily, copy and save of a filtered view, clear confirmation on the Server segment

## Bug note (scroll, reported by user)

- Symptom: the log stream could not be scrolled at all with wheel or scrollbar, while the other GUI checks passed.
- Suspected cause: the scroll container held rows as direct flex children without the library Scrollable content wrapper (flex_none, h_auto, min_h_full) and was sized with flex_1 inside the relative root, so the content could size to fit instead of overflowing and max_offset stayed zero. Restructured to mirror gpui-component Scrollable (size_full scroll area, flex_col, lock_scroll_axis, content wrapper), and moved the wheel listener to the root so it does not sit on the scrolling element itself. No agent-runnable GUI loop was available offline (gpui-kit test-support needs the gpui-fast crate, missing from the local cache), so the fix is verified by code inspection against the library pattern only.
- pending user verify: wheel and scrollbar scrolling and follow pinning in the running app.

## Update (v3 alignment, reported by user)

After rapid start/stop cycles in the real app, five fixes were applied: server lines parse their uptime/level-letter prefix at append so WARN/ERROR chips and the level filter work on Server lines; the Server source label switches on distinct port-plus-model labels in the store instead of instance ids; row columns are fixed-width so every message starts at the same x position; toolbar, stream and footer now share one card; lifecycle events (Launching, pid, Started, Stopping, Stopped) are App/runtime lines with port or model name in the message while Server keeps only llama-server's own output. The Launching command line collapses to one row with a Show command toggle (raw stays complete for Copy/Save). The Jump to latest button was removed by decision in the previous round and stays removed.

- pending user verify: WARN chip and cleaned message on W srv server_setup lines, level filter showing Server WARN lines, Server label surviving rapid same-model same-port restarts, tooltip on the source label, aligned message column, single-card layout, lifecycle lines under App/runtime, Launching collapse/expand toggle, Copy/Save raw completeness.

## Update (v4 source label, reported by user)

The source label rule changed again: server lines always show the short model name from the instance snapshot (first three dash-separated parts), never Server, with port, full name and instance id in the tooltip; the source column is fixed at 100px with ellipsis; the server tag trailing colon is trimmed at parse (load: becomes load); the WARN/ERROR badge shrank to the demo size (10px text on 16px line, raised background, 4px radius). Instance id, snapshot and raw export are unchanged.

- pending user verify: model short name on every server line (single and multiple instances), tooltip contents, ellipsis in the 100px column, load category without colon, smaller badge.

## Update (segmented control, reported by user)

The All/App/Server segment was restyled as a segmented control matching the reference image: raised track (2px inner padding, 8px radius), 28px options with 12px horizontal padding and 6px radius, selected option on the step background with primary text, unselected options transparent with secondary text that brightens on hover, counts in 11px muted mono without parentheses, no border or shadow. GPUI Kit TabBar segmented exists but was not used: its fixed indicator paints the theme background token with a raised shadow, its frame padding is 4px, and its size presets cannot give 28px height with 12px horizontal padding at once. The WARN/ERROR badge horizontal padding dropped by 2px in total (6px to 5px per side).

- pending user verify: segmented control appearance against the reference image (track, selected pill, hover, counts), badge width.

## Update (segment colors and card, reported by user)

Per user feedback the segment track uses #292929 (added as the named token theme::bg_segment in theme.rs), the selected option sits one DESIGN level above it on raised, segment labels use xs medium per DESIGN.md typography, and the Console Logs card itself now fills with the card token #272727 instead of the app background. The WARN/ERROR badge horizontal padding dropped to 2px per side.

- pending user verify: segment font size/weight and colors against DESIGN.md, card fill #272727, badge at 2px per side.

The segment track also gained a 1px border in the theme border token per user request.

- pending user verify: segment border visibility against the card fill.

The WARN/ERROR badge now shrink-wraps its text instead of stretching across the full 52px level slot, which made the visible side padding much wider than the code value; its padding follows the sequence of user adjustments and ends at 0 vertical / 6px horizontal per side.

- pending user verify: badge width hugs the WARN/ERROR text with 6px per side.
