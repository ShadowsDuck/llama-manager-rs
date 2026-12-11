# 09: Manual verification checklist

**What to build:** รวมแถว manual verification ของพื้นที่ runtime/UI state และที่เก็บข้อมูลแอปที่ยังต้องตรวจโดยผู้ใช้ไว้ในที่เดียว เพื่อไล่ตรวจตามแพลตฟอร์มจนครบ

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ตรวจครบทุกแถวตามสถานะแพลตฟอร์ม

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| เปลี่ยน app data dir + restart (C-05) | ☑ | ☐ | ☐ |
| ลบ app data dir แล้วเปิดแอป → ใช้ default + toast, dir เดิมไม่ถูกสร้าง (C-05) | ☑ | ☐ | ☐ |
| Overview v10: Console logs เปลี่ยนตาม instance ที่เลือก | ☐ | ☐ | ☐ |

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- save → load round-trip ทุก field ของ settings
