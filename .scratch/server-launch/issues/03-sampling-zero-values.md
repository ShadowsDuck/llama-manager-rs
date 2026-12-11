# 03: ค่า 0 ใน sampling ถูก omit

**What to build:** การตั้งค่า sampling เป็น 0 (เช่น temperature 0 เพื่อ greedy) ส่งไปถึง server จริง แทนที่จะถูก omit จน server ใช้ค่า default

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ตั้ง temp 0 → request ใช้ greedy จริง
- [ ] sampling = 0 → argument ยังถูกส่ง
