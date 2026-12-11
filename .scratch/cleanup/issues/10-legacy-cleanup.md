# 10: Legacy Go/MyGo cleanup

**What to build:** ไฟล์โปรเจกต์เก่า Go/MyGo ถูกย้ายออกจากพื้นที่หลักของ repo ตามขั้นตอน cleanup ที่ตกลงไว้ โดย Rust app ยัง build และทำงานได้เหมือนเดิม

**Blocked by:** Cleanup preconditions (formerly in CLEANUP_PLAN.md; see git history)

**Status:** ready-for-agent

- [ ] ไฟล์ legacy ถูกย้ายออกนอกพื้นที่หลักตามขั้นตอนที่ตกลง
- [ ] cargo build และแอปยังทำงานได้หลังย้าย
- [ ] ไม่มีโค้ด Rust อ้างถึงไฟล์ที่ย้ายไปแล้ว
