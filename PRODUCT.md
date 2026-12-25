# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Windows desktop users running local LLMs with `llama.cpp` who want to manage backend releases, `.gguf` models, and `llama-server` instances from a single native control panel instead of juggling terminals, release pages, and model folders.

## Product Purpose

Llama Manager RS wraps the full local `llama.cpp` operational workflow into one desktop window:

- Detect hardware (CPU/GPU/VRAM) and install matching `llama.cpp` backend builds from `ggml-org/llama.cpp` GitHub releases.
- Organize and inspect `.gguf` models on disk, including linking external files in place without copying or moving them.
- Configure `llama-server` parameters per model via named per-model profiles and launcher presets (*Default*, *Long context*, *Fast*), including **Fit to VRAM** and a copyable launch command preview.
- Start, stop, restart, and monitor one or more `llama-server` instances side by side with live metrics and unified console logs.
- Hand off chat to `llama-server`'s own WebUI in the user's default browser.

Success means users can install a backend, point at existing models, tune and launch reliable local inference servers safely, and inspect logs/status without leaving the control panel for CLI work.

## Positioning

- **Native Rust + GPUI desktop app** — no Electron, no WebView, and no built-in chat UI (chat is intentionally delegated to `llama-server`'s WebUI).
- **Non-destructive model management & portability** — links existing `.gguf` files in place without copying/moving, and supports portable mode via an empty `.portable` marker file next to the executable.
- **Windows process safety** — runs spawned `llama-server` processes inside a Windows Job Object so closing or crashing the app cannot leave orphaned servers, enforces a single-instance lock, and resolves busy-port ownership safely.

## Operating Context

- Desktop-first Windows 10/11 x64 environment (primary target; Linux/macOS builds exist but are incomplete).
- Works alongside existing local `.gguf` collections, writable executable folders (for Windows self-update), and `llama-server`'s browser WebUI.
- Data is split between the **Bootstrap directory** (`settings.json` in `%APPDATA%\llama-manager` or the exe folder in portable mode) and the configurable **App data directory** (`registered_models.json`, `configs/<model>.json`, `backends/<release-tag>-<variant>/`).
- Uses `docs/screenshot-overview.png`, `README.md`, `GLOSSARY.md`, and `AGENTS.md` as repository references.

## Capabilities and Constraints

- **Actual platform:** Native Windows x64 desktop application built in Rust 2024 on `gpui-kit` (`=1.0.0`). `## Platform` is recorded as `web` solely to satisfy the Impeccable schema enum.
- **No in-app chat:** Chat was removed; never add or restore Playground, sessions, branching, edit/regenerate, attachments, or in-app model selectors. Use **Open WebUI** to open `llama-server`'s WebUI in the browser.
- **No guessing `llama.cpp` CLI flags:** Flags and values must be verified against the installed backend via `llama-server --help`.
- **Process safety:** Never kill processes by name (`taskkill /IM`, `Stop-Process -Name`); only stop PIDs verified as belonging to this app.
- **Shared terminology (`GLOSSARY.md`):** Use *App settings*, *Settings file*, *Bootstrap directory*, *App data directory*, *Models directory*, *Default model*, *Backend release*, *App update*, *Staged update*, *Model scan*, *Per-model profile*, *Log line*, *Level*, *Category*, *Source*, and *Server instance*.
- **Key pages:** Overview (instance control, tok/s, GPU memory, endpoint, Open WebUI), Models (library, linking, per-model profiles, settings), Console Logs (unified app + server stream), Runtimes (llama.cpp releases install/switch/uninstall), and Settings (directories, default model, app updates).
- **Primary target constraint:** Windows x64 is the supported target; Linux/macOS remain incomplete. Unsigned release binary triggers Windows SmartScreen on first run. Self-update requires a writable executable location and runs on Windows release builds with SHA-256 verification when published.
- **Offline build constraint:** Cargo commands require `--offline`.

## Brand Commitments

- **Name:** Llama Manager RS (independent desktop shell for `llama.cpp`, not affiliated with the `llama.cpp` project).
- **Credits:** Based on `llama-manager` by Bunnywaffle (MIT); Rust/GPUI rewrite maintained by Tanaphat Partoom (`ShadowsDuck`).
- **Assets:** App icon at `resources/icon.png`; overview screenshot at `docs/screenshot-overview.png`.

## Evidence on Hand

- `README.md` — product overview, feature list, data layout, and getting-started workflow.
- `GLOSSARY.md` — canonical domain terminology.
- `docs/screenshot-overview.png` — real Overview page screenshot showing two running server instances, generation speed, and GPU memory usage.
- `Cargo.toml` — Rust 2024 + `gpui-kit = "=1.0.0"` dependency manifest.
- **Absences not to fabricate:** No user testimonials, pricing, cloud/hosted deployment claims, or formal benchmark claims are present in the repository.

## Product Principles

1. **One control panel for the local workflow:** Consolidate backend installation, model organization, server tuning, process monitoring, and logs without re-implementing chat.
2. **Respect user files and processes:** Link models in place, keep portable mode self-contained, never orphan `llama-server` processes, and never touch unrelated server instances.
3. **Explicit truth over guesswork:** Verify `llama.cpp` flags against the installed binary and show exact launch commands and received log output.
4. **Desktop-native efficiency:** Stay lightweight and fast in Rust + GPUI rather than shipping Electron or a WebView.

## Accessibility & Inclusion

Keyboard focus visibility, disabled/loading states, text contrast, and native accessibility metadata (`.id(...)`, `.role(...)`, `.aria_label(...)`) are maintained for interactive controls and headless UI tests. No formal WCAG certification target is recorded in the repository.
