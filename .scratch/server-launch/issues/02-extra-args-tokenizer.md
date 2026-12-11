# 02: H-02 — `extra_args` ไม่รองรับ quote

**What to build:** `--alias "my model"` ถูกแตกเป็น 2 argument → server error

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `--alias "my model" --temp 0.7` → ได้ 4 argument ถูกต้อง: `--alias`, `my model`, `--temp`, `0.7`


## แนวทางแก้

1. ใช้ shell-words parser (เช่น crate `shell-words`) หรือเขียน tokenizer รองรับ `"` และ `'`
2. ห้ามใช้ shell จริง (คงความปลอดภัยเดิม)

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- extra_args ที่มี quote → tokenize ถูกต้อง (H-02)
