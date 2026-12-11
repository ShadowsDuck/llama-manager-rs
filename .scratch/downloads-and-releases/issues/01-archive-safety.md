# 01: L-02 — Archive extraction safety and size limit

**What to build:** ไม่มี size limit / zip-bomb, path traversal

**ทำแล้วคู่กับ C-03 (pending user verify):** เก็บโครงสร้าง dir, ปฏิเสธ absolute/`..`, จำกัด 8 GiB + 20,000 entries (copy ของ symlink/hardlink นับในงบเดียวกัน), link ต้องชี้ใน dest เท่านั้น

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)
