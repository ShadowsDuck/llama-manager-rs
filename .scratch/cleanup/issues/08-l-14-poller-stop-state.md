# 08: L-14 — Explicit poller stop state

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: L-14
Priority: P2
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

poller หยุดเมื่อ `snap.is_none()`

## ตำแหน่ง

`backend_actions.rs`

## แนวทาง

ใช้สถานะ explicit แทน

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| L-14 | Low | P2 | — | S | `backend_actions.rs` | poller หยุดเมื่อ `snap.is_none()` | ใช้สถานะ explicit แทน |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
