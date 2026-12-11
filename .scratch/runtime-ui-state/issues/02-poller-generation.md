# 02: H-06 — Poller ซ้ำหลัง restart + re-render ถี่

**What to build:** restart หลายครั้ง → poller เก่ายังทำงาน → หลาย poller สะสม, `cx.notify()` ทุก 300ms

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] restart 5 ครั้ง → มี poller active 1 ตัว
- [ ] ไม่มี notify เมื่อ log ไม่เปลี่ยน


## แนวทางแก้

1. เก็บ `poller_generation: u64` หรือ `CancellationToken`
2. poller เก่าต้องหยุดเมื่อ generation เปลี่ยน
3. ใช้ dirty flag/version counter แทน notify ทุก tick
