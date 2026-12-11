# 01: H-09 — งาน I/O หนักทำบน UI thread

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-09
Priority: P1
Effort: M
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| สแกนโฟลเดอร์โมเดลใหญ่ → UI ไม่ค้าง | ☐ | ☐ | ☐ |
