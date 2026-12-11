# 08: M-12 — Physical core count detection

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-12
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

`cores = threads / 2` ผิดบน CPU ไม่มี SMT

## ตำแหน่ง

`hardware.rs`

## แนวทาง

ใช้ `num_cpus::get_physical()` หรือ WMI `NumberOfCores`

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-12 | Medium | P1 | — | S | `hardware.rs` | `cores = threads / 2` ผิดบน CPU ไม่มี SMT | ใช้ `num_cpus::get_physical()` หรือ WMI `NumberOfCores` |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
