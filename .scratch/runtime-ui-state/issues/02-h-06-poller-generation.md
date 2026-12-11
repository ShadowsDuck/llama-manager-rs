# 02: H-06 — Poller ซ้ำหลัง restart + re-render ถี่

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-06
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
