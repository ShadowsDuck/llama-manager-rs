# Unified Models View — แผนและสถานะปัจจุบัน

อัปเดต 2026-12-10 จากการตรวจโค้ดจริง เอกสารฉบับเต็มเดิมถูกย่อเป็นฉบับนี้เพื่ออ่านง่าย (ฉบับเต็มอยู่ท้ายไฟล์ในภาคผนวก) — มติและงานค้างทั้งหมดยังอยู่ครบ รายละเอียดบั๊กแต่ละตัวอยู่ที่ `docs/BACKLOG.md`

## ภาพรวม

- หน้าเดียวชื่อ **Models**: ตารางโมเดล (catalog) ซ้าย + panel ตั้งค่าของโมเดลที่เลือกขวา
- หน้า `Configuration` แยกถูกลบแล้ว settings อยู่กับโมเดลที่เลือก
- อ้างอิง layout จาก `docs/demo/llama-manager-model-v4.html` แต่ `DESIGN.md` ชนะเสมอ

## มติที่ผูกมัด (ตกลง 2026-12-09)

| # | มติ | หมายเหตุ |
|---|---|---|
| 1 | ใช้ชื่อ `Models` พหูพจน์ ลบ `Configuration` ออกจาก sidebar | — |
| 2 | config ต่อโมเดลชนะตอน Start | ห้าม preset override เงียบ ๆ |
| 3 | Profiles ยังไม่ทำ named profiles | เบี่ยงจากแผนเดิม: ปัจจุบันเป็นตารางแสดงแถว Default |
| 4 | Favorites ยังไม่ทำ | — |
| 5 | Panel ความกว้างคงที่ | แผนเดิม ~380px ปัจจุบันใช้ 400px |
| 6 | Discover = การ์ด Curated + ตัวดาวน์โหลด Hugging Face เดิม | — |
| 7 | Metrics บังคับเปิดเสมอ + เขียนอธิบายใน UI | ไม่ทำ toggle |
| 8 | ห้ามเดา llama.cpp flags | ต้องตรวจ `llama-server --help` ของจริงก่อน (ดูหัวข้อ Flags ด้านล่าง) |
| 9 | ค่า default เดิม (temp/top-p/repeat/batch/port) | ห้ามเปลี่ยนโดยไม่มีอนุมัติใหม่ |
| 10 | H-12 (config ชนเมื่อชื่อไฟล์ซ้ำ) | แยกเป็นงานต่างหาก |
| 11 | H-13 (คำเตือน LAN bind) | **ทำแล้วใน Phase 2B** |
| 12 | จอแคบ 960px | ตัดคอลัมน์ส่วนเกิน + truncate ชื่อไฟล์ |

## สถานะปัจจุบัน

### เสร็จแล้ว ใช้จริง

| กลุ่ม | สถานะ | หมายเหตุ |
|---|---|---|
| Phase 0–2B | ✅ เสร็จ | ชื่อหน้า Models, เลือกด้วย path, Installed/Discover, panel ครบทุกฟิลด์เดิม, dirty tracking + Save/Reset, delete dialog ยืนยัน + ตรวจ error, สถานะตาม path, ลบ launch override ใน `start_instance`, H-13 กด Start ซ้ำเพื่อยืนยัน, ลบ `Tab::Configuration` และ `ui/config.rs` |
| Phase 3 | ⚠️ ส่วนใหญ่ | ไม่มีสีเขียวผิดกฎ, sentence case, ไม่ nested card, Tooltip/AlertDialog ของ library, ตารางเต็มการ์ดทุกขนาดจอ, hover/selected พื้นเทามุมโค้ง, คลิก padding ในเซลล์ได้ |
| Phase 4 | ⚠️ บางส่วน | Memory map/lock เป็น switch, Metrics เป็น "Always on" พร้อมคำอธิบาย, Router แสดง models_dir แบบ read-only + ปุ่มไป Settings |
| Phase 5 | ⚠️ ส่วนใหญ่ | Memory estimate ใน panel, Fit to VRAM, Command preview + Copy, Search settings กรองแถวและเปิด Advanced ให้ |
| เอกสาร | ✅ เสร็จ | BACKLOG/TESTING/OVERVIEW อัปเดตแล้ว งานรอบเก่า commit แยกเป็นชุดเรียบร้อย |

### ยังค้าง

| # | งานค้าง | Phase | อ้างอิง |
|---|---|---|---|
| 1 | Verify layout ที่ 960×640 กับผู้ใช้ | 3 | ยังรอ verify |
| 2 | Keyboard focus/activation ของแถว | 3 | ปัจจุบันคลิกอย่างเดียว |
| 3 | ไอคอน info โผล่เฉพาะตอน hover แถว | 3 | ยอมรับไว้จากการ iterate |
| 4 | การ์ด Models เป็น custom surface มุม 12 ไม่มี border | 3 | ต่างจาก `surface_card` |
| 5 | KV cache override V แยก | 4 | มีตัวเดียวเขียน K |
| 6 | Auto context chip/ข้อความ native context | 4 | มี slider + auto-detect แล้ว |
| 7 | Vision auto-search mmproj ตอนเปลี่ยนโมเดล | 4 | ทำเฉพาะตอน Auto-detect |
| 8 | Gate กลุ่ม Thinking ด้วย `has_thinking` | 4 | — |
| 9 | Speculative: spec type/draft max/draft GPU layers | 4 | มีแค่ Draft model picker |
| 10 | LoRA UI เต็มรูปแบบ (เพิ่ม/ลบ/enable/scale) | 4 | M-04 (ปัจจุบันอ่านอย่างเดียว) |
| 11 | แก้ clamp CPU threads / `-ngl` | 4 | M-02 / M-03 |
| 12 | Verify flag continuous batching (`-cb`) | 4 | ดูหัวข้อ Flags |
| 13 | Panel ปรับความกว้างได้ (resizable) | 5 | — |
| 14 | Full Profiles + favorites | 5 | FP-Profiles |
| 15 | Tokenizer รองรับ quote สำหรับ `extra_args` | 5/อื่น ๆ | H-02 |
| 16 | ข้อความ "Changes apply on next start" ใน UI | 2 (ตกหล่น) | มีแค่ใน TESTING.md |

## Flags ที่ต้องตรวจก่อนเพิ่ม control (§4.4 เดิม — ยังไม่เคยบันทึกผล)

backend ติดตั้งอยู่บนเครื่องนี้แล้ว รัน `llama-server --help` จาก backend ที่ติดตั้งผ่าน app settings
แล้วบันทึกผลก่อนแตะงาน Phase 4 ที่เหลือ รายการที่ต้องตรวจ:

`--tensor-split`, `--reasoning-budget`, `--spec-draft-n-min/max`, `--spec-type`,
`--control-vector`, `--no-jinja`, `-cb`/`--cont-batching`/`--no-cont-batching`,
`--embedding`/`--embeddings`, ค่า `-fa`, `--cache-type-v`, ค่า `--split-mode`,
ค่า `--rope-scaling`, ฐานเลข `--main-gpu`, ความหมาย `-ngl -1`/`all`

## คำถามค้าง

1. ให้ agent หา path ของ `llama-server` เองตอนตรวจ flags หรือผู้ใช้จะชี้ path ให้?
2. flag ไหนตรวจแล้วไม่มี ให้ตัด control ทิ้งและบันทึกใน BACKLOG เลยได้ไหม (แนะนำ: ได้)
3. ข้อความ Profiles placeholder ให้ใช้ภาษาอังกฤษตามแผนเดิมหรือข้อความอื่น?
4. H-12: ให้แสดง hint ใน panel เมื่อชื่อไฟล์ซ้ำหรือไม่?
5. Preset ที่เหลืออยู่ (Default/Long context/Fast): ให้เป็นปุ่ม Apply preset ลงฟอร์ม หรือ override ตอน Start แบบ explicit?

## กฎเหล็ก

- ห้ามเดา flags/ค่าของ llama.cpp — ตรวจ `--help` ก่อนเสมอ
- `DESIGN.md` ชนะ demo เสมอ demo เป็นแค่ wireframe
- ห้ามสร้างหน้า chat/Playground ในแอป (CR-03) และห้ามลบไฟล์ Go ของฟีเจอร์ที่ยัง ❌/⚠️ ใน BACKLOG
- งาน UI ต้องให้ผู้ใช้ verify GUI ห้ามอ้างว่าเสร็จจาก compile อย่างเดียว
- สถานะงานที่เหลือทั้งหมดอยู่ที่ `docs/BACKLOG.md` (แหล่งเดียว) ไฟล์นี้เป็นแค่แผนของหน้า Models

## ไฟล์หลัก

| ไฟล์ | หน้าที่ |
|---|---|
| `src/ui/models.rs` | หน้า Models ทั้งหน้า: catalog, Discover, panel, command preview |
| `src/main.rs` | shell, sidebar/topbar, state ของแอป, ตาราง delegate |
| `src/backend_actions.rs` | select/save/reset, Start/Stop, delete, auto-detect |
| `src/backend/server_mgr.rs` | `ServerConfig`, `build_server_args`, save/load config ต่อโมเดล |
| `src/backend/instance.rs` | instance ที่รันจริง + `Profile` เดิมของ launcher (ไม่ใช่ saved profile) |
| `docs/BACKLOG.md` | สถานะงานทั้งหมด (แหล่งเดียว) |
| `docs/TESTING.md` | เช็คลิสต์ตรวจ GUI ด้วยมือ |


---

## ภาคผนวก — ฉบับเต็มเดิม (ก่อนย่อ)

