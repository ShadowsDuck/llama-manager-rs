# 01: งาน I/O หนักทำบน UI thread

**What to build:** การสแกนและ parse โฟลเดอร์โมเดลทำงานเบื้องหลัง หน้าต่างยังตอบสนองได้ลื่นไหลแม้โฟลเดอร์ใหญ่หรือไดรฟ์ช้า โดยมี loading state ระหว่างรอผล

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] สแกนโฟลเดอร์ 10k ไฟล์ → UI ยังตอบสนอง
- [ ] ระหว่างสแกนมี loading state และผลแสดงเมื่อเสร็จ

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| สแกนโฟลเดอร์โมเดลใหญ่ → UI ไม่ค้าง | ☐ | ☐ | ☐ |