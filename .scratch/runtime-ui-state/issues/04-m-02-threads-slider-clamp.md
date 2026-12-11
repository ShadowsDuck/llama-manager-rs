# 04: M-02 — Threads slider clamp mismatch

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-02
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

slider max = `threads.max(16)` แต่ clamp `1.0..16.0` → 32 threads ลากเกิน 16 ไม่ได้

## ตำแหน่ง

`main.rs` — slider + subscriber

## แนวทาง

ใช้ค่า max เดียวกันทั้ง slider และ clamp

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-02 | Medium | P1 | — | S | `main.rs` — slider + subscriber | slider max = `threads.max(16)` แต่ clamp `1.0..16.0` → 32 threads ลากเกิน 16 ไม่ได้ | ใช้ค่า max เดียวกันทั้ง slider และ clamp |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
