# 13: Releases available table and activation persistence

**What to build:** The Releases available-releases table from seeded Backend release rows: tags, titles, dates, variants, and Install, Set Current, or Current actions according to installed state; target acceleration variant selection persisting in the row; Install disabled when that row already has an active download; the Check Releases guidance when nothing is loaded; the Checking presentation from a seeded loading state; and Set Current and Set Active updating the active backend in App settings under the temporary Bootstrap directory.

**Blocked by:** 01 (Persistence test harness), 12 (Releases installed versions)

**Status:** ready-for-agent

- [ ] Seeded release rows show tags, titles, dates, variants, and the Install, Set Current, or Current action matching installed state
- [ ] Switching a release's target acceleration variant persists in the row state
- [ ] With no loaded releases, the Check Releases guidance message shows
- [ ] A seeded checking state shows Checking and disables the control appropriately
- [ ] Install is disabled when that row already has an active download
- [ ] Set Current and Set Active update the active backend in App settings under the temporary Bootstrap directory
