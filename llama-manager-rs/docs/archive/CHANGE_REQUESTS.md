# Llama Manager RS — Change Requests (UI)

> **ARCHIVED — CR-01..CR-04 เสร็จครบเมื่อ 2026-12-02**
> ไฟล์นี้เก็บไว้เป็น decision log (เหตุผลการตัดสินใจ) ไม่ใช่ backlog
> งานที่เหลือดู [../BACKLOG.md](../BACKLOG.md) · สถาปัตยกรรมดู [../OVERVIEW.md](../OVERVIEW.md)

> รายการเปลี่ยนแปลง UI ที่ผู้ใช้ร้องขอ ณ วันที่บันทึก
> เอกสารนี้เป็น **ข้อกำหนด** ให้ AI/developer ลงมือทำทีละ CR
>
> สถานะ: `TODO` = ยังไม่ทำ | `DOING` = กำลังทำ | `DONE` = เสร็จและตรวจแล้ว

## Summary

| ID | สรุป | ไฟล์หลัก | สถานะ |
|---|---|---|---|
| CR-01 | Quick Test Prompt → ปุ่มเปิด llama.cpp WebUI | `ui/overview.rs`, `backend_actions.rs` | DONE |
| CR-02 | Overview Execution Mode: Manage → Config, เอา Uninstall ออก | `ui/overview.rs` | DONE |
| CR-03 | ลบหน้า Playground ออก | `models.rs`, `main.rs`, `ui/mod.rs`, `ui/playground.rs` | DONE |
| CR-04 | Default Effort เพิ่มตัวเลือก `Off` (ปิด thinking) | `main.rs`, `ui/config.rs`, `backend_actions.rs`, `server_mgr.rs` | DONE |

> ทั้ง 4 ข้อเป็น UI/behavior change ไม่ใช่ bug — ไม่ต้องรอ P0 ใน [`../BACKLOG.md`](../BACKLOG.md)
> แต่ CR-01/CR-04 ต้องระวัง interaction กับ H-01 (CLI flags) และ C-01 (server lifecycle)

---

## CR-01 — เปลี่ยน Quick Test Prompt เป็นปุ่มเปิด llama.cpp WebUI

### ปัจจุบัน
หน้า Overview มีการ์ด **"Quick Test Prompt"**:
- input `quick_test_input` (`main.rs`)
- ปุ่ม **Send** → `send_quick_test_async(cx)` (`backend_actions.rs`)
- แสดงผลใน `quick_test_output` (`main.rs`)

### ต้องการ
แทนที่ทั้งการ์ดด้วย **ปุ่มเปิด WebUI ของ llama.cpp** ในเบราว์เซอร์เริ่มต้น
เช่นปุ่ม "Open WebUI" หรือ "Open llama.cpp WebUI"

### ตำแหน่งโค้ด
- `src/ui/overview.rs` — การ์ด "Quick Test Prompt" (ค้นหา `Quick Test Prompt`)
- `src/backend_actions.rs` — `send_quick_test_async()`
- `src/main.rs` — fields `quick_test_input`, `quick_test_output`
- `src/backend/server_mgr.rs` — `ServerConfig.host`, `ServerConfig.port`

### แนวทาง implement
1. อ่าน `host`/`port` จาก config ปัจจุบัน (หรือ `app_settings` ถ้าเก็บไว้)
2. ถ้า `host == "0.0.0.0"` → เปิด `http://127.0.0.1:{port}` (อิง pattern เดียวกับ `connect_host` ใน `server_mgr.rs`)
3. เปิดเบราว์เซอร์:
   - Windows: `cmd /C start "" "<url>"`
   - macOS: `open "<url>"`
   - Linux: `xdg-open "<url>"`
   - หรือเพิ่ม crate `webbrowser`
4. ปุ่มควร **disabled เมื่อ `server_running == false`** พร้อม tooltip "Start the server first"
5. ลบ `quick_test_input` / `quick_test_output` / `send_quick_test_async` ถ้าไม่มีที่ใช้อื่น
   - `send_quick_test_async` ใช้ `send_chat_completion()` ซึ่งจะไม่มีผู้เรียกแล้ว
   - ตัดสินใจว่าจะลบ `send_chat_completion()` ด้วยหรือเก็บไว้ (ดู CR-03)

