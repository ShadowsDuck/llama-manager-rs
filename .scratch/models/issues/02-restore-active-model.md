# 02: H-10 — Active model หลุดหลัง refresh

**What to build:** ดาวน์โหลด/import เสร็จ → โมเดลที่ผู้ใช้เลือกถูก reset เป็น default/first

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] import โมเดลใหม่ → โมเดลที่เลือกอยู่ยังถูกเลือก
- [ ] ตั้ง default model → เปิดแอปใหม่เลือกตัวนั้น


## แนวทางแก้

1. เก็บ path ที่เลือกไว้ก่อน refresh แล้วพยายาม restore
2. ถ้าไม่มีแล้ว → fallback ตาม `app_settings.default_model` → first
3. `default_model_select` ต้องสะท้อน `app_settings.default_model` จริง
