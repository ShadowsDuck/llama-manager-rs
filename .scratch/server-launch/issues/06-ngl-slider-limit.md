# 06: ngl slider limit for large models

**What to build:** ผู้ใช้ตั้ง -ngl เกิน 99 ได้ตามจำนวน layers ของโมเดลใหญ่ (เพิ่ม max หรือกรอกตัวเลขเอง) และรู้ความหมายของ -1/all จาก --help ของ backend ที่ติดตั้ง

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] ตั้ง -ngl เกิน 99 ได้ตามจำนวน layers ของโมเดล
- ผู้ใช้ยืนยันผ่าน GUI: Manual แตะ -ngl 999 ได้ และ Auto ส่ง -ngl all โดย server เปิดติดและตอบ /health ok (ตรวจ process จริงแล้ว)
- ภายหลังผู้ใช้เลือกลดเพดาน slider กลับเป็น 99 และให้ Manual อยู่ที่ 0 ได้โดยไม่สลับเป็น CPU only (custom+0 ยังเปิดเป็น CPU-only ตอน launch เหมือนเดิม)
- [x] ยืนยันความหมาย -1/all จาก --help ของ backend จริง
- ตรวจ backend b13171-vulkan ที่ติดตั้งแล้ว: `-ngl` รับเลขตรง ๆ, `auto` หรือ `all` (default: auto); `--help` ไม่กล่าวถึง `-1`