### Acceptance criteria
- [x] ไม่มีการ์ด Quick Test Prompt แล้ว
- [x] มีปุ่มเปิด WebUI ที่ชี้ไป `http://<host>:<port>` ถูกต้อง
- [x] server ไม่รัน → ปุ่ม disabled หรือแจ้งเตือน ไม่เปิดหน้าเปล่า
- [x] `cargo check` ไม่มี warning ใหม่เรื่อง unused field/function

### หมายเหตุ
- llama.cpp WebUI ให้บริการที่ path `/` ของ server เดียวกัน
- ถ้าในอนาคตมี reverse proxy/HTTPS ต้องคำนึงถึง scheme (`http` vs `https`)

---

## CR-02 — Execution Mode card: Manage → Config และเอา Uninstall ออก

### ปัจจุบัน
การ์ด **Execution Mode** ในหน้า Overview มีปุ่ม:
- **Manage** → เปลี่ยนไป `Tab::Releases`
- **Uninstall** → เรียก `uninstall_version()` แล้ว stop server + refresh

### ต้องการ
- เปลี่ยนปุ่ม **Manage** เป็น **Config**
- **ลบปุ่ม Uninstall ออกทั้งหมด**

### ตำแหน่งโค้ด
- `src/ui/overview.rs` — การ์ด Execution Mode (ค้นหา `dash-manage-backend`, `dash-uninstall-backend`)

### แนวทาง implement
1. เปลี่ยน label "Manage" → "Config" และ id เป็น `dash-config-backend` (หรือคง id เดิมได้ แต่แนะนำให้สื่อความหมาย)
2. เปลี่ยน action จาก `Tab::Releases` → `Tab::Configuration`
3. ลบบล็อกปุ่ม Uninstall ทั้งก้อน (รวม logic `uninstall_version`, `stop_server`, `refresh_versions_and_backends` ที่ผูกกับปุ่มนี้)
4. เก็บ icon ที่ยังใช้ที่อื่นไว้; ลบ import ที่ไม่ใช้ (เช่น `Trash` ถ้าไม่ใช้แล้ว)
5. `uninstall_version()` ใน `release_mgr.rs` **ยังต้องเก็บ** เพราะหน้า Releases ยังใช้

### Acceptance criteria
- [x] การ์ด Execution Mode แสดงปุ่ม GPU / CPU / Custom / **Config**
- [x] กด Config → ไปหน้า Configuration
- [x] ไม่มีปุ่ม Uninstall ในหน้า Overview
- [x] การ uninstall ยังทำได้จากหน้า Releases ตามเดิม
- [x] `cargo check` ผ่าน ไม่มี unused import

---

## CR-03 — ลบหน้า Playground ออก

### ปัจจุบัน
มีหน้า Playground เต็มรูปแบบ:
- nav item `nav-playground`
- `Tab::Playground`
- `src/ui/playground.rs`
- state: `chat_messages`, `chat_loading`, `persona_select`, `threads`
- action: `send_playground_chat_async()` → `stream_chat_completion()`

### ต้องการ
ลบหน้า Playground ออกทั้งหมด (ไม่แสดงใน sidebar และไม่มี route)

### ตำแหน่งโค้ด
- `src/models.rs` — `enum Tab { ... Playground }` + `label()`
- `src/main.rs` — nav button `nav-playground`, `match self.active_tab` arm, `full_height_tab` (`Tab::Logs | Tab::Playground`), state fields
- `src/ui/mod.rs` — `pub mod playground;`
- `src/ui/playground.rs` — ลบไฟล์
- `src/backend_actions.rs` — `send_playground_chat_async()`
- `src/backend/server_mgr.rs` — `stream_chat_completion()` (ถ้าไม่มีผู้ใช้อื่น)

### แนวทาง implement (2 ทางเลือก)

