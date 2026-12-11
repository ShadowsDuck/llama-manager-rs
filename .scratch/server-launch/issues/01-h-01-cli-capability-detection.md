# 01: H-01 — CLI flags อาจไม่ตรงกับ llama.cpp รุ่นที่ติดตั้ง

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-01
Priority: P0
Effort: M
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
