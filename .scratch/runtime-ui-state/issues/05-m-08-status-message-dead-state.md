# 05: M-08 — Resolve dead status_message state

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-08
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

`status_message` เป็น dead state ไม่ถูก render

## ตำแหน่ง

`main.rs` field, set หลายจุดใน `backend_actions.rs`

## แนวทาง

แสดงใน topbar/status bar หรือลบทิ้ง

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-08 | Medium | P1 | — | S | `main.rs` field, set หลายจุดใน `backend_actions.rs` | `status_message` เป็น dead state ไม่ถูก render | แสดงใน topbar/status bar หรือลบทิ้ง |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