**ทางเลือก A — ลบ UI + backend chat ทั้งหมด (สะอาดที่สุด)**
- ลบไฟล์ `ui/playground.rs`
- ลบ `Tab::Playground` และ nav
- ลบ state: `chat_messages`, `chat_loading`, `persona_select`, `threads`, `thread_input` (ถ้ามี)
- ลบ `send_playground_chat_async`, `stream_chat_completion`, `ApiChatMsg` ที่เกี่ยวข้อง
- ระวัง: `send_chat_completion` อาจเหลือใช้กับ CR-01 ชั่วคราว — ถ้า CR-01 เปลี่ยนเป็น WebUI แล้ว ก็ลบได้

**ทางเลือก B — ลบเฉพาะ UI เก็บ backend ไว้**
- ลบหน้า/nav/enum/module
- เก็บ `stream_chat_completion` ไว้ด้วย `#[allow(dead_code)]` เผื่ออนาคต
- เหมาะถ้ายังไม่แน่ใจว่าจะมี chat ในแอปอีกไหม

> **แนะนำ A** ถ้าไม่มีแผนทำ chat ในแอปแล้ว — จะได้ไม่มี dead code ค้าง

### Acceptance criteria
- [x] sidebar ไม่มี Playground
- [x] ไม่มี `Tab::Playground` / `ui/playground.rs`
- [x] แอป build ผ่าน ไม่มี dead_code warning จาก chat ที่ถูกลบ
- [x] หน้า Logs ยังเต็มความสูงได้ตามเดิม (แก้ `full_height_tab` ให้เหลือ `Tab::Logs`)

### ผลกระทบต่อเอกสารอื่น
- `BACKLOG.md` หมวด Chat: ฟีเจอร์ chat ทั้งหมดจะกลายเป็น "ตัดทิ้งโดยเจตนา" (`—`)
- `CLEANUP_PLAN.md` ไฟล์ reference ของ chat (`chat_tree.ts`, `service.go`) อาจไม่จำเป็นแล้ว
- ควรอัปเดตทั้งสองไฟล์หลังทำ CR นี้เสร็จ

---

## CR-04 — Default Effort เพิ่มตัวเลือก `Off` (ปิด thinking)

### ปัจจุบัน
`Default Effort (--reasoning-effort)` มีตัวเลือก:
`Default / Auto`, `Low`, `Medium`, `High`, `Max`

การ map ใน `backend_actions.rs`:
- Low/Medium/High/Max → ส่งค่าเดียวกัน
- Default/Auto → `"auto"` และ `build_server_args()` จะ **ไม่ใส่ flag**

### ต้องการ
เพิ่มตัวเลือก **`Off`** เพื่อปิด thinking/reasoning ของโมเดล

### ตำแหน่งโค้ด
- `src/main.rs` — `reasoning_efforts: Vec<SharedString>`
- `src/ui/config.rs` — `labeled_select("Default Effort (--reasoning-effort)", ...)` (อยู่ใน Advanced Model)
- `src/backend_actions.rs` — `collect_server_config()` และ `apply_server_config_to_ui()`
- `src/backend/server_mgr.rs` — `build_server_args()` เงื่อนไข `reasoning_effort`
- `src/backend/server_mgr.rs` — `ServerConfig::default()` (`reasoning_effort: "auto"`)

### สิ่งที่ต้องตัดสินใจ (สำคัญ)
llama.cpp แต่ละ version มีวิธีปิด thinking ต่างกัน ต้องตรวจ `llama-server --help` ของ backend ที่ติดตั้งจริงก่อน (อ้าง H-01):

| วิธีที่เป็นไปได้ | หมายเหตุ |
|---|---|
| `--reasoning-effort none` | ถ้า version รองรับค่า `none` |
| `--reasoning-budget 0` | บาง version ใช้ budget แทน effort |
| `--reasoning-format none` | ควบคุมการแสดงผล ไม่ได้ปิดการคิดจริง |
| `chat_template_kwargs: {"reasoning_effort":"none"}` | ระดับ request ไม่ใช่ server flag |

> **อย่าเดา** — เก็บผลจาก `llama-server --help` ไว้ใน comment หรือ test

### แนวทาง implement
1. เพิ่ม `"Off"` ใน `reasoning_efforts` (แนะนำให้อยู่หลัง `Default / Auto` หรือท้ายสุด)
2. `collect_server_config()`:
   - `"Off"` → เก็บเป็น `"off"` (หรือ `"none"` ตามที่เลือก)
