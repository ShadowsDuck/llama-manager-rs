# Llama Manager RS — Backlog

> **แหล่งเดียว (single source of truth)** ของงานที่เหลือทั้งหมด: บั๊ก + ฟีเจอร์ที่ยังไม่ port
> ถ้าเอกสารอื่นขัดกับไฟล์นี้ ให้ถือว่าไฟล์นี้ถูกต้อง
>
> - ใช้ **symbol/function name** ในการค้นหา ไม่ใช้ line number (เลขบรรทัดจะเลื่อน)
> - ฟีเจอร์ที่ยังเป็น ❌/⚠️ อยู่ **ห้ามลบไฟล์ Go ต้นทาง** — ดู [CLEANUP_PLAN.md](./CLEANUP_PLAN.md)

## Legend

**สถานะ**

| สัญลักษณ์ | ความหมาย |
|---|---|
| ✅ | ใช้งานได้ |
| ⚠️ | ทำงานแต่มีบั๊ก/ไม่สมบูรณ์ (ดู ID ที่อ้างในหมายเหตุ) |
| ❌ | ยังไม่ทำ |
| — | ตัดทิ้งโดยเจตนา |
| `TODO` / `DOING` / `DONE` | สถานะงานบั๊ก |

**Priority**
- `P0` = ต้องมีก่อนประกาศว่า port เสร็จ (กระทบความถูกต้อง/ความปลอดภัย/การใช้งานหลัก)
- `P1` = ควรมี (UX / ความครบถ้วน)
- `P2` = nice to have / ทำภายหลังได้

**Effort:** `S` ≈ ครึ่งวัน, `M` ≈ 1–2 วัน, `L` ≈ 3+ วัน (รวม test)

> **ไม่มีตารางสรุปตัวเลข** โดยเจตนา — ตารางด้านล่างคือข้อมูลจริง ไม่ต้อง sync ตัวเลขซ้ำอีกที่

---

## 1. เริ่มตรงไหน (priority queue)

### P0 — ความถูกต้อง/ความปลอดภัยของ process/filesystem

| ลำดับ | ID | งาน | depends | effort |
|---|---|---|---|---|
| 1 | C-01 | ลบ global kill → เก็บ PID + Job Object + single-instance + graceful stop | — | L |
| 2 | C-02 | stop server ก่อน uninstall + propagate error | C-01 | S |
| 3 | C-04 | แก้ `resolve_active_bin_dir()` ให้สลับ backend ได้จริง | — | M |
| 4 | C-05 | persist `app_data_dir` ผ่าน bootstrap dir + migration | — | M |
| 5 | C-03 | รองรับ `.tar.gz` | L-02 | M |
| 6 | H-03 | ตรวจ content-length/checksum ก่อน rename | — | M |
| 7 | H-04 | ตั้ง timeout ทุก HTTP call | — | S |
| 8 | H-01 | capability detection ของ CLI flags | — | M |
| 9 | H-02 | tokenizer สำหรับ `extra_args` | — | S |

**Definition of done ของ P0**
- ไม่มี orphan process หลังปิดแอป
- server ที่รันจากภายนอกไม่ถูกฆ่า
- ติดตั้ง/สลับ backend ได้บน Windows และ Linux
- download ที่ขาดกลางทางต้องไม่ถูกนับว่าสำเร็จ

### P1 — UX และความถูกต้องของ state

| ลำดับ | ID | งาน |
|---|---|---|
| 10 | H-05 | แยก app_logs / server_logs + Clear ทำงานจริง |
| 11 | H-06 | poller generation/cancellation |
| 12 | H-07 | drop subscription เก่าใน releases |
| 13 | H-10 | restore active model หลัง refresh |
| 14 | H-11 | `Option<f32>` สำหรับ sampling |
| 15 | H-12 | config key จาก path + migration |
| 16 | H-09 | ย้าย scan/`dir_size`/GGUF parse ไป background |
| 17 | H-13 | warning/API key เมื่อ bind `0.0.0.0` |
| 18 | M-01..M-15 | แก้ตามตาราง medium (ยกเว้น M-05 ที่ตัดออก, M-03/M-09/M-10 ที่เป็น P2) |
| 19 | FP-LoRA-UI | LoRA UI (เพิ่ม/ลบ adapter + scale) |
| 20 | FP-Diagnostics | Diagnostics ครบ + `RepairBackend` |
| 21 | FP-Uninstall-All | Uninstall all backends (verify แล้ว บน Windows) + repair variant |
| 22 | FP-Import | hardlink/symlink import + drag-and-drop |
| 23 | FP-ActivateVersion | `ActivateVersion` ให้ชัดเจน |

**Definition of done ของ P1**
- restart หลายครั้งไม่มี poller ซ้ำ
- UI ไม่ค้างเมื่อสแกนโฟลเดอร์ใหญ่
- ไม่มี dead state (`status_message` ถูกใช้หรือถูกลบ)

### P2 — คุณภาพและความสะอาด

| ลำดับ | ID | งาน |
|---|---|---|
| 24 | L-01 | atomic writes |
| 25 | L-02 | zip/tar safety + size limit (ทำคู่กับ C-03) |
| 26 | L-03..L-15 | เก็บงานเล็ก (ยกเว้น L-04/05/06 ที่รวมใน C-01, L-07 ที่ย้ายไป H-13) |
| 27 | M-03, M-09, M-10 | งาน medium ที่เหลือ |
| 28 | FP-LoRA-Hotswap | Runtime LoRA hot-swap |
| 29 | FP-SaveSnippet | Save snippet dialog |
| 30 | FP-TrimWS | `trimProcessWorkingSet` |
| 31 | FP-ROCm | ROCm variant |

> งาน cleanup ไฟล์ legacy ไม่ได้อยู่ใน backlog นี้ — เป็นขั้นตอนแยกใน [CLEANUP_PLAN.md](./CLEANUP_PLAN.md)

---

## 2. บั๊ก (bugs)

> บั๊กคือฟีเจอร์ที่ **port แล้วแต่ยังไม่ถูกต้อง** ต่างจากฟีเจอร์ที่ยังไม่ port (ข้อ 3)
> ID `C/H/M/L` คงไว้เหมือนเดิมเพื่อให้ commit message และการอ้างอิงเดิมยังใช้ได้

### 2.1 ตารางสรุป C/H

| ID | Severity | สถานะ | Priority | depends | effort | Acceptance (ย่อ) |
|---|---|---|---|---|---|---|
| C-01 | Critical | DONE | P0 | — | L | server ภายนอกไม่ถูกฆ่า; ปิดแอปไม่มี orphan; เปิดแอปซ้อนถูกปฏิเสธ |
| C-02 | Critical | DONE | P0 | C-01 | S | uninstall ขณะรัน → stop ก่อน; ลบไม่ได้ต้องแสดง error จริง |
| C-03 | Critical | DOING | P0 | L-02 | M | ติดตั้ง `.tar.gz` ได้; `.zip` ยังได้ |
| C-04 | Critical | DONE | P0 | — | M | เลือก Vulkan/CPU แล้วใช้ binary จริง |
| C-05 | Critical | DONE | P0 | — | M | เปลี่ยน data dir แล้วยังอยู่หลัง restart |
| H-01 | High | TODO | P0 | — | M | start ได้กับ ≥2 version; flag ไม่รองรับถูก skip + warning |
| H-02 | High | TODO | P0 | — | S | `extra_args` ที่มี quote แตกถูกต้อง |
| H-03 | High | DONE | P0 | — | M | ตัดเน็ต → error + `.part`; ไฟล์ครบเท่านั้นที่ rename |
| H-04 | High | TODO | P0 | — | S | เน็ตหลุด → error ภายใน timeout ไม่ค้างตลอดไป |
| H-05 | High | TODO | P1 | — | S | Clear log ว่างจริง; app log ไม่หาย |
| H-06 | High | TODO | P1 | — | S | restart 5 ครั้ง → poller active 1 ตัว |
| H-07 | High | TODO | P1 | — | S | refresh 10 ครั้ง → subscription คงที่ |
| H-09 | High | TODO | P1 | — | M | สแกน 10k ไฟล์ → UI ยังตอบสนอง |
| H-10 | High | TODO | P1 | — | S | import โมเดลใหม่ → โมเดลที่เลือกยังอยู่ |
| H-11 | High | TODO | P1 | — | S | ตั้ง temp 0 → greedy จริง |
| H-12 | High | TODO | P1 | — | M | ชื่อซ้ำคนละ dir → config แยก + migrate ของเก่า |
| H-13 | High | DOING | P1 | — | S | `0.0.0.0` → warning + ยืนยันก่อน Start (กด Start ซ้ำ) ทำแล้วใน Phase 2B, pending user verify; API key ยังไม่ทำ |
| H-14 | High | DONE | P1 | — | S | ไฟล์ mmproj เลือกเป็น main model ไม่ได้; ลิงก์ผ่าน Vision Projector เท่านั้น |

