# 08: M-12 — Physical core count detection

**What to build:** `cores = threads / 2` ผิดบน CPU ไม่มี SMT

ใช้ `num_cpus::get_physical()` หรือ WMI `NumberOfCores`

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)
