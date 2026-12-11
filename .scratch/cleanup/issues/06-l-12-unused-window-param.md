# 06: L-12 — Remove unused _window parameter

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: L-12
Priority: P2
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

param `_window` ไม่ได้ใช้

## ตำแหน่ง

`main.rs` — `nav_button`

## แนวทาง

ลบ param

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| L-12 | Low | P2 | — | S | `main.rs` — `nav_button` | param `_window` ไม่ได้ใช้ | ลบ param |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
