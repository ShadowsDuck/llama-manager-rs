# 05: Resolve dead status_message state

**What to build:** status_message ไม่เป็น dead state: ข้อความสถานะถูกแสดงใน UI จริงทุกจุดที่ตั้งค่า หรือ state นี้ถูกถอดออกถ้าไม่มีใครใช้

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] ไม่มี dead state status_message เหลืออยู่ หรือข้อความถูก render จริง

ผู้ใช้ขอถอดข้อความสถานะบน topbar ออกภายหลัง จึงใช้ทางถอด state ทั้งหมด (field และทุกจุดที่ตั้งค่า) แทนการ render
