# 07: Hardlink/symlink import and drag-and-drop

**What to build:** ผู้ใช้ import โมเดลผ่าน hardlink/symlink และด้วยการลากไฟล์มาวางในแอปได้ โดยไฟล์ที่ import มาใช้งานได้เหมือนต้นฉบับ

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] import แบบ hardlink ได้และไฟล์ใช้งานได้
- [ ] import แบบ symlink ได้และไฟล์ใช้งานได้
- [ ] ลากไฟล์ GGUF วางในแอปแล้ว import ได้

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Import GGUF จาก path ภายนอก | ☐ | ☐ | ☐ |