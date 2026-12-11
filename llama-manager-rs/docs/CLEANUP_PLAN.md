# Llama Manager RS — Cleanup Plan (หลัง port เสร็จและยืนยันแล้ว)

> เอกสารนี้เป็น **แผนงานรออนุมัติ** ไม่ใช่คำสั่งให้ลบทันที
> ใช้เมื่อ: port เสร็จ → ตรวจสอบครบ → **ผู้ใช้ยืนยันว่าเสร็จทั้งหมดแล้ว** → จึงเริ่ม cleanup
>
> **หลักการ:** ค่าเริ่มต้นคือ **ย้ายไป `legacy/` (quarantine) ไม่ใช่ลบ**
> การลบถาวรเป็นขั้นสุดท้ายแยกต่างหาก หลังตรวจว่าไม่ต้องใช้ reference แล้ว

---

## 0. เงื่อนไขก่อนเริ่ม (Preconditions)

ต้องผ่านทุกข้อก่อนแตะไฟล์:

```text
[ ] cargo check --offline --all-targets ผ่าน
[ ] cargo test --offline ผ่านทั้งหมด
[ ] ทดสอบ manual บน Windows ครบ (start/stop/install/download/open WebUI)
[ ] เคลียร์ P0 ทั้งหมดใน BACKLOG.md (✅ หรือตัดสินใจว่าข้ามได้)
[ ] ผู้ใช้ยืนยันว่า Rust port ครบฟีเจอร์ที่ต้องการแล้ว
[ ] มี backup หรือ version control ก่อนทำอะไรกับไฟล์
```

> ⚠️ ถ้ายังมี ❌/⚠️ ระดับ P0 ใน [BACKLOG.md](./BACKLOG.md)
> ให้ **ย้ายไป `legacy/` เท่านั้น ห้ามลบถาวร** เพราะยังต้องใช้เป็น reference

---

## 1. ขั้นที่ 0 — Backup / Version control (ทำก่อนทุกอย่าง)

### สถานะ: repo นี้เป็น git repository แล้ว

`git init` + initial commit ทำแล้ว (2026-12-02) — ใช้ `git status` เพื่อยืนยันว่าสะอาดก่อนเริ่ม

ถ้าต้องการ snapshot เพิ่มเติมก่อน cleanup:

```powershell
$Root = "E:\Downloads\llama-manager-main\llama-manager-main"
Set-Location $Root
Get-Location          # ต้องได้ path ด้านบน ยืนยันก่อนไปต่อ

# ทางเลือก A: commit สถานะปัจจุบัน
git status
git add .
git commit -m "chore: snapshot before legacy cleanup"

# ทางเลือก B: สำรองเป็น zip
Compress-Archive -Path "$Root\*" `
  -DestinationPath "E:\Downloads\llama-manager-backup-$(Get-Date -Format yyyyMMdd).zip"
