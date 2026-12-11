# 02: H-10 — Active model หลุดหลัง refresh

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-10
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
