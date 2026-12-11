# 07: M-11 — Unknown VRAM when nvidia-smi fails

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-11
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

`nvidia-smi` ล้ม → VRAM hardcode "12 GB"

## ตำแหน่ง

`hardware.rs` — `detect_windows()`

## แนวทาง

คืน "Unknown" หรือ query WMI/DXGI

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-11 | Medium | P1 | — | S | `hardware.rs` — `detect_windows()` | `nvidia-smi` ล้ม → VRAM hardcode "12 GB" | คืน "Unknown" หรือ query WMI/DXGI |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
