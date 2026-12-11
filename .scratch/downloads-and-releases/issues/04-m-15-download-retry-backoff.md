# 04: M-15 — Download retry with backoff

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-15
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

download ไม่มี retry/backoff

## ตำแหน่ง

`models_mgr.rs`, `release_mgr.rs`

## แนวทาง

retry 3 ครั้ง exponential, รักษา `.part`

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-15 | Medium | P1 | — | S | `models_mgr.rs`, `release_mgr.rs` | download ไม่มี retry/backoff | retry 3 ครั้ง exponential, รักษา `.part` |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
