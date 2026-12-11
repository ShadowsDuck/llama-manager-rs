# 02: L-03 — Unique temp filenames in gguf_parser tests

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: L-03
Priority: P2
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

temp filename คงที่

## ตำแหน่ง

`gguf_parser.rs` test

## แนวทาง

ใช้ unique temp name

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| L-03 | Low | P2 | — | S | `gguf_parser.rs` test | temp filename คงที่ | ใช้ unique temp name |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- gguf_parser ใช้ unique temp file ต่อ test (L-03)
