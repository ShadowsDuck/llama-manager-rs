# 03: H-04 — Timeouts on all HTTP calls

Status: ready-for-agent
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
