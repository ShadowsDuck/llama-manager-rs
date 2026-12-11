# 05: bind `0.0.0.0` เปิด API ออก LAN โดยไม่มีคำเตือน/API key

**What to build:** เมื่อ bind เป็น 0.0.0.0 หรือ host ที่เปิดออก LAN แอปเตือนและบังคับยืนยันก่อน start ทุกครั้ง และรองรับ API key ที่ปฏิเสธ request ที่ไม่มี key

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ตั้ง 0.0.0.0 → มี warning + ต้องยืนยันก่อน start
- [ ] ถ้าเปิด API key → request ที่ไม่มี key ถูกปฏิเสธ

## Comments

- **สถานะ 2026-12-10 — DOING (code complete, pending user verify):** panel เตือนเมื่อ host เป็น LAN bind (`server_mgr::is_lan_bind_host`) และ `start_instance` ต้องกด Start ครั้งที่สองเพื่อยืนยัน; เหลือ API key (`--api-key`) และสถานะ "เปิดให้ LAN" ใน topbar
- ย้ายมาจาก L-07 เดิม เพราะเป็นความเสี่ยงด้านความปลอดภัย ไม่ใช่เรื่องความสะอาด
