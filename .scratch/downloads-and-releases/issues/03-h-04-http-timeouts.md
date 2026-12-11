# 03: H-04 — Timeouts on all HTTP calls

Status: resolved
Blocked by: None (can start immediately)
Backlog ID: H-04
Priority: P0
Effort: S
Backlog status at migration: TODO
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

**ตำแหน่ง**
ทุกจุดที่เรียก `ureq`:
- `models_mgr::fetch_hf_repo_ggufs`, `download_model_with_progress`
- `release_mgr::fetch_github_releases`, `download_and_install_release`
- `server_mgr::run_troubleshoot_checks`

**ผลกระทบ**
task ค้าง indefinite, UI ค้างสถานะ loading, cancel ไม่ทำงาน

**แนวทางแก้**
1. ตั้ง `timeout_connect` + `timeout_read` (เช่น 10s / 60s; download ใช้ read timeout ยาวขึ้น)
2. surface error กลับ UI ทุกครั้ง
3. download ที่ยาว ต้องยัง cancel ได้ระหว่างรอ

**Acceptance criteria**
- เน็ตหลุด → error ภายในเวลาที่กำหนด ไม่ค้างตลอดไป

---

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)
- 2026-12-11: Implemented โดย agent เพิ่ม http_agent ใน backend/download.rs: timeout_connect 10s ทุกจุด timeout_read 60s สำหรับ API fetch (fetch_hf_repo_ggufs, fetch_github_releases) และ 120s สำหรับ download ผ่าน download_to_part ตัวเดิมที่ download_model_with_progress และ download_and_install_release ใช้ร่วมกัน ส่วน download_to_part คืน "Download cancelled" ถ้า cancel ถูกตั้งอยู่ตอนที่ read/call พังจาก timeout แล้ว (cancel ระหว่าง stall จึงมีผลช้าสุดเท่า read timeout คือ 120s สำหรับ download ไม่ใช่ทันที เพราะ thread บล็อกอยู่ใน read ของ ureq จนกว่า timeout จะครบ)
- 2026-12-11: Agent-verified: cargo test 56 ตัวผ่าน (เพิ่ม unit test ใน backend/download.rs: stalled_body_errors_instead_of_hanging, cancel_during_stall_returns_cancelled, cancel_before_headers_returns_cancelled, http_agents_carry_connect_and_read_timeouts) cargo check/clippy ได้ baseline เดิมไม่มี warning ใหม่ fmt ไม่เพิ่ม diff จาก baseline และ build ผ่าน เปิดแอพใหม่ไว้ที่ PID 1028
- 2026-12-11: ขอบเขตต่างจาก ticket: server_mgr::run_troubleshoot_checks ปัจจุบันไม่มี HTTP call (เช็คพอร์ตด้วย TcpListener::bind อย่างเดียว) จึงไม่มีจุดต้องใส่ timeout ส่วนโค้ดโหลดโมเดลใน models_mgr ตอนนี้เข้าไม่ถึงจาก GUI เพราะปุ่มสลับ Installed/Discover ถูกวาดเฉพาะในหน้า Discover เอง (default เปิด Installed เสมอ) โค้ดส่วนนั้นใส่ timeout ไว้แล้วแต่ทำ GUI verify ได้เฉพาะหน้า Releases เท่านั้น — รอ user verify ตาม TESTING.md
- 2026-12-11: GUI verify โดย user (reported by user): ขั้น 1 ตัดเน็ตกลางดาวน์โหลด release ได้ error ภายใน stall timeout ไม่ค้าง loading (ผ่าน); ขั้น 3 ตอนเน็ตดับ (DNS fail: resolve dns name 'github.com:443': No such host is known. (os error 11001)) ได้ error toast ทันที ไม่ค้าง (ผ่าน) ฝั่ง agent ตรวจซ้ำว่าไม่มี connection พอร์ต 443 ค้างอยู่หลัง error
- 2026-12-11: ขั้น 2 cancel ระหว่างโหลด: รอบแรกได้ 2 toast (Cancelling คู่กับ Install Failed/Download cancelled) แก้ suppressed error toast ใน commit 1ace62b แล้วยังเจอเคสซ้อนตอนกด cancel จังหวะโหลดเสร็จพอดี (Cancelling คู่กับ Runtime Installed) แก้ย้าย toast ไปยิงตามผลจริงใน commit 99f9238 แล้ว user re-verify ผ่าน (reported by user) — commit ปิดงาน: 831b8a3, be94926, 1ace62b, 99f9238


## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| H-04: ตัดเน็ตกลางดาวน์โหลด release → error ภายใน stall timeout ไม่ค้าง loading และ `.part` อยู่; กด Cancel ระหว่างโหลด → หยุด; เปิดหน้า Releases ตอนเน็ตดับ → error toast ไม่ค้าง loading | ☑ | ☐ | ☐ |
