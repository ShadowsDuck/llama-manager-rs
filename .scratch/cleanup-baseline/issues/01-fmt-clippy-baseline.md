# 01: ทำความสะอาด baseline fmt/clippy ให้เขียวสนิท

**What to build:** baseline ของ llama-manager-rs เขียวสนิท (check/test/clippy/fmt) ผ่านงานทำความสะอาดสองก้อนแยก commit กัน คือ cargo fmt ทั้ง repo ด้วยค่า default ของ rustfmt และแก้ clippy ทุก category ให้เป็นศูนย์ พร้อม pin toolchain กัน baseline พังซ้ำ งานนี้ต้องจบก่อนกลับไปทำ ticket models/01

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [x] รัน cargo fmt ทั้ง repo ด้วย default ของ rustfmt (edition 2024) ไม่สร้าง rustfmt.toml และ cargo fmt --check ผ่าน
- [x] clippy เป็นศูนย์ทุก category: collapsible_if และ manual_range_patterns ใน gguf_parser.rs, unnecessary_sort_by ใน models_mgr.rs, field_reassign_with_default ใน server_mgr.rs และ backend_actions.rs
- [x] ลบ BackendVariantInfo และ default_backend_for_host ใน release_mgr.rs (งานเดียวกับ ticket cleanup/05)
- [x] มี rust-toolchain.toml pin channel และ components rustfmt/clippy
- [ ] cargo check/test (56 ตัวเท่าเดิม)/clippy/fmt-check เขียวครบ และ build .exe เปิดแอพได้ โดยผู้ใช้ smoke test ว่าเปิดแอพแล้ว หน้า Models เห็นโมเดล และเลือกโมเดลแล้วค่าพารามิเตอร์ขึ้น