ข้อความด้านล่างคือเอกสารฉบับเต็มจาก commit `cf41efc` เก็บไว้เพื่ออ้างอิงรายละเอียดเชิงลึก (ตาราง divergence, matrix ฟิลด์ต่อตัว, feasibility, checklist เต็ม) สถานะ checklist ในภาคผนวกเป็นของก่อน audit 2026-12-10 — ให้ยึดฉบับย่อด้านบนเป็นสถานะปัจจุบัน

# Unified `Models` View — Implementation Plan

Status: planning only. No application code changed by this document.

Decision record: the Thai open questions in §7 were answered by the user on
2026-12-09. §7.1 is now the binding decision log; §7.2 keeps only questions
that are still open.

Scope: merge the current `Models` page (`src/ui/models.rs`) and `Configuration`
page (`src/ui/config.rs`) into one `Models` destination, using
`docs/demo/llama-manager-model-v4.html` as the layout and interaction reference
and `DESIGN.md` as the visual and interaction authority.

Path of this plan:
`llama-manager-rs/docs/plan/unified-models-view-plan.md`

---

## 0. Executive Summary

- **Name the page `Models` (plural), not `Model`.** It is a catalog plus a
  per-model settings workspace. The demo's singular `Model` and sidebar
  `Library` are rejected; `Configuration` disappears as a destination.
- **The demo already matches about 90% of the existing settings fields.** The
  real work is structural: one master-detail page, one source of truth for the
  selected model, one save path, and a settings panel that reuses the existing
  `ServerConfig` fields instead of inventing a second config model.
- **Two existing behaviors constrain how truthful the page can be.**
  1. Config is stored per model as
     `<app_data_dir>/configs/<model filename>.json`, keyed by filename only
     (`server_mgr::model_config_path`). Duplicate filenames in different
     folders share one config (BACKLOG `H-12`). **Deferred: separate task; the
     page must document the limitation.**
  2. `start_instance()` saves the current config, then **overrides**
     `context_size`, `cache_type_k`, and `cache_type_v` with the launcher
     profile preset (`Default` / `Long context` / `Fast`), and overrides
     `device` / `main_gpu` with the launcher GPU selection. Saved settings are
     therefore not fully authoritative at launch. **Resolved: remove the silent
     override; per-model config wins.**
- **Missing demo features are small and bounded, except profiles.** Truly new
  data or UI work: tensor split, reasoning budget, draft speculative controls,
  control vector, unified KV-cache shorthand, Auto context, memory estimate in
  the panel, Fit to VRAM, dirty tracking, command preview, and profile/favorite
  persistence. Profiles and favorites are new product concepts, not a port of
  existing data. The user approved a **non-functional Profiles card placeholder**
  in the panel; it must be visibly marked as unavailable and tracked as debt,
  not shipped as a working feature.
- **Existing backend support to reuse:** `gguf_parser::DetectedModelParams`
  already exposes `context_length`, `recommended_context`, `block_count`,
  `has_thinking`, `mmproj_path`, `draft_spec_type`, and sampling values.
  `log_parse::estimate_memory()` already estimates weights, KV, and buffers.
  `ServerInstance.config` keeps the config that was actually applied to a
  running instance.
- **Several demo controls are not shippable as drawn.** Green primary buttons,
  green focus rings, hover-only delete/info actions, a gradient range track,
  a custom segmented control, and a resizable handle that glows green all
  conflict with `DESIGN.md` or GPUI Kit behavior.

---

## 1. Page Naming, Information Architecture, and Layout

### 1.1 Recommendation: `Models`

Use the plural noun **Models**.

Reasons:

- The page lists many models and opens one model's settings. A plural
  destination describes the collection; the singular belongs to a detail
  header.
- `Models` already exists in the sidebar, `Tab::Models`, `DESIGN.md`, and the
  product lexicon. Keeping it avoids renaming a destination the user knows.
- `Configuration` stops being a top-level destination. Configuration becomes a
  property of the selected model, not a separate place in the navigation.
- The demo's `Library` implies a read-only collection and conflicts with the
  existing `Models` label. Do not introduce a second name for the same object.
- Compound labels such as `Models & Configuration` repeat what the master-detail
  layout already says. `DESIGN.md` prefers the shortest accurate noun.

Terminology for the page:

| Term | Meaning |
|---|---|
| `Models` | The destination and model catalog. |
| `Model settings` | The right-hand panel for the selected model. |
| `Launch preset` | The existing `instance::Profile` (`Default`, `Long context`, `Fast`) chosen on the Overview launcher. This is **not** a user-created profile. |
| `Profile` | Reserved for the demo's saved per-model configuration variants. The shipped UI is only a **disabled placeholder card**; no persistence or behavior. Do not use this word for `instance::Profile` in new UI copy. |
| `Configuration` | Existing serialized `ServerConfig`; use only in code and migration notes, not as a navigation label. |

### 1.2 Navigation and tab model

Changes to the shell:

- Target sidebar order: `Overview`, `Models`, `Console Logs`, `Releases`,
  `Settings` (no `Configuration`).
- Rename nothing else. `Console Logs` already differs from the demo's
  `Console logs`; keep the existing product term.
- The target removes `Tab::Configuration` from `src/models.rs` and from the
  navigation in `src/main.rs`. Sequencing matters: keep it as a fallback until
  the panel reaches field parity, then remove it (Phase 2B).
- Update every deep link that currently sets `Tab::Configuration`:
  - `src/ui/models.rs` → Configure action.
  - `src/ui/overview.rs` → both "Edit model" actions.
  - Replace with: set `Tab::Models`, select the model by path, open/focus the
    settings panel.
- Keep the topbar exactly as the shell defines it: page title leading,
  run-state pill and `Stop all` trailing. Do not move the demo's `Start` button
  or hardware toggle into the topbar.
- The demo's `Demo hardware` control is intentionally omitted; see §5.

### 1.3 Layout overview

Use a sidebar-workspace shell with a master-detail content region. This is one
of the approved shells in the GPUI Kit design guides.

```
┌ Sidebar 232 ┬ Topbar 56: "Models" ............. status pill · Stop all ┐
│ Overview    │ ┌ Installed | Discover ┐                                 │
│ Models      │ │ [Search models]                 [Import] [Refresh]     │
│ Console Logs│ │                                                         │
│ Releases    │ │ Table: Name | Quant | Size | Modified | Status | Action│
│ Settings    │ │  ...                                                    │
│             │ │                                                         │
│ HW footer   │ └──────────────────────────┬──────────────────────────────┘
│             │                            │ Model settings               │
│             │                            │ filename + path (mono)       │
│             │                            │ [Auto-detect from GGUF]      │
│             │                            │ Memory                       │
│             │                            │ Speed                        │
│             │                            │ Server                       │
│             │                            │ Advanced (collapsed)         │
│             │                            │ Profiles (unavailable)       │
│             │                            │ [Reset]          [Save]      │
│             │                            │ Command preview (later)      │
└─────────────┴────────────────────────────┴──────────────────────────────┘
```

Regions and ownership:

- **Catalog region** (`flex_1`, `min_w_0`): subview switch, toolbar, table.
  The table body scrolls; the table header stays fixed.
- **Settings panel**: fixed initial width around `380px`, `min_w_0` on the
  catalog. The panel owns its own vertical scroll and its own sticky footer.
  The page itself does not scroll.
- **Do not nest a filled card inside a filled card.** The catalog is a
  `surface_card` containing a table. The settings panel is a second surface
  separated by a hairline and surface tone, not a card inside the catalog card.
- **Minimum window**: current minimum is 960×640. At 960px, sidebar 232 +
  panel 380 + page padding 40 leaves about 308px for the catalog. Plan for a
  compact table at that width: filename truncates, `Modified` may be dropped,
  and actions collapse to one visible overflow button plus the primary
  `Configure` action. Never hide the only path to an action.
- **Responsive rule** from the design guides: preserve the primary task,
  allow panes to reach a documented minimum, collapse secondary labels, move
  low-frequency actions into a menu, and scroll only the region that overflows.

### 1.4 Interaction model

- **Selection identity is the absolute model path**, not the list index.
  Filtering, sorting, refreshing, and rescanning can reorder rows. Keep
  `selected_model_path: Option<String>` and derive the row index when needed.
  This also aligns with the design guide rule to preserve selection by domain
  identity.
- **Load:** selecting a model loads its config with
  `server_mgr::load_model_config`, fills the existing input entities, and
  stores an immutable `loaded_config_snapshot`.
- **Dirty state:** `dirty = collect_server_config() != loaded_config_snapshot`.
  Compare parsed values, not raw input strings, so `0.70` and `0.7` are equal.
- **Save:** one explicit `Save` in the panel footer. It calls the existing
  `save_current_model_config()` path and then refreshes
  `loaded_config_snapshot`. Disable Save when not dirty. Show
  `Unsaved changes` / `All changes saved` as text, not a colored pill.
- **Reset:** restore the fields from `loaded_config_snapshot` without writing
  to disk.
- **Auto-detect:** keep `auto_detect_active_gguf()` as the explicit action.
  It already fills layers, recommended context, sampling values, Jinja, and an
  auto-detected mmproj. It should update the dirty state after it runs.
- **Saving while running:** allowed, but the panel states
  `Changes apply on next start.` Do not imply a hot reload. The existing
  `ServerInstance.config` snapshot makes a future "Reload model" possible, but
  that is out of scope for phase 1.
- **Running status:** derive from `self.instances` by matching `model_path`.
  Show `Running` with a dot and count, `Loading` if all matching instances are
  loading, otherwise `Stopped`. Do not add a second topbar status widget.
- **Delete:** open a confirmation dialog (`Dialog` / `AlertDialog`) naming the
  file and whether it is external. The current handler deletes immediately and
  ignores the `Result` (BACKLOG `M-06`); the redesign must not preserve that
  behavior. Refuse deletion while any instance is running, as today.
