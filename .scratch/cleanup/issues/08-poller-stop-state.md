# 08: Explicit poller stop state

**What to build:** สถานะการหยุดของ poller เป็น explicit state ที่อ่านและสั่งหยุดได้แน่นอน แทนการเดาจาก snap.is_none()

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] poller หยุดตาม explicit state ที่กำหนด (finished AtomicBool เท่านั้น, ถอด snap.is_none() ออก)
- [ ] พฤติกรรมการ poll เดิมไม่เปลี่ยน (pending user verify)
