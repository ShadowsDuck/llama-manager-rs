# Llama Manager RS — Testing

> วิธีตรวจสอบว่าโค้ดยังทำงาน — คำสั่ง baseline, test ที่มีอยู่, test ที่ควรเพิ่ม และ manual matrix
> รายละเอียดบั๊ก/ฟีเจอร์ที่อ้างถึงอยู่ใน [BACKLOG.md](./BACKLOG.md)

---

## 1. Baseline commands

รันก่อนเริ่มงานทุกครั้ง เพื่อยืนยันสถานะตั้งต้น:

```powershell
cd llama-manager-rs

# compile ทั้ง workspace + tests
cargo check --offline --all-targets

# unit tests
cargo test --offline

# build exe สำหรับ manual verify (check/test ไม่ได้สร้างไฟล์นี้)
cargo build --offline

# lint (ถ้าติดตั้ง component แล้ว)
cargo clippy --offline --all-targets -- -D warnings

# format
cargo fmt --check
```

### Build & run (manual verification)

```powershell
cargo build --offline
.\target\debug\llama-manager-rs.exe
```

- `cargo check` ไม่ link binary และ `cargo test` สร้างเฉพาะ test harness → **ต้อง `cargo build` ใหม่ก่อนเปิดแอปทุกครั้งหลังแก้โค้ด**
- ไฟล์ที่เปิดใช้: `llama-manager-rs\target\debug\llama-manager-rs.exe`
- ต้องการไฟล์จริง/เร็วกว่า: `cargo build --release --offline` → `target\release\llama-manager-rs.exe`
- ถ้ามี instance เก่าเปิดอยู่ ให้ปิดก่อน (single-instance lock จะปฏิเสธตัวใหม่)

**Baseline ปัจจุบัน**

```text
cargo check --offline --all-targets        → ผ่าน (2 dead_code warnings เดิม)
cargo test  --offline                      → 39 passed, 0 failed
cargo clippy --all-targets -- -D warnings  → ยัง fail จาก lint เดิม (ไม่ใช่ของงานใหม่)
cargo fmt --check                          → ยัง fail จาก formatting diff เดิม
```

> clippy/fmt fail อยู่ก่อนแก้: เวลาแก้ ให้เทียบเฉพาะ diagnostic ใหม่ที่ชี้ไปยังไฟล์ที่แตะ
> ห้าม reformat ทั้ง repo ปนกับ bug fix

Warnings เดิม (ไม่เกี่ยวกับงานใหม่):

- `BackendVariantInfo` never constructed — `release_mgr.rs` (L-11)
- `default_backend_for_host()` never used — `release_mgr.rs` (L-11)

> `cargo fmt --check` ยังไม่ผ่านทั้ง repo — มี formatting diff เดิมอยู่หลายไฟล์
> ถ้าจะบังคับใช้ ต้องรัน `cargo fmt` ทั้งโปรเจกต์แยกเป็น commit ต่างหาก

---

## 2. Unit tests ที่มีอยู่

