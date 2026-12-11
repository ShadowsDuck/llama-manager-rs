# 05: bind `0.0.0.0` เปิด API ออก LAN โดยไม่มีคำเตือน/API key

**What to build:** เมื่อ bind เป็น 0.0.0.0 หรือ host ที่เปิดออก LAN แอปเตือนและบังคับยืนยันก่อน start ทุกครั้ง และรองรับ API key ที่ปฏิเสธ request ที่ไม่มี key

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ตั้ง 0.0.0.0 → มี warning + ต้องยืนยันก่อน start
- [ ] ถ้าเปิด API key → request ที่ไม่มี key ถูกปฏิเสธ
