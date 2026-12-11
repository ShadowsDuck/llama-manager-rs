# 04: H-12 — Config ผูกด้วยชื่อไฟล์อย่างเดียว

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-12
Priority: P1
Effort: M
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- model config path ต่างกันเมื่อ path ต่างกัน (H-12)
