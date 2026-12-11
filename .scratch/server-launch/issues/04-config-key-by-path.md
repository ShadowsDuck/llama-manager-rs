# 04: H-12 — Config ผูกด้วยชื่อไฟล์อย่างเดียว

**What to build:** โมเดลชื่อเดียวกันคนละโฟลเดอร์ใช้ config ร่วมกัน

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] 2 โมเดลชื่อ `model.gguf` คนละ dir → config แยกกัน
- [ ] ผู้ใช้ที่มี `configs/model.gguf.json` เดิม → เปิดแอปแล้ว config ยังถูกโหลดและย้ายเป็น key ใหม่อัตโนมัติ


## แนวทางแก้

1. ใช้ hash ของ absolute path เป็น key หรือ sanitize path เป็นชื่อไฟล์
2. เก็บ mapping path → config id ใน registry
3. **ต้องมี migration:** ตอนโหลด config ให้ fallback ไปอ่านชื่อไฟล์แบบเก่า (`<basename>.json`) ก่อน
   ถ้าเจอให้ย้าย/บันทึกเป็น key ใหม่แล้วลบไฟล์เก่า (หรือเก็บ alias ไว้)
   ไม่งั้น config เดิมของผู้ใช้จะ "หาย" หลังอัปเดต

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- model config path ต่างกันเมื่อ path ต่างกัน (H-12)
