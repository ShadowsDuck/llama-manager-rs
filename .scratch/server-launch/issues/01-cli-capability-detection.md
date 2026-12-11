# 01: CLI flags อาจไม่ตรงกับ llama.cpp รุ่นที่ติดตั้ง

**What to build:** แอปตรวจ flag ที่ llama-server ของ backend ที่ติดตั้งรองรับก่อนใช้ โดยข้าม flag ที่ไม่รองรับพร้อม log warning แทนการ start ล้ม และ start server สำเร็จกับ backend อย่างน้อยสองรุ่นที่ help output ต่างกัน

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Start สำเร็จกับ backend อย่างน้อย 2 version ต่างกัน
- [ ] flag ที่ไม่รองรับถูก skip พร้อม warning ใน log

## Comments

- **หมายเหตุจาก CR-04:** `--reasoning [on|off|auto]` ถูกตรวจกับ backend จริงแล้วว่าใช้ได้ แต่ยังไม่มี capability check — version เก่ามากที่ไม่มี flag นี้อาจ start ไม่ขึ้น
