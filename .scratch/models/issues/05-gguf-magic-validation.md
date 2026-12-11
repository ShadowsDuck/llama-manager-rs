# 05: M-07 — GGUF magic validation

**What to build:** ไม่ตรวจ magic `GGUF` → ไฟล์ผิดชนิดหลุดเข้าไป

อ่าน 4 bytes แรก เทียบ `GGUF`

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ทำตามแนวทางข้างต้นเสร็จ และตรวจด้วยวิธีตาม workflow ของ repo (agent checks + ผู้ใช้ตรวจ GUI เมื่อเกี่ยวกับ UI)

## โควตาเทสที่เกี่ยว (migrated from TESTING.md)

- detect magic GGUF: ไฟล์ผิด → ปฏิเสธ (M-07)
- gguf_parser: array type ไม่รู้จัก → skip ได้ไม่ panic
- gguf_parser: string length เกิน cap → error ไม่ allocate มหาศาล
