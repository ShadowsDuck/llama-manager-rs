# 05: Manual verification checklist

**What to build:** รวมแถว manual verification ของพื้นที่การจัดการ backend (ติดตั้ง/ถอน/สลับ variant) ที่ยังต้องตรวจโดยผู้ใช้ไว้ในที่เดียว เพื่อไล่ตรวจตามแพลตฟอร์มจนครบ

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ติดตั้ง release `.zip` (Windows: ☑, Linux: —, macOS: —)
- [ ] Uninstall backend ขณะ server รัน (C-02) (Windows: ☑, Linux: ☐, macOS: ☐)
- [ ] Uninstall All backends (toast + refresh) (Windows: ☑, Linux: ☐, macOS: ☐)
- [ ] Uninstall ตอน `.exe` ถูก process อื่นล็อก → error จริง + path (Windows: ☑, Linux: ☐, macOS: ☐)
- [ ] สลับ CUDA/Vulkan/CPU (C-04) (Windows: ☑, Linux: ☐, macOS: —)
- [ ] โควตาเทส: uninstall: ลบ dir จริง / error เมื่อไม่มีสิทธิ์
