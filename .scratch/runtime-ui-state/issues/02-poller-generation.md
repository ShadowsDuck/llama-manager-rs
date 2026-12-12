# 02: Poller ซ้ำหลัง restart + re-render ถี่

**What to build:** หลัง restart หลายครั้งมี poller ที่ทำงานอยู่เพียงตัวเดียว และ UI ไม่ re-render ทุก tick เมื่อ log ไม่เปลี่ยนแปลง

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] restart 5 ครั้ง → มี poller active 1 ตัว — pending user verify
- [ ] ไม่มี notify เมื่อ log ไม่เปลี่ยน — pending user verify