3. `apply_server_config_to_ui()`:
   - `"off"` → เลือก row ของ Off (ต้องอัปเดต index mapping)
4. `build_server_args()`:
   - `"off"` → ใส่ flag ที่ปิด thinking ตามผลตรวจ `--help`
   - คงพฤติกรรมเดิม: `"auto"`/`"default"` → ไม่ใส่ flag
5. เพิ่ม test ใน `server_mgr::tests` ว่า config `off` สร้าง args ถูกต้อง

### Acceptance criteria
- [x] dropdown มี `Off`
- [x] เลือก Off → save config → JSON มี `reasoningEffort: "off"`
- [x] start server → args มี flag ปิด thinking (ตาม version ที่รองรับ)
- [x] โหลด config เดิม → dropdown แสดงค่าที่บันทึกถูกต้อง
- [x] เลือก Default/Auto → ยังไม่ใส่ flag เหมือนเดิม
- [x] มี unit test ครอบ mapping `off`

### ความเสี่ยง
- ถ้าใส่ flag ที่ version ไม่รองรับ → server start ไม่ขึ้น (เชื่อมกับ H-01)
- ควรทำ capability check หรือ fallback: ถ้า flag ไม่รองรับ ให้ log warning และเริ่มแบบไม่ใส่ flag

---

## ลำดับที่แนะนำในการทำ

| ลำดับ | CR | เหตุผล |
|---|---|---|
| 1 | CR-02 | งานเล็ก เสี่ยงต่ำ ทำเสร็จเร็ว |
| 2 | CR-01 | ต้องรู้ host/port และการเปิด browser |
| 3 | CR-03 | กระทบหลายไฟล์ ควรทำหลัง CR-01 (เพราะ Quick Test อาจใช้ chat backend ร่วมกัน) |
| 4 | CR-04 | ต้องตรวจ `--help` จริงก่อน จึงควรทำหลังสุด |

> CR-01 กับ CR-03 เกี่ยวกับ chat backend ร่วมกัน (`send_chat_completion`, `stream_chat_completion`)
> ควรทำติดกันเพื่อ 결정ว่าจะเก็บหรือลบ backend chat ทั้งชุด

---

## Checklist รวม

```text
[x] CR-01 Quick Test → Open WebUI button
[x] CR-02 Manage → Config, remove Uninstall
[x] CR-03 remove Playground page
[x] CR-04 add "Off" to Default Effort + map flag
[x] cargo check / test ผ่าน
[x] อัปเดต BACKLOG.md (chat ถูกตัดออก)
[x] อัปเดต OVERVIEW.md / TESTING.md ถ้ามีงานเกี่ยวข้อง
```

## ผลการ implement (2026-12-02)

- **CR-01:** การ์ด Quick Test ถูกแทนด้วยการ์ด **llama.cpp WebUI** + ปุ่ม `Open WebUI`
  (`open_webui()` ใน `backend_actions.rs`); ปุ่ม disabled เมื่อ server ไม่รัน; host `0.0.0.0` ถูก map เป็น `127.0.0.1`
- **CR-02:** ปุ่ม `Config` (id `dash-config-backend`) ไป `Tab::Configuration`; ลบบล็อก Uninstall ออกจาก Overview
  (ยัง uninstall ได้จากหน้า Releases)
- **CR-03:** ลบ `ui/playground.rs`, `Tab::Playground`, nav, state และ backend chat
  (`send_chat_completion`, `stream_chat_completion`, `ApiChatMsg`) ทั้งหมด
- **CR-04:** เพิ่ม `Off` เป็นตัวเลือกสุดท้าย; map เป็น `reasoningEffort: "off"` และ
  `build_server_args()` ใส่ `--reasoning off` (ตรวจจาก `llama-server --help` จริงแล้วว่า
  `-rea, --reasoning [on|off|auto]` มีอยู่); มี unit test `reasoning_off_disables_thinking`
- ตรวจผ่าน: `cargo check --offline --all-targets` (เหลือ warning เดิม 2 ตัว),
  `cargo test --offline` (4 passed)
