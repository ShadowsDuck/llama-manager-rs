# 03: M-01 — Relative mod time formatting

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-01
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

แสดง `20000d ago` แทน `2d ago`

## ตำแหน่ง

`models_mgr.rs` — `format_mod_time()`

## แนวทาง

ใช้ `SystemTime::now().duration_since(mtime)` แล้ว format relative

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-01 | Medium | P1 | — | S | `models_mgr.rs` — `format_mod_time()` | แสดง `20000d ago` แทน `2d ago` | ใช้ `SystemTime::now().duration_since(mtime)` แล้ว format relative |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- format_mod_time: mtime = now - 2 days → "2d ago" (M-01)
