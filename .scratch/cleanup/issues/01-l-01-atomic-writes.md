# 01: L-01 — Atomic file writes

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: L-01
Priority: P2
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

เขียนไฟล์ non-atomic

## ตำแหน่ง

`settings.rs`, `server_mgr.rs`, `models_mgr.rs`

## แนวทาง

เขียน `.tmp` แล้ว rename

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| L-01 | Low | P2 | — | S | `settings.rs`, `server_mgr.rs`, `models_mgr.rs` | เขียนไฟล์ non-atomic | เขียน `.tmp` แล้ว rename |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
