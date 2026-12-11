# 01: H-05 — Log ของแอปหายเมื่อ sync runtime

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-05
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Overview v10: Console logs เปลี่ยนตาม instance ที่เลือก | ☐ | ☐ | ☐ |
