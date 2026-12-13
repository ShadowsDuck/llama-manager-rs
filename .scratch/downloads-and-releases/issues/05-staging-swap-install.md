# 05: ติดตั้ง release แบบ staging แล้ว swap ทับตัวเดิม

**What to build:** ผู้ใช้ติดตั้ง release ได้โดยตัวใหม่ถูกโหลดและแตกไฟล์ใน staging folder ก่อน แล้วจึงย้ายเข้า backends/<version> ถ้ากลางทางพังหรือกด Cancel ต้องไม่มี staging ตกค้างและ backend ตัวเดิมที่เคยติดตั้งไว้ใช้ได้เหมือนเดิม และถ้า cudart ของ variant CUDA โหลดหรือแตกพลาด install ต้องล้มเหลวแทนที่จะรายงานสำเร็จ

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] ติดตั้ง release ปกติสำเร็จและ Start ได้ (ผู้ใช้ verify ผ่าน 2026-12-14, reported by user)
- [x] Cancel ระหว่างโหลดแล้ว backend เดิมยัง Start ได้ และไม่มีโฟลเดอร์ staging ตกค้าง (ผู้ใช้ verify ผ่าน + agent เช็กโฟลเดอร์แล้ว 2026-12-14)
- [x] swap_staging_into_place ย้าย staging เข้า backends/<version> ให้ (unit test ผ่าน, agent-verified)

หมายเหตุการปิดงาน 2026-12-14 (ตามคำสั่งผู้ใช้): ปุ่ม Install ในหน้า Releases มีเฉพาะแถว tag+variant ที่ยังไม่ติดตั้ง (llama-manager-rs/src/ui/releases.rs:324) จึงไม่มี UI path ไปถึงการ reinstall ทับเวอร์ชันเดิมหรือทับตัวที่กำลังรันอยู่ — ลบ guard กัน reinstall และสาขาลบโฟลเดอร์ปลายทางเดิมตอน swap ออกหมดแล้ว acceptance เดิมเรื่อง swap ทับโฟลเดอร์เดิมและบล็อกตัวที่กำลังรันอยู่ปิดด้วยเหตุนี้ ส่วน cudart พังแล้วยังเป็น fatal ในโค้ดตาม Go แต่ไม่ได้ทำ GUI-verify (จำลองยากจากหน้าจอ) ปิดตามคำสั่งผู้ใช้เช่นกัน