```

> ใช้ git commit แยกงานแต่ละ issue ตาม workflow ใน [AGENTS.md](../../AGENTS.md)

---

## 2. สรุปสถานะไฟล์ใน repo

```text
llama-manager-main/
├─ llama-manager-rs/          ← โปรเจกต์ใหม่ (Rust + GPUI)  ✅ เก็บ
│  ├─ src/                    ← source หลัก                   ✅ เก็บ
│  ├─ docs/                   ← เอกสารชุดนี้                  ✅ เก็บ
│  ├─ Cargo.toml / Cargo.lock ← dependency                    ✅ เก็บ
│  ├─ build.rs                ← stack size                    ✅ เก็บ
│  ├─ .cargo/config.toml      ← ซ้ำกับ build.rs (L-10)        ⚠️ ทบทวน
│  └─ target/                 ← build artifacts (~13.8 GB)*   🗑️ ลบได้ (ปลอดภัย)
│
├─ *.go (12 ไฟล์)             ← โปรเจกต์เก่า Go/MyGo          📦 ย้ายไป legacy/
├─ go.mod / go.sum            ← Go modules                    📦 ย้ายไป legacy/
├─ index.html                 ← frontend เก่า (69 KB)         📦 ย้ายไป legacy/
├─ src/*.ts, src/style.css    ← frontend เก่า                 📦 ย้ายไป legacy/
├─ package.json / package-lock.json / tsconfig.json / vite.config.ts / mygo.config.ts  📦 legacy/
├─ public/ , resources/       ← icon ของโปรเจกต์เก่า          ⚠️ ตรวจก่อนย้าย
├─ README.md                  ← บรรยายเวอร์ชัน Go             ✏️ เขียนใหม่
├─ .gitignore                 ← ignore ของ Go เป็นหลัก        ✏️ อัปเดต
├─ .agents/skills/mygo-maintenance/  ← skill เฉพาะ MyGo       📦 ย้ายไป legacy/
├─ .agents/skills/gpui-kit*/  ← skill ที่ยังใช้                ✅ เก็บ
└─ skills-lock.json           ← ล็อก gpui-kit skills          ✅ เก็บ
```

\* ตัวเลข ~13.8 GB เป็น snapshot ณ วันที่วัด — `target/` โตขึ้นได้ทุกครั้งที่ build
ให้ดูขนาดจริงด้วยคำสั่งในขั้นที่ 1

**สัญลักษณ์:** ✅ เก็บ | 📦 ย้ายไป `legacy/` | 🗑️ ลบได้ทันที (regenerate ได้) | ⚠️ ตรวจก่อน | ✏️ แก้ไข

---

## 3. รายการไฟล์ Legacy (โปรเจกต์เก่า Go/MyGo)

ทั้งหมดนี้เป็นของเวอร์ชัน Go + MyGo + WebView2 ซึ่งถูกแทนที่ด้วย Rust/GPUI แล้ว
**แต่ยังมีคุณค่าเป็น reference** สำหรับฟีเจอร์ที่ยังไม่ port (ดูข้อ 6)

### 3.1 Go backend

| ไฟล์ | ขนาด | หมายเหตุ |
|---|---|---|
| `main.go` | 2.9 KB | entry point เดิม |
| `service.go` | 24.5 KB | service layer เดิม |
| `server_mgr.go` | 49.7 KB | เทียบเท่า `backend/server_mgr.rs` |
| `release_mgr.go` | 45.5 KB | เทียบเท่า `backend/release_mgr.rs` |
| `model_mgr.go` | 15.4 KB | เทียบเท่า `backend/models_mgr.rs` |
| `gguf_parser.go` | 14.6 KB | เทียบเท่า `backend/gguf_parser.rs` |
| `hardware.go` | 10.4 KB | เทียบเท่า `backend/hardware.rs` |
| `troubleshoot.go` | 17.2 KB | Rust ยังมีแค่ 4 checks — เก็บไว้อ่าน |
| `cmd_exec_windows.go` | 3.6 KB | มี Job Object — Rust ยังไม่มี |
| `cmd_exec_other.go` | 1.8 KB | เทียบเท่า `backend/cmd_exec.rs` |
| `server_mgr_test.go` | 11.7 KB | test เดิม (ใช้เป็น reference) |
| `backend_match_test.go` | 4.2 KB | test เดิม (ใช้เป็น reference) |
| `go.mod`, `go.sum` | 0.8 KB | Go modules |

### 3.2 Frontend เดิม (WebView2 + TypeScript)

| ไฟล์/โฟลเดอร์ | หมายเหตุ |
|---|---|
| `index.html` (69 KB) | UI เดิมทั้งหมด (ดู UX ของ LoRA/vision/chat) |
| `src/main.ts` | entry ของ frontend เดิม |
| `src/chat_tree.ts` | chat tree เดิม — **ตัดทิ้งโดยเจตนา (CR-03)** ไม่ต้อง port |
| `src/mygo.ts` | MyGo runtime bindings |
| `src/ui_native.ts` | native bridge เดิม |
| `src/style.css` | style เดิม |
| `public/` | static assets เดิม |
| `vite.config.ts`, `tsconfig.json` | tooling เดิม |
| `package.json`, `package-lock.json` | npm deps เดิม |
| `mygo.config.ts` | config ของ MyGo |

### 3.3 Skill เฉพาะ MyGo

| ไฟล์/โฟลเดอร์ | หมายเหตุ |
|---|---|
| `.agents/skills/mygo-maintenance/` | ใช้กับ Go/MyGo เท่านั้น — ไม่เกี่ยว Rust |

> **ห้ามลบ/ย้าย** `.agents/skills/gpui-kit/`, `.agents/skills/gpui-kit-design-guides/`, `skills-lock.json` — ยังใช้กับโปรเจกต์ Rust

---

## 4. ขั้นตอน cleanup (Stage A — quarantine)

> รันจาก root ของ repo หลัง backup แล้วเท่านั้น
> ทุกคำสั่งใช้ `$Root` เพื่อกัน cd ผิดโฟลเดอร์

```powershell
$Root = "E:\Downloads\llama-manager-main\llama-manager-main"
Set-Location $Root
Get-Location          # ต้องเป็น $Root ก่อนทำขั้นถัดไป
```

### ขั้นที่ 1 — เก็บพื้นที่จาก build artifacts (ปลอดภัย ไม่ต้อง backup)

```powershell
$Rs = Join-Path $Root "llama-manager-rs"

