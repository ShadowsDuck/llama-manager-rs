# 07: FP-Import — Hardlink/symlink import and drag-and-drop

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: FP-Import
Priority: P1
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

Hardlink/symlink import and drag-and-drop

## Parity rows (BACKLOG §3)

| 22 | FP-Import | hardlink/symlink import + drag-and-drop |
| **hardlink / symlink import** (`createSymlink`) | ❌ | — | P1 | FP-Import |
| **Drag-and-drop import** | ❌ | — | P1 | FP-Import |

## Acceptance criteria

- ฟีเจอร์ในแถว parity ข้างต้นเปลี่ยนสถานะจาก ❌/⚠️ เป็น ✅ ได้จริง และอัปเดตตาราง parity ใน archive นี้เมื่อเสร็จ

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Import GGUF จาก path ภายนอก | ☐ | ☐ | ☐ |