| Test | ไฟล์ | ครอบอะไร |
|---|---|---|
| `builds_gpu_and_cpu_args_accurately` | `backend/server_mgr.rs` | การสร้าง CLI args GPU/CPU |
| `reasoning_off_disables_thinking` | `backend/server_mgr.rs` | `reasoningEffort = "off"` → `--reasoning off` (CR-04) |
| `matches_cuda_versions_and_rejects_specialized_cpu` | `backend/release_mgr.rs` | การให้คะแนน/กรอง asset |
| `backend_selection_overrides_stale_active_version` | `backend/release_mgr.rs` | `active_backend` ชนะ `active_version` ที่ค้าง + fallback variant ใหม่สุด (C-04) |
| `extracts_tar_gz_and_hoists_wrapper_dir` | `backend/release_mgr.rs` | แตก `.tar.gz` แล้ว hoist wrapper dir ให้ `llama-server` อยู่ที่ root (C-03) |
| `extracts_zip_with_flat_layout` | `backend/release_mgr.rs` | แตก `.zip` แบบ flat ยังทำงานเหมือนเดิม (C-03) |
| `reads_pax_and_gnu_long_paths` | `backend/release_mgr.rs` | อ่าน PAX `path=` และ GNU long name ใน tar (C-03) |
| `materializes_symlinks_inside_dest_only` | `backend/release_mgr.rs` | symlink ถูก copy เป็นไฟล์ และไม่หลุดออกนอก dest (L-02) |
| `rejects_parent_dir_paths_in_tar_and_zip` | `backend/release_mgr.rs` | ปฏิเสธ `../` ทั้ง tar และ zip (L-02) |
| `rejects_tar_entry_over_the_size_limit` | `backend/release_mgr.rs` | จำกัดขนาดรวม/extracted payload กัน zip-bomb (L-02) |
| `supported_archive_names` | `backend/release_mgr.rs` | ตรวจนามสกุลที่รองรับ `.zip`/`.tar`/`.tar.gz`/`.tgz` (C-03) |
| `extracts_plain_tar_and_resolves_hardlinks_from_root` | `backend/release_mgr.rs` | แตก `.tar` ธรรมดา + hardlink อ้างจาก root ของ archive (C-03/L-02) |
| `reads_pax_linkpath_for_symlinks` | `backend/release_mgr.rs` | PAX `linkpath=` แทน linkname ที่ถูกตัดใน header (C-03) |
| `projector_files_are_not_listed_as_models` | `backend/models_mgr.rs` | mmproj ถูกกรองออกจาก model list (H-14) |
| `parses_synthetic_gguf_v3_header` | `backend/gguf_parser.rs` | parse GGUF header |
| `terminating_the_job_kills_the_assigned_child` | `backend/job_object.rs` | Job Object terminate ฆ่า child จริง (C-01) |
| `dropping_the_job_kills_the_child` | `backend/job_object.rs` | `KILL_ON_JOB_CLOSE` ฆ่า child เมื่อปิด handle (C-01) |
| `rejects_a_second_instance_and_releases_on_drop` | `backend/instance_lock.rs` | single-instance lock และปล่อยเมื่อ drop (C-01/L-04) |
| `detects_a_bound_port` | `backend/cmd_exec.rs` | bind probe ตรวจ port ว่าง/ไม่ว่าง (C-01) |
| `finds_the_pid_owning_a_local_listener` | `backend/cmd_exec.rs` | map port → PID ผ่าน OS TCP table (C-01) |
| `reports_this_process_name` | `backend/cmd_exec.rs` | ดึงชื่อ process จาก PID (C-01) |

---

## 3. Tests ที่ควรเพิ่ม

> แต่ละข้ออ้าง issue ID จาก [BACKLOG.md](./BACKLOG.md)

### `server_mgr`

```text
- extra_args ที่มี quote → tokenize ถูกต้อง (H-02)
- sampling = 0 → argument ยังถูกส่ง (H-11)
- model config path ต่างกันเมื่อ path ต่างกัน (H-12)
- build_server_args กับ config ว่าง → ไม่ panic
- saved_config_round_trips_to_launch_args: ค่า context/KV/device/main_gpu/port ที่ Save ถูกส่งเข้า args ตรง ๆ (Phase 2B, ทำแล้ว)
- lan_bind_hosts_are_detected: 0.0.0.0/::/* เท่านั้นที่ถือเป็น LAN bind (Phase 2B, ทำแล้ว)
```

### `release_mgr`

```text
- asset selection: cuda / vulkan / cpu / metal / rocm
- extract .zip และ .tar.gz ไป temp dir (C-03)
- uninstall: ลบ dir จริง / error เมื่อไม่มีสิทธิ์ (C-02)
```

### `models_mgr`

```text
- format_mod_time: mtime = now - 2 days → "2d ago" (M-01)
- detect magic GGUF: ไฟล์ผิด → ปฏิเสธ (M-07)
- resume: มี .part ครึ่งเดียว + server รองรับ Range → ต่อไฟล์ถูกต้อง (H-03)
- download ที่ content-length ไม่ตรง → error (H-03)
```

### `download`

