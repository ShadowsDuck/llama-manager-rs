# 02: ติดตั้ง release รองรับแค่ `.zip`

**What to build:** ผู้ใช้ติดตั้ง release asset แบบ .tar.gz บน Linux/macOS ได้สำเร็จ และแตกไฟล์แล้วพบ llama-server ในตำแหน่งที่แอปหาเจอ โดยยังติดตั้ง .zip บน Windows ได้เหมือนเดิม

**Blocked by:** 01: Archive extraction safety and size limit

**Status:** ready-for-human

- [ ] ติดตั้ง release `.tar.gz` บน Linux ได้ (pending user verify)
- [ ] ติดตั้ง `.tar.gz` บน macOS ได้ (pending user verify)
- [x] ยังติดตั้ง `.zip` บน Windows ได้เหมือนเดิม
- [ ] แตกไฟล์แล้วพบ llama-server ที่ root ของ backend และ Start ได้ (pending user verify — Linux/macOS)

หมายเหตุ: แตกไฟล์จริง b13171 ทั้ง ubuntu-x64 และ macos-arm64 ด้วย `extract_archive` แล้ว `llama-server` อยู่ root (ELF/Mach-O) — เหลือติดตั้งและ Start บนเครื่อง Linux/macOS จริง
