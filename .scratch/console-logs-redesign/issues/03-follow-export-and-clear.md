# 03: Follow, export, and safe clear on the stream

**What to build:** Acting on the filtered stream: the view follows new lines only while pinned to the bottom and offers Jump to latest when scrolled away; Copy and Save export exactly the currently filtered lines as verbatim raw text (Save through a native save dialog); Clear acts on the current segment scope, and while the server scope covers all instances (instance filter is phase 2) it requires a confirmation first.

**Blocked by:** 02

**Status:** ready-for-human

- [x] While pinned to the bottom, new lines auto-scroll into view; scrolling up unpins without the viewport being moved by incoming lines, Jump to latest appears, and using it re-pins to the bottom
- [x] Copy places exactly the filtered lines on the clipboard as raw text with no timestamp or source prefix; Save writes the same content to a chosen .log file via the native save dialog
- [x] Clear on All clears app and server lines, on App clears only app lines, and on Server clears server lines for every instance in phase 1 only after a confirmation dialog
- [x] Clearing server lines removes them as VRAM parsing input, so measured VRAM can fall back to estimates until new server lines arrive
- [x] Seam tests cover copy/save content equality with the filtered raw lines and each clear scope
- [ ] User verified in the app: follow pinning and Jump to latest while a server logs heavily, copy and save of a filtered view, clear confirmation on the Server segment

## Bug note (scroll, reported by user)

- Symptom: the log stream could not be scrolled at all with wheel or scrollbar, while the other GUI checks passed.
- Suspected cause: the scroll container held rows as direct flex children without the library Scrollable content wrapper (flex_none, h_auto, min_h_full) and was sized with flex_1 inside the relative root, so the content could size to fit instead of overflowing and max_offset stayed zero. Restructured to mirror gpui-component Scrollable (size_full scroll area, flex_col, lock_scroll_axis, content wrapper), and moved the wheel listener to the root so it does not sit on the scrolling element itself. No agent-runnable GUI loop was available offline (gpui-kit test-support needs the gpui-fast crate, missing from the local cache), so the fix is verified by code inspection against the library pattern only.
- pending user verify: wheel and scrollbar scrolling, follow pinning, and Jump to latest in the running app.