- **No model selected:** show a useful panel empty state:
  `Select a model to configure.` If the catalog is empty, the empty state
  explains import and Discover actions.
- **Discover:** curated downloads and the Hugging Face downloader move under a
  `Discover` subview, keeping their existing async/progress behavior. The
  settings panel is hidden there; use the full content width.

### 1.5 Subviews and placement of existing features

| Current feature | New placement | Notes |
|---|---|---|
| Installed models table | `Models` → `Installed` | Primary subview. Selection opens the panel. |
| Curated models table | `Models` → `Discover` | Keep existing download buttons and progress toasts. |
| Hugging Face GGUF downloader | `Models` → `Discover` | Keep the repo input, search, and result download actions. |
| Server & model parameters | `Models` → `Installed` → right panel | All existing fields remain reachable. |
| Models directory / default model / app data | `Settings` | Global app settings, not per-model. Show the models path as read-only text in the catalog header with a "Change in Settings" action. |
| Launch preset selector | `Overview` launcher | Decision: per-model config wins. The launcher preset must no longer override saved context/KV silently; demote it to an explicit opt-in or remove it. Do not duplicate it in the model panel. |
| Demo `Profiles` table | Panel placeholder card only | Non-functional card, visibly marked unavailable. No persistence, no launch behavior. See §5.2. Existing `instance::Profile` is a different concept. |

### 1.6 State model

Keep one owner: `LlamaManagerApp`, as today. The GPUI Kit state-ownership rule
is to put domain and view state in the narrowest owner and avoid a second
hidden source of truth.

New fields (names are proposals, not code):

| Field | Purpose |
|---|---|
| `models_subview: ModelsSubview` | `Installed` or `Discover`. |
| `selected_model_path: Option<String>` | Stable selection identity. |
| `loaded_config_snapshot: Option<ServerConfig>` | Dirty comparison and Reset source. |
| `models_search: Entity<InputState>` | Filters installed rows by filename/quant. |
| `discover_search` / existing HF inputs | Reuse existing entities. |
| `model_panel_open: bool` | Optional for narrow layouts; panel visibility. |
| `model_panel_width: f32` | Only if resizing is approved later (Phase 5). |

Derived state, not stored:

- selected row index;
- dirty flag;
- running state by model path;
- memory estimate for the selected model;
- command preview arguments.

Rules:

- The existing `InputState`/`SelectState`/`SliderState` entities remain the
  controlled behavioral state for fields. `ServerConfig` is collected on demand
  through `collect_server_config()`, not mirrored into a second mutable struct.
- `loaded_config_snapshot` is the only snapshot. It represents "last saved or
  loaded", not "last rendered".
- Do not keep a separate `selected_model_index`; it breaks under filtering.

### 1.7 Dataflow summary

```
select row (path)
  → set selected_model_path
  → load_model_config(app_data_dir, path)
  → apply_server_config_to_ui()
  → loaded_config_snapshot = cfg
  → render panel

edit any control
  → input entity / UI field changes
  → dirty = collect_server_config() != loaded_config_snapshot
  → render footer state

Save
  → collect_server_config()
  → save_model_config(app_data_dir, path, cfg)
  → loaded_config_snapshot = cfg
  → toast + status near Save

Start (Overview launcher, target behavior)
  → collect_server_config()
  → save_model_config()
  → use per-model config as the source of truth
  → optional explicit preset override only when the user turns it on
  → build_server_args()
```

Resolved: per-model config is authoritative. The current silent override of
`context_size`, `cache_type_k`, `cache_type_v`, `device`, and `main_gpu` inside
`start_instance()` must be removed or made opt-in with a visible label. The
panel may then claim "these are the settings used to run".

---

## 2. `DESIGN.md` Alignment Rules (vs the HTML Demo)

`DESIGN.md` wins. The HTML file is a wireframe for layout, hierarchy, and
interaction flow only. The following divergences must be corrected during
implementation.

### 2.1 Visual divergences

| # | Demo pattern | Divergence from `DESIGN.md` | Required alignment |
|---|---|---|---|
| 1 | Sidebar `240px`, radius/sidebar padding 16/12 | `DESIGN.md` sidebar is `232px`; current shell uses 232. | Keep the current 232px shell. Do not resize the sidebar from the demo. |
| 2 | Nav `36px` high, radius 8; active fill `#3F3F3F`; hover `#323232` | `DESIGN.md` navItem radius is 6; active nav = white 12% fill + white 28% border; hover = `listHover #303030`. | Use existing `nav_button` (already radius 6); do not copy demo nav colors. |
| 3 | Font: `Geist` / `Geist Mono` | `DESIGN.md` uses the platform default UI font and `Consolas` for mono. | Do not hardcode Geist. Use theme sans; use `Consolas` only for numbers/paths/logs. |
| 4 | Body `13px`; topbar title `15px` | `DESIGN.md` xs is the workhorse; topbar title is `base` semibold. | Use existing text helpers (`text_xs`, `text_base`, `text_sm`); no new font scale. |
| 5 | Page padding 24 topbar / 16 content / 16 gap | `DESIGN.md`: page padding 20, card padding 18, card gap 14, topbar height 56. | Keep 20px content padding and 14px card gap; topbar stays 56. |
| 6 | Cards `radius:12px`, padding 16, gap 16, no border | `surface_card` is radius 10, padding 18, gap 14, 1px border. | Reuse `surface_card`; no local radius override and no borderless card copy. |
| 7 | `.fld` fill `#323232`, radius 8, transparent border | Input field = `#1F1F1F`, radius 6, `borderInput #3F3F3F` at rest. | Reuse `clean_input` / `clean_select`; never style fields ad hoc. |
| 8 | Focus outline: 2px green | Focus ring = `primary` at 18%, 1.5px, plus `textSecondary` border. Green is not a focus color. | Use the existing `focused_field_frame` behavior. |
| 9 | Primary button `#17B88B` with dark green text | `DESIGN.md`: near-white `#FAFAFA`, on-primary `#181818`; green is never a button fill. | `btn().primary()`; no local green primary. |
| 10 | Danger button red fill | `DESIGN.md` allows danger styling for destructive commitments. | Use the GPUI Kit `danger` variant, not a hand-built red button. |
| 11 | `.btn:active { transform: translateY(1px) }` | `DESIGN.md` motion is limited to the switch spring and toasts; no press translation. | Use the Button pressed state; no transform. |
| 12 | Custom `.seg` segmented control | No segmented-control token; GPUI Kit has `ButtonGroup` / `Toggle` / `Tabs`. | Use `ButtonGroup` or `TabBar` with consistent geometry; do not hand-build a second control. |
| 13 | Switch `32×18`, checked green | `clean_switch` is `36×20`, checked near-white track, dark thumb, spring. | Reuse `clean_switch`; no green switch. |
| 14 | Range input with `linear-gradient` track | `DESIGN.md` forbids gradients; motion/color must use tokens. | Use GPUI Kit `Slider` (already used for `-ngl` and threads). No custom track gradient. |
| 15 | Status badge: 24px high, radius 12, green dot, green text anywhere | Status pill is full radius with a 6px dot; active uses green tint 12% fill / 35% border. Loading color is an open `DESIGN.md` gap. | Use `status_pill` / existing badge helpers. Do not invent a second pill. |
| 16 | Two search inputs in the catalog (`models`, `profiles`) plus settings search | One search per region; the profile table is not shipped, only a disabled placeholder card. | Keep one model search in the catalog; search settings only if per-setting search is approved. |
| 17 | Info icon hidden until row hover/focus | `DESIGN.md`: never hide the only path to an action behind hover; tooltips supplement, not replace, labels. | Put help text below the field or use `.tooltip()` on a visible, focusable label. |
| 18 | Delete icon opacity 0 until row hover | Explicitly forbidden: "Never hide the only path to an action behind hover." | Keep a visible `Configure` action and a visible overflow/delete action, or a visible icon button with an accessible name. |
| 19 | Favorite star per row | New state; no favorite field in `LocalModel` or persistence. | Out of scope per §7.1; see §5. |
| 20 | Sticky table header inside a custom scroll div | Table header/body ownership is a component concern. | Use the existing table helpers; keep the header outside the scrolling body. |
| 21 | Panel `width:420`, `border-left: rgba(white,.08)`, draggable green handle | Panel is a surface; green handle would be decorative accent use. The GPUI Kit design guides allow resizable master-detail regions, but structural borders use theme tokens. | Use `border_subtle`/surface tone; use `h_resizable` only if resizing is approved, with a neutral handle. |
| 22 | Memory bar uses arbitrary `#5a5a5a` / `#7a7a7a` and green KV segment | Green is allowed for GPU memory bars and charts, but other grays should be tokens. | Use theme helpers for weights/buffers; keep green only for the KV/GPU series per `DESIGN.md`. |
| 23 | Tooltip `#3F3F3F` + white 16% border | Popovers/menus/selects use the GPUI Kit popover surface; no second anchored style. | Use GPUI Kit `Tooltip`; no custom positioned tooltip. |
| 24 | Custom dialog overlay + `dbox` radius 12 | Overlay/dialog styling belongs to GPUI Kit `Dialog`; `DESIGN.md` has one popover surface. | Use `Dialog` / `AlertDialog`; do not copy the demo box. |
| 25 | Command footer with arbitrary `<b>` spans and raw HTML code | Mono is for commands/paths; use a `#1F1F1F` inset with 6px radius. | Render a read-only mono block using theme helpers; no raw colored spans. |
| 26 | Uppercase group labels (`MEMORY`, etc.) in current code, mixed title case in demo | `DESIGN.md` Known Gaps: copy casing is mixed; pick one rule. | Standardize new section labels to sentence case (`Memory`, `Multi-GPU`, `Thinking`, …). Do not change unrelated copy in the same task. |
| 27 | `@media(max-width:900px)` hides the sidebar; panel shrinks to 340 | `DESIGN.md`: fixed 232px sidebar; minimum window 960; no collapsed sidebar. | No responsive sidebar hide. Handle narrow windows by truncation, column reduction, and panel minimums. |
| 28 | Topbar contains `Demo hardware`, a second segmented control, `Start`, count, badge | Shell topbar is title + status pill + `Stop all`; page actions belong to the page. | Keep the shell; put model actions in the panel. Start remains on Overview unless a separate decision is made. |
| 29 | Row is a `div` with `tabindex` and Enter/Space handlers | GPUI focus/keyboard behavior must use the framework, not DOM patterns. | Use a focusable row/button pattern, visible selected fill, keyboard activation, and no hidden focus. |
| 30 | Numeric fields right-aligned in a mono font | `DESIGN.md` says numbers right-align or use mono. | Use mono for numeric values where feasible; keep labels sans. |
| 31 | Global hairline `rgba(252,252,252,.08)` | `DESIGN.md` structural border is solid `#3A3A3A` (`border_subtle`). | Use `border_subtle` / theme border helpers everywhere; no translucent white lines. |
| 32 | Selected row fill `--step #3F3F3F`; hover `--raised #323232` | `DESIGN.md` list active is `#363636` and list hover is `#303030`. | Use the theme list-active/list-hover tokens, not the demo's step/raised fills. |

