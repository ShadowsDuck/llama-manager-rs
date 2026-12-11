# 06: M-09 — Cross-platform folder opener

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-09
Priority: P2
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

ใช้ `explorer` อย่างเดียว → Linux/macOS ใช้ไม่ได้

## ตำแหน่ง

`ui/settings.rs`

## แนวทาง

แยก opener ตาม OS (`open`, `xdg-open`, `explorer`)

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-09 | Medium | P2 | — | S | `ui/settings.rs` | ใช้ `explorer` อย่างเดียว → Linux/macOS ใช้ไม่ได้ | แยก opener ตาม OS (`open`, `xdg-open`, `explorer`) |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
