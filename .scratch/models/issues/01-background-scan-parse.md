# 01: งาน I/O หนักทำบน UI thread

**What to build:** การสแกนและ parse โฟลเดอร์โมเดลทำงานเบื้องหลัง หน้าต่างยังตอบสนองได้ลื่นไหลแม้โฟลเดอร์ใหญ่หรือไดรฟ์ช้า โดยมี loading state ระหว่างรอผล

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] สแกนโฟลเดอร์ 10k ไฟล์ → UI ยังตอบสนอง
- [ ] ระหว่างสแกนมี loading state และผลแสดงเมื่อเสร็จ
