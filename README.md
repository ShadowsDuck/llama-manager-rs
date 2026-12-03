# Llama Manager

A native desktop application for running and managing **llama.cpp**. Install backends, organise your `.gguf` models, tune server parameters, and supervise `llama-server` from a single window.

Built with **Rust 2024** and **GPUI Kit** — a native, GPU-accelerated UI with no Electron or WebView layer.

---

## Features

### Backends

- Browse `ggml-org/llama.cpp` releases and automatically pick the asset that matches your hardware (CUDA, Vulkan, CPU, Metal).
- Download, extract and install a backend in one click, including the CUDA runtime DLLs.
- Keep several versions side by side, switch the active one, or uninstall the ones you no longer need.
- Scans the install directory and validates that `llama-server` is actually present before you start it.

### Models

- Scan a models directory or register existing `.gguf` files in place — nothing is copied.
- Browse Hugging Face repositories and download individual GGUF files with live progress and resumable `.part` downloads.
- Curated quick-start models (Llama 3.2 3B, Qwen 2.5 Coder 7B, DeepSeek R1 Distill 7B).
- Reads GGUF metadata (architecture, block count, context length, quantisation, MTP tensors) and uses it to pre-fill sane settings.

### Server control

- Start, stop and restart `llama-server` with the exact argument set you configured.
- On Windows the child process is contained in a **Job Object**, so a crashed or closed app cannot leave an orphaned server behind.
- If a port is busy, the owner is resolved through the Windows TCP table so you know which process to deal with.
- Single-instance lock: a second instance of the same installation refuses to start instead of fighting over ports and settings.
- Live `stdout`/`stderr` viewer with copy-to-clipboard.

### Configuration

- **Sampling** — temperature, top-p/top-k, min-p, typical-p, repeat/presence/frequency penalties, seed, max tokens.
- **Memory & performance** — GPU layers, context size, batch sizes, flash attention, KV cache types (`f16`/`q8_0`/`q4_0`), mlock, no-mmap, thread counts.
- **Concurrency** — parallel slots, continuous batching, HTTP/batch threads, embeddings, Prometheus metrics.
- **Device & RoPE** — main GPU, split mode, RoPE scale and frequency base.
- **Advanced** — vision projector (`--mmproj`), speculative decoding with a draft model, reasoning format/effort, Jinja chat templates.
- **Router mode** (`--models-path`) to serve a whole directory of models from one server.
- Per-model configuration is saved to disk and restored when you select that model again.

### Hardware & diagnostics

- CPU, GPU and VRAM detection (WMI + `nvidia-smi` on Windows, `/proc` + `nvidia-smi` on Linux, Metal on macOS).
- Diagnostics for missing binaries, port availability and CUDA runtime DLLs.
- The hardware summary is shown in the sidebar so you always know what the current build targets.

### Extras

- **Open WebUI** launches the chat interface that `llama-server` serves, in your default browser.
- **Portable mode** — drop a file named `.portable` next to the executable and settings, models and backends stay in that folder.

---

## Requirements

| Item | Requirement |
|---|---|
| OS | Windows 10/11 x64 (primary target). Linux and macOS build, but are not fully supported yet. |
| Toolchain | Rust 1.85 or newer (edition 2024) |
| Network | GitHub (backends) and Hugging Face (models) |
| llama.cpp | Not required — the app installs and manages backends for you |

---

## Build & run

```powershell
cd llama-manager-rs
cargo build --release
```

The executable is `llama-manager-rs/target/release/llama-manager-rs.exe`.

For development:

```powershell
cargo run --release
```

---

## First run

1. Open the **Releases** tab and install a llama.cpp backend. The app preselects the build that matches your GPU; other variants are one dropdown away.
2. Open **Models**, then either download a curated model, fetch one from a Hugging Face repo, or import a `.gguf` file you already have.
3. Go to **Configuration** and adjust context size, GPU layers and sampling. Settings are stored per model.
4. Press **Start** on the Overview tab and watch the server come up in **Logs**.
5. Press **Open WebUI** to chat with the running model in your browser.

