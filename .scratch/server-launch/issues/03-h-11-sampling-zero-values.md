# 03: H-11 — ค่า 0 ใน sampling ถูก omit

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-11
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Default Effort = `Off` → args มี `--reasoning off` | ☐ | ☐ | ☐ |

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- sampling = 0 → argument ยังถูกส่ง (H-11)
