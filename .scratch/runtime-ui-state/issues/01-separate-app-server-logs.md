# 01: Log ของแอปหายเมื่อ sync runtime

**What to build:** log ของแอปและ log ของ server แยก buffer กัน ไม่ทับหายเมื่อ sync runtime และปุ่ม Clear ล้าง buffer ต้นทางจริงจนกว่าจะมี log ใหม่

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Clear log → ว่างจริงจนมี log ใหม่
- [ ] log ของแอปไม่หายเมื่อ server มี output

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Overview v10: Console logs เปลี่ยนตาม instance ที่เลือก | ☐ | ☐ | ☐ |