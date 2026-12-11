# 05: GGUF magic validation

**What to build:** ไฟล์โมเดลที่นำเข้ามาต้องมี magic GGUF ถูกต้องก่อนเข้าระบบ ไฟล์ผิดชนิดถูกปฏิเสธ และ parser ทนข้อมูลผิดรูปแบบได้โดยไม่ panic หรือจองหน่วยความจำเกินเหตุ

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] detect magic GGUF: ไฟล์ผิด → ปฏิเสธ และไฟล์ GGUF จริงผ่านการตรวจ
- [x] gguf_parser: array type ไม่รู้จัก → skip ได้ไม่ panic
- [x] gguf_parser: string length เกิน cap → error ไม่ allocate มหาศาล
