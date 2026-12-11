# 05: Manual verification checklist

**What to build:** รวมแถว manual verification ของพื้นที่การจัดการ backend (ติดตั้ง/ถอน/สลับ variant) ที่ยังต้องตรวจโดยผู้ใช้ไว้ในที่เดียว เพื่อไล่ตรวจตามแพลตฟอร์มจนครบ

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ตรวจครบทุกแถวตามสถานะแพลตฟอร์ม

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| ติดตั้ง release `.zip` | ☑ | — | — |
| Uninstall backend ขณะ server รัน (C-02) | ☑ | ☐ | ☐ |
| Uninstall All backends (toast + refresh) | ☑ | ☐ | ☐ |
| Uninstall ตอน `.exe` ถูก process อื่นล็อก → error จริง + path | ☑ | ☐ | ☐ |
| สลับ CUDA/Vulkan/CPU (C-04) | ☑ | ☐ | — |

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- uninstall: ลบ dir จริง / error เมื่อไม่มีสิทธิ์
