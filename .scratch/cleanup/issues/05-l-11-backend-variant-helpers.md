# 05: L-11 — Remove or use BackendVariantInfo helpers

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: L-11
Priority: P2
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

`BackendVariantInfo`, `default_backend_for_host` ไม่ถูกใช้

## ตำแหน่ง

`release_mgr.rs`

## แนวทาง

ลบหรือใช้งาน

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| L-11 | Low | P2 | — | S | `release_mgr.rs` | `BackendVariantInfo`, `default_backend_for_host` ไม่ถูกใช้ | ลบหรือใช้งาน |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
