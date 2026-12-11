# 05: H-13 — bind `0.0.0.0` เปิด API ออก LAN โดยไม่มีคำเตือน/API key

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-13
Priority: P1
Effort: S
Backlog status at migration: DOING
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Host 0.0.0.0: panel เตือน LAN bind; Start ครั้งแรกขึ้น LAN Binding, กด Start ครั้งที่สองเริ่ม server ได้ | ☐ | ☐ | ☐ |
