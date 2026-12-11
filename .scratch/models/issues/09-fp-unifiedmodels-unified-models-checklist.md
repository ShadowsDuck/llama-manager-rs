# 09: FP-UnifiedModels — Unified Models view: remaining verification checklist

Status: ready-for-human
Blocked by: None (can start immediately)
Backlog ID: FP-UnifiedModels
Priority: P1
Backlog status at migration: TODO
Note: เฟสหลักเสร็จและใช้จริง เหลือเช็คลิสต์ GUI ใน TESTING.md
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

Unified Models view: remaining verification checklist

## Parity rows (BACKLOG §3)

| **Unified Models view** (catalog + Model settings panel + Discover) | ⚠️ | `ui/models.rs` | P1 | FP-UnifiedModels — Phase 1–2B เสร็จและใช้จริง (`Tab::Configuration` ลบแล้ว, per-model config ชนะตอน Start, H-13 เตือน LAN bind); หน้า Models ปัจจุบันใช้ simple Table (Name flex เต็มการ์ด, คลิกแถวเลือกตาม path, หัวตารางคลิกเรียงได้), Profiles card แสดงแถว Default จาก config ที่ Save, panel มี groups/Advanced + memory estimate/Fit to VRAM/search settings/command preview; รอบล่าสุด: hover แถวเต็มแถว+มุมโค้ง, คลิก padding ในเซลล์ได้, dialog ลบอยู่กลางจอ, ไม่มีปุ่ม Refresh ในการ์ด Models; รอบล่าสุด user verify แล้ว: hover เต็มแถว, dialog กลางจอ, ไม่มีปุ่ม Refresh, Status เป็นข้อความ+จุด; เหลือเช็คลิสต์เก่าใน TESTING.md ที่ยังไม่ตรวจ — งานค้างดู plan §สถานะ/งานค้าง |

## Acceptance criteria

- ฟีเจอร์ในแถว parity ข้างต้นเปลี่ยนสถานะจาก ❌/⚠️ เป็น ✅ ได้จริง และอัปเดตตาราง parity ใน archive นี้เมื่อเสร็จ

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
