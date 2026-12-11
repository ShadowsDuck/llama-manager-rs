# 06: M-14 — HF repo fetch with blobs sizes and mmproj filtering

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-14
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

ไม่ใส่ `?blobs=true` → ขนาด "Unknown", list รวม mmproj

## ตำแหน่ง

`models_mgr.rs` — `fetch_hf_repo_ggufs()`

## แนวทาง

ใช้ tree API พร้อม `blobs=true`, กรอง `.gguf`

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-14 | Medium | P1 | — | S | `models_mgr.rs` — `fetch_hf_repo_ggufs()` | ไม่ใส่ `?blobs=true` → ขนาด "Unknown", list รวม mmproj | ใช้ tree API พร้อม `blobs=true`, กรอง `.gguf` |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
