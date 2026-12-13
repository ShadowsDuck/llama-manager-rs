# 04: Single /STACK setting

**What to build:** ค่าตั้ง /STACK ของ Windows build ถูกกำหนดจากจุดเดียว ไม่มีการตั้งซ้ำที่อาจขัดแย้งกัน

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] มีจุดกำหนด /STACK เพียงจุดเดียว (build.rs เท่านั้น, ตรวจ PE stack reserve = 8388608)
- [x] build ใช้ค่า stack ตรงตามที่กำหนด