```text
- body ครบตาม Content-Length → สำเร็จ, ไฟล์ขนาดตรง
- body ขาดกลางทาง → error + .part อยู่ (ไม่ rename)
- resume 206 จาก offset ที่ถูกต้อง → ต่อไฟล์ครบ
- server ไม่สนใจ Range (200) → เริ่มใหม่ ไม่ append ปน
- 206 ผิด offset (Content-Range) → error, ไม่แตะ .part
- header ไม่มี size → ใช้ expected size จาก API ยืนยันขนาด
- short body เทียบ expected size → error `Download incomplete` (H-03)
- HTTP 404 → error, ไม่สร้าง .part
- 416 + `Content-Range: bytes */size` ครบแล้ว → ถือว่าจบ; ไม่ครบ → error
- parse `Content-Range` (`bytes 0-9/10`, `bytes 5-9/*`, ค่าผิด)
```

### `settings`

```text
- save → load round-trip ทุก field
- app_data_dir เปลี่ยนแล้วยังอ่านได้หลัง restart (C-05)
- settings.json อยู่ที่ bootstrap dir เท่านั้น, data dir ไม่ถูกเขียน settings.json
- appDataDir ว่าง → ใช้ bootstrap dir
- appDataDir หายไป/สร้างไม่ได้ → ใช้ bootstrap dir, ไม่สร้าง path เดิม, เก็บ pointer เดิมไว้
```

### `gguf_parser`

```text
- array type ไม่รู้จัก → skip ได้ไม่ panic
- string length เกิน cap → error ไม่ allocate มหาศาล
- ใช้ unique temp file ต่อ test (L-03)
```

---

## 4. Integration tests ที่ควรมี

```text
tests/process_lifecycle.rs
  - start → poll_alive = true → stop → poll_alive = false
  - restart 5 ครั้ง → มี child เดียว
  - drop runtime → child ตาย (Job Object)

tests/download.rs (mock HTTP server)
  - ดาวน์โหลดสำเร็จ → ไฟล์ขนาดตรง
  - ตัดกลางทาง → error + .part อยู่
  - resume → ไฟล์สมบูรณ์
  - cancel → .part อยู่ ไม่ rename

tests/settings_persist.rs
  - เปลี่ยน data dir → reload → ค่ายังอยู่
```

> H-03 ทำเป็น unit test ใน `src/backend/download.rs` แล้ว (mock HTTP server ด้วย `TcpListener`,
> ไม่เพิ่ม dependency):
> `completes_when_body_matches_content_length`, `truncated_body_keeps_part_and_errors`,
> `resumes_from_existing_part_with_206`, `restarts_when_server_ignores_range`,
> `rejects_resume_at_the_wrong_offset`, `uses_expected_total_when_headers_omit_size`,
> `rejects_short_body_against_expected_total`, `rejects_unexpected_http_status`,
> `treats_complete_part_as_done_on_416`, `rejects_416_when_part_is_not_complete`,
> `parses_content_range_forms`
> — การตัดเน็ตจริงระหว่างดาวน์โหลดยังอยู่ใน manual matrix

> H-04 ทำเป็น unit test ใน `src/backend/download.rs` แล้ว: `stalled_body_errors_instead_of_hanging`,
> `cancel_during_stall_returns_cancelled`, `cancel_before_headers_returns_cancelled`,
> `http_agents_carry_connect_and_read_timeouts` — timeout ที่ตั้ง: `timeout_connect` 10s ทุกจุด,
> `timeout_read` 60s สำหรับ API fetch และ 120s (stall timeout) สำหรับ download; การตัดเน็ตจริงหน้า Releases
> ยังอยู่ใน manual matrix

> C-05 ทำเป็น unit test ใน `src/backend/settings.rs` แล้ว (ไม่ต้องแยก `tests/settings_persist.rs`):
> `app_data_dir_survives_reload`, `missing_data_dir_falls_back_without_recreating`, `empty_app_data_dir_uses_bootstrap`

> แนะนำใช้ mock HTTP server ในตัว (เช่น `tiny_http` หรือ `wiremock`) เพื่อไม่ต้องพึ่งเน็ต

> Job Object (`KILL_ON_JOB_CLOSE`) และ single-instance lock มี unit test จริงแล้วใน
> `backend/job_object.rs` และ `backend/instance_lock.rs` (C-01) — ส่วน `tests/process_lifecycle.rs`
> ต้องใช้ `llama-server` จริง จึงยังอยู่ใน manual matrix

---

## 5. Manual test matrix

> **ใครเป็นคนกด:** แอปเป็น GUI-only (`main.rs` ไม่รับ CLI argument) — ปุ่ม/หน้าต่างต้องให้ผู้ใช้กดเอง
> agent เปิด exe และตรวจ process/port/ไฟล์ด้วย PowerShell ได้ แต่ **ห้ามติ๊กช่องเองถ้ายังไม่ได้เห็นผลจริง**
> (ดูรายละเอียดที่ `AGENTS.md` หัวข้อ Division of labor)

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Start/Stop/Restart server | ☑ | ☐ | ☐ |
| Overview v10: เพิ่มโมเดลที่ 2 → tabs 2 อัน, Start พร้อมกันได้ | ☐ | ☐ | ☐ |
| Overview v10: Stop ราย instance + Stop all | ☐ | ☐ | ☐ |
| Overview v10: port ชน → เลื่อนไป port ถัดไปอัตโนมัติ | ☐ | ☐ | ☐ |
| Overview v10: Start ใช้ context/KV/device/main-gpu จาก per-model config ที่ Save ใน Models panel (ไม่มี launch preset override) | ☐ | ☐ | ☐ |
| Overview v10: VRAM เกิน → warning แต่ Start ยังได้ | ☐ | ☐ | ☐ |
| Overview v10: Stats popover แสดงค่าจริงจาก `/metrics` | ☐ | ☐ | ☐ |
| Overview v10: Send test request ได้คำตอบจริง | ☐ | ☐ | ☐ |
| Overview v10: Console logs เปลี่ยนตาม instance ที่เลือก | ☐ | ☐ | ☐ |
| Overview v10: ไม่มี instance → การ์ด/สถิติยังแสดง, ค่าขาดเป็น `N/A` | ☐ | ☐ | ☐ |
| Overview v10: หน้าต่างกว้าง < 1000px → sidebar ยังอยู่ | ☐ | ☐ | ☐ |
| Overview v10: CPU/RAM/GPU/VRAM มีเส้นคั่น, CPU name ไม่มี `-Core Processor` | ☐ | ☐ | ☐ |
| Overview v10: Context chip เป็น `8K`/`16K` และมี Port chip หลัง Start | ☐ | ☐ | ☐ |
| Overview v10: Context in use ตรงกับ context ต่อ slot (ไม่คูณจำนวน slot) | ☐ | ☐ | ☐ |
| Overview v10: Generation speed มี grid + ตัวเลขก่อน Start และ reset ตอน Add model | ☐ | ☐ | ☐ |
| Overview v10: Stats popover เปิดชิดขวา, GPU memory bar มนหัวท้าย | ☐ | ☐ | ☐ |
| Overview v10: Stats popover เลื่อนตามเนื้อหาและถูกขอบ scroll ตัด ไม่ถูกดันเข้าจอ | ☑ | ☐ | ☐ |
| Overview v10: VRAM ใน stats strip ใช้ค่า live และตรงกับการ์ด GPU memory | ☑ | ☐ | ☐ |
| Overview v10: กด Stats ซ้ำ, คลิกนอก popover, หรือเปลี่ยน tab แล้ว popover ปิด | ☑ | ☐ | ☐ |
| Overview v10: กด Esc แล้ว Stats popover ปิด | ☑ | ☐ | ☐ |
| Multi-GPU: เลือก GPU + `Runs on` chip + memory bar ต่อ GPU | ☐ | — | — |
| Server ภายนอกไม่ถูกฆ่า | ☑ | ☐ | ☐ |
| ปิดแอประหว่างรัน → ไม่มี orphan | ☑ | ☐ | ☐ |
| เปิดแอปซ้อน → ถูกปฏิเสธ | ☑ | ☐ | ☐ |
| ติดตั้ง release `.zip` | ☑ | — | — |
| ติดตั้ง release `.tar.gz` | — | ☐ | ☐ |
| Uninstall backend ขณะ server รัน (C-02) | ☑ | ☐ | ☐ |
| Uninstall All backends (toast + refresh) | ☑ | ☐ | ☐ |
| Uninstall ตอน `.exe` ถูก process อื่นล็อก → error จริง + path | ☑ | ☐ | ☐ |
| สลับ CUDA/Vulkan/CPU (C-04) | ☑ | ☐ | — |
| Vision/Draft อยู่ใน Models panel (Memory/Speculative) + Overview summary (H-14) | ☑ | ☐ | ☐ |
| Models: sidebar ไม่มี Configuration; Installed/Discover สลับได้, Discover มี Curated + Hugging Face เหมือนเดิม | ☐ | ☐ | ☐ |
| Models panel: เลือกแถว → โหลดค่าที่ Save; แก้ค่า → Unsaved changes และ Save กดได้; Save → All changes saved; Reset คืนค่าเดิมโดยไม่เขียนไฟล์ | ☐ | ☐ | ☐ |
| Models panel: สลับโมเดลขณะ dirty → เตือนและไม่สลับจน Save หรือ Reset | ☐ | ☐ | ☐ |
| Models panel: ไม่มีโมเดล → empty state "Select a model to configure."; Auto-detect from GGUF เปลี่ยนค่าและเข้า dirty state | ☐ | ☐ | ☐ |
| Models: ค้นหาด้วยชื่อ/quant กรองแถวได้; Refresh แล้วยังเลือกโมเดลเดิม (อ้าง path ไม่ใช่ index) | ☐ | ☐ | ☐ |
| Models: ลบโมเดล → dialog ยืนยันระบุชื่อไฟล์ (external = unlink ไม่ลบไฟล์จริง); ยกเลิกแล้วไฟล์ยังอยู่; ลบไม่ได้ → error toast จริง | ☐ | ☐ | ☐ |
| Models panel: โมเดลกำลังรัน/โหลด → สถานะ Running/Loading ตรง Overview + ข้อความ "Changes apply on next start." | ☐ | ☐ | ☐ |
| Models: Profiles card แสดงแถว Default (Name/Port/Context/GPU) ของโมเดลที่เลือกพร้อม header เสมอ; เปลี่ยนโมเดลแล้วแถวเปลี่ยนตาม; ปุ่ม Save as new profile ยัง disabled (named profiles ยังไม่มี persistence) | ☐ | ☐ | ☐ |
| Models (demo v4): ย่อหน้าต่างแคบ — header และชื่อไฟล์ไม่ยุบเป็นตัวอักษรแนวตั้ง (ตารางเลื่อนแนวนอนแทน), การ์ด Models/Profiles ไม่มีกรอบซ้อนสองชั้น | ☐ | ☐ | ☐ |
| Models (รอบแก้ตาราง/tooltip): ตาราง Models คอลัมน์ตรงไม่เบี้ยว แถวชื่อบรรทัดเดียว; Profiles เป็น DataTable เหมือน Models แสดงแถว Default เปลี่ยน Port/Context/GPU ตาม panel; tooltip อธิบายค่าแคบ 260px ตัดบรรทัด; ไอคอน i ไม่แสดงจน hover แถวตั้งค่านั้นแล้วชี้ไอคอนจึงเห็น tooltip; หัวข้อกลุ่ม (Memory/Thinking/Speed) จางกว่าป้ายตั้งค่าและห่างจากกลุ่มก่อนหน้า; Vision: Link file ซ้าย switch ขวาสุด; Extra arguments เป็น textarea 3 บรรทัดเต็มแถว พิมพ์หลายบรรทัดได้และค่าเข้า command preview; Context: slider ห่างช่องตัวเลข 16px | ☐ | ☐ | ☐ |
| Models panel: Context slider กับช่องตัวเลข sync กันทั้งสองทาง; Fit to VRAM ลด Context เมื่อ estimate เกิน VRAM; Vision ใช้ Link file + switch (เปิดแล้วเลือกไฟล์ = มี mmproj, ปิด = ล้างค่า); KV cache type ช่องเดียวเปลี่ยนทั้ง K และ V; โมเดลรันอยู่ + แก้ค่า dirty → ปุ่ม Reload model รีสตาร์ทด้วยค่าใหม่; แถบ Command ท้ายหน้าแสดง args ปัจจุบันและ Copy ได้ | ☐ | ☐ | ☐ |
| Host 0.0.0.0: panel เตือน LAN bind; Start ครั้งแรกขึ้น LAN Binding, กด Start ครั้งที่สองเริ่ม server ได้ | ☐ | ☐ | ☐ |
| หน้าต่าง 960×640: catalog + panel ไม่ทับกัน, Configure/Delete ยังกดได้, panel scroll เอง | ☐ | ☐ | ☐ |
| Models (รอบล่าสุด): hover แถวเต็มแถวไม่ดับข้ามเซลล์; dialog ลบโมเดลอยู่กลางจอ; การ์ด Models ไม่มีปุ่ม Refresh; Status เป็นข้อความ (Running มีจุดเขียว) | ☑ | ☐ | ☐ |
| ดาวน์โหลดโมเดล + resume (H-03) | ☑ | ☐ | ☐ |
| ตัดเน็ตกลางดาวน์โหลด backend → error + `.part` → retry resume (H-03) | ☑ | ☐ | ☐ |
| H-04: ตัดเน็ตกลางดาวน์โหลด release → error ภายใน stall timeout ไม่ค้าง loading และ `.part` อยู่; กด Cancel ระหว่างโหลด → หยุด; เปิดหน้า Releases ตอนเน็ตดับ → error toast ไม่ค้าง loading | ☐ | ☐ | ☐ |
| Import GGUF จาก path ภายนอก | ☐ | ☐ | ☐ |
| ปุ่ม `Open WebUI` (server รัน / ไม่รัน) | ☐ | ☐ | ☐ |
| `Edit in Model` (Overview launcher/detail) → Models panel ของโมเดลที่เลือก | ☐ | ☐ | ☐ |
| Default Effort = `Off` → args มี `--reasoning off` | ☐ | ☐ | ☐ |
| เปลี่ยน app data dir + restart (C-05) | ☑ | ☐ | ☐ |
| ลบ app data dir แล้วเปิดแอป → ใช้ default + toast, dir เดิมไม่ถูกสร้าง (C-05) | ☑ | ☐ | ☐ |
| สแกนโฟลเดอร์โมเดลใหญ่ → UI ไม่ค้าง | ☐ | ☐ | ☐ |

---

## 6. เกณฑ์คุณภาพก่อน merge

```text
[ ] cargo fmt --check ผ่าน (หรือ diff ไม่เพิ่มขึ้น)
[ ] cargo clippy -- -D warnings ผ่าน (หรือ warning ลดลง)
[ ] cargo test ผ่านทั้งหมด
[ ] ไม่มี dead_code warning ใหม่
[ ] issue ที่แก้มี test หรือ manual verification บันทึกไว้
[ ] ไม่เปลี่ยน CLI flag behavior โดยไม่มี test/capability check
```

---

## 7. หมายเหตุสำหรับ AI ที่จะมาทำงานต่อ

1. **ทำ `git init` + commit ก่อนแตะโค้ด** — repo นี้เพิ่ม git แล้ว; commit สถานะก่อนแก้ทุกครั้ง
2. อ่าน [OVERVIEW.md](./OVERVIEW.md) ก่อนเพื่อเข้าใจ data flow
3. เลือกงานจาก P0 ใน [BACKLOG.md](./BACKLOG.md) ก่อนเสมอ
4. ค้นหา symbol ด้วยชื่อฟังก์ชัน ไม่ใช่ line number
5. รัน baseline commands ก่อนและหลังแก้
6. ถ้าแก้ process/filesystem ให้ทดสอบ manual บน Windows จริงด้วย เพราะ unit test จำลอง process ยาก
7. หลีกเลี่ยงการ refactor ใหญ่พร้อมกับการแก้บั๊ก — แยก commit
8. แยกงานกับผู้ใช้ตาม `AGENTS.md` (Division of labor) — agent ทำ click ใน GUI ไม่ได้ และห้ามติ๊ก manual matrix แทนผู้ใช้
