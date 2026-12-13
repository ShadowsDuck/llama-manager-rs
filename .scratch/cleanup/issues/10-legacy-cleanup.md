# 10: Legacy Go/MyGo cleanup

**What to build:** ไฟล์โปรเจกต์เก่า Go/MyGo ถูกย้ายออกจากพื้นที่หลักของ repo ตามขั้นตอน cleanup ที่ตกลงไว้ โดย Rust app ยัง build และทำงานได้เหมือนเดิม

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] ไฟล์ legacy ถูกลบถาวรออกจาก repo ตามที่ user เลือก (git rm, กู้คืนได้จาก git history)
- [ ] cargo build และแอปยังทำงานได้หลังย้าย (pending user verify — build ผ่าน, แอปเปิดติด)
- [x] ไม่มีโค้ด Rust อ้างถึงไฟล์ที่ย้ายไปแล้ว
