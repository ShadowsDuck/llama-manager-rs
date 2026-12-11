# 03: Timeouts on all HTTP calls

**What to build:** การค้นหาโมเดลบน Hugging Face การดึงรายการ release บน GitHub และการดาวน์โหลดไฟล์ต้องหมดเวลาและแจ้ง error แทนการค้าง loading ตลอดไปเมื่อเน็ตหลุดหรือค้างกลางทาง และการดาวน์โหลดที่ค้างอยู่ต้องกด Cancel ให้หยุดได้

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] เน็ตหลุด → error ภายในเวลาที่กำหนด ไม่ค้างตลอดไป
