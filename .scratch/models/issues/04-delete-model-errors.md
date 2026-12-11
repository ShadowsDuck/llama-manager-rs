# 04: M-06 — Delete model confirmation and error handling

**What to build:** `delete_model` ignore error → toast "Model Removed" เสมอ

ตรวจ `Result` แล้วแสดง error — **แก้แล้ว (Phase 2, pending user verify):** confirmation dialog ก่อนลบ + toast error จริงเมื่อลบไม่ได้

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Models: ลบโมเดล → dialog ยืนยันระบุชื่อไฟล์ (external = unlink ไม่ลบไฟล์จริง); ยกเลิกแล้วไฟล์ยังอยู่; ลบไม่ได้ → error toast จริง | ☐ | ☐ | ☐ |