> **ID ที่ถูกตัดออก (ไม่นำกลับมาใช้):** `H-08`, `M-05`, `M-16`, `M-17`
> เพราะหน้า Playground และ backend chat ถูกลบตาม CR-03

### 2.2 รายละเอียด C/H

#### C-01 — `kill_zombie_servers()` ฆ่า process ทั้งเครื่อง

**อาการ**
เมื่อ start server ระบบจะสั่ง kill `llama-server.exe` ทุกตัวในเครื่อง ไม่ใช่แค่ตัวที่แอปสร้าง

**ตำแหน่ง**
- `src/backend/cmd_exec.rs` — `kill_zombie_servers()`
- ถูกเรียกจาก `src/backend/server_mgr.rs` ใน `ServerRuntime::start()` (ก่อน spawn)

**สาเหตุ**
ใช้คำสั่งระดับระบบ:
- Windows: `taskkill /F /IM llama-server.exe`
- Unix: `pkill -f llama-server`

**ผลกระทบ**
- ฆ่า server ที่ผู้ใช้รันเองจาก terminal
- ฆ่า instance ของแอปอื่น/แอปเดียวกันที่เปิดซ้อน
- ข้อมูล/งานที่กำลังประมวลผลหาย

**แนวทางแก้**
1. ลบการ kill แบบ global ออก
2. เก็บ `Child`/PID ที่แอป spawn เองไว้ใน `ServerRuntime`
3. ถ้าต้องการกัน port ซ้ำ ให้ตรวจ PID ที่ bind port (เช่น `netstat -ano` แล้ว map PID → process name) และ kill เฉพาะเมื่อเป็น child ของเรา
4. Windows: ผูก child เข้า **Job Object** (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`) เพื่อให้ process ตายตามแอป
5. เพิ่ม single-instance lock (mutex/named pipe/file lock) กันเปิดแอปซ้อน
6. ทำ graceful stop ก่อน `child.kill()` (ส่ง signal/ปิด stdin) แล้วค่อย force kill หลัง timeout

> งานนี้ครอบคลุม **L-04** (single-instance), **L-05** (graceful stop), **L-06** (Drop guarantee)
> ด้วย — ไม่ต้องแยกทำซ้ำ ให้ถือเป็น sub-task ของ C-01

**Acceptance criteria**
- เปิด llama-server จาก terminal เอง แล้วกด Start ในแอป → server ภายนอกต้องไม่ตาย
- ปิดแอประหว่าง server รัน → ไม่มี orphan `llama-server` ค้าง (Job Object ทำงาน)
- เปิดแอปซ้อน → instance ที่สองถูกปฏิเสธหรือ focus ตัวเดิม

> **สถานะ 2026-12-03 — DONE:** เก็บ `Child`/PID, per-child Job Object (`KILL_ON_JOB_CLOSE`),
> bind-first port guard (ไม่ฆ่า process ภายนอก และรายงาน PID/ชื่อผ่าน `GetExtendedTcpTable`),
> single-instance lock, Unix graceful stop (SIGTERM → SIGKILL)
> **Manual verified บน Windows:** server ภายนอกไม่ถูกฆ่า, port conflict แสดง PID จริง,
> ปิดแอป 3 รูปแบบ (ปิดหน้าต่าง / Task Manager / ระหว่าง start) ไม่มี orphan,
> เปิดแอปซ้อนถูกปฏิเสธ, restart 5 ครั้งเหลือ child เดียว · Linux/macOS ยังไม่ทดสอบ

---

#### C-02 — Uninstall/ลบ backend ก่อน stop server

**อาการ**
กด Uninstall version ขณะ server รันอยู่ → ไฟล์ `.exe` ถูกล็อกบน Windows → ลบไม่สำเร็จ แต่ UI แจ้งสำเร็จ

**ตำแหน่ง**
- `src/ui/releases.rs` — ปุ่ม uninstall
- `src/backend/release_mgr.rs` — `uninstall_version()`
- `src/backend_actions.rs` — flow ที่เรียก uninstall

**สาเหตุ**
ไม่มีการเรียก `stop_server()` และไม่ตรวจว่า version ที่จะลบเป็นตัวที่กำลังรัน

**แนวทางแก้**
1. ก่อน uninstall: ถ้า `server_running` และ binary dir ตรงกับ version ที่จะลบ → stop ก่อน
2. ตรวจผลลัพธ์ `remove_dir_all` — ถ้า error ให้ toast error ไม่ใช่ success
3. กันลบ version ที่เป็น `active_version` โดยไม่ยืนยัน

**Acceptance criteria**
- Uninstall ขณะรัน → server ถูก stop ก่อน แล้วลบสำเร็จ
- ถ้าลบไม่สำเร็จ → แสดง error จริง พร้อม path ที่ค้าง

> **สถานะ 2026-12-03 — DONE:** manual verified บน Windows แล้ว
> - `ServerRuntime::running_bin_dir()` เก็บ bin dir ของ child ที่รันอยู่ (ไม่พึ่ง `active_version` ที่อาจถูก clear ไปแล้ว)
> - `uninstall_backend_version()` / `uninstall_all_backends()` ใน `backend_actions.rs`: stop ก่อนถ้า version ที่ลบคือตัวที่รัน, ตรวจ `Result` แล้ว toast error พร้อม path
> - `Uninstall All` สลับลำดับเป็น stop → ลบ → สรุปผล
> - ลบ `let _ = uninstall_version(...)` ทั้ง 3 จุดใน `ui/releases.rs`
> - Reproduced ก่อนแก้ (Windows): กดถังขยะขณะรัน → ไม่มี toast, server ยังรัน, `activeVersion` ถูก clear; `Uninstall All` → toast แค่ "Server Stopped" และ backend ไม่ถูก ลบ
>
> **Manual verified บน Windows (2026-12-03, user กดเอง):** uninstall ขณะ server รัน → server หยุดเอง,
> toast `Backend Removed` ขึ้น, แถวใน "Installed llama.cpp Versions" หายไป (backend dir ถูกลบจริง)
> · `Uninstall All` verify แล้ว บน Windows (2026-12-03, user กดเอง): toast ขึ้นหลังลบ · Linux/macOS ยังไม่ทดสอบ
> · **error path verify แล้ว (Windows, 2026-12-03):** ถือ read handle จาก process อื่นบน `llama-server.exe`
> → toast `Uninstall Failed` + `The process cannot access the file … (os error 32) — could not remove <path>`,
> แถวยังอยู่ใน list · ปลด lock แล้วกดซ้ำ → `Backend Removed` + ลบสำเร็จ (backend dir หายจริง)
> → เหลือเฉพาะ Linux/macOS ที่ยังไม่ทดสอบ

---

#### C-03 — ติดตั้ง release รองรับแค่ `.zip`

**อาการ**
บน Linux/macOS release asset มักเป็น `.tar.gz` → ดาวน์โหลดแล้วแตกไม่ได้/ติดตั้งไม่สำเร็จ

**ตำแหน่ง**
- `src/backend/release_mgr.rs` — `download_and_install_release()`, `extract_archive()`, `extract_zip()`, `extract_tar()`

**สาเหตุ**
implementation แตกไฟล์เฉพาะ zip

**แนวทางแก้**
1. เพิ่ม `tar` + `flate2` (gzip) แล้วเลือก extractor ตามนามสกุล
2. เก็บ logic extract เป็น trait/function เดียว: `extract_archive(path, dest)`
3. คงข้อกำหนดความปลอดภัย: ห้าม path traversal, จำกัดขนาด

**Acceptance criteria**
- ติดตั้ง release `.tar.gz` บน Linux ได้
- ยังติดตั้ง `.zip` บน Windows ได้เหมือนเดิม

> **สถานะ 2026-12-09 — DOING (code complete, pending user verify):** `extract_archive()` เลือก
> `.zip` / `.tar` / `.tar.gz` / `.tgz` ตามนามสกุล; ใช้ `flate2` (MultiGzDecoder) และ tar reader ภายใน
> (ไม่เพิ่ม crate `tar` เพราะ offline cache ไม่มี) รองรับ PAX `path=`/`linkpath=`, GNU long name/long link,
> symlink (เทียบโฟลเดอร์ที่เก็บไฟล์) และ hardlink (เทียบ root ของ archive);
> เก็บโครงสร้าง dir แล้ว hoist wrapper dir / dir ที่มี `llama-server` ขึ้นไปที่ root ของ backend;
> คงสิทธิ์ execute บน Unix; cudart asset ใช้ extractor เดียวกัน · unit test 9 ตัวผ่าน
> (`extracts_tar_gz_and_hoists_wrapper_dir`, `extracts_zip_with_flat_layout`,
> `rejects_parent_dir_paths_in_tar_and_zip`, `rejects_tar_entry_over_the_size_limit`,
> `materializes_symlinks_inside_dest_only`, `reads_pax_and_gnu_long_paths`,
> `extracts_plain_tar_and_resolves_hardlinks_from_root`, `reads_pax_linkpath_for_symlinks`,
> `supported_archive_names`)
> · ปรับให้เข้ากับ `zip 9` (`entry.name()` คืน `Result`) พร้อมกับงานชุดนี้
> · ตรวจ agent-side: แตก `.tar.gz` ที่สร้างด้วย `tar.exe` ของ Windows และ `.zip` จาก `Compress-Archive`
> ผ่าน test ชั่วคราวแล้ว (ลบ test ออกแล้ว, รวม 39 tests ผ่าน)
> · **Manual verified บน Windows (2026-12-09, reported by user):** ติดตั้ง backend `.zip` (CPU)
> → toast สำเร็จ และกด Start ได้; agent ตรวจ filesystem: `backends\b13097-cpu\llama-server.exe`
> มีจริง (52 ไฟล์, 64.3 MB)
> · **ยังเหลือ:** ติดตั้ง `.tar.gz` บน Linux → C-03 ยังเป็น DOING จนกว่าจะตรวจ Linux

---

#### C-04 — สลับ backend (CUDA/Vulkan/CPU) ไม่มีผลจริง

**อาการ**
กด "Use Backend" ใน Settings แล้วยังรันตัวเดิม

**ตำแหน่ง**
- `src/backend/release_mgr.rs` — `resolve_active_bin_dir()`
- `src/ui/settings.rs` — ปุ่ม Use Backend
- `src/backend_actions.rs` — ตัวเขียน `active_backend`

**สาเหตุ**
`resolve_active_bin_dir()` เช็ค `active_version` ก่อน `active_backend` → ถ้ามี active version อยู่ ค่า backend ที่เพิ่งเลือกจะถูก ignore

**แนวทางแก้**
1. กำหนด source of truth เดียว: แนะนำให้ `active_backend` เป็นตัวชี้ (เช่น `"cuda-12.4"`, `"vulkan"`, `"cpu"`) แล้ว resolve path จาก variant ที่เลือก
2. หรือถ้าใช้ `active_version` เป็นหลัก → ปุ่ม Use Backend ต้องเขียน `active_version` ให้ตรงกับ variant นั้นด้วย
3. เขียน test ครอบ priority ของ resolver

**Acceptance criteria**
- เลือก Vulkan → start server ใช้ binary ของ Vulkan จริง (ตรวจ log/version)
- สลับไป CPU → ใช้ binary CPU จริง

> **สถานะ 2026-12-04 — DONE (Windows):** `resolve_active_bin_dir()` ให้ `active_backend`
> ชนะ `active_version` ที่ค้าง และ fallback ไป backend variant ใหม่สุดที่ติดตั้ง; ปุ่ม Use Backend
> ใน Settings เรียก `activate_backend_variant()` เขียนทั้ง `active_version` (id ใหม่สุดของ variant)
> และ `active_backend` ลง settings แล้ว refresh; unit test
> `backend_selection_overrides_stale_active_version` ผ่าน
> **Manual verified บน Windows (2026-12-04, user กดเอง):** Use Backend → Vulkan → Start
> → process ชี้ `backends\b12974-vulkan\llama-server.exe`; สลับไป CPU → Start
> → process ชี้ `backends\b12974-cpu\llama-server.exe`; ปิด/เปิดแอปใหม่ `settings.json`
> ยังเป็น `activeBackend: cpu`, `activeVersion: b12974-cpu` · Linux/macOS ยังไม่ทดสอบ

---

#### C-05 — `app_data_dir` ไม่ persist ข้ามการเปิดแอป

**อาการ**
เปลี่ยน App Data Directory ใน Settings แล้วบันทึก → เปิดแอปใหม่กลับไปใช้ default

**ตำแหน่ง**
- `src/backend/settings.rs` — `get_bootstrap_dir()`, `resolve_data_dir()`, `load_settings()`, `save_settings()`
- `src/backend_actions.rs` — flow บันทึก app data dir
- `src/main.rs` — startup + single-instance lock

**สาเหตุ**
ตอน startup เรียก `get_app_data_dir()` (default) ก่อนอ่าน settings → ค่าที่บันทึกไว้ในโฟลเดอร์ใหม่ไม่ถูกอ่าน
นอกจากนี้ `load_settings()` เขียนทับ `app_data_dir` ด้วย bootstrap dir และ `save_settings()` เขียน `settings.json`
ลง data dir ใหม่ → pointer หายทุกครั้ง

**แนวทางแก้**
1. แยก "bootstrap dir" (ที่อยู่ของ settings.json) ออกจาก "data dir" ที่ผู้ใช้เลือก
2. เก็บ pointer ไปยัง data dir ในตำแหน่ง bootstrap ที่คงที่ (เช่น OS config dir)
3. หรือย้าย settings.json ไป bootstrap dir เสมอ และเก็บ `app_data_dir` เป็น field
4. ถ้าเปลี่ยน dir ต้องมี flow migrate/copy ข้อมูลเดิม หรืออย่างน้อยยืนยันกับผู้ใช้

**Acceptance criteria**
- เปลี่ยน data dir → ปิด/เปิดแอป → ยังใช้ dir ใหม่
- ข้อมูลเดิม (models/configs) ยังเข้าถึงได้หรือมีคำเตือนชัดเจน

> **สถานะ 2026-12-08 — DONE (Windows, verified):** แยก `get_bootstrap_dir()` (ที่อยู่ `settings.json`,
> คงที่: `.portable` / OS config dir) ออกจาก data dir; `resolve_data_dir()` ใช้ `settings.appDataDir`
> และยอมรับเฉพาะ path ที่มีอยู่จริง (ไม่สร้าง path ที่หาย); `save_settings()` เขียน `settings.json`
> ที่ bootstrap เท่านั้น; startup + single-instance lock ใช้ bootstrap dir; เปลี่ยน dir จาก Settings
> แสดง warning ว่าไม่ migrate ข้อมูลเดิม · unit test 3 ตัวผ่าน:
> `app_data_dir_survives_reload`, `missing_data_dir_falls_back_without_recreating`, `empty_app_data_dir_uses_bootstrap`
> · path ที่บันทึกไว้หายไป (ลบโฟลเดอร์/ไดรฟ์ยังไม่ mount) → fallback ไป bootstrap **โดยไม่สร้างโฟลเดอร์เดิมขึ้นมาใหม่**,
> เก็บ pointer เดิมไว้ให้รอบถัดไปลองอีกครั้ง, และมี toast + log เตือน (`Data Dir Not Found`)
> · **Manual verified บน Windows (2026-12-08, reported by user):** เปลี่ยน dir → ปิด/เปิดแอป → ยังใช้ dir ใหม่;
> ลบ dir แล้วเปิดแอป → ใช้ default + toast, dir เดิมไม่ถูกสร้างกลับ · ตรวจ filesystem โดย agent:
> `%APPDATA%\llama-manager\settings.json` เก็บ pointer เดิม (`appDataDir`) และมี `backends/`, `configs/`,
> `model_configs/`, `models/` อยู่ที่ bootstrap; path ที่ถูกลบยังไม่ถูกสร้าง · Linux/macOS ยังไม่ทดสอบ
> · **ข้อจำกัด:** ผู้ใช้ที่เคยตั้ง custom dir ด้วย build เก่า (ก่อน fix) ไม่มี pointer ใน bootstrap
> → ต้องเลือก dir ใหม่หนึ่งครั้งหลังอัปเดต; ไม่มี auto-migration ของ `backends/`/`configs/`

---

#### H-01 — CLI flags อาจไม่ตรงกับ llama.cpp รุ่นที่ติดตั้ง

**ตำแหน่ง**
- `src/backend/server_mgr.rs` — `build_server_args()`

**รายละเอียด**
flag ที่มีความเสี่ยง: `--reasoning`, `--reasoning-effort`, `--spec-type`, `--spec-draft-ngl`, `--spec-draft-n-max`, `--models-path` (ใช้ร่วมกับ `-m`), `--device none`, `-fa auto`

**แนวทางแก้**
1. ตรวจ `llama-server --help` ของ version จริง แล้ว map flag ตาม version
2. ทำ capability detection: parse help output เก็บ set ของ flag ที่รองรับ
3. ถ้า flag ไม่รองรับ → ข้าม + log warning (ไม่ทำให้ start ล้ม)

**Acceptance criteria**
- Start สำเร็จกับ backend อย่างน้อย 2 version ต่างกัน
- flag ที่ไม่รองรับถูก skip พร้อม warning ใน log

> **หมายเหตุจาก CR-04:** `--reasoning [on|off|auto]` ถูกตรวจกับ backend จริงแล้วว่าใช้ได้
> แต่ยังไม่มี capability check — version เก่ามากที่ไม่มี flag นี้อาจ start ไม่ขึ้น

---

#### H-02 — `extra_args` ไม่รองรับ quote

**ตำแหน่ง**
- `src/backend/server_mgr.rs` — `build_server_args()` (ใช้ `split_whitespace()`)

**อาการ**
`--alias "my model"` ถูกแตกเป็น 2 argument → server error

**แนวทางแก้**
1. ใช้ shell-words parser (เช่น crate `shell-words`) หรือเขียน tokenizer รองรับ `"` และ `'`
2. ห้ามใช้ shell จริง (คงความปลอดภัยเดิม)

**Acceptance criteria**
- `--alias "my model" --temp 0.7` → ได้ 4 argument ถูกต้อง: `--alias`, `my model`, `--temp`, `0.7`

---

#### H-03 — ดาวน์โหลดไม่ตรวจความสมบูรณ์

**ตำแหน่ง**
- `src/backend/models_mgr.rs` — `download_model_with_progress()`
- `src/backend/release_mgr.rs` — `download_and_install_release()`

**อาการ**
connection ขาดกลางทาง → ไฟล์ `.gguf`/zip ไม่ครบ แต่แจ้ง success

**แนวทางแก้**
1. อ่าน `Content-Length` (และ `Content-Range` ตอน resume) แล้วเทียบขนาดจริงก่อน rename
2. ถ้ามี checksum (HF ให้ `ETag`/`X-Linked-Size`, GitHub มี digest) → ตรวจ SHA256
3. ตรวจ HTTP status: ต้องเป็น 200/206 เท่านั้น
4. ถ้าไม่ครบ → เก็บ `.part` ไว้ resume และแจ้ง error

**Acceptance criteria**
- ตัดเน็ตกลางดาวน์โหลด → ได้ error + `.part` ยังอยู่ → resume ต่อได้
- ไฟล์สมบูรณ์เท่านั้นที่ถูก rename เป็น `.gguf`

> **สถานะ 2026-12-09 — DONE (Windows, reported by user):**
> เพิ่ม `src/backend/download.rs` เป็น helper เดียวที่ใช้ทั้งโมเดล, release asset และ cudart:
> ดาวน์โหลดลง `.part` เสมอ, resume ด้วย `Range` + ตรวจ `Content-Range` ว่า start ตรงกับขนาด `.part`,
> ถ้า server ตอบ 200 (ไม่รองรับ Range) จะเริ่มใหม่ทั้งไฟล์, รับเฉพาะ HTTP 200/206,
> และเทียบขนาดจริงกับ `Content-Length`/`Content-Range`/ขนาดจาก API ก่อนให้ caller rename
> · ไม่ครบ → คืน error และ **เก็บ `.part`** ไว้ resume; cancel ของ release ยังลบโฟลเดอร์ติดตั้งทิ้งเหมือนเดิม
> · `models_mgr::download_model_with_progress` และ `release_mgr::download_and_install_release` รวมถึง
> cudart asset เรียก helper นี้แทนโค้ดเดิม
> · unit test 11 ตัวผ่าน (mock HTTP server ด้วย `TcpListener`, ไม่เพิ่ม crate):
> `completes_when_body_matches_content_length`, `truncated_body_keeps_part_and_errors`,
> `resumes_from_existing_part_with_206`, `restarts_when_server_ignores_range`,
> `rejects_resume_at_the_wrong_offset`, `uses_expected_total_when_headers_omit_size`,
> `rejects_short_body_against_expected_total`, `rejects_unexpected_http_status`,
> `treats_complete_part_as_done_on_416`, `rejects_416_when_part_is_not_complete`,
> `parses_content_range_forms`
> · **Manual verified บน Windows (2026-12-09, reported by user):** ตัดเน็ตกลางดาวน์โหลดโมเดล
> `DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf` → toast error
> `Download interrupted: An existing connection was forcibly closed by the remote host. (os error 10054)`
> และมีไฟล์ `DeepSeek-R1-Distill-Qwen-7B-Q4_K_M.gguf.part` ใน models dir; เปิดเน็ตแล้วโหลดซ้ำ
> → resume ต่อจากเดิม ได้ `.gguf` ครบและใช้งานได้ · backend (release asset) พฤติกรรมเดียวกัน (reported by user)
> · หมายเหตุ: ถ้า server ไม่ส่ง `Content-Length`/`Content-Range` และ API ไม่มีขนาด จะตรวจขนาดไม่ได้
> (กันได้เฉพาะกรณี chunked ที่ ureq รายงาน premature EOF) · Linux/macOS ยังไม่ทดสอบ

---

#### H-04 — HTTP request ไม่มี timeout

**ตำแหน่ง**
ทุกจุดที่เรียก `ureq`:
- `models_mgr::fetch_hf_repo_ggufs`, `download_model_with_progress`
- `release_mgr::fetch_github_releases`, `download_and_install_release`
- `server_mgr::run_troubleshoot_checks`

**ผลกระทบ**
task ค้าง indefinite, UI ค้างสถานะ loading, cancel ไม่ทำงาน

**แนวทางแก้**
1. ตั้ง `timeout_connect` + `timeout_read` (เช่น 10s / 60s; download ใช้ read timeout ยาวขึ้น)
2. surface error กลับ UI ทุกครั้ง
3. download ที่ยาว ต้องยัง cancel ได้ระหว่างรอ

**Acceptance criteria**
- เน็ตหลุด → error ภายในเวลาที่กำหนด ไม่ค้างตลอดไป

---

#### H-05 — Log ของแอปหายเมื่อ sync runtime

**ตำแหน่ง**
- `src/backend_actions.rs` — `sync_runtime_state()`
- `src/ui/logs.rs` — ปุ่ม Clear

**อาการ**
`sync_runtime_state()` แทนที่ `console_logs` ด้วย runtime logs ทั้งก้อน → log ของแอปหาย และ Clear ถูก refill ทันที

**แนวทางแก้**
1. แยก buffer: `app_logs` (ของแอป) กับ `server_logs` (ของ process)
2. แสดงรวมแบบ chronological หรือแยก tab
3. Clear ต้อง clear buffer ต้นทาง ไม่ใช่แค่ UI

**Acceptance criteria**
- Clear log → ว่างจริงจนมี log ใหม่
- log ของแอปไม่หายเมื่อ server มี output

---

#### H-06 — Poller ซ้ำหลัง restart + re-render ถี่

**ตำแหน่ง**
- `src/backend_actions.rs` — `spawn_log_poller()`, `restart_server()`

**อาการ**
restart หลายครั้ง → poller เก่ายังทำงาน → หลาย poller สะสม, `cx.notify()` ทุก 300ms

**แนวทางแก้**
1. เก็บ `poller_generation: u64` หรือ `CancellationToken`
2. poller เก่าต้องหยุดเมื่อ generation เปลี่ยน
3. ใช้ dirty flag/version counter แทน notify ทุก tick

**Acceptance criteria**
- restart 5 ครั้ง → มี poller active 1 ตัว
- ไม่มี notify เมื่อ log ไม่เปลี่ยน

---

#### H-07 — Subscription leak ใน Releases

**ตำแหน่ง**
- `src/backend_actions.rs` — `fetch_releases_async()` (สร้าง `SelectState` ต่อแถว)
- `src/models.rs` — `ReleaseEntry` เก็บ `Entity<SelectState<...>>` และ `_subscriptions`

**อาการ**
refresh releases หลายครั้ง → subscription เก่าไม่ถูก drop → memory โต + `row_idx` ชี้ผิดแถว

**แนวทางแก้**
1. เก็บ subscription ต่อ entry แล้ว drop เมื่อ entry ถูกแทนที่
2. หรือใช้ subscription ระดับ list ตัวเดียว + map ด้วย id
3. หลีกเลี่ยงการเก็บ `Entity<SelectState>` ใน data model — เก็บเฉพาะค่าที่เลือก

**Acceptance criteria**
- refresh 10 ครั้ง → จำนวน subscription คงที่
- เลือก variant ในแถวที่ N → ตรงกับแถวนั้นเสมอ

---

#### H-09 — งาน I/O หนักทำบน UI thread

**ตำแหน่ง**
- `src/backend_actions.rs` — `refresh_models_from_disk()`, `dir_size()`, parse GGUF

**อาการ**
โฟลเดอร์ใหญ่/ไดรฟ์ช้า → หน้าต่างค้าง

**แนวทางแก้**
1. ย้าย scan/`dir_size`/parse ไป `background_executor`
2. ส่งผลกลับผ่าน `this.update(cx, ...)`
3. แสดง loading state ระหว่างรอ

**Acceptance criteria**
- สแกนโฟลเดอร์ 10k ไฟล์ → UI ยังตอบสนอง

---

#### H-10 — Active model หลุดหลัง refresh

**ตำแหน่ง**
- `src/backend_actions.rs` — `refresh_models_from_disk()`, `sync_select_models()`

**อาการ**
ดาวน์โหลด/import เสร็จ → โมเดลที่ผู้ใช้เลือกถูก reset เป็น default/first

**แนวทางแก้**
1. เก็บ path ที่เลือกไว้ก่อน refresh แล้วพยายาม restore
2. ถ้าไม่มีแล้ว → fallback ตาม `app_settings.default_model` → first
3. `default_model_select` ต้องสะท้อน `app_settings.default_model` จริง

**Acceptance criteria**
- import โมเดลใหม่ → โมเดลที่เลือกอยู่ยังถูกเลือก
- ตั้ง default model → เปิดแอปใหม่เลือกตัวนั้น

---

#### H-11 — ค่า 0 ใน sampling ถูก omit

**ตำแหน่ง**
- `src/backend/server_mgr.rs` — `build_server_args()`

**อาการ**
ตั้ง `temperature = 0` (greedy) ไม่มีผล เพราะโค้ด omit ค่า 0 → server ใช้ default

**แนวทางแก้**
1. ใช้ `Option<f32>` สำหรับค่าที่ "ไม่ตั้ง" vs "ตั้งเป็น 0"
2. หรือส่งค่าที่ผู้ใช้ตั้งเสมอเมื่อ field ถูก enable

**Acceptance criteria**
- ตั้ง temp 0 → request ใช้ greedy จริง

---

#### H-12 — Config ผูกด้วยชื่อไฟล์อย่างเดียว

**ตำแหน่ง**
- `src/backend/server_mgr.rs` — `model_config_path()`

**อาการ**
โมเดลชื่อเดียวกันคนละโฟลเดอร์ใช้ config ร่วมกัน

**แนวทางแก้**
1. ใช้ hash ของ absolute path เป็น key หรือ sanitize path เป็นชื่อไฟล์
2. เก็บ mapping path → config id ใน registry
3. **ต้องมี migration:** ตอนโหลด config ให้ fallback ไปอ่านชื่อไฟล์แบบเก่า (`<basename>.json`) ก่อน
   ถ้าเจอให้ย้าย/บันทึกเป็น key ใหม่แล้วลบไฟล์เก่า (หรือเก็บ alias ไว้)
   ไม่งั้น config เดิมของผู้ใช้จะ "หาย" หลังอัปเดต

**Acceptance criteria**
- 2 โมเดลชื่อ `model.gguf` คนละ dir → config แยกกัน
- ผู้ใช้ที่มี `configs/model.gguf.json` เดิม → เปิดแอปแล้ว config ยังถูกโหลดและย้ายเป็น key ใหม่อัตโนมัติ

---

#### H-13 — bind `0.0.0.0` เปิด API ออก LAN โดยไม่มีคำเตือน/API key

**ตำแหน่ง**
- `src/backend/server_mgr.rs` — `build_server_args()` (`--host`)
- `src/ui/models.rs` — ช่อง host ใน Model settings panel; `backend_actions::start_instance` — จุดยืนยัน

**อาการ**
ผู้ใช้ตั้ง host เป็น `0.0.0.0` แล้ว API เปิดให้ทุกเครื่องใน LAN เข้าถึงได้ โดยไม่มีคำเตือนและไม่มี API key

**ผลกระทบ**
- เครื่องอื่นในเครือข่ายเรียก `/v1/chat/completions` ได้
- อาจถูกใช้เป็น proxy ฟรี หรือดึงข้อมูลโมเดล

**แนวทางแก้**
1. แสดง warning ชัดเจนเมื่อ host ไม่ใช่ `127.0.0.1`/`localhost`
2. รองรับ `--api-key` และสุ่มค่าให้อัตโนมัติเมื่อ bind `0.0.0.0`
3. แสดงสถานะ "เปิดให้ LAN" ใน topbar

**Acceptance criteria**
- ตั้ง `0.0.0.0` → มี warning + ต้องยืนยันก่อน start
- ถ้าเปิด API key → request ที่ไม่มี key ถูกปฏิเสธ

> **สถานะ 2026-12-10 — DOING (code complete, pending user verify):** panel เตือนเมื่อ host เป็น LAN bind
> (`server_mgr::is_lan_bind_host`) และ `start_instance` ต้องกด Start ครั้งที่สองเพื่อยืนยัน;
> เหลือ API key (`--api-key`) และสถานะ "เปิดให้ LAN" ใน topbar

> ย้ายมาจาก L-07 เดิม เพราะเป็นความเสี่ยงด้านความปลอดภัย ไม่ใช่เรื่องความสะอาด

---

#### H-14 — ไฟล์ mmproj ถูกเลือกเป็น main model ได้

**อาการ**
เลือก `*.mmproj*.gguf` เป็นโมเดลหลักแล้ว Start → server ออกทันที:
`CLIP cannot be used as main model, use it with --mmproj instead`

**ตำแหน่ง**
- `src/backend/models_mgr.rs` — `list_local_models()`, `walk_models_dir()`
- `src/backend_actions.rs` — `start_server()`
- `src/ui/overview.rs` / `src/ui/config.rs` — ตำแหน่ง input ของ linked assets

**สาเหตุ**
model list ไม่กรองไฟล์ projector ออก จึงเลือกเป็น `-m` ได้

**แนวทางแก้**
1. กรอง `mmproj` (case-insensitive) ออกจาก model list ทั้ง scan และ registered external
2. คง `gguf_parser` ที่สแกนโฟลเดอร์ข้างโมเดลไว้ เพื่อ auto-detect projector
3. Guard ใน `start_server()`: ถ้า path เป็น projector → toast error ไม่ spawn
4. ย้าย Vision Projector / Draft Model / LoRA Adapters ไปหน้า Configuration
   (per-model launch args ที่ต้อง Save) — Overview เหลือ summary + `Edit in Configuration`
5. อย่าเรียก "Drafter (MTP)" — field นี้คือ draft model (`-md`); MTP เป็น `--spec-type` แยก

**Acceptance criteria**
- model list ไม่มีไฟล์ mmproj
- เลือกโมเดลปกติ + Vision ที่ auto-detect → start สำเร็จและ args มี `--mmproj`
- ล้าง Vision แล้ว Save → เลือกโมเดลเดิมใหม่ยังว่าง
- start ด้วย path ที่เป็น mmproj (เช่น จาก config เก่า) → toast error ไม่ spawn

> **สถานะ 2026-12-04 — DONE (Windows, reported by user):** กรอง mmproj ใน `list_local_models()` +
> `start_server()` guard; ย้าย Vision/Draft/LoRA ไป Config section "LINKED ASSETS" พร้อมปุ่ม Clear
> และ hint เรื่อง Save; Overview เหลือ summary + `Edit in Configuration`; unit test
> `projector_files_are_not_listed_as_models` ผ่าน
> **Manual verified (2026-12-04, reported by user):** model list ไม่มี mmproj, Linked Assets
> อยู่หน้า Configuration, Clear Vision + Save แล้วเลือกโมเดลเดิมใหม่ค่ายังว่าง, Overview summary
> และปุ่ม Edit in Configuration ใช้งานได้, Start ใส่ `--mmproj` ตามค่า Vision
> · Linux/macOS ยังไม่ทดสอบ

---

### 2.3 ตาราง M/L

| ID | Severity | Priority | depends | effort | ตำแหน่ง | ปัญหา | แนวทาง |
|---|---|---|---|---|---|---|---|
| M-01 | Medium | P1 | — | S | `models_mgr.rs` — `format_mod_time()` | แสดง `20000d ago` แทน `2d ago` | ใช้ `SystemTime::now().duration_since(mtime)` แล้ว format relative |
| M-02 | Medium | P1 | — | S | `main.rs` — slider + subscriber | slider max = `threads.max(16)` แต่ clamp `1.0..16.0` → 32 threads ลากเกิน 16 ไม่ได้ | ใช้ค่า max เดียวกันทั้ง slider และ clamp |
| M-03 | Medium | P2 | — | S | `main.rs`, `ui/models.rs` | `-ngl` slider max 99 → โมเดล >99 layers offload ไม่เต็ม | เพิ่ม max หรือ numeric input; เช็ก `--help` ว่า `-1`/`all` หมายถึงอะไร |
| M-04 | Medium | P1 | — | S | `ui/models.rs` | LoRA UI ไม่มี handler เพิ่ม/ลบ/scale (panel แสดง read-only + preserve on save) | เชื่อม handler; ดู FP-LoRA-UI |
| M-06 | Medium | P1 | — | S | `ui/models.rs` | `delete_model` ignore error → toast "Model Removed" เสมอ | ตรวจ `Result` แล้วแสดง error — **แก้แล้ว (Phase 2, pending user verify):** confirmation dialog ก่อนลบ + toast error จริงเมื่อลบไม่ได้ |
| M-07 | Medium | P1 | — | S | `models_mgr.rs`, `server_mgr.rs` | ไม่ตรวจ magic `GGUF` → ไฟล์ผิดชนิดหลุดเข้าไป | อ่าน 4 bytes แรก เทียบ `GGUF` |
| M-08 | Medium | P1 | — | S | `main.rs` field, set หลายจุดใน `backend_actions.rs` | `status_message` เป็น dead state ไม่ถูก render | แสดงใน topbar/status bar หรือลบทิ้ง |
| M-09 | Medium | P2 | — | S | `ui/settings.rs` | ใช้ `explorer` อย่างเดียว → Linux/macOS ใช้ไม่ได้ | แยก opener ตาม OS (`open`, `xdg-open`, `explorer`) |
| M-10 | Medium | P2 | — | S | `backend_actions.rs` — `refresh_versions_and_backends()` | backend list ไม่มี ROCm แต่เลือก asset ได้ | เพิ่ม variant `rocm` ให้สอดคล้อง scoring |
| M-11 | Medium | P1 | — | S | `hardware.rs` — `detect_windows()` | `nvidia-smi` ล้ม → VRAM hardcode "12 GB" | คืน "Unknown" หรือ query WMI/DXGI |
| M-12 | Medium | P1 | — | S | `hardware.rs` | `cores = threads / 2` ผิดบน CPU ไม่มี SMT | ใช้ `num_cpus::get_physical()` หรือ WMI `NumberOfCores` |
| M-13 | Medium | P1 | — | S | `server_mgr.rs` — `run_troubleshoot_checks()` | มี 4 checks แต่ README อ้าง 6 + self-repair | เพิ่ม checks หรือปรับ README |
| M-14 | Medium | P1 | — | S | `models_mgr.rs` — `fetch_hf_repo_ggufs()` | ไม่ใส่ `?blobs=true` → ขนาด "Unknown", list รวม mmproj | ใช้ tree API พร้อม `blobs=true`, กรอง `.gguf` |
| M-15 | Medium | P1 | — | S | `models_mgr.rs`, `release_mgr.rs` | download ไม่มี retry/backoff | retry 3 ครั้ง exponential, รักษา `.part` |
| L-01 | Low | P2 | — | S | `settings.rs`, `server_mgr.rs`, `models_mgr.rs` | เขียนไฟล์ non-atomic | เขียน `.tmp` แล้ว rename |
| L-02 | Low | P2 | C-03 | S | `release_mgr.rs` — `extract_archive()` | ไม่มี size limit / zip-bomb, path traversal | **ทำแล้วคู่กับ C-03 (pending user verify):** เก็บโครงสร้าง dir, ปฏิเสธ absolute/`..`, จำกัด 8 GiB + 20,000 entries (copy ของ symlink/hardlink นับในงบเดียวกัน), link ต้องชี้ใน dest เท่านั้น |
| L-03 | Low | P2 | — | S | `gguf_parser.rs` test | temp filename คงที่ | ใช้ unique temp name |
| L-04 | Low | — | — | — | ทั้งแอป | ไม่มี single-instance lock | **DONE (C-01)** — `instance_lock` (named mutex / flock) |
| L-05 | Low | — | — | — | `server_mgr.rs` — `stop()` | `child.kill()` hard kill | **DONE (C-01)** — Unix SIGTERM; Windows force ผ่าน Job Object |
| L-06 | Low | — | — | — | `server_mgr.rs` — `Drop` | ไม่รับประกัน child ตาย | **DONE (C-01)** — Job Object + force-only Drop |
| L-08 | Low | P2 | — | S | `README.md` (root) | ยังบรรยาย Go/MyGo | อัปเดตเป็น Rust/GPUI (ตอน cleanup) |
| L-09 | Low | — | — | S | repo root | `target/` ยังไม่ถูก ignore | **DONE** — เพิ่ม `/llama-manager-rs/target/` ใน `.gitignore` แล้ว |
| L-10 | Low | P2 | — | S | `build.rs` + `.cargo/config.toml` | ตั้ง `/STACK` ซ้ำ | เลือกที่เดียว |
| L-11 | Low | P2 | — | S | `release_mgr.rs` | `BackendVariantInfo`, `default_backend_for_host` ไม่ถูกใช้ | ลบหรือใช้งาน |
| L-12 | Low | P2 | — | S | `main.rs` — `nav_button` | param `_window` ไม่ได้ใช้ | ลบ param |
| L-13 | Low | P2 | — | S | `models.rs` — `default_backends()` | `installed: true` placeholder | ใช้ค่าจริงตั้งแต่ต้น |
| L-14 | Low | P2 | — | S | `backend_actions.rs` | poller หยุดเมื่อ `snap.is_none()` | ใช้สถานะ explicit แทน |
| L-15 | Low | P2 | CLEANUP_PLAN | M | repo root | ไฟล์โปรเจกต์เก่า Go/MyGo ยังปนกับ Rust | ดู [CLEANUP_PLAN.md](./CLEANUP_PLAN.md) |

> `L-07` ย้ายไปเป็น **H-13** แล้ว (ความปลอดภัย ไม่ใช่ความสะอาด)

---

## 3. ฟีเจอร์ Go → Rust (parity)

> ตารางนี้บอกว่าฟีเจอร์ของเวอร์ชัน Go/MyGo ถูก port มาแค่ไหน
> แถวที่เป็น ❌/⚠️ คือ backlog ที่ยังเหลือ — priority อยู่ในคอลัมน์ขวา
>
> **Chat / Playground ถูกตัดทิ้งโดยเจตนา (CR-03, 2026-12-02)** — ไม่ใช่ backlog
> ทางเลือก chat คือใช้ **llama.cpp WebUI** ผ่านปุ่ม `Open WebUI` ในหน้า Overview (CR-01)

### 3.1 Backend / Release management

อ้างอิง Go: `service.go`, `release_mgr.go`

| ฟีเจอร์ (Go) | สถานะ | ตำแหน่ง Rust | Priority | หมายเหตุ |
|---|---|---|---|---|
| `CheckReleases` — ดึง release จาก GitHub | ✅ | `release_mgr::fetch_github_releases` | — | |
| `DownloadBackend(tag, variant)` | ✅ | `release_mgr::download_and_install_release` | — | `.zip` + `.tar.gz`/`.tgz` ผ่าน `extract_archive` (C-03) |
| `GetInstalledBackends` | ✅ | `backend_actions::refresh_versions_and_backends` | — | |
| `SetActiveBackend` / `SwitchBackend` | ✅ | `release_mgr::resolve_active_bin_dir` | — | `active_backend` ชนะ stale version + Use Backend persist (C-04) |
| `GetInstalledVersions` | ✅ | `release_mgr::get_installed_versions` | — | |
| `ActivateVersion(id)` | ⚠️ | `AppSettings.active_version` | P1 | มี field แต่ไม่มีฟังก์ชัน activate ชัดเจน (FP-ActivateVersion) |
| `UninstallBackend(variant)` | ✅ | `backend_actions::uninstall_backend_version` | — | stop ก่อนลบ + toast error จริง (C-02) |
| `UninstallAllBackends()` | ⚠️ | `backend_actions::uninstall_all_backends` | P1 | stop→ลบ→สรุปผล verify แล้ว (Windows); `repairVariantForHost` ยังไม่มี (FP-Uninstall-All) |
| `RepairBackend(action)` | ❌ | — | P1 | FP-Diagnostics |
| `repairVariantForHost(configured)` | ❌ | — | P1 | FP-Uninstall-All |
| ROCm variant | ❌ | — | P2 | scoring มี rocm แต่ list ไม่มี → M-10 / FP-ROCm |

### 3.2 Models

อ้างอิง Go: `model_mgr.go`, `service.go`

| ฟีเจอร์ (Go) | สถานะ | ตำแหน่ง Rust | Priority | หมายเหตุ |
|---|---|---|---|---|
| `ListModels` (scan recursive) | ✅ | `models_mgr::list_local_models` | — | |
| `ImportModel(sourcePath)` — copy เข้า models/ | ✅ | `backend_actions::import_gguf_async` | — | |
| **hardlink / symlink import** (`createSymlink`) | ❌ | — | P1 | FP-Import |
| **Drag-and-drop import** | ❌ | — | P1 | FP-Import |
| `DeleteModel` | ✅ | `backend_actions::delete_model_by_path` | P1 | confirmation dialog กลางจอ + ตรวจ `Result` แล้ว (M-06, pending user verify) |
| `SetModelsDir` | ✅ | `backend/settings.rs` | — | |
| `FetchHFRepo` | ⚠️ | `models_mgr::fetch_hf_repo_ggufs` | P1 | ไม่ใส่ `?blobs=true` → M-14 |
| `DownloadModel` (progress/resume/cancel) | ✅ | `models_mgr::download_model_with_progress` | — | ตรวจขนาด/resume ผ่าน `download.rs`; verified Windows (H-03) |
| `AutoDetectMMProj` | ⚠️ | `gguf_parser::extract_model_parameters` | P1 | Rust หา mmproj ในโฟลเดอร์เดียวกับโมเดล; projector ถูกกรองออกจาก model list (H-14) |
| `OpenFolderInExplorer` | ⚠️ | `ui/settings.rs` | P2 | Windows only → M-09 |
| `SelectFolderDialog` / `SelectFileDialog` | ✅ | `rfd` | — | |
| **Unified Models view** (catalog + Model settings panel + Discover) | ⚠️ | `ui/models.rs` | P1 | FP-UnifiedModels — Phase 1–2B เสร็จและใช้จริง (`Tab::Configuration` ลบแล้ว, per-model config ชนะตอน Start, H-13 เตือน LAN bind); หน้า Models ปัจจุบันใช้ simple Table (Name flex เต็มการ์ด, คลิกแถวเลือกตาม path, หัวตารางคลิกเรียงได้), Profiles card แสดงแถว Default จาก config ที่ Save, panel มี groups/Advanced + memory estimate/Fit to VRAM/search settings/command preview; รอบล่าสุด: hover แถวเต็มแถว+มุมโค้ง, คลิก padding ในเซลล์ได้, dialog ลบอยู่กลางจอ, ไม่มีปุ่ม Refresh ในการ์ด Models; รอบล่าสุด user verify แล้ว: hover เต็มแถว, dialog กลางจอ, ไม่มีปุ่ม Refresh, Status เป็นข้อความ+จุด; เหลือเช็คลิสต์เก่าใน TESTING.md ที่ยังไม่ตรวจ — งานค้างดู plan §สถานะ/งานค้าง |
| **`SaveSnippetDialog`** | ❌ | — | P2 | FP-SaveSnippet |

### 3.3 Server config & launch

อ้างอิง Go: `server_mgr.go`, `service.go`

| ฟีเจอร์ (Go) | สถานะ | ตำแหน่ง Rust | Priority | หมายเหตุ |
|---|---|---|---|---|
| `GetServerConfig` / `SaveServerConfig` | ✅ | `backend_actions::collect_server_config` | — | |
| `GetModelConfig` / `SaveModelConfig` | ⚠️ | `server_mgr::model_config_path` | P1 | key ชนเมื่อชื่อไฟล์ซ้ำ → H-12 (panel แสดง hint เมื่อชื่อไฟล์ซ้ำ) |
| `DetectModelParameters` (GGUF) | ✅ | `gguf_parser::extract_model_parameters` | — | |
| `AutoDetectAndApplyModelConfig` | ✅ | `backend_actions::auto_detect_active_gguf` | — | |
| `StartServer` / `StopServer` / `GetServerStatus` | ⚠️ | `backend_actions::start_instance` / `stop_instance` / `stop_all_instances` | P1 | multi-instance แล้ว; per-model config เป็นแหล่งความจริงตอน Start (ไม่มี preset override); unit test ผ่าน แต่รอผู้ใช้ตรวจ GUI |
| **Overview v10 multi-instance** (tabs, launcher/detail, Stop per instance, Stop all) | ⚠️ | `ui/overview.rs`, `backend/instance.rs` | P1 | รอผู้ใช้ตรวจ GUI |
| **GPU selection** (`--device` / `--main-gpu`) | ⚠️ | `instance::list_devices`, `backend_actions::start_instance` | P1 | per-model `device`/`main-gpu` ถูกใช้ตรง ๆ (launcher ไม่ override แล้ว); เครื่องนี้มี GPU เดียว → multi-GPU ยังไม่ทดสอบ |
| **VRAM estimate + guard** | ⚠️ | `log_parse::estimate_memory` | P1 | เตือนอย่างเดียว ไม่บล็อก Start; รอตรวจค่าเทียบของจริง |
| **Stats popover + live metrics** (`/metrics`, `/slots`, `/props`) | ✅ | `runtime_metrics::sample`, `ui/overview.rs` | P1 | ต้องมี `--metrics`; ผู้ใช้ตรวจ Stats/VRAM บน Windows แล้ว |
| **Send test request** | ⚠️ | `runtime_metrics::test_request` | P1 | ยิง `/v1/chat/completions` จริง; รอผู้ใช้ตรวจ GUI |
| **Per-instance console logs** | ⚠️ | `ui/logs.rs` | P1 | ตาม instance ที่เลือก; รอผู้ใช้ตรวจ GUI |
| `GetRecentLogs` | ⚠️ | `ServerRuntime::logs`, `ui/logs.rs` | P1 | per-instance แล้ว; log แอปหาย → H-05 |
| **Router Mode** (`--models-path`) | ✅ | `server_mgr::build_server_args` | — | |
| Reasoning format (`--reasoning-format`) | ✅ | `server_mgr::build_server_args` | — | |
| Reasoning effort (`--reasoning-effort`) | ✅ | `server_mgr::build_server_args` | — | ต้องตรวจ flag กับ version จริง → H-01 |
| Speculative decoding (draft model) | ✅ | `server_mgr::build_server_args` | — | |
| Vision projector (`--mmproj`) | ✅ | `server_mgr::build_server_args` | — | |
| **LoRA config** (`--lora`) | ✅ | `server_mgr::build_server_args` | — | |
| **LoRA UI** (เพิ่ม/ลบ adapter + scale) | ❌ | `ui/models.rs` Adapters | P1 | FP-LoRA-UI / M-04 — panel แสดงรายการ read-only และ preserve ค่าเดิมเมื่อ Save; เพิ่ม/ลบ/scale ยังไม่ทำ |
| **Profiles** (named per-model configurations) | ❌ | — | P2 | FP-Profiles — Profiles card แสดง Default profile (config ที่ Save ล่าสุดของโมเดล) เป็นแถวตารางเท่านั้น; การสร้าง/สลับ named profiles และ persistence ยังไม่ทำ (ปุ่ม Save as new profile disabled) เป็น debt จาก unified Models plan |
| **Runtime LoRA hot-swap** (`/lora-adapters`) | ❌ | — | P2 | FP-LoRA-Hotswap |
| Parallel / rope / cache / threads | ✅ | `server_mgr::build_server_args` | — | |
| Sampling ค่า 0 (greedy) | ⚠️ | `server_mgr::build_server_args` | P1 | ค่า 0 ถูก omit → H-11 |
| `extra_args` parsing | ⚠️ | `server_mgr::build_server_args` | P1 | ไม่รองรับ quote → H-02 |

### 3.4 Process lifecycle / OS integration

อ้างอิง Go: `cmd_exec_windows.go`, `cmd_exec_other.go`, `main.go`

| ฟีเจอร์ (Go) | สถานะ | ตำแหน่ง Rust | Priority | หมายเหตุ |
|---|---|---|---|---|
| Hidden console window (`CREATE_NO_WINDOW`) | ✅ | `cmd_exec::hidden_command` | — | |
| **Windows Job Object** (`KILL_ON_JOB_CLOSE`) | ✅ | `job_object::JobHandle` | — | per-child job → C-01 |
| `assignProcessToJob` | ✅ | `JobHandle::assign` | — | C-01 |
| `terminateProcessTree` | ✅ | `JobHandle::terminate` + Unix process group SIGTERM | — | C-01 |
| `trimProcessWorkingSet` | ❌ | — | P2 | FP-TrimWS |
| Cleanup on quit (`OnBeforeQuit`/`OnQuit`) | ✅ | `ServerRuntime::Drop` + Job Object | — | Job Object รับประกันแม้ `Drop` ไม่ทำงาน |
| `KillZombieProcesses` | — | — | — | **ลบแล้ว** — แทนด้วย Job Object + port guard (C-01) |
| Single-instance guard | ✅ | `instance_lock` (named mutex / flock) | — | C-01 |
| `migrateDirContents` (ย้ายข้อมูลเมื่อเปลี่ยน data dir) | ❌ | — | P0 | C-05 แก้ persistence แล้ว; ยังไม่มีการย้ายข้อมูล (มี warning ตอนเปลี่ยน dir) |
| Periodic status ticker | ⚠️ | pollers | P1 | poller ซ้ำ → H-06 |

### 3.5 Diagnostics / Troubleshoot

อ้างอิง Go: `troubleshoot.go`

| ฟีเจอร์ (Go) | สถานะ | ตำแหน่ง Rust | Priority | หมายเหตุ |
|---|---|---|---|---|
| `RunDiagnostics` (full scan) | ⚠️ | `server_mgr::run_troubleshoot_checks` | P1 | มี 4 checks, Go มีมากกว่า → M-13 |
| ตรวจ GPU runtime libs (CUDA/Vulkan) | ❌ | — | P1 | FP-Diagnostics |
| ตรวจ port ว่าง | ❌ | — | P1 | FP-Diagnostics |
| ตรวจ permission ของโฟลเดอร์ | ❌ | — | P1 | FP-Diagnostics |
| `RepairBackend` (auto-fix) | ❌ | — | P1 | FP-Diagnostics |

> `AutoDetectMMProj` นับอยู่ในหมวด **Models** แล้ว ไม่นับซ้ำที่นี่

---

## 4. กฎเกี่ยวกับไฟล์ legacy

ฟีเจอร์ไหนในตารางข้อ 3 ที่ยังเป็น ❌ หรือ ⚠️ **ห้ามลบไฟล์ Go ต้นทาง** จนกว่าจะ port เสร็จ
ให้ย้ายไป `legacy/` ตาม [CLEANUP_PLAN.md](./CLEANUP_PLAN.md) แทน

หลัง port ฟีเจอร์นั้นเสร็จและมี test ครอบแล้ว ค่อยอัปเดตสถานะในตารางนี้เป็น ✅
แล้วจึงตัดไฟล์ reference ออกจาก `legacy/` ได้
