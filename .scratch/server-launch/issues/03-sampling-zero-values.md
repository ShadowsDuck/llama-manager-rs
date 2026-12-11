# 03: ค่า 0 ใน sampling ถูก omit

**What to build:** การตั้งค่า sampling เป็น 0 (เช่น temperature 0 เพื่อ greedy) ส่งไปถึง server จริง แทนที่จะถูก omit จน server ใช้ค่า default

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ตั้ง temp 0 → request ใช้ greedy จริง
- [ ] sampling = 0 → argument ยังถูกส่ง

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Default Effort = `Off` → args มี `--reasoning off` | ☐ | ☐ | ☐ |