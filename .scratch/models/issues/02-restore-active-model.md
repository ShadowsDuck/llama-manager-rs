# 02: Active model หลุดหลัง refresh

**What to build:** โมเดลที่ผู้ใช้เลือกอยู่ปัจจุบันไม่หลุดไปเป็น default/first เมื่อ refresh รายชื่อ และเมื่อโมเดลที่เลือกหายไปจริงระบบ fallback ไป default model ก่อน first model

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] import โมเดลใหม่ → โมเดลที่เลือกอยู่ยังถูกเลือก
- [ ] Refresh รายชื่อ → โมเดลที่เลือกอยู่ยังถูกเลือก (อ้าง path ไม่ใช่ index)
- [ ] ตั้ง default model → เปิดแอปใหม่เลือกตัวนั้น (ไม่ใช่ตัวเลือกครั้งล่าสุด)
- [ ] โมเดลที่เลือกถูกลบไปแล้ว แต่ default ยังอยู่ → fallback ไป default model
- [ ] โมเดลที่เลือกและ default หายทั้งคู่ → เลือกตัวแรก โหลด config และตั้ง snapshot ใหม่
- [ ] หลัง fallback ต้องไม่ขึ้น Unsaved Changes ปลอม และสลับโมเดลได้ทันที
- [ ] default model หายจากดิสก์ → คงค่าใน settings และแสดง `<ชื่อ> (missing)` พร้อมคำเตือน ไม่แทนที่ด้วยตัวบนสุด

## Decisions

- Refresh ยึด path ของโมเดลที่เลือกเป็นหลัก.
- Fallback order: selected → default → first.
- Fallback ต้องโหลด config ของโมเดลใหม่และรีเซ็ต dirty snapshot ด้วย.
- Default ที่หายไม่ถูกล้างหรือเขียนทับ; UI แสดงชื่อเดิมพร้อม `(missing)`.
- False dirty หลังโมเดลหายเป็นส่วนหนึ่งของ ticket นี้.
- Profiles (named) ไม่อยู่ในขอบเขต; warning นี้เทียบ model config snapshot ไม่ใช่ profile.
