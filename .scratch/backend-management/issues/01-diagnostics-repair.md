# 01: Diagnostics completion and RepairBackend

**What to build:** ผู้ใช้ตรวจสุขภาพ backend ที่ติดตั้งอยู่ได้ครบ (GPU runtime libs, พอร์ตว่าง, permission ของโฟลเดอร์ปลายทาง) และสั่ง RepairBackend ให้ระบบแก้ backend ที่มีปัญหาได้ โดยรวมขอบเขตของ M-13 (จำนวน checks และ README) ไว้ใน ticket นี้

**Blocked by:** None (can start immediately)

**Status:** wontfix

**Note:** ผู้ใช้ไม่ต้องการฟีเจอร์ Troubleshoot/Repair — ลบออกทั้งหมดแล้ว

- [ ] Diagnostics ตรวจ GPU runtime libs (CUDA/Vulkan) ได้
- [ ] Diagnostics ตรวจพอร์ตว่างได้
- [ ] Diagnostics ตรวจ permission ของโฟลเดอร์ปลายทางได้
- [ ] RepairBackend แก้ไข backend ที่มีปัญหาให้กลับมาใช้งานได้
- [ ] จำนวน checks และ README ของ Diagnostics ถูกต้อง (M-13)
