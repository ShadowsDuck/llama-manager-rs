# 01: Log ของแอปหายเมื่อ sync runtime

**What to build:** log ของแอปและ log ของ server แยก buffer กัน ไม่ทับหายเมื่อ sync runtime และปุ่ม Clear ล้าง buffer ต้นทางจริงจนกว่าจะมี log ใหม่

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] Clear log → ว่างจริงจนมี log ใหม่ — pending user verify
- [ ] log ของแอปไม่หายเมื่อ server มี output — pending user verify
