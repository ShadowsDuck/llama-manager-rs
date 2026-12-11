# 06: M-03 — ngl slider limit for large models

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-03
Priority: P2
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

`-ngl` slider max 99 → โมเดล >99 layers offload ไม่เต็ม

## ตำแหน่ง

`main.rs`, `ui/models.rs`

## แนวทาง

เพิ่ม max หรือ numeric input; เช็ก `--help` ว่า `-1`/`all` หมายถึงอะไร

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-03 | Medium | P2 | — | S | `main.rs`, `ui/models.rs` | `-ngl` slider max 99 → โมเดล >99 layers offload ไม่เต็ม | เพิ่ม max หรือ numeric input; เช็ก `--help` ว่า `-1`/`all` หมายถึงอะไร |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
