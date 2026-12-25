<div align="center">

<img src="resources/icon.png" alt="Llama Manager RS icon" height="96" />

# Llama Manager RS

**A native desktop control panel for [llama.cpp](https://github.com/ggml-org/llama.cpp)**

Install llama.cpp backends, organise your `.gguf` models, tune `llama-server` for your GPU,
and run one or more local inference servers — from a single window. No Electron, no WebView:
built in Rust 2024 on [GPUI Kit](https://gpui.rs), with a dark, dense, desktop-first interface.

![Version](https://img.shields.io/badge/version-0.1.1-blue?style=flat-square)
![Platform](https://img.shields.io/badge/platform-Windows%20x64-lightgrey?style=flat-square)
![Rust](https://img.shields.io/badge/Rust-2024-orange?style=flat-square)
[![License](https://img.shields.io/badge/License-MIT-green?style=flat-square)](LICENSE)

[Download](#download--run) • [Features](#features) • [Interface](#interface) • [Getting started](#getting-started) • [Build from source](#build-from-source)

<img src="docs/screenshot-overview.png" alt="Llama Manager RS — Overview page with two running server instances, generation speed, and GPU memory usage" />

</div>

Llama Manager RS wraps the whole llama.cpp workflow that is usually spread across terminals,
release pages, and model folders: picking the right backend build for your GPU, keeping models
you already have on disk, setting context / GPU layers / sampling per model, starting
`llama-server`, watching it work, and opening the chat WebUI it serves. Chat itself is *not*
in the app — `llama-server`'s own WebUI opens in your browser.

> [!WARNING]
> Version 0.1.1 targets **Windows x64**. Linux and macOS builds exist but are incomplete.
> The release executable is unsigned, so Windows SmartScreen may show a warning on first run.

## Download & run

1. Go to the [Releases page](https://github.com/ShadowsDuck/llama-manager-rs/releases)
   and download **`llama-manager-rs.exe`** from the latest release.
2. Put it in a folder you can write to (self-update replaces the executable in place).
3. Double-click to run. There is no installer and no separate runtime to install.

> [!NOTE]
> Keep the exe in a writable location. A read-only folder (for example under
> `Program Files`) will break in-app updates.

On first launch the app detects your CPU/GPU and recommends a backend variant. You do **not**
need llama.cpp installed beforehand — backends are downloaded and managed by the app.

## Features

### Backends (Runtimes page)

- Browses `ggml-org/llama.cpp` GitHub releases and preselects the asset that matches your
  hardware (CUDA, Vulkan, ROCm, Metal, or CPU).
- One-click download, extraction, and install — including CUDA runtime DLLs where required.
- Keep several versions side by side, switch the active one, or uninstall old builds
  (with confirmation).
- Verifies that `llama-server` is actually present before a backend can be used.

### Models

- Scans your models directory for `.gguf` files (subfolders included); search and sort the
  model table.
- Link existing `.gguf` files **in place** with **Add file** or drag-and-drop — nothing is
  copied or moved. Choose the models folder to scan it directly; files are validated before
  being registered, and `*mmproj*` vision projectors are kept out of the model list.
- Reads GGUF metadata (architecture, context length, quantisation) to suggest sane starting
  values, including a **Fit to VRAM** action that lowers context to fit your free VRAM.

### Configuration (per model, saved to disk)

Settings are stored per model as named **profiles**, restored automatically when you select
that model again; the active profile name is shown in the Models panel header. Launcher
presets (*Default*, *Long context*, *Fast*) give quick starting points, and profiles can be
created, renamed, and deleted (with confirmation).

- **Sampling** — temperature, top-p/top-k, min-p, typical-p, repeat/presence/frequency
  penalties, seed, max predicted tokens.
- **Memory & performance** — context size, GPU layers, batch sizes, flash attention,
  KV cache types (`f16` / `q8_0` / `q4_0`), thread counts, mlock / no-mmap.
- **Concurrency** — parallel slots, continuous batching, HTTP/batch threads, embeddings,
  Prometheus metrics, host/port.
- **Multi-GPU & RoPE** — main GPU, split mode, device list, RoPE scale and frequency base.
- **Advanced** — vision projector (`--mmproj`), speculative decoding with a draft model,
  LoRA adapters, reasoning format/effort, Jinja chat templates, router mode (`--models-path`),
  and free-form extra `llama-server` arguments. Context, port, and extra args are validated
  inline, and flags managed by the app are refused in extra args.
- Launch command preview (copyable) so you can see exactly what will run.

### Running servers (Overview page)

- Start and stop `llama-server` instances with the configured arguments, from Overview or
  the Models panel header. Run several instances side by side (`+ Add model`); each gets
  its own port.
- Live metrics per instance: prompt/decode **tok/s**, GPU memory per device, context usage,
  status pill in the top bar, and **Stop all** (with confirmation) when you need everything
  down now.
- **Open WebUI** opens the chat interface served by `llama-server` in your default browser.
- Starting a server bound to a LAN address asks for confirmation first.
- On Windows, servers run inside a **Job Object**, so closing or crashing the app cannot
  leave an orphaned `llama-server` behind. If a port is busy, the owning process is resolved
  for you. A single-instance lock prevents two copies fighting over ports and settings.

### Console Logs

- Full-height stream for app and server output in **All**, **App**, and **Server** views,
  stamped with receive time, source, and `WARN` / `ERROR` badges.
- Search by category or message, filter by level, and on the Server view filter by server
  instance (including stopped instances); copy or save the currently filtered lines.
- Clear the current view or selected instance with confirmation, and expand launch lines
  with **Show command**.

### Hardware & updates

- CPU, GPU, and VRAM detection shown in the sidebar footer, so the recommended backend
  always matches the machine you are on.
- **Self-update (Windows release builds):** the app checks GitHub for new versions on
  launch and daily, verifies the SHA-256 digest when the release publishes one, stages the
  update without restarting, and applies it on restart. Auto-update can be turned off in
  Settings.

### Portable mode

Drop an empty file named `.portable` next to the executable and settings, backends, and
profiles stay in that folder — handy for a USB stick or a self-contained install.

## Interface

Dark-only desktop shell: a fixed left sidebar, a top bar with the page title, run-state pill
and **Stop all**, and a scrolling content area. The sidebar footer always shows your
platform, GPU, active backend, and VRAM.

| Page | What it is for |
|---|---|
| **Overview** | Start/stop servers, instance tabs, tok/s and GPU-memory cards, endpoint + Open WebUI |
| **Models** | Your `.gguf` library, linking external files, per-model profiles and all server settings |
| **Console Logs** | App and server log stream with search, level, and instance filters |
| **Runtimes** | llama.cpp releases: install, switch, and uninstall backend builds |
| **Settings** | Models dir, app data dir, default model, and app updates |

Keyboard shortcuts: `Ctrl+1`–`Ctrl+5` switch pages, `Ctrl+F` focuses search on Models and
Console Logs, and `Esc` closes the Overview Stats popover.

## Getting started

1. Open **Runtimes** and install a llama.cpp backend. The build matching your GPU is
   preselected; other variants are one dropdown away.
2. Open **Models**, point the app at your models directory, or link a `.gguf` file you
   already have. The file stays where it is.
3. Adjust context size, GPU layers, and sampling — or press **Fit to VRAM** — then save
   the profile for that model.
4. Go to **Overview** and press **Start server**. Watch output arrive in **Console Logs**.
5. Press **Open WebUI** and chat with the model in your browser.

## Requirements

| Item | Requirement |
|---|---|
| OS | Windows 10/11 x64 (primary target). Linux/macOS: builds run, but support is incomplete. |
| GPU (optional) | NVIDIA (CUDA), Vulkan-capable, ROCm, or Metal GPU for acceleration; CPU-only works too |
| Network | Needed to download backends, and to check for app updates |
| llama.cpp | Not required — the app installs and manages backends for you |

## Where data is stored

`settings.json` (models dir, app data dir, default model, active backend) lives in the
**bootstrap directory**: the executable folder in portable mode, otherwise the OS config
directory + `llama-manager` (`%APPDATA%\llama-manager` on Windows).

Everything else lives in the app data directory, which you can change in Settings:

```text
<app_data_dir>/
├─ registered_models.json      # external .gguf files linked in place
├─ configs/
│  └─ <model>.json             # per-model profiles
└─ backends/
   └─ <release-tag>-<variant>/
      ├─ llama-server.exe
      └─ *.dll
```

> [!NOTE]
> Changing the app data directory does not move existing contents — the app keeps using
> the new location from the next launch if the folder exists and is usable. Directory
> paths in Settings are read-only; use **Browse** to change one and **Explorer** to open it.

## Build from source

Requires Rust (edition 2024). On Windows, building also needs the Windows SDK
(`rc.exe` is used to embed the app icon) — see `build.rs`.

```powershell
cargo build --release --offline
```

The executable is `target\release\llama-manager-rs.exe`. For development:

```powershell
cargo run --release --offline
cargo test --offline
cargo clippy --offline --all-targets
cargo fmt --check
```

Headless UI integration tests live under `src/ui_tests/` and run with `cargo test --offline`.

## Project layout

```text
src/
├─ main.rs               # app state, window shell (sidebar, topbar, toasts), shortcuts
├─ models.rs             # view models and defaults
├─ backend/              # settings, hardware, GGUF metadata, model catalog, logs, updater,
│                        # atomic file writes, job object, instance lock
│  ├─ profiles/          # per-model profile store and save session
│  ├─ release/           # llama.cpp release downloads, archive extraction, installs
│  └─ server/            # launch args, runtime spawn/stop, supervisor, metrics, instances
├─ backend_actions/      # feature commands: server, models, profiles, config, releases, updater
├─ ui/                   # theme, shared widgets, and page views
│  ├─ overview/          # launcher, instance detail, speed/memory charts, recent logs
│  ├─ models/            # model table, profiles card, settings panel
│  ├─ logs.rs            # Console Logs page
│  ├─ releases.rs        # Runtimes page
│  └─ settings.rs        # Settings page
└─ ui_tests/             # headless UI integration tests and harness

resources/               # app icon and Windows resource script (build.rs)
docs/                    # overview screenshot, ADRs, design demos
```

See [`AGENTS.md`](AGENTS.md) for development workflow and constraints.

## Credits

Based on **[llama-manager](https://github.com/bunnywaffle/llama-manager)** by
[Bunnywaffle](https://github.com/bunnywaffle) (MIT). This Rust/GPUI rewrite is maintained by
[Tanaphat Partoom](https://github.com/ShadowsDuck).

---

*Llama Manager RS is an independent desktop shell for llama.cpp. It is not affiliated with
the llama.cpp project.*
