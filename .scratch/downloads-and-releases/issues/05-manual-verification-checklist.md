# 05: Manual verification checklist

**What to build:** รวมแถว manual verification ของพื้นที่การดาวน์โหลดและติดตั้ง release ที่ยังต้องตรวจโดยผู้ใช้ไว้ในที่เดียว เพื่อไล่ตรวจตามแพลตฟอร์มจนครบ (แถว Windows ของ H-04 ผ่านแล้วจาก user verify)

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ตรวจครบทุกแถวตามสถานะแพลตฟอร์ม

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| ดาวน์โหลดโมเดล + resume (H-03) | ☑ | ☐ | ☐ |
| ตัดเน็ตกลางดาวน์โหลด backend → error + `.part` → retry resume (H-03) | ☑ | ☐ | ☐ |
| H-04: ตัดเน็ตกลางดาวน์โหลด release → error ภายใน stall timeout ไม่ค้าง loading และ `.part` อยู่; กด Cancel ระหว่างโหลด → หยุด; เปิดหน้า Releases ตอนเน็ตดับ → error toast ไม่ค้าง loading | ☑ | ☐ | ☐ |
| ติดตั้ง release `.tar.gz` | — | ☐ | ☐ |
