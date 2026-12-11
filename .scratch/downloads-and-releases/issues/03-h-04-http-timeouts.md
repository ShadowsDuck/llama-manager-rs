# 03: H-04 — Timeouts on all HTTP calls

Status: ready-for-human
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