### 2.2 Additional page rules

- **One focal point per surface.** The catalog's selected row and the panel's
  `Save` are the only strong emphasis. Do not add green headings or decorative
  icons to every section.
- **No card inside a card.** The settings panel is a surface. Group settings
  with a section label, spacing, and hairline separators, not nested filled
  boxes.
- **Section order is deliberate.** Put frequently changed runtime settings
  first (`Memory`, `Speed`, `Server`), then sampling, then advanced groups.
- **Copy:** sentence case; names the object and outcome. `Save`, `Reset`,
  `Auto-detect from GGUF`, `Import GGUF…`, `Refresh`, `Configure`, `Delete`.
  Commands that open a picker take `…` (`Link…`, `Import GGUF…`).
- **Flag labels:** keep the teaching flag in the label when it exists in the
  current UI (`Context Size (-c)`, `CPU Threads (-t)`, `Lock Memory in RAM
  (--mlock)`). Do not invent a flag to match the demo.
- **Control semantics:** the GPUI Kit design guides use `Checkbox` for
  independent choices and `Switch` for settings that take effect immediately.
  This page has an explicit `Save`, so a Switch must not imply an instant
  effect. Prefer `Checkbox` for deferred booleans, or keep `clean_switch` only
  for fields that already use it in the current Configuration page and pair it
  with the `Changes apply on next start` note.
- **States:** rest, hover, pressed, selected, focus-visible, disabled, loading,
  error. Every row action and panel action must remain reachable by keyboard.
- **Single deliberate placeholder:** the `Profiles` card is the only disabled
  control allowed, because the user approved it as a visible placeholder. It
  must say it is unavailable, not pretend to be interactive. No other dead
  control is acceptable.
- **Numbers and paths:** mono. Long paths truncate in a fixed lane; never push
  adjacent controls.
- **The panel scrolls, not the page.** The catalog table body scrolls
  independently. This matches `DESIGN.md` region-owned scrolling.

---

## 3. Settings Sections Matrix (Demo vs Existing Code)

The demo groups settings as `Memory`, `Multi-GPU`, `Thinking`, `Speed`,
`Sampling`, `Server`, `Context extension`, `Speculative decoding`, `Adapters`,
and `Extra arguments`. Most fields already exist in `ServerConfig`; several
exist in the backend but have no UI; a few are new.

Legend:

- **Exists** = field, UI, save, and launch mapping already exist.
- **Partial** = field exists but the UI is incomplete, misplaced, or the
  semantics differ.
- **Backend-only** = `ServerConfig`/`build_server_args` supports it, but the UI
  does not expose it.
- **New** = no field and no verified launch mapping.

### 3.1 Memory

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| Context (`--ctx-size`) | `Auto` = model max; slider over 128…native | `context_size`; top-level input + 2K…128K preset pills; default `4096`; `gguf_parser` exposes `context_length` / `recommended_context`; auto-detect sets recommended | No `Auto` choice; default is not model-native; preset cap 128K | Add an `Auto` chip/toggle that uses `context_length`; show native context as help text; keep numeric input and presets. Do not change existing defaults without approval. |
| GPU memory segmented (`Auto` / `Manual` / `CPU only`) | Auto fits as many layers as possible | `execution_mode` (`gpu` / `cpu` / `custom`) + `gpu_layers`; UI uses three cards `Only GPU`, `Only CPU`, `Custom / Hybrid`; GPU maps `-ngl 99` | Demo's `Auto` vs `Manual` semantics do not map 1:1; `Only GPU` is effectively all layers; no explicit Auto label | Keep the three-card model. Rename/clarify copy: `GPU (all layers)`, `CPU only (-ngl 0 --device none)`, `Custom`. Do not add a fourth mode without a backend meaning. |
| GPU layers (`-ngl`) | Slider 0…layer count | `gpu_layers` slider 0…99 + presets; auto-detect clamps `block_count` to 99 | Slider max 99 breaks >99-layer models (BACKLOG `M-03`); no numeric entry | Keep slider, add numeric input, and size max from `block_count` when known; verify `-ngl` semantics for `-1`/`all` with `llama-server --help` before using them. |
| KV cache type (`--cache-type-k`) | One value for K and V: `f16` / `q8_0` / `q4_0` | Separate `cache_type_k` and `cache_type_v` selects in Advanced; defaults `f16`; `build_server_args` skips `f16` | Demo has one control; app has two; placement is advanced | Primary `KV cache type` control writes both K and V. Keep a secondary `V cache override` only if advanced users need asymmetric types. Do not remove `cache_type_v`. |
| Vision (`--mmproj`) | Switch; auto-searches mmproj; disabled when unsupported | `mmproj_path` input + `Link…`/`Clear`; auto-detect fills path when found; parser exposes `mmproj_path` | No switch; no automatic detection on selection; no disabled state; path is a free-text field | Represent as switch backed by `mmproj_path.is_empty()`; on model selection, run the existing parser and prefill the discovered projector; allow manual `Link…`/`Clear`. Disable when the model has no vision projector and no manual path. |
| Memory map (`--no-mmap`) | Switch on = mmap enabled | `no_mmap` checkbox in Advanced; label is inverted ("Disable Memory Mapping") | Checkbox vs switch; inverted label | Use `clean_switch` labeled `Memory map`; checked = `!no_mmap`. Keep the flag mapping. |
| Memory lock (`--mlock`) | Switch | `mlock` checkbox in Advanced | Checkbox vs switch; buried | Use `clean_switch`; place in the same Memory group. |

### 3.2 Multi-GPU

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| Main GPU (`--main-gpu`) | `GPU 0` | `main_gpu` numeric input; `start_instance()` currently overrides it from launcher GPU selection; `gpu_devices` exists | Numeric input instead of a device picker; per-model value is overridden at start; no multi-GPU test on this machine | Populate a `Select` from `gpu_devices` when more than one GPU exists; after Phase 2B removes the override, the per-model value wins. |
| Split mode (`--split-mode`) | `layer` | `split_mode` select: `none`, `layer`, `row`; default `none` | Values match demo; default differs | Keep the select. Show it only with more than one GPU. |
| Tensor split (`--tensor-split`) | Empty = auto | **New**: no `tensor_split` field, no UI | Missing field and missing verified flag | Add only after verifying `--tensor-split` syntax with the installed `llama-server --help`. Hide when one GPU. Do not guess "2,1" parsing rules. |

### 3.3 Thinking

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| Reasoning on/off/auto (`--reasoning`) | `auto` | `reasoning_effort` select (`Default`, `Off`, `Low`, `Medium`, `High`, `Max`); `build_server_args` emits `--reasoning off` only when effort is `off`; comment says `-rea, --reasoning` is verified | A single enum conflates "enable reasoning" and "effort"; no explicit `on`; no separate `auto` reasoning control | Decide the model: either keep effort as the single control, or add `reasoning_enabled` with `auto`/`on`/`off` and keep effort separate. Verify `--reasoning` values first. |
| Reasoning effort (`--reasoning-effort`) | `default` | `reasoning_effort` has `auto`/`off`/`low`/`medium`/`high`/`max`; emitted when not default/auto | Demo lacks `max`; default naming differs | Keep existing values; label the default explicitly. Do not remove `max`. |
| Token budget (`--reasoning-budget`) | Empty = no limit | **New**: no `reasoning_budget` field | Missing field/flag | Add only after `--help` verification. If absent in the installed backend, omit and document. |
| Reasoning format (`--reasoning-format`) | `auto` | Select: `None (Standard / Auto)`, `DeepSeek Legacy (<think>)`, `DeepSeek (reasoning_content)`; collected as `none` / `deepseek-legacy` / `deepseek` | Demo's `auto` is not a stored value; `none` label conflates none/auto; demo options differ | Decide whether "auto" means "emit no flag" (current `none`). Rename label to `None` or add an explicit `Auto` value with a verified mapping. Do not guess a flag value. |
| Chat template / Jinja (`--jinja`) | `auto` | `enable_jinja: bool`; emits `--jinja` only when true; no `--no-jinja` | Tri-state in demo; boolean in app; no explicit off flag | Keep boolean for phase 1. Only add tri-state if `--no-jinja` is verified and the product needs it. |
| Section visibility | Hidden unless model supports reasoning | `DetectedModelParams.has_thinking` exists; UI always shows reasoning fields | No conditional visibility | Gate the group with `has_thinking` when params are known; otherwise show with a neutral note. |

