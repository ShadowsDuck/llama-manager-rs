# 03: H-07 — Subscription leak ใน Releases

Status: ready-for-agent
Blocked by: None (can start immediately)
Backlog ID: H-07
Priority: P1
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

**ตำแหน่ง**
- `src/backend_actions.rs` — `fetch_releases_async()` (สร้าง `SelectState` ต่อแถว)
- `src/models.rs` — `ReleaseEntry` เก็บ `Entity<SelectState<...>>` และ `_subscriptions`

**อาการ**
refresh releases หลายครั้ง → subscription เก่าไม่ถูก drop → memory โต + `row_idx` ชี้ผิดแถว

**แนวทางแก้**
1. เก็บ subscription ต่อ entry แล้ว drop เมื่อ entry ถูกแทนที่
2. หรือใช้ subscription ระดับ list ตัวเดียว + map ด้วย id
3. หลีกเลี่ยงการเก็บ `Entity<SelectState>` ใน data model — เก็บเฉพาะค่าที่เลือก

**Acceptance criteria**
- refresh 10 ครั้ง → จำนวน subscription คงที่
- เลือก variant ในแถวที่ N → ตรงกับแถวนั้นเสมอ

---

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
