# 09: Models delete-model confirmation

**What to build:** Deleting a model from the Models table: the delete action opens a confirmation dialog, cancel preserves the file, and confirm removes only the selected model file from the temporary Models directory and refreshes the list.

**Blocked by:** 01 (Persistence test harness), 05 (Models browse, selection, and configuration panel)

**Status:** ready-for-agent

- [ ] Delete action shows a confirmation dialog and cancel keeps the model file
- [ ] Confirming removes only the selected model file from the temporary Models directory and refreshes the list
