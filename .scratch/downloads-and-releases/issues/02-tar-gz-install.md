# 02: ติดตั้ง release รองรับแค่ `.zip`

**What to build:** ผู้ใช้ติดตั้ง release asset แบบ .tar.gz บน Linux/macOS ได้สำเร็จ และแตกไฟล์แล้วพบ llama-server ในตำแหน่งที่แอปหาเจอ โดยยังติดตั้ง .zip บน Windows ได้เหมือนเดิม

**Blocked by:** 01: Archive extraction safety and size limit

**Status:** ready-for-agent

- [ ] ติดตั้ง release `.tar.gz` บน Linux ได้
- [ ] ติดตั้ง `.tar.gz` บน macOS ได้
- [ ] ยังติดตั้ง `.zip` บน Windows ได้เหมือนเดิม
- [ ] แตกไฟล์แล้วพบ llama-server ที่ root ของ backend และ Start ได้

## Comments

- **สถานะ 2026-12-09 — DOING (code complete, pending user verify):** `extract_archive()` เลือก `.zip` / `.tar` / `.tar.gz` / `.tgz` ตามนามสกุล; ใช้ `flate2` (MultiGzDecoder) และ tar reader ภายใน (ไม่เพิ่ม crate `tar` เพราะ offline cache ไม่มี) รองรับ PAX `path=`/`linkpath=`, GNU long name/long link, symlink (เทียบโฟลเดอร์ที่เก็บไฟล์) และ hardlink (เทียบ root ของ archive); เก็บโครงสร้าง dir แล้ว hoist wrapper dir / dir ที่มี `llama-server` ขึ้นไปที่ root ของ backend; คงสิทธิ์ execute บน Unix; cudart asset ใช้ extractor เดียวกัน · unit test 9 ตัวผ่าน (`extracts_tar_gz_and_hoists_wrapper_dir`, `extracts_zip_with_flat_layout`, `rejects_parent_dir_paths_in_tar_and_zip`, `rejects_tar_entry_over_the_size_limit`, `materializes_symlinks_inside_dest_only`, `reads_pax_and_gnu_long_paths`, `extracts_plain_tar_and_resolves_hardlinks_from_root`, `reads_pax_linkpath_for_symlinks`, `supported_archive_names`) · ปรับให้เข้ากับ `zip 9` (`entry.name()` คืน `Result`) พร้อมกับงานชุดนี้ · ตรวจ agent-side: แตก `.tar.gz` ที่สร้างด้วย `tar.exe` ของ Windows และ `.zip` จาก `Compress-Archive` ผ่าน test ชั่วคราวแล้ว (ลบ test ออกแล้ว, รวม 39 tests ผ่าน) · **Manual verified บน Windows (2026-12-09, reported by user):** ติดตั้ง backend `.zip` (CPU) → toast สำเร็จ และกด Start ได้; agent ตรวจ filesystem: `backends\b13097-cpu\llama-server.exe` มีจริง (52 ไฟล์, 64.3 MB) · **ยังเหลือ:** ติดตั้ง `.tar.gz` บน Linux → C-03 ยังเป็น DOING จนกว่าจะตรวจ Linux

## Manual verification checklist

> ย้ายมาจาก docs/TESTING.md (manual test matrix) วันที่ 2026-12-11 ระหว่างเลิกใช้ TESTING.md — สถานะแพลตฟอร์มคงเดิมจากต้นฉบับ GUI verify ต้องทำโดย user ตาม division of labor ใน AGENTS.md

| Scenario | Windows | Linux | macOS |
|---|---|---|---|
| ติดตั้ง release `.tar.gz` | — | ☐ | ☐ |