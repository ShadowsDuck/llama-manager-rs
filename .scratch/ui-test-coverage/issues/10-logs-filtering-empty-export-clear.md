# 10: Logs filtering, empty states, Copy, and Clear

**What to build:** Console Logs behavior: All, App, and Server segments switching visible lines with counts and footer totals; case-insensitive search with a zero-match report; Level filter narrowing lines and updating the empty state; the three empty-state messages with Go to Overview; Copy writing the currently filtered raw lines to the test clipboard; disabled Copy and Clear states; Clear for App and All scopes directly and the Server confirmation dialog with cancel and confirm.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] All, App, and Server segments switch visible Log lines and update counts and footer totals
- [ ] Search filters Log lines case-insensitively and reports zero matches
- [ ] Level filter narrows visible lines and updates the empty state
- [ ] No server output, no app messages, and no filter matches show their correct message and Go to Overview action
- [ ] Go to Overview switches tabs
- [ ] Copy copies the currently filtered raw lines to the test clipboard
- [ ] Copy and Clear are disabled when the current segment has no lines
- [ ] Clear clears App and All scopes directly and asks for confirmation before clearing Server logs, with cancel and confirm both covered
