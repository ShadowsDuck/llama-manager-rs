# 03: M-01 — Relative mod time formatting

**What to build:** แสดง `20000d ago` แทน `2d ago`

ใช้ `SystemTime::now().duration_since(mtime)` แล้ว format relative

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- format_mod_time: mtime = now - 2 days → "2d ago" (M-01)