# ดูขนาดจริงก่อน
"{0:N1} GB" -f ((Get-ChildItem (Join-Path $Rs "target") -Recurse -File -Force -ErrorAction SilentlyContinue |
  Measure-Object Length -Sum).Sum / 1GB)

Set-Location $Rs
cargo clean            # ลบ target/ ทั้งหมด

# หรือถ้าไม่อยากใช้ cargo:
# Remove-Item -Recurse -Force (Join-Path $Rs "target") -WhatIf   # ดูว่าจะลบอะไร
# Remove-Item -Recurse -Force (Join-Path $Rs "target")
```

> `target/` เป็น generated artifact — ลบได้เสมอ ไม่ต้องเก็บใน `legacy/`
> แต่หลังลบต้อง build ใหม่ (ใช้เวลา)

### ขั้นที่ 2 — ย้าย Go backend ไป `legacy/`

```powershell
Set-Location $Root
$Legacy = Join-Path $Root "legacy"
New-Item -ItemType Directory -Force $Legacy | Out-Null

$GoFiles = @(
  "main.go","service.go","server_mgr.go","release_mgr.go","model_mgr.go",
  "gguf_parser.go","hardware.go","troubleshoot.go",
  "cmd_exec_windows.go","cmd_exec_other.go",
  "server_mgr_test.go","backend_match_test.go",
  "go.mod","go.sum"
)

# ดูสิ่งที่จะย้ายก่อน
$GoFiles | ForEach-Object { Get-Item (Join-Path $Root $_) -ErrorAction SilentlyContinue } |
  Select-Object Name, Length

Move-Item -Path ($GoFiles | ForEach-Object { Join-Path $Root $_ }) -Destination $Legacy -ErrorAction Continue
```

### ขั้นที่ 3 — ย้าย frontend เดิมไป `legacy/`

```powershell
Set-Location $Root
$Frontend = @(
  "index.html","mygo.config.ts","vite.config.ts","tsconfig.json",
  "package.json","package-lock.json","src","public"
)

# ตรวจว่ามีจริงและเป็นของเก่า (src/ มี .ts ไม่ใช่ .rs)
$Frontend | ForEach-Object { Get-Item (Join-Path $Root $_) -ErrorAction SilentlyContinue } |
  Select-Object Name, Mode

Move-Item -Path ($Frontend | ForEach-Object { Join-Path $Root $_ }) -Destination $Legacy
```

> ⚠️ `src/` ที่นี่คือ `$Root\src` (TypeScript) **ไม่ใช่** `llama-manager-rs\src` (Rust)
> ตรวจ `Get-Location` และ path ให้ดีก่อนรัน — ใช้ `Join-Path $Root` ช่วยกันพลาด

### ขั้นที่ 4 — ย้าย skill ของ MyGo

```powershell
$MygoSkill = Join-Path $Root ".agents\skills\mygo-maintenance"
if (Test-Path $MygoSkill) {
  Move-Item -Path $MygoSkill -Destination (Join-Path $Legacy "mygo-maintenance")
}
```

### ขั้นที่ 5 — ตรวจและจัดการ `resources/`

```powershell
# ตรวจว่าโค้ด Rust อ้างถึง resources/ หรือ icon.png ไหม
Get-ChildItem (Join-Path $Root "llama-manager-rs\src") -Recurse -Filter *.rs |
  Select-String -Pattern "resources|icon\.png"
