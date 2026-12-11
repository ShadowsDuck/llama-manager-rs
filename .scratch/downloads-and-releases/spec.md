# Downloads and releases — spec

พื้นที่: การดาวน์โหลด release/model ผ่าน HTTP (integrity, resume และ timeout อยู่ใน `download_to_part`)


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| ดาวน์โหลดโมเดล + resume (H-03) | ☑ | ☐ | ☐ |
| ตัดเน็ตกลางดาวน์โหลด backend → error + `.part` → retry resume (H-03) | ☑ | ☐ | ☐ |
