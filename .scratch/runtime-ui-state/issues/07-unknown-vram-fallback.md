# 07: Unknown VRAM when nvidia-smi fails

**What to build:** เมื่อ nvidia-smi ใช้ไม่ได้ ค่า VRAM ที่แสดงเป็น Unknown หรือค่าจริงจากแหล่งสำรอง แทนตัวเลข hardcode ที่ผิด

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] nvidia-smi ล้ม → VRAM แสดง Unknown หรือค่าจริงจากแหล่งสำรอง — pending user verify
- [x] ไม่มี hardcode VRAM ผิดค้างอยู่ใน Rust (legacy hardware.go อ้างอิงเท่านั้น)