### 3.4 Speed

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| CPU threads (`-t`) | Empty = auto | `threads` slider 1…`threads.max(16)`; subscriber clamps to 1…16 (BACKLOG `M-02`); default from hardware | Slider clamps at 16 even when the slider max is larger; no numeric entry | Fix the clamp and add a numeric field. Keep hardware-derived default. |
| Flash attention (`-fa` / `--flash-attn`) | `auto` / `on` / `off` | `flash_attention: bool`; switch in the main section; emits `-fa auto` when true, `-fa off` when false | Boolean cannot represent Auto/On/Off; flag name differs from demo | Keep the switch for phase 1 (`Auto` when on). If tri-state is required, add a `Select` and verify `-fa` values against `--help`. Do not add `--flash-attn` blindly. |
| Parallel slots (`--parallel`) | `1` | `parallel_slots` input in Advanced; default `1`; emits `-np` only when >1 | Placement only | Move to `Speed`; keep numeric input. |
| Batch size (`-b`) | `4096` | `batch_size` input in Advanced; default `512`; always emitted | Default differs from demo; placement | Keep current default unless approved; move to `Speed`. |
| Micro-batch (`-ub`) | `512` | `micro_batch_size` input in Advanced; default `512`; emitted when >0 | Placement only | Move to `Speed`. |
| Continuous batching (`--no-cont-batching`) | On | `cont_batching: bool` in Advanced; emits `-cb` when true; demo disables with `--no-cont-batching` | Flag semantics likely differ; must verify `-cb` vs `--cont-batching` / `--no-cont-batching` | **Do not change behavior blind.** Verify with the installed `llama-server --help`; then expose a correctly labeled switch. If `-cb` is invalid, fix the mapping as a separate bug. |
| Max tokens (`-n`) | Not in demo | `max_predict` in the main section; `-1` unlimited; default `-1` | App-only field | Keep it; place near Context or in Speed. Do not drop it. |

### 3.5 Sampling

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| Temperature (`--temp`) | `0.65` | `temperature` input; default `0.7`; emitted when >0 | Default differs | Keep field. Align default only with approval; zero handling is BACKLOG `H-11`. |
| Top P (`--top-p`) | `0.95` | `top_p`; default `0.9`; emitted when >0 and ≤1 | Default differs | Same as above. |
| Top K (`--top-k`) | `40` | `top_k`; default `40` | None | Keep. |
| Min P (`--min-p`) | `0.05` | `min_p`; default `0.05` | None | Keep. |
| Typical P (`--typical`) | `1` | `typical_p`; default `1.0`; emitted when ≠1 | None | Keep. |
| Repeat penalty (`--repeat-penalty`) | `1` | `repeat_penalty`; default `1.1` | Default differs | Keep; align only with approval. |
| Repeat window (`--repeat-last-n`) | `64` | `repeat_last_n`; default `64` | None | Keep. |
| Presence penalty (`--presence-penalty`) | `0` | `presence_penalty`; default `0`; emitted when ≠0 | None | Keep. |
| Frequency penalty (`--frequency-penalty`) | `0` | `frequency_penalty`; default `0` | None | Keep. |
| Seed (`--seed`) | Empty = random | `seed` input; default `-1`; emitted when ≥0 | None | Keep. |
| Advanced visibility | Some sampling fields hidden behind `Advanced` | Entire sampling group is hidden behind the current advanced accordion | Placement only | Keep sampling under `Advanced` but make the grouping legible. Do not duplicate every field at top level. |

### 3.6 Server

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| Host (`--host`) | `127.0.0.1` | `host` input; default `127.0.0.1`; help text warns about LAN | No warning/confirmation for `0.0.0.0` (BACKLOG `H-13`) | Keep field; add the H-13 warning before treating this page as complete. Do not silently expose the API. |
| Port (`--port`) | Empty = auto 8081 | `port` input; default `8080`; start reserves a free port and reports it | Auto-port semantics differ; `collect_server_config` falls back to 8080 | Keep explicit port + display the reserved port at start. Do not claim the field is an auto allocator. |
| Metrics (`--metrics`) | On, toggleable | `metrics` checkbox forced `true` and disabled; `collect_server_config` and `apply_server_config_to_ui` force true; required by Overview stats | User cannot disable; demo allows it | Keep forced-on with a clear explanation, or add a toggle with a visible warning that Overview stats stop. Decide explicitly; do not leave a disabled checkbox that looks broken. |
| Embeddings (`--embeddings`) | Off, toggleable | `embedding` checkbox in Advanced; `build_server_args` emits `--embedding` | Flag name differs (`--embedding` vs demo `--embeddings`); placement | Keep field; verify the supported flag spelling with `--help` before renaming. Move to `Server`. |
| HTTP threads (`--threads-http`) | Empty = auto | `threads_http` input in Advanced; default `0` (omitted) | Placement | Move to `Server`; label `HTTP threads`. |
| Router mode (`--models-path`) | Off | `router_mode` switch card; `models_dir` comes from the global models-dir input; no path field in the config page | Demo shows a conditional models path; app hides the path in Settings; per-model config stores a stale `models_dir` | Treat `models_dir` as a global app setting. Show it read-only under the router switch with `Change in Settings`. Do not duplicate the folder picker. |
| Models path (`--models-path`) | Conditional text field | `models_dir` string in `ServerConfig`, copied from the global input at collect time | Stale per-model value risk; no panel control | Do not edit per model. Normalize to the current `AppSettings.models_dir` when saving/starting, or exclude it from per-model display. |

### 3.7 Context extension

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| RoPE scaling (`--rope-scaling`) | `auto` | `rope_scaling` select: `none`, `linear`, `yarn`; default `none`; emits only when not none | No `auto` value | Keep values; use `none` as "emit nothing". Label as `None (auto)`. Verify whether the backend accepts `auto` before adding it. |
| RoPE scale (`--rope-scale`) | Empty = auto | `rope_scale` input; default `1.0`; emitted when ≠1 | Empty vs 1.0 semantics are close | Keep numeric; show `1.0` as default/auto-equivalent. |
| RoPE base (`--rope-freq-base`) | Empty = auto | `rope_freq_base` input; default `0`; emitted when >0 | Empty vs 0 semantics are close | Keep numeric; use placeholder `Auto` and explain `0 = backend default`. |

### 3.8 Speculative decoding

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| Type (`--spec-type`) | `none` | `draft_spec_type` exists; emitted when not empty/none; UI missing | Backend-only | Add a `Select` (`none` / `draft` / `ngram`) only after verifying the accepted values. |
| Draft model (`-md`) | `auto` / `none` | `draft_model_path` input + `Link…`/`Clear`; emitted when the path exists | No auto-discovery in the panel; no tri-state | Keep path picker. If "auto" is desired, define it as "search the model folder with the existing parser" and do not invent a flag. |
| Draft max (`--spec-draft-n-max`) | Empty = auto | `draft_max_tokens` exists; default `16`; emitted when >0 and draft/spec enabled; UI missing | Backend-only | Add numeric input; label with the verified flag. |
| Draft min (`--spec-draft-n-min`) | Empty = auto | **New**: no `draft_min_tokens` field | Missing field/flag | Add only after `--help` verification; otherwise omit and document. |
| Draft GPU layers | Not in demo | `draft_gpu_layers` exists; emits `--spec-draft-ngl`; UI missing | App-only | Add in Advanced if speculative controls are added; keep CPU-only behavior (`0`, `--device none`). |

### 3.9 Adapters

| Demo control (flag) | Demo default | Current code | Gap | Plan |
|---|---|---|---|---|
| LoRA file (`--lora`) | Empty | `lora_adapters: Vec<LoraAdapterConfig>` with `path`, `scale`, `enabled`; UI has an `Add LoRA Adapter…` button but the handler is incomplete (BACKLOG `M-04`) | UI incomplete; demo models a single adapter | Fix the add/remove/scale/enable flow. Keep the list; do not reduce the backend to one LoRA. |
| LoRA scale (`--lora-scaled`) | `1` | `LoraAdapterConfig.scale`; `build_server_args` currently joins all enabled paths with `--lora` and does not emit `--lora-scaled` | Scale is stored but not applied | Either implement `--lora-scaled` for non-1 scale after `--help` verification, or hide scale until supported. Do not show a control that does nothing. |
| Control vector (`--control-vector`) | Empty | **New**: no field | Missing field/flag | Out of scope unless explicitly requested; verify before adding. |

### 3.10 Extra arguments

| Demo control | Demo behavior | Current code | Gap | Plan |
|---|---|---|---|---|
| Extra arguments | Textarea; quotes supported; refuses flags the app owns | Single-line `extra_args_input`; `split_whitespace()`; no quoting; no owned-flag rejection (BACKLOG `H-02`) | Dangerous/misleading for values with spaces | Use a multi-line input if available; fix parsing in a separate change (H-02) before advertising quoting. Clearly state that arguments are passed through. Do not add a shell. |

### 3.11 Fields that exist in the app but not in the demo

These must remain reachable; do not silently drop them during the merge.

