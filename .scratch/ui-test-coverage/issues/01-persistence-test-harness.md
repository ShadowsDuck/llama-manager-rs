# 01: Persistence test harness

**What to build:** A reusable headless test helper that builds the app through the existing environment-injection constructor with temporary Bootstrap, App data, and Models directories under build output, isolated per test and cleaned up afterward. The existing sidebar navigation test runs through it and stays green.

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] Helper constructs the app without reading real settings, starting hardware or background tasks, or touching user directories
- [x] Each test gets a fresh unique temporary directory under build output, removed when the test ends
- [x] Sidebar navigation test still asserts topbar title and active tab for every tab
- [x] No real model scan, network request, or process launch runs from the helper
