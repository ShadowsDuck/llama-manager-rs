# 04: M-06 — Delete model confirmation and error handling

Status: ready-for-human
Blocked by: None (can start immediately)
Backlog ID: M-06
Priority: P1
Effort: S
Backlog status at migration: TODO
Note: แก้โค้ดแล้ว รอผู้ใช้ตรวจ GUI (pending user verify) ตาม BACKLOG เดิม
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

`delete_model` ignore error → toast "Model Removed" เสมอ

## ตำแหน่ง

`ui/models.rs`

## แนวทาง

ตรวจ `Result` แล้วแสดง error — **แก้แล้ว (Phase 2, pending user verify):** confirmation dialog ก่อนลบ + toast error จริงเมื่อลบไม่ได้

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| M-06 | Medium | P1 | — | S | `ui/models.rs` | `delete_model` ignore error → toast "Model Removed" เสมอ | ตรวจ `Result` แล้วแสดง error — **แก้แล้ว (Phase 2, pending user verify):** confirmation dialog ก่อนลบ + toast error จริงเมื่อลบไม่ได้ |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Models: ลบโมเดล → dialog ยืนยันระบุชื่อไฟล์ (external = unlink ไม่ลบไฟล์จริง); ยกเลิกแล้วไฟล์ยังอยู่; ลบไม่ได้ → error toast จริง | ☐ | ☐ | ☐ |
