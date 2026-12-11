# 05: M-07 — GGUF magic validation

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: M-07
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

ไม่ตรวจ magic `GGUF` → ไฟล์ผิดชนิดหลุดเข้าไป

## ตำแหน่ง

`models_mgr.rs`, `server_mgr.rs`

## แนวทาง

อ่าน 4 bytes แรก เทียบ `GGUF`

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-07 | Medium | P1 | — | S | `models_mgr.rs`, `server_mgr.rs` | ไม่ตรวจ magic `GGUF` → ไฟล์ผิดชนิดหลุดเข้าไป | อ่าน 4 bytes แรก เทียบ `GGUF` |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- detect magic GGUF: ไฟล์ผิด → ปฏิเสธ (M-07)
- gguf_parser: array type ไม่รู้จัก → skip ได้ไม่ panic
- gguf_parser: string length เกิน cap → error ไม่ allocate มหาศาล
