# 01: CLI flags อาจไม่ตรงกับ llama.cpp รุ่นที่ติดตั้ง

**What to build:** แอปตรวจ flag ที่ llama-server ของ backend ที่ติดตั้งรองรับก่อนใช้ โดยข้าม flag ที่ไม่รองรับพร้อม log warning แทนการ start ล้ม และ start server สำเร็จกับ backend อย่างน้อยสองรุ่นที่ help output ต่างกัน

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] Start สำเร็จกับ backend อย่างน้อย 2 version ต่างกัน (pending user verify)
- [ ] flag ที่ไม่รองรับถูก skip พร้อม warning ใน log (pending user verify)
