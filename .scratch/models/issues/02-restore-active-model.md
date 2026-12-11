# 02: Active model หลุดหลัง refresh

**What to build:** โมเดลที่ผู้ใช้เลือกอยู่ปัจจุบันไม่หลุดไปเป็น default/first เมื่อ refresh รายชื่อ และเมื่อโมเดลที่เลือกหายไปจริงระบบ fallback ไป default model ก่อน first model

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] import โมเดลใหม่ → โมเดลที่เลือกอยู่ยังถูกเลือก
- [ ] ตั้ง default model → เปิดแอปใหม่เลือกตัวนั้น
- [ ] โมเดลที่เลือกถูกลบไปแล้ว → fallback ไป default model ก่อน first model
