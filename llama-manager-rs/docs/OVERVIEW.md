# Llama Manager RS — Overview

> เอกสารสถาปัตยกรรมของโปรเจกต์ Rust port
> เอกสารชุดนี้มี 3 ไฟล์ — อ่านตามงาน:

| อยากทำอะไร | อ่านไฟล์ |
|---|---|
| เข้าใจโครงสร้าง/โมดูล/data flow | **OVERVIEW.md** (ไฟล์นี้) |
| ดูว่ามีบั๊กอะไร / ฟีเจอร์อะไรยังขาด / ทำอะไรต่อ | [BACKLOG.md](./BACKLOG.md) |
| รัน test / ตรวจสอบก่อน merge | [TESTING.md](./TESTING.md) |
| แผนลบ/ย้ายโปรเจกต์เก่า Go/MyGo | [CLEANUP_PLAN.md](./CLEANUP_PLAN.md) |

## Project facts (quick reference)

| Item | Value |
|---|---|
| Project root | `llama-manager-rs/` |
| Language / Edition | Rust 2024 |
| UI framework | `gpui-kit` 0.7 (locked 0.7.3) |
| Entry point | `src/main.rs` |
| App state | `LlamaManagerApp` in `src/main.rs` |
| Backend logic | `src/backend/*` |
| UI screens | `src/ui/*` |
| Commands/orchestration | `src/backend_actions.rs` |
| View models | `src/models.rs` |
| Primary target | Windows (x64) |
| Secondary targets | Linux / macOS (ยังไม่สมบูรณ์) |

> Build/test commands และสถานะล่าสุดอยู่ใน [TESTING.md](./TESTING.md) — ไม่เก็บซ้ำที่นี่
> รายการ issue ทั้งหมดอยู่ใน [BACKLOG.md](./BACKLOG.md) — ใช้ symbol/function name ในการค้นหา ไม่ใช้ line number

---

## 1. What this project is

`llama-manager-rs` คือเดสก์ท็อปแอปพลิเคชัน Rust สำหรับจัดการและรัน **llama.cpp**:

- สแกน/นำเข้า/ดาวน์โหลดโมเดล `.gguf`
- ดาวน์โหลดและติดตั้ง llama.cpp backend (CUDA / Vulkan / CPU / Metal / ROCm ตามแพลตฟอร์ม)
- ตั้งค่าและเปิด/ปิด `llama-server`
- ดู log ของ process
- เปิด **llama.cpp WebUI** (หน้า chat ที่ server ให้บริการเอง) ผ่านเบราว์เซอร์
- ตั้งค่า hardware/backend/models directory

โปรเจกต์นี้เป็น **Rust rewrite** ของเวอร์ชันเดิมที่ใช้ Go/MyGo + WebView2 โดยเปลี่ยน UI มาเป็น **GPUI Kit** แบบ native

---

## 2. Tech stack

| Layer | Technology |
|---|---|
| Language | Rust 2024 |
| UI | `gpui-kit` 0.7.3 (GPUI-based component library) |
| Serialization | `serde`, `serde_json` |
| HTTP | `ureq` 2 (blocking, ใช้ใน background executor) |
| Archive | `zip` 2 |
| File dialogs | `rfd` 0.15 |
| Paths | `directories` 5 |
| Build | Cargo, `build.rs` ตั้ง stack size 8 MB บน Windows |

Dependencies อยู่ใน `Cargo.toml`; เวอร์ชันจริงล็อกใน `Cargo.lock`

---

## 3. High-level architecture

```
┌──────────────────────────────────────────────────────────────┐
│                         src/main.rs                          │
│  LlamaManagerApp                                             │
│   - state ทั้งหมด (models, releases, config, toasts)         │
│   - render shell: sidebar, topbar, content area, toasts      │
│   - main(): สร้าง window + theme + app                       │
└───────────────┬──────────────────────────────────────────────┘
                │ calls / listeners
┌───────────────▼──────────────────────────────────────────────┐
│                    src/backend_actions.rs                    │
│  คำสั่งของผู้ใช้ + async orchestration                        │
│   - start/stop/restart server                                │
│   - load/save model config                                   │
│   - import/scan/download models                              │
│   - fetch/install releases                                   │
│   - hardware detection                                       │
│   - open llama.cpp WebUI                                    │
└───────────────┬──────────────────────────────────────────────┘
                │
┌───────────────▼──────────────────────────────────────────────┐
│                       src/backend/*                          │
│  settings  hardware  models_mgr  release_mgr  server_mgr     │
│  gguf_parser  cmd_exec                                       │
└───────────────┬──────────────────────────────────────────────┘
                │ files / HTTP / child process
┌───────────────▼──────────────────────────────────────────────┐
│  app_data_dir/                                               │
│   settings.json                                              │
│   registered_models.json                                     │
│   configs/<model>.json                                       │
│   models/*.gguf                                              │
│   backends/<tag>-<variant>/llama-server(.exe)                 │
└──────────────────────────────────────────────────────────────┘
```