| Field | Current UI | Plan |
|---|---|---|
| `max_predict` (`-n`) | Main config section | Keep near Context or in Speed. |
| `threads_batch` (`-tb`) | Advanced → Concurrency | Keep in Advanced → Server/Concurrency. |
| `device` (`--device`) | No direct UI; set by launcher GPU/CPU mode | Keep derived; do not expose a raw text field. |
| `execution_mode` | Three mode cards | Keep; map carefully to flags. |
| `draft_gpu_layers` | No UI | Expose only with speculative controls. |
| `draft_max_tokens` | No UI | Expose with speculative controls. |
| `draft_spec_type` | No UI | Expose with speculative controls. |
| `models_dir` | Global Settings input, copied into config | Treat as global; do not per-model edit. |
| `lora_adapters` list | Partially wired | Complete with visible actions and scaling. |
| `metrics` | Forced-on disabled checkbox | Explain or make a real toggle. |
| `no_mmap`, `mlock` | Checkboxes | Convert to switches in Memory. |

### 3.12 Behavioral mismatches to resolve before calling the page truthful

1. **Launch override — resolved: per-model config wins.** `start_instance()`
   currently overrides context/KV with `instance::Profile` and overrides GPU
   fields with the launcher selection. Remove that silent override. If a launch
   preset remains, it becomes an explicit opt-in with a visible label. The panel
   is the source of truth.
2. **Config identity.** `model_config_path()` keys by filename. Two models with
   the same filename share a config (`H-12`). The unified page should not make
   this more visible without fixing it or documenting it.
3. **Router path ownership.** `models_dir` is global but serialized per model.
   Make the global setting the source of truth.
4. **Metrics forced on.** The current disabled checkbox looks like a broken
   control. Decide whether it is a product constraint or a toggle.
5. **Zero-valued sampling.** `build_server_args` omits zero values, so a user
   cannot request greedy sampling with `temperature = 0` (`H-11`). Do not
   advertise "0 = greedy" until fixed.
6. **Extra arguments.** Whitespace splitting breaks quoted values (`H-02`).
7. **Delete errors.** The current delete path ignores `Result` (`M-06`).

### 3.13 Recommended section order in the panel

1. Header: filename, path, size/quant, running state.
2. `Memory`: Context, GPU mode/layers, KV cache, Vision, Memory map, Memory lock.
3. `Speed`: CPU threads, Flash attention, Parallel slots, Batch, Micro-batch,
   Continuous batching.
4. `Server`: Host, Port, Metrics, Embeddings, HTTP threads, Router + models
   path.
5. `Sampling` (under Advanced): temperature, top-p, top-k, min-p, typical,
   repeat penalty/window, presence/frequency, seed.
6. `Thinking` (under Advanced): reasoning controls, effort, budget, format,
   Jinja.
7. `Multi-GPU` (under Advanced, only with >1 GPU): main GPU, split mode,
   tensor split.
8. `Context extension` (under Advanced): RoPE scaling/scale/base.
9. `Speculative decoding` (under Advanced): type, draft model, draft max/min,
   draft GPU layers.
10. `Adapters` (under Advanced): LoRA list. Control vector only if separately
    requested and verified.
11. `Extra arguments` (under Advanced).
12. `Profiles`: disabled placeholder card, clearly marked unavailable. No table.
13. Footer: dirty state, `Reset`, `Save`, command preview (preview deferred).

This order keeps the demo's hierarchy but makes the advanced boundary explicit
and keeps frequently changed runtime controls near the top.

---

## 4. Feasibility Audit and Alternatives

Audited against `gpui-kit`, the GPUI Kit Coding Guides, the GPUI Kit Design
Guides, and `unslop`.

### 4.1 Reusable components and helpers

| Need | GPUI Kit / existing helper | Fit |
|---|---|---|
| Page shell, sidebar, topbar | Existing `main.rs` shell | Reuse. Do not clone the demo shell. |
| Catalog card and header | `surface_card`, `surface_header` | Reuse. |
| Table | Existing `table_container`, `table_header_row`, `table_row`; optionally `table::DataTable` | The current hand-built rows are consistent with the app. Use `DataTable` only if sorting/filtering/virtualization become necessary. |
| Table header outside scroll | Existing table helpers | Keep header outside the body; no custom sticky CSS. |
| Model search | `InputState` + `Input` | Reuse `clean_input`; filter in state. |
| Model selection | Focusable row / `Button` pattern | Selected fill, keyboard activation, stable by path. |
| Subview switch | `tab::TabBar` or `button::ButtonGroup` | Prefer `TabBar` for `Installed` / `Discover`; a segmented control is acceptable only via `ButtonGroup`. |
| Settings fields | `clean_input`, `clean_select` | Reuse; do not style fields locally. |
| Toggles | `clean_switch` | Reuse for map/lock/vision/batching. |
| Sliders | `Slider` + `SliderState` | Already used for `-ngl` and threads. |
| Numeric fields | `Input` or `input::NumberInput` | Use `NumberInput` only if its event/validation contract fits; otherwise `Input` + parse is consistent with current code. |
| Advanced disclosure | `accordion::Accordion` / `collapsible::Collapsible` or the current custom header | Reuse the current `config_adv_open` pattern; a library `Accordion` is optional. |
| Tooltips | `tooltip::Tooltip` via `.tooltip()` | Use only as a supplement; critical help stays visible. |
| Confirmation dialog | `Dialog` / `AlertDialog` via `WindowExt` | Use for delete. |
| Download progress | Existing download toast + `Progress` | Keep. |
| Command preview | Mono text block + `Clipboard` or clipboard action | Verify the clipboard API; do not fake a Copy button. |
| Resizable panel | `h_resizable`, `resizable_panel`, `ResizableState` | Available, but deferred to Phase 5; fixed width first. |
| Memory bar | `div` segments with theme tokens; `chart` only if a real chart is needed | Do not add a chart library for one bar. |
| Icons | Lucide `IconName` | One family only. |

### 4.2 Unsupported / anti-pattern requests and alternatives

| Demo request | Why it fails the audit | Alternative |
|---|---|---|
| Green primary `Start` / `Save` buttons | `DESIGN.md`: green is never a button fill; primary is near-white. | `btn().primary()`. |
| Green focus ring | Focus is a primary/white ring; green is status/chart only. | Existing focused field frame; add a visible focus ring for rows and icon buttons if missing. |
| Custom segmented GPU mode | A second segmented-control style; selection must use the item's own surface, not a new component. | Keep the three execution-mode cards; use `ButtonGroup` only for `Installed`/`Discover`. |
| Custom green switch | Library switch has defined geometry and near-white checked state. | `clean_switch`. |
| Gradient range track and custom thumb | No gradients; no one-off control geometry. | `Slider`. |
| Hover-only delete and info icons | Explicitly forbidden: the only path to an action cannot be hover-only. Inspired-by-AI hover toolbars are called out by the design guides and `unslop`. | Visible `Configure` + overflow menu/visible delete; visible help text or tooltip on a focusable label. |
| Two/three search boxes on one screen | Redundant search regions; `unslop` warns against noisy chrome. | One search per visible region; remove the profile search unless profiles ship. |
| Favorites (stars) | New data and persistence; no current field. | Out of scope; add only with a persistence design. |
| Profiles table and "Save as new profile" | New data model; conflicts with `instance::Profile`; needs file format, naming, migration, and launch semantics. | Decisions: ship a **non-functional panel card placeholder only**, visibly marked unavailable. No table, no persistence, no launch behavior. Full feature stays out of scope. |
| Per-setting search that filters arbitrary rows | New behavior; requires stable row identity, matching, and auto-expansion of hidden groups. Useful but not required. | Deferred to Phase 5; keep the current advanced disclosure first. |
| "Fit to VRAM" | Backend can estimate (`estimate_memory`), but there is no fit algorithm and no guarantee that context is the only lever. | Deferred to Phase 5: implement a pure helper that reduces context by the model's native steps and re-estimates; show the proposed value before applying. Do not silently change GPU layers. |
| "Reload model" when settings changed | Requires stop/start, applied-config comparison, and safe handling of running instances. `ServerInstance.config` makes comparison possible, but restart semantics are not designed. | Phase 5 or later. Phase 1 states "Changes apply on next start." |
| Resizable panel with a green handle | Resizing is supported, but the handle color is decorative accent. | Fixed 380px panel in the first implementation; if resizing is added, use a neutral `resize_handle` and persist the width. |
| Command execution from the preview | The app spawns `llama-server`; a shell command surface invites command injection and bypasses validation. | Read-only preview plus Copy. Never execute pasted text. |
| Parsing the demo's "Auto" values as new flags | AGENTS.md forbids guessing CLI flags. | Verify every new flag with the installed `llama-server --help`; if not verifiable, omit it. |

### 4.3 Feature feasibility summary

| Feature | Feasibility | Effort | Notes |
|---|---|---|---|
| Catalog + settings panel layout | High | M | Master-detail is an approved shell. Main work is composition and state wiring. |
| Stable selection by path | High | S | Replace index selection; update handlers. |
| Dirty tracking and Reset | High | S–M | Compare collected config to `loaded_config_snapshot`. |
| Save via existing path | High | S | Already exists; adjust to selected model and refresh snapshot. |
| Subviews for Discover | High | S | Move existing cards into a subview. |
| Search installed models | High | S | Filter in state; no custom component needed. |
| Auto context | High | S | `DetectedModelParams.context_length` exists. |
| Unified KV cache control | High | S | Write both K and V; keep advanced override. |
| Memory estimate in panel | High | S | Reuse `estimate_memory`; build a plan from current config, not the launcher profile. |
| Fit to VRAM / context | Medium | M | Needs a pure fit helper and a clear policy for GPU layers vs context. |
| Command preview | Medium | S–M | `build_server_args` exists; need safe display and quoting correctness (H-02). |
| Running status by model | High | S | Match `instances` by `model_path`. |
| Delete confirmation and error handling | High | S | Dialog + check `Result` (M-06). |
| Tensor split | Medium | S–M | Field + flag verification + hidden on single GPU. |
| Reasoning budget / draft min | Medium | S–M | Only if `--help` confirms the flags. |
| Control vector | Medium | S–M | New field, file picker, flag verification. |
| Profiles per model | Low–Medium | L | New data model, migration, launch semantics, UI. Only a disabled placeholder card ships in this task. |
| Favorites | Low | S–M | New persisted field + filter/sort. |
| Live reload of running instance | Medium | M–L | Stop/start, race handling, applied snapshot, user feedback. |
| Per-setting search | Medium | M | Filtering hidden groups, empty states, keyboard focus. |
| Resizable panel | High | S | `h_resizable`; persist width; handle color neutral. |

