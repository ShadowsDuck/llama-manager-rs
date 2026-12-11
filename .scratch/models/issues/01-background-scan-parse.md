# 01: H-09 — งาน I/O หนักทำบน UI thread

**What to build:** โฟลเดอร์ใหญ่/ไดรฟ์ช้า → หน้าต่างค้าง

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] สแกนโฟลเดอร์ 10k ไฟล์ → UI ยังตอบสนอง


## แนวทางแก้

1. ย้าย scan/`dir_size`/parse ไป `background_executor`
2. ส่งผลกลับผ่าน `this.update(cx, ...)`
3. แสดง loading state ระหว่างรอ

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| สแกนโฟลเดอร์โมเดลใหญ่ → UI ไม่ค้าง | ☐ | ☐ | ☐ |
