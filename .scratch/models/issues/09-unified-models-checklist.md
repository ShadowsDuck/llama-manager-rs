# 09: Unified Models view: remaining verification checklist

**What to build:** หน้า Models แบบรวมใช้งานได้จริงครบทุกจุด ทั้ง catalog ของโมเดลที่ติดตั้ง panel ตั้งค่าโมเดลรายตัว และ Discover ตามเช็คลิสต์ GUI ที่เหลือของฟีเจอร์นี้

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] เช็คลิสต์ Manual verification ใน ticket นี้ผ่านครบทุกแถวบน Windows
- [ ] ฟีเจอร์ Unified Models ใช้งานได้จริงทุกจุดที่เช็คลิสต์ครอบคลุม

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| Vision/Draft อยู่ใน Models panel (Memory/Speculative) + Overview summary (H-14) | ☑ | ☐ | ☐ |
| Models: sidebar ไม่มี Configuration; Installed/Discover สลับได้, Discover มี Curated + Hugging Face เหมือนเดิม | ☐ | ☐ | ☐ |
| Models panel: เลือกแถว → โหลดค่าที่ Save; แก้ค่า → Unsaved changes และ Save กดได้; Save → All changes saved; Reset คืนค่าเดิมโดยไม่เขียนไฟล์ | ☐ | ☐ | ☐ |
| Models panel: สลับโมเดลขณะ dirty → เตือนและไม่สลับจน Save หรือ Reset | ☐ | ☐ | ☐ |
| Models panel: ไม่มีโมเดล → empty state "Select a model to configure."; Auto-detect from GGUF เปลี่ยนค่าและเข้า dirty state | ☐ | ☐ | ☐ |
| Models: ค้นหาด้วยชื่อ/quant กรองแถวได้; Refresh แล้วยังเลือกโมเดลเดิม (อ้าง path ไม่ใช่ index) | ☐ | ☐ | ☐ |
| Models panel: โมเดลกำลังรัน/โหลด → สถานะ Running/Loading ตรง Overview + ข้อความ "Changes apply on next start." | ☐ | ☐ | ☐ |
| Models: Profiles card แสดงแถว Default (Name/Port/Context/GPU) ของโมเดลที่เลือกพร้อม header เสมอ; เปลี่ยนโมเดลแล้วแถวเปลี่ยนตาม; ปุ่ม Save as new profile ยัง disabled (named profiles ยังไม่มี persistence) | ☐ | ☐ | ☐ |
| Models (demo v4): ย่อหน้าต่างแคบ — header และชื่อไฟล์ไม่ยุบเป็นตัวอักษรแนวตั้ง (ตารางเลื่อนแนวนอนแทน), การ์ด Models/Profiles ไม่มีกรอบซ้อนสองชั้น | ☐ | ☐ | ☐ |
| Models (รอบแก้ตาราง/tooltip): ตาราง Models คอลัมน์ตรงไม่เบี้ยว แถวชื่อบรรทัดเดียว; Profiles เป็น DataTable เหมือน Models แสดงแถว Default เปลี่ยน Port/Context/GPU ตาม panel; tooltip อธิบายค่าแคบ 260px ตัดบรรทัด; ไอคอน i ไม่แสดงจน hover แถวตั้งค่านั้นแล้วชี้ไอคอนจึงเห็น tooltip; หัวข้อกลุ่ม (Memory/Thinking/Speed) จางกว่าป้ายตั้งค่าและห่างจากกลุ่มก่อนหน้า; Vision: Link file ซ้าย switch ขวาสุด; Extra arguments เป็น textarea 3 บรรทัดเต็มแถว พิมพ์หลายบรรทัดได้และค่าเข้า command preview; Context: slider ห่างช่องตัวเลข 16px | ☐ | ☐ | ☐ |
| Models panel: Context slider กับช่องตัวเลข sync กันทั้งสองทาง; Fit to VRAM ลด Context เมื่อ estimate เกิน VRAM; Vision ใช้ Link file + switch (เปิดแล้วเลือกไฟล์ = มี mmproj, ปิด = ล้างค่า); KV cache type ช่องเดียวเปลี่ยนทั้ง K และ V; โมเดลรันอยู่ + แก้ค่า dirty → ปุ่ม Reload model รีสตาร์ทด้วยค่าใหม่; แถบ Command ท้ายหน้าแสดง args ปัจจุบันและ Copy ได้ | ☐ | ☐ | ☐ |
| หน้าต่าง 960×640: catalog + panel ไม่ทับกัน, Configure/Delete ยังกดได้, panel scroll เอง | ☐ | ☐ | ☐ |
| Models (รอบล่าสุด): hover แถวเต็มแถวไม่ดับข้ามเซลล์; dialog ลบโมเดลอยู่กลางจอ; การ์ด Models ไม่มีปุ่ม Refresh; Status เป็นข้อความ (Running มีจุดเขียว) | ☑ | ☐ | ☐ |
| `Edit in Model` (Overview launcher/detail) → Models panel ของโมเดลที่เลือก | ☐ | ☐ | ☐ |
| Models: ลบโมเดล → dialog ยืนยันระบุชื่อไฟล์ (external = unlink ไม่ลบไฟล์จริง); ยกเลิกแล้วไฟล์ยังอยู่; ลบไม่ได้ → error toast จริง | ☐ | ☐ | ☐ |
| Import GGUF จาก path ภายนอก | ☐ | ☐ | ☐ |
| สแกนโฟลเดอร์โมเดลใหญ่ → UI ไม่ค้าง | ☐ | ☐ | ☐ |
