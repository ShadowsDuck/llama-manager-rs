# 09: Manual verification checklist

**What to build:** รวมแถว manual verification ของพื้นที่ runtime/UI state และที่เก็บข้อมูลแอปที่ยังต้องตรวจโดยผู้ใช้ไว้ในที่เดียว เพื่อไล่ตรวจตามแพลตฟอร์มจนครบ

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] เปลี่ยน app data dir + restart (C-05) (Windows: ☑, Linux: ☐, macOS: ☐)
- [ ] ลบ app data dir แล้วเปิดแอป → ใช้ default + toast, dir เดิมไม่ถูกสร้าง (C-05) (Windows: ☑, Linux: ☐, macOS: ☐)
- [ ] Overview v10: Console logs เปลี่ยนตาม instance ที่เลือก (Windows: ☐, Linux: ☐, macOS: ☐)
- [ ] โควตาเทส: save → load round-trip ทุก field ของ settings
