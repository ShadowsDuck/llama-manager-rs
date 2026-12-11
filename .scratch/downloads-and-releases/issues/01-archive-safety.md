# 01: Archive extraction safety and size limit

**What to build:** การแตกไฟล์ release archive ปลอดภัยทุกชนิด: ปฏิเสธ absolute path และ path traversal จำกัดขนาดรวมและจำนวน entry กัน zip-bomb (นับ symlink/hardlink ในงบเดียวกัน) บังคับให้ link ชี้ภายในโฟลเดอร์ปลายทางเท่านั้น และเก็บโครงสร้างโฟลเดอร์เดิมไว้เมื่อแตกไฟล์

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] แตกไฟล์ที่มี ../ หรือ absolute path ถูกปฏิเสธ
- [ ] เกิน 8 GiB หรือเกิน 20,000 entries ถูกปฏิเสธ
- [ ] symlink/hardlink ไม่ชี้หลุดออกนอก dest
- [ ] แตกไฟล์ปกติแล้วโครงสร้างโฟลเดอร์และตำแหน่ง llama-server ถูกต้อง
