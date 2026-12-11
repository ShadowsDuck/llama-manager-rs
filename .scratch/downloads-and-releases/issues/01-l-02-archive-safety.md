# 01: L-02 — Archive extraction safety and size limit

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: L-02
Priority: P2
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

ไม่มี size limit / zip-bomb, path traversal

## ตำแหน่ง

`release_mgr.rs` — `extract_archive()`

## แนวทาง

**ทำแล้วคู่กับ C-03 (pending user verify):** เก็บโครงสร้าง dir, ปฏิเสธ absolute/`..`, จำกัด 8 GiB + 20,000 entries (copy ของ symlink/hardlink นับในงบเดียวกัน), link ต้องชี้ใน dest เท่านั้น

## Acceptance criteria

- ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## Source row (BACKLOG §2.3)

| L-02 | Low | P2 | C-03 | S | `release_mgr.rs` — `extract_archive()` | ไม่มี size limit / zip-bomb, path traversal | **ทำแล้วคู่กับ C-03 (pending user verify):** เก็บโครงสร้าง dir, ปฏิเสธ absolute/`..`, จำกัด 8 GiB + 20,000 entries (copy ของ symlink/hardlink นับในงบเดียวกัน), link ต้องชี้ใน dest เท่านั้น |

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
