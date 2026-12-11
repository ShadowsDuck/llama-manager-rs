# 02: H-02 — `extra_args` ไม่รองรับ quote

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-02
Priority: P0
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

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

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- extra_args ที่มี quote → tokenize ถูกต้อง (H-02)
