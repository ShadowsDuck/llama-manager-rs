# 03: ค่า 0 ใน sampling ถูก omit

**What to build:** การตั้งค่า sampling เป็น 0 (เช่น temperature 0 เพื่อ greedy) ส่งไปถึง server จริง แทนที่จะถูก omit จน server ใช้ค่า default

**Blocked by:** None (can start immediately)

**Status:** resolved

- ค่าที่ส่ง 0 ให้จริง: --temp, --top-p, --top-k, --min-p, --repeat-last-n (typical-p และ repeat-penalty ที่ 0 ยัง omit เพราะ --help ไม่ระบุความหมายของ 0 สำหรับสองค่านี้)
- [x] ตั้ง temp 0 → request ใช้ greedy จริง
- ยืนยันแล้ว: launch args มี --temp 0.00 และ generation_settings.temperature = 0.0 จาก server จริง (token อาจยังต่างกันบ้างจาก GPU nondeterminism)
- [x] sampling = 0 → argument ยังถูกส่ง
