# 04: Download retry with backoff

**What to build:** การดาวน์โหลดที่สะดุดกลางทางลองใหม่เองอัตโนมัติสูงสุด 3 ครั้งแบบ exponential backoff โดยรักษาไฟล์ .part ไว้ resume ต่อได้ และแจ้ง error เมื่อครบจำนวนครั้งแล้วยังไม่สำเร็จ

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] retry อัตโนมัติสูงสุด 3 ครั้งแบบ exponential backoff (ลองใหม่ 3 ครั้งหลังครั้งแรก รวมสูงสุด 4 attempts)
- [x] ไฟล์ .part คงอยู่ระหว่าง retry และ resume ต่อได้
- [ ] ครบ 3 ครั้งแล้วยังไม่สำเร็จ → error ที่ผู้ใช้เห็น (pending user verify)
