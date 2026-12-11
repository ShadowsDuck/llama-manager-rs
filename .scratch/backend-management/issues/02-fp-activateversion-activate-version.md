# 02: FP-ActivateVersion — Explicit ActivateVersion

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: FP-ActivateVersion
Priority: P1
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

Explicit ActivateVersion

## Parity rows (BACKLOG §3)

| 23 | FP-ActivateVersion | `ActivateVersion` ให้ชัดเจน |
| `ActivateVersion(id)` | ⚠️ | `AppSettings.active_version` | P1 | มี field แต่ไม่มีฟังก์ชัน activate ชัดเจน (FP-ActivateVersion) |

## Acceptance criteria

- ฟีเจอร์ในแถว parity ข้างต้นเปลี่ยนสถานะจาก ❌/⚠️ เป็น ✅ ได้จริง และอัปเดตตาราง parity ใน archive นี้เมื่อเสร็จ

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
