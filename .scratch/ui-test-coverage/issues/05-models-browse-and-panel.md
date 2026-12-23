# 05: Models browse, selection, and configuration panel

**What to build:** The Models page browse flow: search filtering with a no-match state, column sorting cycling ascending, descending, and default, row selection opening the configuration panel and loading its profiles, empty panel and profiles guidance, launch command preview with Copy (clipboard plus toast) and its disabled states, scan-disabled controls, and rendering seeded configuration values across server settings, execution mode, GPU mode, toggles, sliders, selects, preset pills, and advanced options.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Search text filters model rows and the no-match state appears when nothing matches
- [ ] Column sorting toggles ascending, descending, and default order
- [ ] Selecting a model row opens the configuration panel for it and loads its profiles
- [ ] With no model selected, the empty configuration panel and profiles area show their guidance text
- [ ] With a selected model, the launch command preview appears and Copy copies it to the test clipboard and shows a toast
- [ ] Copy command is disabled with no command available or during a Model scan
- [ ] During a Model scan, scan-dependent Models controls are disabled
- [ ] Seeded server settings, execution mode, GPU mode, toggles, sliders, selects, preset pills, and advanced options render in the configuration panel
