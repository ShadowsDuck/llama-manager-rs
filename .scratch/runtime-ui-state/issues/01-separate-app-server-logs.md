# 01: Log ของแอปหายเมื่อ sync runtime

**What to build:** log ของแอปและ log ของ server แยก buffer กัน ไม่ทับหายเมื่อ sync runtime และปุ่ม Clear ล้าง buffer ต้นทางจริงจนกว่าจะมี log ใหม่

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] Clear log → ว่างจริงจนมี log ใหม่
- [x] log ของแอปไม่หายเมื่อ server มี output
