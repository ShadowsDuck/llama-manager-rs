# 05: Remove or use BackendVariantInfo helpers

**What to build:** helper ที่ไม่ถูกใช้ถูกนำมาใช้จริงหรือถูกลบออก เพื่อไม่ให้มี dead code ของ BackendVariantInfo และ default_backend_for_host ค้างอยู่

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] ไม่มี dead code จาก helper ทั้งสองเหลืออยู่ หรือถูกเรียกใช้จริง
- [ ] cargo check ไม่มี dead_code warning ของ helper เหล่านี้
