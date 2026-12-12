# 02: Search and level filter on the stream

**What to build:** Finding a line in the unified stream: a search field that matches literal case-insensitive substrings in the displayed category and message with the matches highlighted, plus a level filter (All levels, Warnings and errors, Errors only) that applies exactly to each line's parsed level. Search, level, and segment compose conjunctively, and the footer reflects the filtered count while segment counts stay at retained store totals.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] Typing in search filters to lines whose displayed category or message contains the text, case-insensitively and literally; clearing it restores the segment view
- [ ] Matches are highlighted in the displayed category/message without obscuring the text
- [ ] Level filter offers All levels, Warnings and errors, and Errors only; filtering is by parsed level only, so debug appears solely under All levels and info-level server lines are hidden under Warnings and errors
- [ ] Segment, level, and search combine conjunctively; segment counts remain retained store totals and the footer shows the filtered shown count against total retained lines
- [ ] Store seam tests cover literal search, the three level floors, and combined filtering
- [ ] User verified in the app: search finds and highlights a known term, level filter isolates warnings and errors, combined filters behave as expected