```

ถ้าไม่มีผลลัพธ์ → ย้ายไป legacy:

```powershell
Move-Item -Path (Join-Path $Root "resources") -Destination $Legacy -ErrorAction SilentlyContinue
```

### ขั้นที่ 6 — อัปเดต `.gitignore`

`.gitignore` ปัจจุบันเป็นของ Go (`/dist/`, `/.mygo/`, `mygo_windows_*.syso`, `*.exe`, ...)
ต้องเพิ่มของ Rust และแก้ anchor ให้ถูก:

```gitignore
# Rust
/llama-manager-rs/target/
**/*.rs.bk

# OS
.DS_Store
Thumbs.db

# Runtime data (ถ้าเก็บใน repo)
*.gguf
settings.json
/llama-manager-rs/models/
/llama-manager-rs/bin/

# Legacy quarantine
/legacy/
```

> ใช้ `/bin/` และ `/models/` (มี slash นำหน้า) เพื่อ anchor ที่ root
> ถ้าเขียน `bin/` เฉย ๆ จะ match `src/bin/` หรือโฟลเดอร์ชื่อ `bin` ที่ไหนก็ได้

### ขั้นที่ 7 — เขียน `README.md` ใหม่

`README.md` ปัจจุบันบรรยาย Go/MyGo + WebView2 (~10 MB, ~60 MB RAM) ซึ่งไม่ตรงกับ Rust port แล้ว
ต้องเขียนใหม่ให้ระบุ:
- Rust 2024 + gpui-kit 0.7
- วิธี build: `cargo build --release`
- วิธีรัน: `cargo run --release`
- โครงสร้าง `llama-manager-rs/`
- ชี้ไปที่ `llama-manager-rs/docs/OVERVIEW.md`

### ขั้นที่ 8 — ตรวจ `llama-manager-rs/.cargo/config.toml`

มี `rustflags = ["-C", "link-arg=/STACK:8388608"]` ซ้ำกับ `build.rs` (L-10)
เลือกเก็บที่เดียว — แนะนำเก็บใน `build.rs` แล้วลบ `.cargo/config.toml` หรือกลับกัน

---

## 5. หลัง Stage A — ตรวจสอบว่าไม่พัง

```powershell
$Rs = "E:\Downloads\llama-manager-main\llama-manager-main\llama-manager-rs"
Set-Location $Rs

cargo check --offline --all-targets
cargo test  --offline
cargo build --release --offline
```

```text
[ ] cargo check ผ่าน
[ ] cargo test ผ่าน (4 tests)
[ ] cargo build --release ผ่าน
[ ] เปิด exe แล้ว UI ทำงาน
[ ] start/stop server ได้
[ ] download โมเดลได้
[ ] ไม่มีไฟล์ legacy หลงเหลือที่ root (ตรวจด้านล่าง)
```

ตรวจว่า root สะอาด (ไม่รวม `legacy/` และ `target/`):

```powershell
$Root = "E:\Downloads\llama-manager-main\llama-manager-main"
Get-ChildItem $Root -Recurse -File |
  Where-Object { $_.FullName -notmatch '\\legacy\\' -and $_.FullName -notmatch '\\target\\' } |
  Where-Object {
    $_.Extension -in '.go', '.ts', '.html' -or
    $_.Name -in 'go.mod','go.sum','package.json','mygo.config.ts'
  }
```

ควรได้ผลลัพธ์ว่าง

---

## 6. สิ่งที่ต้องตัดสินใจก่อนลบถาวร (Stage B)

> **แหล่งข้อมูลหลัก:** [BACKLOG.md](./BACKLOG.md) — ตารางฟีเจอร์ Go → Rust ครบทุกหมวด

บางไฟล์ของโปรเจกต์เก่ามี logic ที่ **Rust ยังไม่มี** ถ้าลบทิ้งจะเสีย reference:

| ฟีเจอร์ใน Go | สถานะใน Rust | ไฟล์ reference |
|---|---|---|
| Drag-and-drop import | ❌ | `index.html`, `src/main.ts` |
| NTFS hardlink import | ❌ | `model_mgr.go` (`createSymlink`) |
| Self-repair engine | ⚠️ 4 checks | `troubleshoot.go` |
| Windows Job Object | ❌ | `cmd_exec_windows.go` |
| ROCm backend | ❌ | `release_mgr.go` |
| LoRA UI (Attach image ตัดออกตาม CR-03) | ❌ | `index.html`, `src/*.ts` |
| Runtime LoRA hot-swap | ❌ | `service.go` (`Get/SetRuntimeLoraAdapters`) |
| Save snippet dialog | ❌ | `service.go` (`SaveSnippetDialog`) |
| `trimProcessWorkingSet` | ❌ | `cmd_exec_windows.go` |

> **หมายเหตุ:** CR-03 (ลบ Playground) ทำเสร็จแล้ว — ไฟล์ reference ของ chat
> (`chat_tree.ts`, `service.go` ส่วน chat, router model selector) ไม่จำเป็นอีก
> จึงไม่ปรากฏในตารางนี้

### เงื่อนไขการลบ `legacy/` ถาวร

```text
[ ] BACKLOG.md ไม่มี ❌/⚠️ ระดับ P0/P1 ที่ต้องใช้ reference แล้ว
[ ] หรือ port ฟีเจอร์นั้นเสร็จและมี test ครอบแล้ว
[ ] commit ล่าสุดผ่าน build/test
[ ] backup zip ยังอยู่
```

เมื่อครบแล้วจึงลบ:

```powershell
$Root = "E:\Downloads\llama-manager-main\llama-manager-main"
Set-Location $Root
Get-Location

# ดูว่าจะลบอะไร
Remove-Item -Recurse -Force (Join-Path $Root "legacy") -WhatIf

# ลบจริง
Remove-Item -Recurse -Force (Join-Path $Root "legacy")
```

> ถ้ายังไม่มั่นใจ ให้เก็บ `legacy/` ไว้ (ถูก ignore แล้ว ไม่กระทบ build)

---

## 7. Checklist สรุป

```text
เตรียมการ
[ ] cargo check + test ผ่าน
[ ] เคลียร์ P0 ใน BACKLOG.md
[ ] ผู้ใช้ยืนยันว่า port เสร็จ
[ ] git init + commit (ทำก่อนแก้บั๊ก) หรือ backup zip

Stage A — quarantine (ย้าย ไม่ลบ)
[ ] cargo clean (คืนพื้นที่ target/)
[ ] ย้าย Go backend ไป legacy/
[ ] ย้าย frontend เดิมไป legacy/
[ ] ย้าย .agents/skills/mygo-maintenance ไป legacy/
[ ] ตรวจและย้าย resources/ (ถ้าไม่ใช้)
[ ] อัปเดต .gitignore (anchor /bin/ /models/ /legacy/)
[ ] เขียน README.md ใหม่
[ ] แก้ .cargo/config.toml ซ้ำกับ build.rs
[ ] cargo check / test / build --release ผ่าน
[ ] เปิดแอปและทดสอบ flow หลัก

Stage B — ลบถาวร (ทำเมื่อพร้อมเท่านั้น)
[ ] BACKLOG ไม่มี P0/P1 ที่ต้องใช้ reference
[ ] Remove-Item legacy -WhatIf ตรวจก่อน
[ ] ลบ legacy/ จริง
```

---

## 8. หมายเหตุ

- เอกสารนี้ **ไม่ลบไฟล์ใด ๆ** — เป็นแผนให้ทำเมื่อได้รับ confirm
- ค่าเริ่มต้นคือ **ย้ายไป `legacy/`** ไม่ใช่ลบ — ปลอดภัยที่สุดระหว่าง port ฟีเจอร์ที่เหลือ
- การลบถาวรเป็น **Stage B** แยกต่างหาก ต้องผ่านเงื่อนไขในข้อ 6
- `target/` เป็นข้อยกเว้นเดียวที่ลบได้ทันที เพราะ regenerate ได้
- หลัง cleanup ควรอัปเดต `docs/OVERVIEW.md` และเช็คลิสต์ manual verification ใน `.scratch/` ให้ตัดงานที่เกี่ยวข้องออก
