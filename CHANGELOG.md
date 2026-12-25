# Changelog

All notable changes to Llama Manager RS are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-12-26

### Added

- Filter Console Logs by server instance (including stopped instances), with Clear scoped
  to the selected instance.
- Keyboard shortcuts: `Ctrl+1`–`Ctrl+5` switch pages, `Ctrl+F` focuses search on Models
  and Console Logs, and `Esc` closes the Overview Stats popover.
- Confirmation dialogs for backend uninstall and Uninstall all, Stop all servers,
  restarting to apply an update, and starting a server on a LAN address.
- Copy buttons inside the Models directory and App data directory fields in Settings.
- Loading spinners and subtle UI motion for scans, downloads, dialogs, toasts, switches,
  and the Logs segment control.

### Changed

- Overview: removed the non-functional GPU selector from the launcher; Stop all is hidden
  when idle, status/uptime wording is clearer, GPU memory and generation speed cards are
  equal-width, and Other apps VRAM uses live per-process VRAM on single-GPU setups.
- Settings: directory path fields are read-only and change only through Browse; the
  Settings file path and Portable mode badge are shown more clearly.
- Models: the panel header shows the active profile name, Start/Stop moved into the panel
  header, and context/port/extra-arg validation is shown inline.
- Polished buttons, badges, focus rings, tooltips, empty states, and copy across the app;
  Console Logs toolbar uses two rows and tints WARN/ERROR lines.

### Fixed

- Live decode tok/s is computed from counter and slot deltas when `llama-server` reports
  zero predicted tokens/sec during generation.
- Extra arguments that override app-managed flags are rejected at start instead of
  silently overriding them.
- Profile and backend-release settings writes surface errors and keep in-memory state
  aligned with disk.

## [0.1.0] - 2026-12-16

### Added

- Native Windows desktop app for managing llama.cpp backends, `.gguf` models, and
  `llama-server` instances, built with Rust and GPUI Kit — no Electron or WebView.
- Install, switch, and uninstall llama.cpp backend builds from GitHub releases on the
  Runtimes page, with the asset matching your GPU (CUDA, Vulkan, ROCm, Metal, or CPU)
  preselected automatically.
- Model library on the Models page: scan a models directory, link existing `.gguf`
  files in place without copying them, and read GGUF metadata to suggest settings.
  Includes a Fit to VRAM action that lowers context size to fit free VRAM.
- Per-model configuration profiles saved to disk, plus Default / Long context / Fast
  launcher presets. Covers sampling, context size, GPU layers, KV cache types,
  batching, threads, multi-GPU and RoPE options, vision projector (`--mmproj`),
  speculative decoding draft models, reasoning format/effort, Jinja chat templates,
  router mode, and extra `llama-server` arguments, with a copyable launch-command preview.
- Overview page to run one or more `llama-server` instances side by side, each with its
  own port, live prompt/decode tok/s and per-GPU memory metrics, endpoint box, and
  Open WebUI to chat in the browser. Servers run inside a Windows Job Object so no
  orphaned process is left behind, and a busy port reports its owning process.
- Unified Console Logs page streaming app and server output with levels and timestamps.
- CPU/GPU/VRAM hardware detection shown in the sidebar, used to recommend backends.
- Self-update on Windows release builds: checks GitHub for new versions, verifies the
  SHA-256 digest published with the release asset, stages the update, and applies it
  on restart.
- Portable mode: place a `.portable` file next to the executable to keep settings,
  backends, and profiles in that folder.

[0.1.1]: https://github.com/ShadowsDuck/llama-manager-rs/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/v0.1.0