### UI layer

`src/ui/*` มีฟังก์ชัน `render_<tab>` เป็น method ของ `LlamaManagerApp`:

| File | Tab / responsibility |
|---|---|
| `ui/overview.rs` | Overview v10 (instance tabs, launcher/detail, live stats, GPU memory), WebUI launcher |
| `ui/models.rs` | Unified Models: installed catalog + Discover + per-model settings panel |
| `ui/logs.rs` | Console log viewer |
| `ui/releases.rs` | Installed versions + GitHub releases |
| `ui/settings.rs` | Backend, models dir, app data dir |
| `ui/mod.rs` | Shared widgets (`surface_card`, `status_pill`, `clean_input`, `btn`, toasts) |
| `ui/theme.rs` | Dark theme palette |

---

## 4. Module responsibilities

### `src/main.rs`

- ประกาศ `mod backend`, `mod backend_actions`, `mod models`, `mod ui`
- นิยาม `LlamaManagerApp` ซึ่งเป็น state กลางเกือบทั้งหมด
- สร้าง input/select/slider entities
- ผูก subscription ของ slider และ select
- render shell: sidebar 232px, topbar 56px, content area, toast stack
- เริ่มต้น async tasks: hardware detection, release fetch

**State groups ใน `LlamaManagerApp`:**

- App/runtime: `app_data_dir`, `hw_info`, `app_settings`, `llama_pids`, `download_cancel`, `active_download`
- UI feedback: `toasts`, `next_toast_id`, `troubleshoot_report`, `status_message`, `hf_loading`, `releases_loading`
- Navigation: `active_tab`, `overview_linked_open`, `config_adv_open`, `models_subview`, `selected_model_path`, `loaded_config_snapshot`, `lan_start_pending`
- Instances: `instances`, `selected_instance`, `next_instance_id`, `show_launcher`, `launcher_gpu`, `gpu_devices`, `gpu_devices_loading`, `launcher_model_size`, `launcher_model_params`
- Server config: `backend_installed`, `exec_mode`, `gpu_layers`, `cpu_threads`, flags ต่าง ๆ
- Data: `local_models`, `curated_models`, `hf_results`, `installed_versions`, `releases`, `backends`, `console_logs`
- Controls: sliders, input states, select states
- Subscriptions: `_subscriptions`

### `src/backend_actions.rs`

เป็น “controller” หลักของแอป:

- `active_model_path()`
- `sync_instances()` / `spawn_ui_poller()`
- `launcher_plan()` / `pick_gpu()` / `free_vram_for()`
- `refresh_models_from_disk()`
- `sync_select_models()`
- `refresh_versions_and_backends()`
- `collect_server_config()` / `apply_server_config_to_ui()`
- `select_model_by_path()` / `open_model_settings()` / `is_config_dirty()` / `reset_model_settings()`
- `confirm_delete_model()` / `delete_model_by_path()` / `model_status_label()`
- `load_active_model_config()` / `save_current_model_config()`
- `start_instance()` / `stop_instance()` / `stop_all_instances()` / `send_test_request()`
- `load_gpu_devices_async()` / `spawn_instance_poller()`
- `auto_detect_active_gguf()`
- `import_gguf_async()` / `link_file_dialog()`
- `browse_models_dir_async()` / `browse_appdata_dir_async()`
- `run_troubleshoot_diagnostics()`
- `download_model_async()` / `spawn_download_poller()`
- `fetch_hf_repo_async()`
- `fetch_releases_async()` / `install_release_async()`
- `open_webui(id)`

### `src/backend/settings.rs`

- `get_bootstrap_dir()`: ตำแหน่ง `settings.json` คงที่ — ใช้ `.portable` ข้าง exe ถ้ามี, ไม่งั้นใช้ OS config dir + `llama-manager`
- `resolve_data_dir()`: แปลง `settings.appDataDir` เป็น path จริง; ว่าง/ไม่มีอยู่/สร้างไม่ได้ → ใช้ bootstrap dir (ไม่สร้าง path เดิมขึ้นมาใหม่)
- `load_settings()` / `save_settings()`: อ่าน/เขียน `settings.json` ที่ bootstrap dir เท่านั้น เพื่อให้ pointer คงอยู่ข้าม restart
- `AppSettings { models_dir, app_data_dir, active_backend, active_version, default_model }`

### `src/backend/hardware.rs`