---

## Where data is stored

The app data directory is resolved in this order:

1. The executable's folder, if a `.portable` file is present
2. The OS config directory + `llama-manager` (for example `%APPDATA%\llama-manager` on Windows)
3. `.llama-manager` in the working directory, as a fallback

```text
<app_data_dir>/
├─ settings.json               # models dir, app data dir, active backend/version
├─ registered_models.json      # external model paths registered in place
├─ configs/
│  └─ <model-file-name>.json   # server configuration per model
├─ models/
│  └─ *.gguf                   # downloaded or placed models
└─ backends/
   └─ <release-tag>-<variant>/
      ├─ llama-server(.exe)
      └─ *.dll
```

---

## Project layout

```text
llama-manager-rs/
├─ src/
│  ├─ main.rs               # app state, window, shell (sidebar, topbar, toasts)
│  ├─ backend_actions.rs    # commands: start/stop, import, download, install, diagnostics
│  ├─ models.rs             # view models and defaults
│  ├─ backend/
│  │  ├─ server_mgr.rs      # ServerConfig, argument builder, process supervision
│  │  ├─ release_mgr.rs     # GitHub releases, asset scoring, install/uninstall
│  │  ├─ models_mgr.rs      # model scan, Hugging Face, resumable downloads
│  │  ├─ gguf_parser.rs     # GGUF metadata reader
│  │  ├─ hardware.rs        # CPU/GPU/VRAM detection
│  │  ├─ settings.rs        # app data dir and settings persistence
│  │  ├─ cmd_exec.rs        # hidden process spawning, port owner lookup
│  │  ├─ job_object.rs      # Windows Job Object containment
│  │  └─ instance_lock.rs   # single-instance guard
│  └─ ui/                   # overview, models, config, logs, releases, settings, theme
├─ docs/                    # architecture, backlog, testing, cleanup plan
└─ build.rs                 # 8 MB stack on Windows
```

Deeper documentation lives in [`llama-manager-rs/docs/OVERVIEW.md`](llama-manager-rs/docs/OVERVIEW.md).

---

## Development

Run from `llama-manager-rs/`:

```powershell
cargo check --offline --all-targets
cargo test --offline
cargo clippy --offline --all-targets -- -D warnings
cargo fmt --check
```

| Document | Purpose |
|---|---|
| [`docs/OVERVIEW.md`](llama-manager-rs/docs/OVERVIEW.md) | Architecture, modules, runtime flows, persistence |
| [`docs/BACKLOG.md`](llama-manager-rs/docs/BACKLOG.md) | Open issues and feature gaps, with priorities |
| [`docs/TESTING.md`](llama-manager-rs/docs/TESTING.md) | Test commands and manual verification matrix |
| [`docs/CLEANUP_PLAN.md`](llama-manager-rs/docs/CLEANUP_PLAN.md) | Plan for retiring the legacy sources |

---

## Platform support

| Platform | Status |
|---|---|
| Windows x64 | Primary target — backends, process containment, port lookup and hardware detection are implemented and tested |
| Linux | Builds; process containment and backend selection are incomplete |
| macOS | Builds; Metal detection exists, the rest is incomplete |

---

## Credits

This project is based on **[llama-manager](https://github.com/bunnywaffle/llama-manager)** by
[Bunnywaffle](https://github.com/bunnywaffle), released under the MIT License.

Maintained by [Tanaphat Partoom](https://github.com/ShadowsDuck). The legacy Go/MyGo sources at the
repository root are kept as reference for features that have not been migrated yet.

---

## License

MIT License — see [LICENSE](LICENSE) for the full text.

Original work Copyright (c) 2026 Bunnywaffle; Rust implementation and subsequent changes
Copyright (c) 2026 Tanaphat Partoom.
