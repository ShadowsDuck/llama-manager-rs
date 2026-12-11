# 04: Config ผูกด้วยชื่อไฟล์อย่างเดียว

**What to build:** โมเดลชื่อเดียวกันแต่คนละโฟลเดอร์มี config แยกกันตาม path จริง และ config เดิมแบบใช้ basename ถูกย้ายเป็น key ใหม่ให้อัตโนมัติเมื่อเปิดแอป ข้อมูลผู้ใช้เดิมไม่หาย

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] 2 โมเดลชื่อ model.gguf คนละ dir → config แยกกัน
- [ ] ผู้ใช้ที่มี configs/model.gguf.json เดิม → เปิดแอปแล้ว config ยังถูกโหลดและย้ายเป็น key ใหม่อัตโนมัติ