### 4.4 Flag verification checklist (mandatory before adding controls)

AGENTS.md: never guess llama.cpp flags or values. Locate the installed backend
through app settings and run `llama-server --help`. Record the exact output for
each item before implementation.

- [ ] `--tensor-split` syntax and value format.
- [ ] `--reasoning-budget` exists and its value type/range.
- [ ] `--spec-draft-n-min` or the current equivalent; confirm `--spec-draft-n-max`.
- [ ] `--spec-type` accepted values (demo uses `draft` / `ngram`).
- [ ] `--control-vector` and any scale flag.
- [ ] `--no-jinja` vs only `--jinja`.
- [ ] `--cont-batching`, `-cb`, `--no-cont-batching`: which are valid, and the
      default.
- [ ] `--embedding` vs `--embeddings`.
- [ ] `-fa` accepted values (`auto`, `on`, `off`) and whether `--flash-attn` is
      an alias.
- [ ] `--cache-type-v` support.
- [ ] `--split-mode` values (`none`, `layer`, `row`) and whether more exist.
- [ ] `--rope-scaling` values (`none`, `linear`, `yarn`, `auto`).
- [ ] `--main-gpu` indexing base (0 or 1).
- [ ] `-ngl` semantics for `-1` / `all`, if the UI needs more than the layer
      count.

If a flag cannot be verified, do not add its control. Ask the user.

### 4.5 Architecture and state notes

- Follow the GPUI Kit state-ownership rule: `LlamaManagerApp` remains the owner;
  input/select/slider entities remain the behavioral controls; no second hidden
  config source.
- Keep the render function compositional. Split `render_models` into small
  methods:
  - `render_models_catalog`
  - `render_models_discover`
  - `render_model_panel`
  - `render_model_panel_section`
  - `render_model_command_preview`
- Do not create a new feature entity just to hold every field. The app already
  uses one entity; a second entity would duplicate ownership and complicate
  input subscriptions.
- Convert index-based handlers to path-based handlers. A helper
  `selected_model()` returns `Option<&LocalModel>` by path.
- Keep `collect_server_config()` and `apply_server_config_to_ui()` as the single
  mapping layer. Do not add a second field mapper in the panel.
- `render` must not notify unconditionally. Dirty state should be computed
  during render or updated only on mutations that can change it.

### 4.6 Testing strategy

Unit-testable without GUI:

- selection lookup by path survives reordering/filtering;
- dirty comparison treats `0.70` and `0.7` as equal;
- config save/load round trip for the panel fields;
- command preview matches `build_server_args` for a known config;
- context fit helper never returns below a documented minimum or above the
  native context;
- memory estimate uses the model's `context_length` / `block_count` when
  available;
- starting from a saved config uses its context/KV/device values, not a launch
  preset;
- the Profiles placeholder never contributes arguments or config keys;
- no new config field is silently dropped by `serde` defaults.

Requires GUI verification by the user:

- selecting a model loads its saved values;
- editing shows dirty, Save persists, Reset restores;
- switching models discards uncommitted edits only after a documented
  confirmation or with an explicit discard path;
- delete confirmation and error path;
- running/loading/stopped states match Overview;
- keyboard focus order and visible focus;
- layout at 960×640 and 1160×760.

Do not mark these "DONE" without user verification.

---

## 5. Out-of-Scope Items

### 5.1 Demo hardware widget — intentionally omitted

The demo's topbar hardware selector (`Demo hardware`, `1 GPU`, `2 GPUs`) is
**excluded entirely**. It is demo scaffolding: it mutates a fake `HW` constant
and drives a fake memory estimate. The real app already has:

- `hardware::detect_hardware()` for platform/GPU/VRAM;
- `instance::list_devices()` / `gpu_devices` for device selection;
- `log_parse::estimate_memory()` for the real estimate;
- the sidebar hardware footer for the detected summary.

Implementing the demo control would add a fake mode switch with no backend
meaning and would duplicate hardware truth. The unified page must not include
it. The multi-GPU group may still read the real `gpu_devices` count.

### 5.2 Other exclusions

- **Playground / in-app chat** — already removed by CR-03; never recreate.
- **Profiles table and "Save as new profile"** — the feature stays out of
  scope: new data model, persistence, migration, and launch semantics. Existing
  `instance::Profile` is a launch preset, not a saved profile.
  - **Approved exception:** a **non-functional Profiles card** in the panel,
    placed after `Extra arguments` and before the footer.
  - The card shows the section title `Profiles`, one line of explanatory copy
    (`Not available yet. One model will be able to keep several named
    configurations.`), and a disabled `Save as new profile` button.
  - It must not look broken: use the disabled control state, a muted helper
    line, and no fake rows. Do not show an empty table with dead icons.
  - It stores nothing, loads nothing, and never reaches `ServerConfig`,
    `build_server_args`, or the launch path.
  - Track it in `docs/BACKLOG.md` as a visible placeholder so it is removed or
    completed later. A disabled control is technical debt, not a feature.
- **Favorite stars** — out of scope; no persistence and no current field.
- **Per-setting search** — out of scope; not required for the first merge.
- **Resizable panel** — out of scope; fixed 380px first.
- **Reload running model** — out of scope; phase 1 says changes apply on next
  start.
- **Fit to VRAM** — out of scope for this task; needs an approved fit policy.
- **Command preview / Copy** — out of scope for this task; do it after H-02
  quoting is fixed.
- **Command execution** — never.
- **Control vector** — only if explicitly requested and verified.
- **Light theme** — `DESIGN.md` says dark-only; do not derive one.
- **Sidebar collapse** — `DESIGN.md` Known Gaps; not part of this task.
- **Changing global app settings** — models directory, app data directory,
  default model, and active backend stay in `Settings`.
- **Chat-only Go features** — do not port them.

---

## 6. Phased Implementation Checklist

Do not combine the large UI merge with unrelated bug fixes. Each phase should
be a reviewable change. Fixes such as H-02, H-11, H-12, H-13, M-02, M-03, and
M-06 are separate tasks unless the user explicitly bundles them.

### Phase 0 — Decisions and guardrails

Decisions are confirmed (see §7.1). Remaining work:

- [x] Confirm the page name `Models` and removal of `Configuration` from the
      sidebar.
- [x] Decide whether per-model saved settings are authoritative at start, or
      whether launch presets override context/KV. **Resolved: per-model config
      wins; remove the silent preset override or make it explicit opt-in.**
- [x] Confirm profiles/favorites are out of scope. **Resolved: favorites out;
      Profiles ships as a disabled placeholder card only.**
- [x] Confirm the panel is fixed-width. **Resolved: fixed ~380px.**
- [x] Confirm new-flag verification is allowed. **Resolved: allowed, using the
      installed backend's `llama-server --help`.**
- [ ] Record the exact `llama-server --help` output for the flags in §4.4.
  - Deferred (2026-12-10): เครื่องนี้เพิ่งลง Windows ใหม่และยังไม่มี `llama-server` backend ติดตั้งอยู่
    จึง verify flags ไม่ได้ Phase 1–2B ใช้เฉพาะ flags/fields เดิมเท่านั้น (ไม่มี flag ใหม่);
    ให้ทำ checklist นี้ก่อน Phase 4 เมื่อติดตั้ง backend แล้ว
- [x] Record the current Clippy baseline and test baseline before edits. (2026-12-10: `cargo check` ผ่าน, `cargo test` 50 ผ่าน, `cargo clippy` exit 0 มี warning เดิม 25 (bin) / 27 (test), `cargo fmt --check` มี diff เดิมหลายไฟล์ — ดูรายงานงาน Phase 0–2B)
- [x] Add the disabled Profiles placeholder card to `docs/BACKLOG.md` as debt. (FP-Profiles ใน §3.3)

Exit criteria: decisions recorded in this plan or `BACKLOG.md`; no unresolved
question blocks phase 1.

### Phase 1 — Shell, navigation, and selection

- [x] Keep `Tab::Configuration` as a temporary fallback during Phase 1. Do not
      remove the nav item until Phase 2 proves field parity in the new panel.
- [x] Update Overview deep links to `Tab::Models` plus model selection.
- [x] Add `selected_model_path` and path-based selection helpers.
- [x] Add the `Installed` / `Discover` subview switch using an existing
      component.
- [x] Move curated/HF cards into `Discover` without changing their behavior.
- [x] Keep the existing models table as the starting point; remove
      index-based actions.
- [x] Add the right panel scaffold with an empty state.

Exit criteria: navigation works; `cargo check`, tests, Clippy, and fmt pass;
every existing field still has a reachable UI; old deep links open the correct
model. The old Configuration page may still exist as a fallback.

### Phase 2 — Panel with existing fields

- [x] Render the panel header (filename, path, size/quant, status).
- [x] Reuse `clean_input`, `clean_select`, `clean_switch`, `Slider`.
- [x] Group `Memory`, `Speed`, `Server`, and Advanced.
- [x] Wire `apply_server_config_to_ui` / `collect_server_config`.
- [x] Add `loaded_config_snapshot` and dirty comparison.
- [x] Add `Save` and `Reset` in a sticky footer.
- [x] Add the `Changes apply on next start` note.
- [x] Add Auto-detect, and make it update dirty state.
- [x] Add delete confirmation and `Result` handling.
- [x] Add running/loading/stopped status by model path.
- [x] Add the disabled `Profiles` placeholder card after `Extra arguments`.

