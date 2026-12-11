# 03: FP-Uninstall-All — Uninstall all backends: repair variant remainder

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: FP-Uninstall-All
Priority: P1
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

Uninstall all backends: repair variant remainder

## Parity rows (BACKLOG §3)

| 21 | FP-Uninstall-All | Uninstall all backends (verify แล้ว บน Windows) + repair variant |
| `UninstallAllBackends()` | ⚠️ | `backend_actions::uninstall_all_backends` | P1 | stop→ลบ→สรุปผล verify แล้ว (Windows); `repairVariantForHost` ยังไม่มี (FP-Uninstall-All) |
| `repairVariantForHost(configured)` | ❌ | — | P1 | FP-Uninstall-All |

## Acceptance criteria

- ฟีเจอร์ในแถว parity ข้างต้นเปลี่ยนสถานะจาก ❌/⚠️ เป็น ✅ ได้จริง และอัปเดตตาราง parity ใน archive นี้เมื่อเสร็จ

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
