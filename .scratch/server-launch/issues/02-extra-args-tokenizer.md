# 02: `extra_args` ไม่รองรับ quote

**What to build:** ผู้ใช้ใส่ extra_args ที่มีเครื่องหมายคำพูดได้ เช่น --alias "my model" แล้วแอปแตก argument ถูกต้องตามที่เขียน โดยไม่ต้องผ่าน shell จริง

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] --alias "my model" --temp 0.7 → ได้ 4 argument ถูกต้อง: --alias, my model, --temp, 0.7