Exit criteria: all existing `ServerConfig` fields are reachable in the panel;
save/load round trip works; no regressions in Overview/launcher; tests pass.

### Phase 2B — Behavioral truth and safety fixes (separate commits)

Keep these separate from the UI merge.

- [x] Remove the silent launch override of context/KV and device in
      `start_instance()`; per-model config wins. If a launch preset remains,
      make it explicit opt-in and label it.
- [x] Add the `0.0.0.0` host warning/confirmation (H-13).
- [x] After field parity is proven, remove `Tab::Configuration` from
      `src/models.rs`, the nav item and render arm in `src/main.rs`, and delete
      the standalone renderer in `src/ui/config.rs`.
- [x] Update `Tab::title` and any remaining `Tab::Configuration` references.
- [x] Add a config round-trip test proving the saved values reach
      `build_server_args` unchanged.

Exit criteria: the launcher uses the saved per-model config; `Configuration` is
gone from the nav; H-13 is handled; tests pass.

### Phase 3 — DESIGN alignment and layout polish

- [ ] Apply the divergence table in §2.
- [ ] Remove green primary/focus/switch/slider-handle uses.
- [ ] Replace hover-only actions with visible actions.
- [ ] Unify section labels and copy casing.
- [ ] Verify 960×640 and 1160×760 layouts; handle table truncation and
      action overflow.
- [ ] Verify keyboard focus and visible focus on rows, fields, and actions.
- [ ] Verify selected row fill vs hover vs focus.
- [ ] No nested filled cards; panel uses a hairline and surface tone.
- [ ] No custom tooltip, dialog, or anchored surface.

Exit criteria: visual review against `DESIGN.md`; user confirms appearance.

### Phase 4 — Missing existing-backend controls

Only after flag verification:

- [ ] Unified KV cache control (K/V override remains in Advanced).
- [ ] Auto context and native-context display.
- [ ] Memory map / memory lock switches.
- [ ] Vision switch backed by `mmproj_path` with auto-detection on select.
- [ ] Reasoning group visibility using `has_thinking`.
- [ ] Speculative decoding controls (`draft_spec_type`, `draft_max_tokens`,
      `draft_gpu_layers`) if verified.
- [ ] Complete LoRA adapter list (add/remove/enable/scale) and fix M-04.
- [ ] Fix CPU-thread clamp (M-02) and `-ngl` max (M-03) if touched.
- [ ] Fix or document the continuous-batching flag mismatch.
- [ ] Fix or document metrics forced-on behavior.
- [ ] Fix or document router `models_dir` ownership.

Exit criteria: every exposed control has a verified flag and a persistence
path; no dead controls except the explicitly tracked, disabled Profiles
placeholder; tests cover mapping.

### Phase 5 — Deferred value-adds ("phase 2" in the decision log)

These are approved in principle but deliberately deferred until the merged page
is stable.

- [ ] Memory estimate in the panel, using the selected model's real metadata.
- [ ] Fit to VRAM / fit context, with a preview and undo/Reset.
- [ ] Command preview + Copy, after H-02 quoting is correct.
- [ ] Resizable panel with neutral handle and persisted width.
- [ ] Per-setting search with auto-expanded groups.
- [ ] Full Profiles data model and favorites. The disabled placeholder card
      ships earlier; the working feature does not.

Exit criteria: each item has its own decision and tests; no silent behavior
changes.

### Phase 6 — Documentation and handoff

- [ ] Update `docs/BACKLOG.md` with completed items and new dependencies.
- [ ] Update `docs/TESTING.md` with manual GUI checks and expected results.
- [ ] Update `docs/OVERVIEW.md` if the page/tab structure changes.
- [ ] Record remaining user checks as "pending user verify".
- [ ] Commit the plan/implementation separately from bug fixes.

Exit criteria: docs match the code; manual checks are either verified or
clearly pending.

---

## 7. Decisions and Remaining Questions (Thai)

### 7.1 Decision log (2026-12-09)

มติต่อไปนี้ถือเป็นข้อผูกมัดของ plan นี้แล้ว

| # | หัวข้อ | มติ | ผลต่อ plan |
|---|---|---|---|
| 1 | ชื่อหน้าและเมนู | `Models` (พหูพจน์), ลบ `Configuration` | §1.1, §1.2, Phase 1 |
| 2 | แหล่งความจริงของ config | per-model config ชนะ | ลบ silent override ใน `start_instance()`; preset ต้องเป็น opt-in (§1.7, §3.12, Phase 2B) |
| 3 | Profiles | ยังไม่ทำ function แต่ทำ card UI รอไว้ | disabled placeholder card เท่านั้น (§5.2, Phase 2) |
| 4 | Favorites | ยังไม่ทำ | อยู่นอก scope |
| 5 | ชื่อไฟล์ plan | คงชื่อเดิม | `docs/plan/unified-models-view-plan.md` |
| 6 | Panel | ความกว้างคงที่ ~380px | ไม่ทำ `h_resizable` ในรอบนี้ |
| 7 | Discover | ย้าย Curated + Hugging Face เป็น subview | §1.5, Phase 1 |
| 8 | Memory estimate / Fit to VRAM | เลื่อนไป phase ถัดไป | อยู่ใน Phase 5 |
| 9 | Command preview | เลื่อนไปหลังแก้ H-02 | อยู่ใน Phase 5 |
| 10 | Metrics | บังคับเปิด + อธิบาย | คง checkbox/ข้อความอธิบาย; ไม่ทำ toggle |
| 11 | ตรวจ flags | อนุญาตให้รัน `llama-server --help` | §4.4 เป็น checklist บังคับ |
| 12 | ค่า default | คงค่าเดิม | ห้ามเปลี่ยน temp/top-p/repeat/batch/port โดยไม่มีการอนุมัติใหม่ |
| 13 | H-12 config key | แยกงานต่างหาก | ระบุข้อจำกัดเรื่องชื่อไฟล์ซ้ำใน UI/plan; ไม่แก้ในงานนี้ |
| 14 | H-13 LAN warning | ทำก่อนถือว่างานเสร็จ | อยู่ใน Phase 2B |
| 15 | หน้าจอ 960px | ตัด `Modified` + truncate | §1.3, Phase 3 |

### 7.2 Questions still open

1. **ตำแหน่ง backend ที่ใช้ตรวจ flags:** ต้องระบุ path ของ `llama-server`
   ที่ติดตั้งผ่าน app settings (`app_data_dir`/backend) เพื่อรัน `--help`
   ได้จริง — ให้ agent ค้นหาเองได้ หรือผู้ใช้จะชี้ path?
2. **Flags ที่ตรวจแล้วไม่มี:** ถ้า `--tensor-split`, `--reasoning-budget`,
   `--spec-draft-n-min`, `--control-vector`, `--no-jinja`, หรือ
   `--no-cont-batching` ไม่มีใน backend ที่ติดตั้ง ให้ตัด control นั้นออกแล้ว
   บันทึกใน `BACKLOG.md` ใช่หรือไม่? (แนะนำ: ใช่)
3. **ข้อความ placeholder ของ Profiles:** ใช้ข้อความภาษาอังกฤษตาม §5.2
   (`Not available yet. One model will be able to keep several named
   configurations.`) หรือต้องการข้อความไทย/ข้อความอื่น?
4. **H-12 ใน UI:** จะแสดงคำเตือนเรื่อง config ชนกันเมื่อชื่อไฟล์ซ้ำหรือไม่?
   (แนะนำ: แสดง hint ที่ panel header จนกว่างาน H-12 จะเสร็จ)
5. **Preset ที่เหลือ:** ถ้ายังเก็บ `Default` / `Long context` / `Fast` ไว้เป็น
   ทางเลือกหลังจาก per-model config ชนะ ต้องการให้มันเป็นปุ่ม "Apply preset"
   ที่เขียนค่าลงฟอร์ม (แก้ไขได้ก่อน Save) หรือเป็น override ตอน Start แบบ
   explicit? (แนะนำ: Apply preset ที่เขียนลงฟอร์ม เพื่อให้เห็นค่าก่อน Save)

---

## Appendix A — Planned File Touch Map (for implementation)

| File | Planned change |
|---|---|
| `src/models.rs` | Remove `Tab::Configuration`; update `Tab::title`. |
| `src/main.rs` | Remove nav item/render arm; update deep links; add page state fields. |
| `src/ui/models.rs` | Become the unified page: catalog, Discover, panel, actions. |
| `src/ui/config.rs` | Extract reusable field sections into the panel; remove the standalone page after parity. |
| `src/ui/overview.rs` | Redirect edit actions to `Tab::Models`; keep launcher behavior. |
| `src/backend_actions.rs` | Path-based selection, dirty snapshot, save/reset helpers; remove the silent launch override so the per-model config wins. |
| `src/backend/server_mgr.rs` | Only if new verified fields/flags are added; config identity if H-12 is in scope. |
| `src/backend/settings.rs` | Only if `models_dir` ownership is normalized. |
| `src/ui/mod.rs` | Reuse helpers; add shared page-specific helpers only if reused. |
| `docs/BACKLOG.md` | Update statuses and dependencies. |
| `docs/TESTING.md` | Add manual GUI checks. |
| `docs/OVERVIEW.md` | Update tab/page description if the structure changes. |

Do not edit legacy Go files. Do not recreate chat. Do not add unknown
llama.cpp flags.