- `HardwareInfo`: OS, arch, CPU, cores/threads, GPU, VRAM, backend flags
- `fast_hardware_placeholder()`: ข้อมูลเร็ว ๆ สำหรับ first frame
- `detect_hardware()`: ใช้ `OnceLock` cache
- Windows: PowerShell WMI + `nvidia-smi`
- Linux: `/proc/cpuinfo` + `nvidia-smi`
- macOS: ตรวจ Apple Silicon/Metal

### `src/backend/models_mgr.rs`

- `ModelInfo`, `HuggingFaceFile`, `DownloadProgress`
- `format_bytes()`, `detect_quant()`
- registry ของ external models (`registered_models.json`)
- `list_local_models()`: scan recursive depth 3
- `register_external_model()`, `delete_model()`
- `fetch_hf_repo_ggufs()`
- `download_model_with_progress()`: resume ด้วย `.part` + HTTP Range

### `src/backend/release_mgr.rs`

- `ReleaseInfo`, `ReleaseAsset`, `InstalledVersionInfo`
- `server_exe_name()`
- asset compatibility / scoring:
  - `is_asset_compatible_with_host()`
  - `score_primary_asset()`
  - `cuda_version_of()`
  - `is_specialized_build()`
- `get_installed_versions()`
- `resolve_active_bin_dir()`
- `uninstall_version()`
- `fetch_github_releases()` จาก `ggml-org/llama.cpp`
- `download_and_install_release()`
- `extract_zip_flat()`
- `available_variants_for_release()`

### `src/backend/server_mgr.rs`

- `ServerConfig`: โครงสร้าง config ทั้งหมด (sampling, memory, parallel, rope, draft, LoRA, reasoning)
- `model_config_path()`, `load_model_config()`, `save_model_config()`
- `build_server_args()`: แปลง config เป็น CLI args
- `ServerRuntime`:
  - spawn child process
  - capture stdout/stderr ลง `VecDeque<String>` สูงสุด 600 บรรทัด
  - `poll_alive()`, `stop()`, `Drop`
- `run_troubleshoot_checks()`

### `src/backend/instance.rs`

- `ServerInstance`: state ของ llama-server หนึ่งตัว (model, port, GPU, profile, metrics, logs, memory)
- `InstanceLive` + `InstanceLaunch`: ค่าที่ poller เขียน และข้อมูลตอนสร้าง instance
- `Profile`: preset `Default` (16K/f16), `Long context` (32K/q8_0), `Fast` (8K/f16)
- `list_devices()` / `parse_devices()`: อ่าน GPU จาก `llama-server --list-devices`
- `reserve_port()` / `next_port_candidate()`: เริ่มจาก port ที่ตั้งไว้ แล้วเลื่อนหา port ว่าง

### `src/backend/runtime_metrics.rs`

- `fetch_health()`: `/health` → `Ready` / `Loading` / `Unreachable`
- `sample()`: รวม `/metrics` + `/slots` + `/props` เป็น `RuntimeSnapshot`
- `parse_prometheus()`: อ่าน gauge `llamacpp:*`
- `test_request()`: ยิง POST `/v1/chat/completions` จริง

### `src/backend/log_parse.rs`

- `parse_logs()`: ดึง model/KV/compute/output buffer และ offloaded layers จาก log
- `estimate_memory()` / `build_model_memory()`: ประมาณและวัด VRAM ที่ใช้
- `strip_ansi()`, `format_bytes()`

### `src/backend/hardware_monitor.rs` / `gpu_monitor.rs`

- sampler เบื้องหลังสำหรับ CPU/RAM และ PDH GPU counters
- รับ `llama_pids` เพื่อแยก VRAM ของ process ที่แอปสร้างเอง

### `src/backend/gguf_parser.rs`

- อ่าน GGUF v2/v3 header + metadata
- `MetaValue` enum
- skip arrays/strings อย่าง streaming
- ตรวจจับ MTP tensors
- `extract_model_parameters()` คืนค่า block count, context, sampling, rope, thinking, mmproj, summary

### `src/backend/cmd_exec.rs`

- `hidden_command()`: Windows `CREATE_NO_WINDOW`
- `port_available()`: ตรวจว่า port ว่างก่อนจองให้ instance

---

## 5. Main runtime flows

### 5.1 Startup

```
main()
 → gpui_kit::application().run()
 → apply_llama_dark_theme()
 → open_window()
 → LlamaManagerApp::new()
     → get_bootstrap_dir()
     → load_settings()  // resolve app_data_dir จาก bootstrap
     → fast_hardware_placeholder()
     → hardware_monitor::start(llama_pids)
     → refresh_models_from_disk()
     → sync_select_models()
     → refresh_versions_and_backends()
     → load_active_model_config()
     → detect_hardware_async()
     → load_gpu_devices_async()
     → spawn_ui_poller()
     → fetch_releases_async()
```

