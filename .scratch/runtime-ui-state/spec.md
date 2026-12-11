# Runtime / UI state — spec

พื้นที่: สถานะ runtime และที่เก็บข้อมูลแอป (app data dir / settings)


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| เปลี่ยน app data dir + restart (C-05) | ☑ | ☐ | ☐ |
| ลบ app data dir แล้วเปิดแอป → ใช้ default + toast, dir เดิมไม่ถูกสร้าง (C-05) | ☑ | ☐ | ☐ |

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- save → load round-trip ทุก field ของ settings
