# 05: Manual verification checklist

**What to build:** รวมแถว manual verification ของพื้นที่การดาวน์โหลดและติดตั้ง release ที่ยังต้องตรวจโดยผู้ใช้ไว้ในที่เดียว เพื่อไล่ตรวจตามแพลตฟอร์มจนครบ (แถว Windows ของ H-04 ผ่านแล้วจาก user verify)

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ดาวน์โหลดโมเดล + resume (H-03) (Windows: ☑, Linux: ☐, macOS: ☐)
- [ ] ตัดเน็ตกลางดาวน์โหลด backend → error + `.part` → retry resume (H-03) (Windows: ☑, Linux: ☐, macOS: ☐)
- [ ] H-04: ตัดเน็ตกลางดาวน์โหลด release → error ภายใน stall timeout ไม่ค้าง loading และ `.part` อยู่; กด Cancel ระหว่างโหลด → หยุด; เปิดหน้า Releases ตอนเน็ตดับ → error toast ไม่ค้าง loading (Windows: ☑, Linux: ☐, macOS: ☐)
- [ ] ติดตั้ง release `.tar.gz` (Windows: —, Linux: ☐, macOS: ☐)
