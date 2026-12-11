# 04: M-02 — Threads slider clamp mismatch

**What to build:** slider max = `threads.max(16)` แต่ clamp `1.0..16.0` → 32 threads ลากเกิน 16 ไม่ได้

ใช้ค่า max เดียวกันทั้ง slider และ clamp

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)
