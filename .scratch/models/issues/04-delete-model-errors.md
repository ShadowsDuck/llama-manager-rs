# 04: Delete model confirmation and error handling

**What to build:** การลบโมเดลต้องผ่าน dialog ยืนยันที่ระบุชื่อไฟล์ก่อนลบเสมอ และลบไม่ได้ต้องแสดง error จริงแทนการแจ้งว่า Model Removed ทั้งที่ไฟล์ยังอยู่

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] ลบโมเดลมี dialog ยืนยันระบุชื่อไฟล์ก่อนทุกครั้ง
- [ ] ลบไม่ได้ → toast error จริง ไม่ใช่ Model Removed
- [ ] ยกเลิก dialog แล้วไฟล์ยังอยู่
