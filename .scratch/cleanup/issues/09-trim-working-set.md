# 09: trimProcessWorkingSet

**What to build:** แอปคืน working set ส่วนเกินให้ Windows ผ่าน trimProcessWorkingSet ได้ เพื่อลดการใช้หน่วยความจำขณะ idle

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] trimProcessWorkingSet ถูกเรียกและลด working set ได้จริงบน Windows (ผู้ใช้ verify ผ่าน 2026-12-14, reported by user — Working set ของ llama-manager-rs.exe ลดจาก 27,708K เหลือ 7,084K จากภาพ Task Manager ที่ผู้ใช้ส่ง)
