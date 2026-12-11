# 04: Delete model confirmation and error handling

**What to build:** การลบโมเดลต้องผ่าน dialog ยืนยันที่ระบุชื่อไฟล์ก่อนลบเสมอ และลบไม่ได้ต้องแสดง error จริงแทนการแจ้งว่า Model Removed ทั้งที่ไฟล์ยังอยู่

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] ลบโมเดลมี dialog ยืนยันระบุชื่อไฟล์ก่อนทุกครั้ง
- [ ] ลบไม่ได้ → toast error จริง ไม่ใช่ Model Removed
- [ ] ยกเลิก dialog แล้วไฟล์ยังอยู่

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Models: ลบโมเดล → dialog ยืนยันระบุชื่อไฟล์ (external = unlink ไม่ลบไฟล์จริง); ยกเลิกแล้วไฟล์ยังอยู่; ลบไม่ได้ → error toast จริง | ☐ | ☐ | ☐ |