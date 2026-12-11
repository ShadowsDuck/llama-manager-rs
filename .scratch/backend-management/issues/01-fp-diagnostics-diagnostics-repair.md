# 01: FP-Diagnostics — Diagnostics completion and RepairBackend

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: FP-Diagnostics
Priority: P1
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

Diagnostics completion and RepairBackend

## งานที่รวมเข้ามาใน ticket นี้

- M-13 (merged: จำนวน checks และ README ใน ticket นี้)

## Parity rows (BACKLOG §3)

| 20 | FP-Diagnostics | Diagnostics ครบ + `RepairBackend` |
| `RepairBackend(action)` | ❌ | — | P1 | FP-Diagnostics |
| ตรวจ GPU runtime libs (CUDA/Vulkan) | ❌ | — | P1 | FP-Diagnostics |
| ตรวจ port ว่าง | ❌ | — | P1 | FP-Diagnostics |
| ตรวจ permission ของโฟลเดอร์ | ❌ | — | P1 | FP-Diagnostics |
| `RepairBackend` (auto-fix) | ❌ | — | P1 | FP-Diagnostics |

## Acceptance criteria

- ฟีเจอร์ในแถว parity ข้างต้นเปลี่ยนสถานะจาก ❌/⚠️ เป็น ✅ ได้จริง และอัปเดตตาราง parity ใน archive นี้เมื่อเสร็จ

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
