# 10: แจ้งสาเหตุเมื่อ server instance ตายก่อน Ready

**What to build:** ผู้ใช้เห็นสาเหตุใน Console เมื่อ llama-server ตายก่อนพร้อมใช้งาน โดยไม่ต้อง block หน้า UI รอ /health แบบ Go: poller เดิมแจ้ง [error] พร้อมบรรทัด meaningful ล่าสุดจาก log ของ instance นั้น และ instance ค้างเป็น Error ให้เปิดดู log ต่อได้ ส่วน instance ที่ยังโหลดเกิน 60 วินาทีมี [warn] เตือนครั้งเดียวแล้วยังรอต่อ

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] Start ด้วย config/โมเดลที่ทำให้ server ตายก่อน Ready แล้วเห็น [error] snippet ใน Console และแถว instance เป็น Error (ผู้ใช้ verify ผ่าน 2026-12-14, reported by user)
- [x] โหลดเกิน 60 วินาทีเห็น [warn] ยัง loading ครั้งเดียว และยังเปลี่ยนเป็น Ready ได้เมื่อโหลดเสร็จ (ผู้ใช้ verify ผ่าน 2026-12-14, reported by user)
- [x] last_meaningful_error เลือกบรรทัด error ล่าสุด ตัดที่ 160 ตัว และ fallback ไปบรรทัดล่าสุดได้ (unit test ผ่าน, agent-verified)
