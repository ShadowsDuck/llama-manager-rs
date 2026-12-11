# 10: Manual verification checklist

**What to build:** รวมแถว manual verification ของพื้นที่ server launch และ Overview ที่ยังต้องตรวจโดยผู้ใช้ไว้ในที่เดียว เพื่อไล่ตรวจตามแพลตฟอร์มจนครบ

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ตรวจครบทุกแถวตามสถานะแพลตฟอร์ม

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Start/Stop/Restart server | ☑ | ☐ | ☐ |
| Overview v10: เพิ่มโมเดลที่ 2 → tabs 2 อัน, Start พร้อมกันได้ | ☐ | ☐ | ☐ |
| Overview v10: Stop ราย instance + Stop all | ☐ | ☐ | ☐ |
| Overview v10: port ชน → เลื่อนไป port ถัดไปอัตโนมัติ | ☐ | ☐ | ☐ |
| Overview v10: Start ใช้ context/KV/device/main-gpu จาก per-model config ที่ Save ใน Models panel (ไม่มี launch preset override) | ☐ | ☐ | ☐ |
| Overview v10: VRAM เกิน → warning แต่ Start ยังได้ | ☐ | ☐ | ☐ |
| Overview v10: Stats popover แสดงค่าจริงจาก `/metrics` | ☐ | ☐ | ☐ |
| Overview v10: Send test request ได้คำตอบจริง | ☐ | ☐ | ☐ |
| Overview v10: ไม่มี instance → การ์ด/สถิติยังแสดง, ค่าขาดเป็น `N/A` | ☐ | ☐ | ☐ |
| Overview v10: หน้าต่างกว้าง < 1000px → sidebar ยังอยู่ | ☐ | ☐ | ☐ |
| Overview v10: CPU/RAM/GPU/VRAM มีเส้นคั่น, CPU name ไม่มี `-Core Processor` | ☐ | ☐ | ☐ |
| Overview v10: Context chip เป็น `8K`/`16K` และมี Port chip หลัง Start | ☐ | ☐ | ☐ |
| Overview v10: Context in use ตรงกับ context ต่อ slot (ไม่คูณจำนวน slot) | ☐ | ☐ | ☐ |
| Overview v10: Generation speed มี grid + ตัวเลขก่อน Start และ reset ตอน Add model | ☐ | ☐ | ☐ |
| Overview v10: Stats popover เปิดชิดขวา, GPU memory bar มนหัวท้าย | ☐ | ☐ | ☐ |
| Overview v10: Stats popover เลื่อนตามเนื้อหาและถูกขอบ scroll ตัด ไม่ถูกดันเข้าจอ | ☑ | ☐ | ☐ |
| Overview v10: VRAM ใน stats strip ใช้ค่า live และตรงกับการ์ด GPU memory | ☑ | ☐ | ☐ |
| Overview v10: กด Stats ซ้ำ, คลิกนอก popover, หรือเปลี่ยน tab แล้ว popover ปิด | ☑ | ☐ | ☐ |
| Overview v10: กด Esc แล้ว Stats popover ปิด | ☑ | ☐ | ☐ |
| Multi-GPU: เลือก GPU + `Runs on` chip + memory bar ต่อ GPU | ☐ | — | — |
| Server ภายนอกไม่ถูกฆ่า | ☑ | ☐ | ☐ |
| ปิดแอประหว่างรัน → ไม่มี orphan | ☑ | ☐ | ☐ |
| เปิดแอปซ้อน → ถูกปฏิเสธ | ☑ | ☐ | ☐ |
| ปุ่ม `Open WebUI` (server รัน / ไม่รัน) | ☐ | ☐ | ☐ |
| Default Effort = `Off` → args มี `--reasoning off` | ☐ | ☐ | ☐ |
| Host 0.0.0.0: panel เตือน LAN bind; Start ครั้งแรกขึ้น LAN Binding, กด Start ครั้งที่สองเริ่ม server ได้ | ☐ | ☐ | ☐ |

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- build_server_args กับ config ว่าง → ไม่ panic
- integration tests/process_lifecycle.rs (start → poll_alive → stop, restart 5 ครั้งต้องมี child เดียว, drop runtime → child ตาย) — ต้องใช้ `llama-server` จริง จึงยังอยู่ฝั่ง manual verification
