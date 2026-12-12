# 08: Physical core count detection

**What to build:** จำนวน physical cores ที่ใช้อ้างอิงเป็นค่าจริงของ CPU แม้เครื่องไม่มี SMT เพื่อให้ threads ที่แนะนำถูกต้อง

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] physical cores ถูกต้องทั้งบน CPU แบบมีและไม่มี SMT (ใช้ physical_core_count ของ OS ผ่าน sysinfo แทน threads/2)
- [ ] threads เริ่มต้นอิง physical cores จริง — pending user verify
