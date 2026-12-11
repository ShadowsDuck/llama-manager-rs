# 07: FP-LoRA-UI — LoRA UI: add/remove adapter and scale

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: FP-LoRA-UI
Priority: P1
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

LoRA UI: add/remove adapter and scale

## งานที่รวมเข้ามาใน ticket นี้

- M-04 (merged: LoRA UI มี handler อยู่ใน ticket นี้ ห้ามทำซ้ำ)

## Parity rows (BACKLOG §3)

| 19 | FP-LoRA-UI | LoRA UI (เพิ่ม/ลบ adapter + scale) |
| M-04 | Medium | P1 | — | S | `ui/models.rs` | LoRA UI ไม่มี handler เพิ่ม/ลบ/scale (panel แสดง read-only + preserve on save) | เชื่อม handler; ดู FP-LoRA-UI |
| **LoRA UI** (เพิ่ม/ลบ adapter + scale) | ❌ | `ui/models.rs` Adapters | P1 | FP-LoRA-UI / M-04 — panel แสดงรายการ read-only และ preserve ค่าเดิมเมื่อ Save; เพิ่ม/ลบ/scale ยังไม่ทำ |

## Acceptance criteria

- ฟีเจอร์ในแถว parity ข้างต้นเปลี่ยนสถานะจาก ❌/⚠️ เป็น ✅ ได้จริง และอัปเดตตาราง parity ใน archive นี้เมื่อเสร็จ

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
