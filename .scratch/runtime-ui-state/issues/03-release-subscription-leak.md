# 03: H-07 — Subscription leak ใน Releases

**What to build:** refresh releases หลายครั้ง → subscription เก่าไม่ถูก drop → memory โต + `row_idx` ชี้ผิดแถว

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] refresh 10 ครั้ง → จำนวน subscription คงที่
- [ ] เลือก variant ในแถวที่ N → ตรงกับแถวนั้นเสมอ


## แนวทางแก้

1. เก็บ subscription ต่อ entry แล้ว drop เมื่อ entry ถูกแทนที่
2. หรือใช้ subscription ระดับ list ตัวเดียว + map ด้วย id
3. หลีกเลี่ยงการเก็บ `Entity<SelectState>` ใน data model — เก็บเฉพาะค่าที่เลือก
