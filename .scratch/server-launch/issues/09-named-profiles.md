# 09: Named per-model profiles

**What to build:** ผู้ใช้บันทึกชุดตั้งค่าโมเดลเป็น named profile หลายชุดต่อโมเดลและสลับใช้งานได้ โดย profile เริ่มต้นเดิมยังคงทำงานเหมือนเดิม

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

รวม ticket 04 ที่ถูกแทนที่ด้วยการตัดสินใจผูก profile ด้วยชื่อไฟล์ (ดู docs/adr/0001-named-per-model-profiles-by-filename.md)

- [x] Default profile มีเสมอ ลบและเปลี่ยนชื่อไม่ได้ และ config เดิมไฟล์เดียวถูก seed เป็น Default โดยไฟล์ basename เดิมชนะไฟล์ข้างโมเดล .llama.json ตามลำดับ load เดิม
- [ ] Save as new profile สร้างจากค่าฟอร์มปัจจุบันรวมค่าที่ยังไม่ Save ตั้งชื่อผ่าน dialog แล้วชุดใหม่ active ทันที
- [ ] Save และ Start auto-save เขียนลง active profile เท่านั้น และการสลับ profile โหลด ServerConfig ทั้งชุดลงฟอร์ม
- [ ] คลิกแถวสลับ profile ได้ แถว active แสดงป้ายชัดเจน และสลับขณะฟอร์ม dirty ถูกบล็อกเหมือนสลับโมเดล
- [ ] Rename และ Delete named profile ได้โดย Delete มี confirm dialog และลบ active แล้วกลับไป Default ส่วน Duplicate ไม่อยู่ใน v1
- [ ] ชื่อว่าง ชื่อซ้ำในโมเดลเดียวกันโดยไม่สนตัวพิมพ์ และชื่อ Default ถูกปฏิเสธพร้อม toast
- [ ] สลับหรือ Save ขณะ server รันอยู่มีผลเฉพาะ Start หรือ Reload ครั้งถัดไปโดยไม่ restart instance ที่รันอยู่เอง
- [x] ไฟล์ configs/<basename>.json ถูกยกระดับเป็น wrapper เก็บ active id และ profiles ย้ายโฟลเดอร์แล้วยังใช้ profiles เดิมแต่เปลี่ยนชื่อไฟล์แล้วไม่ตาม
- [x] ไฟล์ profiles ที่อ่านไม่ได้ fallback เป็น Default และสำรองไฟล์เดิมเป็น .bak ก่อนเขียนทับครั้งแรก
- [ ] ลบหรือ unlink โมเดลในแอปไม่ลบไฟล์ profiles ทิ้ง
