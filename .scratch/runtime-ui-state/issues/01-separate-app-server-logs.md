# 01: H-05 — Log ของแอปหายเมื่อ sync runtime

**What to build:** `sync_runtime_state()` แทนที่ `console_logs` ด้วย runtime logs ทั้งก้อน → log ของแอปหาย และ Clear ถูก refill ทันที

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Clear log → ว่างจริงจนมี log ใหม่
- [ ] log ของแอปไม่หายเมื่อ server มี output


## แนวทางแก้

1. แยก buffer: `app_logs` (ของแอป) กับ `server_logs` (ของ process)
2. แสดงรวมแบบ chronological หรือแยก tab
3. Clear ต้อง clear buffer ต้นทาง ไม่ใช่แค่ UI

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Overview v10: Console logs เปลี่ยนตาม instance ที่เลือก | ☐ | ☐ | ☐ |
