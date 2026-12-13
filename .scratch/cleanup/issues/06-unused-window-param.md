# 06: Remove unused _window parameter

**What to build:** พารามิเตอร์ _window ที่ไม่ได้ใช้ถูกถอดออกจน signature สะท้อนการใช้งานจริง

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] ไม่มี _window ที่ไม่ถูกใช้เหลืออยู่ (ยกเว้น paint() ใน overview.rs ที่ trait บังคับ signature)
- [x] โค้ดที่เรียกใช้ยังทำงานเหมือนเดิมทุกจุด
