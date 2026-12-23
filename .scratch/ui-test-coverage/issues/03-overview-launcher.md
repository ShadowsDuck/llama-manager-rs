# 03: Overview launcher guards, summary, and instance switching

**What to build:** Launcher behavior on Overview: the no-model warning, the LAN bind first-click warning, summary chips and edit-model navigation for a selected model, switching to an instance detail view by selecting a card, and returning to the launcher from the add-instance card.

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] Start server with no model selected shows a warning toast and does not launch
- [x] With a LAN bind host, the first Start server click shows the LAN warning toast and does not launch
- [x] With a selected model, launcher summary chips reflect the active model and configuration
- [x] Edit-model action opens Models with that model selected
- [x] Selecting an instance card switches Overview to that instance's detail view
- [x] Pressing the add-instance card returns Overview to the launcher