### 5.2 Start / stop instance

```
UI Start server
 → start_instance()
   → launcher_profile() (context + KV cache ของ instance นี้เท่านั้น)
   → collect_server_config()
   → save_model_config() (ถ้ามี model)
   → pick_gpu() → --device / --main-gpu (multi-GPU เท่านั้น)
   → reserve_port() (port ที่ตั้งไว้ก่อน แล้วเลื่อนถ้าชน)
   → estimate_memory() → เตือนถ้าเกิน VRAM ว่าง (ไม่บล็อก Start)
   → resolve_active_bin_dir()
   → ServerRuntime::start()
   → push ServerInstance + selected_instance
   → spawn_instance_poller() (health ทุก 500ms, metrics ทุก 2s)

UI Stop / Stop all
 → stop_instance(id) / stop_all_instances()
   → ServerRuntime::stop() ต่อ instance
   → เลือก instance ถัดไป หรือกลับไปหน้า launcher
```

### 5.3 Download model

```
UI Get
 → download_model_async()
   → guard active_download
   → reset download_cancel
   → spawn_download_poller()
   → background: download_model_with_progress()
       → resume .part ถ้ามี
       → stream 128KB buffer
       → on_progress ทุก 150ms
       → rename .part → .gguf
   → refresh_models_from_disk() + sync_select_models()
```

### 5.4 Install release

```
UI Install
 → install_release_async()
   → guard active_download
   → background: download_and_install_release()
       → score/select asset
       → download archive
       → extract zip (ถ้า .zip)
       → download cudart (CUDA)
       → ตรวจ llama-server exe
   → set active_version / active_backend
   → refresh_versions_and_backends()
```

### 5.5 Open WebUI

```
UI ปุ่ม Open WebUI (ต่อ instance ที่เลือก)
 → open_webui(id)
   → อ่าน host/port ของ instance นั้น (0.0.0.0 → 127.0.0.1)
   → เปิด http://<host>:<port> ในเบราว์เซอร์เริ่มต้น
```

### 5.6 Save/load model config

```
save_current_model_config()
 → collect_server_config()
 → save_model_config(app_data_dir, model_path, cfg)
    → configs/<basename>.json

load_active_model_config()
 → load_model_config()
    → configs/<basename>.json
    → fallback <model>.llama.json
 → apply_server_config_to_ui()
```

---

## 6. Persistence layout

```
app_data_dir/
├─ settings.json                 # AppSettings
├─ registered_models.json        # Vec<String> ของ external model paths
├─ configs/
│  └─ <model-file-name>.json     # ServerConfig ต่อโมเดล
├─ models/
│  └─ *.gguf                     # โมเดลที่ดาวน์โหลด/วางไว้
└─ backends/
   └─ <release-tag>-<variant>/
      ├─ llama-server(.exe)
      ├─ *.dll
      └─ ...
```

`app_data_dir` มาจาก:
1. `settings.appDataDir` ที่บันทึกไว้ใน bootstrap dir (ถ้า path ยังสร้าง/ใช้งานได้)
2. bootstrap dir เอง (`.portable` ข้าง exe, OS config dir + `llama-manager`, หรือ `.llama-manager`)

---

## 7. Concurrency model

- UI อยู่บน GPUI main thread
- งาน network/download/hardware ใช้ `cx.background_executor().spawn(...)`
- ผลลัพธ์กลับมาอัปเดต state ผ่าน `this.update(cx, ...)` หรือ `this.update_in(cx, ...)`
- ใช้ `Arc<AtomicBool>` สำหรับ cancel
- ใช้ `Arc<Mutex<...>>` สำหรับ progress
- `ServerRuntime` ใช้ `Mutex<Option<Child>>`, `Arc<AtomicBool>`, `Mutex<VecDeque<String>>`

---

## 8. Glossary

| Term | Meaning |
|---|---|
| GGUF | ไฟล์โมเดลของ llama.cpp |
| Backend | ชุด binary ของ llama.cpp สำหรับ hardware หนึ่ง ๆ |
| Release asset | ไฟล์ zip/tar.gz จาก GitHub release |
| Variant | cuda / vulkan / cpu / metal / rocm |
| NGL | จำนวน layer ที่ offload ไป GPU (`-ngl`) |
| MTP | Multi-Token Prediction / nextn layers |
| mmproj | Vision projector สำหรับ multimodal |
| Draft model | โมเดลเล็กสำหรับ speculative decoding |
| Router mode | ให้ llama-server เสิร์ฟหลายโมเดลจาก directory |
