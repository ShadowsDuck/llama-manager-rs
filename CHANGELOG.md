# Changelog

All notable changes to Llama Manager RS are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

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

[0.1.0]: https://github.com/ShadowsDuck/llama-manager-rs/releases/tag/v0.1.0
