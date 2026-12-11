# 09: FP-UnifiedModels — Unified Models view: remaining verification checklist

Status: ready-for-human
Blocked by: None (can start immediately)
Backlog ID: FP-UnifiedModels
Priority: P1
Backlog status at migration: TODO
Note: เฟสหลักเสร็จและใช้จริง เช็คลิสต์ GUI อยู่ในไฟล์นี้แล้ว (ย้ายจาก TESTING.md 2026-12-11)
Migrated from: llama-manager-rs/docs/BACKLOG.md (2026-12-11)

## What to build

Unified Models view: remaining verification checklist

## Parity rows (BACKLOG §3)

| **Unified Models view** (catalog + Model settings panel + Discover) | ⚠️ | `ui/models.rs` | P1 | FP-UnifiedModels — Phase 1–2B เสร็จและใช้จริง (`Tab::Configuration` ลบแล้ว, per-model config ชนะตอน Start, H-13 เตือน LAN bind); หน้า Models ปัจจุบันใช้ simple Table (Name flex เต็มการ์ด, คลิกแถวเลือกตาม path, หัวตารางคลิกเรียงได้), Profiles card แสดงแถว Default จาก config ที่ Save, panel มี groups/Advanced + memory estimate/Fit to VRAM/search settings/command preview; รอบล่าสุด: hover แถวเต็มแถว+มุมโค้ง, คลิก padding ในเซลล์ได้, dialog ลบอยู่กลางจอ, ไม่มีปุ่ม Refresh ในการ์ด Models; รอบล่าสุด user verify แล้ว: hover เต็มแถว, dialog กลางจอ, ไม่มีปุ่ม Refresh, Status เป็นข้อความ+จุด; เหลือเช็คลิสต์เก่าใน TESTING.md ที่ยังไม่ตรวจ — งานค้างดู plan §สถานะ/งานค้าง |

## Acceptance criteria

- ฟีเจอร์ในแถว parity ข้างต้นเปลี่ยนสถานะจาก ❌/⚠️ เป็น ✅ ได้จริง และอัปเดตตาราง parity ใน archive นี้เมื่อเสร็จ

## Comments

- 2026-12-11: Migrated from BACKLOG.md โดยตรงตาม Matt-first migration (หนึ่ง ticket ต่อหนึ่งไฟล์ใต้ .scratch/<feature>/issues/)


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
