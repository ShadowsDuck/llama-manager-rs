# 06: ngl slider limit for large models

**What to build:** ผู้ใช้ตั้ง -ngl เกิน 99 ได้ตามจำนวน layers ของโมเดลใหญ่ (เพิ่ม max หรือกรอกตัวเลขเอง) และรู้ความหมายของ -1/all จาก --help ของ backend ที่ติดตั้ง

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] ตั้ง -ngl เกิน 99 ได้ตามจำนวน layers ของโมเดล
- [x] ยืนยันความหมาย -1/all จาก --help ของ backend จริง
- ตรวจ backend b13171-vulkan ที่ติดตั้งแล้ว: `-ngl` รับเลขตรง ๆ, `auto` หรือ `all` (default: auto); `--help` ไม่กล่าวถึง `-1`
