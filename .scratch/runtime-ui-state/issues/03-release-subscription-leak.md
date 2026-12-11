# 03: Subscription leak ใน Releases

**What to build:** การ refresh รายการ Releases หลายครั้งไม่ทำให้ subscription เก่าค้างสะสม และการเลือก variant ของแต่ละแถวตรงกับแถวที่ผู้ใช้กดเสมอ

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] refresh 10 ครั้ง → จำนวน subscription คงที่
- [ ] เลือก variant ในแถวที่ N → ตรงกับแถวนั้นเสมอ
