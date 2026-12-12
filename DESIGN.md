---
name: llama-manager
description: "Desktop control panel for llama.cpp backends, .gguf models, and llama-server instances."
source:
  theme: "llama-manager-rs/src/ui/theme.rs (apply_llama_dark_theme)"
  sharedWidgets: "llama-manager-rs/src/ui/mod.rs"
  shell: "llama-manager-rs/src/main.rs (render, main)"
mode: dark-only
platforms:
  primary: "Windows x64 desktop"
  secondary: "Linux, macOS (incomplete)"
colors:
  background: "#181818"        # app canvas (bg_app)
  sidebar: "#272727"           # sidebar surface (bg_sidebar)
  card: "#272727"              # cards, popovers, secondary surfaces (bg_card)
  input: "#1F1F1F"             # text fields, table body (bg_input)
  raised: "#323232"            # hovered/active-neutral fills, progress track (raised)
  step: "#3F3F3F"              # stronger raised step (step, border_input)
  accent: "#303030"            # theme accent surface (neutral, not brand green)
  listHover: "#303030"
  listActive: "#363636"
  primary: "#FAFAFA"           # principal action surface (near-white, neutral)
  primaryHover: "#EDEDED"
  primaryActive: "#DDDDDD"
  onPrimary: "#181818"         # text/icon on primary
  foreground: "#FCFCFC"        # primary text (text_primary)
  textSecondary: "#B8B8B8"     # secondary text, borders on focus
  textMuted: "#949494"         # metadata, placeholders, table head
  border: "#3A3A3A"            # hairlines, card/table borders (border_subtle)
  borderInput: "#3F3F3F"       # field borders at rest
  accentGreen: "#17B88B"       # active status, charts and GPU memory bars only (sky_accent)
  warning: "#E0A84E"
  negative: "#E5484D"          # errors, danger actions (Stop, Stop all, Uninstall)
  successBadgeFg: "#34D399"    # success badge text (bg #10B981 at 16% over card)
  toastSuccess: "#22C55E"
  toastInfo: "#60A5FA"
  toastWarning: "#F59E0B"
  toastError: "#EF4444"
typography:
  sans: "platform default UI font (inherited from the GPUI Kit theme; not set in app code)"
  mono: "Consolas"
  weights:
    regular: "default"
    medium: "labels, nav items, values"
    semibold: "titles, field values, table headers"
  scale:
    xs: "body workhorse: nav, labels, fields, tables, toasts, logs"
    sm: "window/brand title, section titles, metric values entering detail"
    base: "topbar page title only"
    2xl: "hero metrics only: tok/s and generation speed figures"
  lineHeight: "inherited from GPUI Kit helpers; not defined in app code"
spacing:
  scale: ["2px", "4px", "6px", "8px", "10px", "12px", "14px", "16px", "20px"]
  cardPadding: "18px"
  cardGap: "14px"
  pagePadding: "20px"
  metricPadding: "14px"
  tablePaddingX: "12px"
  tableHeaderPadY: "8px"
  tableRowPadY: "10px"
radius:
  bar: "2px"
  barTrack: "3px"
  field: "6px"
  navItem: "6px"
  card: "8px"
  surface: "10px"
  largeSurface: "12px"
  pill: "full"
borders:
  width: "1px"
  style: "solid"
elevation:
  base: "flat; separation by surface tone and 1px borders, no shadow"
  toast: "0 6px 16px rgba(0,0,0,0.45)"
  fieldFocus: "0 0 0 1.5px primary at 18% opacity"
motion:
  switchThumb: "spring via cx.theme().motion_tokens().spring_move"
  toastAutoDismiss: "4s"
  other: "none defined in app code"
layout:
  shell: "sidebar workspace (fixed left navigation + topbar + scrolling content)"
  windowDefault: "1160x760"
  windowMin: "960x640"
  sidebarWidth: "232px"
  topbarHeight: "56px"
  contentPadding: "20px"
  toastStackWidth: "360px"
  toastStackInset: "20px bottom-right"
icons: "Lucide (gpui_kit::assets::IconName), one family only"
---

# Llama Manager — Design System

> As-built spec extracted from `llama-manager-rs/src/ui/theme.rs`,
> `src/ui/mod.rs`, and `src/main.rs`. Where the code has no token, this file
> says so in [Known Gaps](#known-gaps) instead of inventing a value.

## Overview

- **Product:** Llama Manager — a desktop app for managing and running
  `llama.cpp` backends, `.gguf` models, and `llama-server` instances.
- **Style:** dark, neutral, dense, technical. Near-monochrome gray surfaces
  (`#181818` / `#272727` / `#323232`); the near-white primary and the green
  accent are spent sparingly. No gradients, no glow, no decoration competing
  with the data.
- **Platform:** Windows x64 desktop first; Linux/macOS incomplete. Desktop
  conventions apply: persistent sidebar, keyboard focus, region-owned
  scrolling, dense data tables. Not a web/mobile layout.
- **Primary task:** start, monitor, and stop `llama-server` instances, then
  open the llama.cpp WebUI. Every screen supports that loop: install backend
  → pick model/GPU → configure → start → watch stats/logs.
- **Chat is not part of this product.** Chat lives in the llama.cpp WebUI,
  opened from the app. Never add an in-app chat surface.

## Colors

Dark-only palette. All values come from `ui::theme` helpers or the
`apply_llama_dark_theme` overrides; the section intro explains each job.

| Token | Value | Job |
|---|---|---|
| `background` | `#181818` | App canvas, main content area, log body |
| `sidebar` / `card` | `#272727` | Sidebar, cards, popovers, secondary surfaces |
| `input` | `#1F1F1F` | Text/select fields, table body, log header inset |
| `raised` / `step` | `#323232` / `#3F3F3F` | Neutral hover/active fills, progress tracks |
| `primary` | `#FAFAFA` | Principal action surface and selected fills. Neutral on purpose — green is never the primary button color |
| `foreground` | `#FCFCFC` | Primary text |
| `textSecondary` | `#B8B8B8` | Secondary text; focused-field border |
| `textMuted` | `#949494` | Metadata, descriptions, table header, inactive status text |
| `border` | `#3A3A3A` | All structural hairlines: cards, tables, sidebar, topbar |
| `borderInput` | `#3F3F3F` | Field border at rest |
| `accentGreen` | `#17B88B` | Active pill, charts, GPU memory bars **only** |
| `warning` / `negative` | `#E0A84E` / `#E5484D` | Warning/error states, danger buttons |

Contrast (WCAG ratio, computed from the hex values):

- `foreground` on `background`: **17.31:1**; on `card`: **14.56:1**
- `textSecondary` on `background`: **8.95:1**; on `card`: **7.53:1**
- `textMuted` on `background`: **5.85:1**; on `card`: **4.92:1**
- `onPrimary` on `primary`: **17.01:1**
- `accentGreen` on `background`: **6.99:1**
- `warning` on `background`: **8.35:1**; `negative` on `background`: **4.54:1**

Intent: every text pairing meets **≥ 4.5:1** for body text. `textMuted` on
`card` (4.92:1) is the floor — never place muted text on a lighter surface,
and never lower it further. Status is never color alone: the status pill
pairs a dot with a text label.

## Typography

- **Sans:** platform default UI font inherited from the GPUI Kit theme. The
  app does not override the family; do not hardcode a product font without a
  theme-level change.
- **Mono:** `Consolas` for numbers, paths, speeds, percentages, log lines,
  and diagnostics. Never for prose.
- **Hierarchy (as used):**
  - `2xl` medium — hero metrics only (generation speed, tok/s).
  - `base` semibold — topbar page title.
  - `sm` semibold — sidebar brand title; `sm` medium — card section titles
    ("Statistics", "GPU memory").
  - `xs` — everything else: nav items (medium), labels (medium), values,
    descriptions (muted), tables, toasts, buttons (`btn()` defaults to `xs`).
  - `xs` semibold — table headers, metric labels, toast titles.
- **Alignment:** numbers and right-column values right-align or use mono;
  prose and identifiers left-align. Long values truncate (`truncate()`) in
  fixed lanes instead of pushing neighbors.
- **Case:** UI copy is product English; see Voice & Content Strategy.

## Layout

- **Shell:** fixed sidebar (232px) + main column. Topbar 56px carries the
  page title (leading) and the run-state pill + `Stop all` (trailing).
  Content scrolls inside its own region (`overflow_y_scrollbar`, 20px
  padding); the Logs tab is full-height and does not scroll the page.
- **Window:** default 1160×760, minimum 960×640 (`window_min_size`). Below
  that, regions shrink and scroll; nothing is hidden without a path back.
- **Density:** compact-to-medium. This is a professional data tool: short
  rows, small type, tables over cards where comparison matters. Density
  changes apply to a whole region, never to a single control.
- **Spacing rhythm:** 2px optical/detail, 4px inside a control group, 8px
  between related controls, 12px table padding, 14px card gap, 16px between
  blocks, 20px page padding. Related < grouped < section, always.
- **Cards:** `surface_card` = 18px padding, 14px gap, 1px border, `#272727`
  fill. No card inside a card; a nested region gets a hairline and spacing,
  not another filled box.
- **Sidebar footer:** hardware summary (Platform / GPU / Backend / VRAM) is
  a persistent `surface`-style box at the sidebar bottom.
- **Toasts:** bottom-right floating stack, 360px wide, 20px inset, max 4
  visible (`push_toast` drops the oldest). Download progress docks in the
  same stack.
- **Responsive behavior at minimum width:** content region scrolls
  vertically; metric boxes flex and truncate; sidebar stays fixed. There is
  no collapsed-sidebar mode (see Known Gaps).

## Elevation & Depth

- **Base surfaces are flat.** Separation comes from surface tone
  (`#181818` canvas → `#272727` card/sidebar → `#1F1F1F` input inset) and
  1px `#3A3A3A` borders. Cards, tables, and panels never cast shadows.
- **Floating layer (toasts only):** one shared shadow —
  `0 6px 16px rgba(0,0,0,0.45)` — on status and download toasts.
- **Focus layer:** focused fields get a `primary` ring at 18% opacity,
  1.5px spread, 0 blur (`focused_field_frame`), plus the border brightening
  to `textSecondary`. This is the only focus treatment the app defines.
- **Popovers/menus/selects** use the GPUI Kit popover surface (`card`
  `#272727`); never invent a second anchored-surface style.

## Shapes

Finite radius scale, taken from current usage:

| Token | Value | Used for |
|---|---|---|
| `bar` | 2px | GPU memory bar segments, color swatches |
| `barTrack` | 3px | Progress/GPU bar tracks |
| `field` / `navItem` | 6px | Inputs, selects, switch-adjacent frames, sidebar nav rows, diagnostics inset |
| `card` | 8px | Metric boxes, tables, sidebar hardware box, settings rows |
| `surface` | 10px | `surface_card`, toasts, log viewer shell |
| `largeSurface` | 12px | Overview detail/statistic panels |
| `pill` | full | Status pill and its 6px dot only |

- Nested radii stay concentric: inner `≈ outer − gap`. A filled child must
  carry its own radius; do not rely on the parent clipping it.
- Buttons use the GPUI Kit `Button` geometry at `xsmall`/`small`/default
  sizes via `btn()`; do not hand-size heights per call site.
- `rounded_full()` is reserved for pills/circles. Nothing else becomes a
  capsule.

## Motion & Micro-interaction

- **Restraint is the rule.** Motion exists only where state changes:
  the switch thumb animates (`spring_move` from the theme motion tokens) and
  nothing else in app code defines a transition. Hover states are instant
  fills; there are no fades, slides, or ambient animations.
- **Toasts** appear for status/download, auto-dismiss after 4s, and can be
  closed manually (X). A toast reports a result that is not already visible
  on screen; never toast what the surface already shows.
- **New motion** must use the GPUI Kit theme motion tokens, must be
  interruptible, and must never be required to understand state. If a
  transition needs a duration or easing not in the theme tokens, add the
  token first — do not scatter one-off timings.

## Voice & Content Strategy

- **Language:** UI copy is English (sentence case preferred: `Start server`,
  `Open WebUI`). Proper nouns and technical names keep their form:
  `llama-server`, `GGUF`, `VRAM`, `WebUI`, `LoRA`.
- **Nouns for destinations, verbs for commands.** Sidebar destinations are
  short nouns: `Overview`, `Models`, `Configuration`, `Console Logs`,
  `Releases`, `Settings`. Buttons name the result in 1–3 words: `Start
  server`, `Stop`, `Stop all`, `Save Configuration`, `Install`, `Browse…`,
  `Open WebUI`, `Copy`, `Clear`.
- **Ellipsis (`…`)** on commands that open a dialog or need more input:
  `Browse…`, `Link…`, `Add LoRA Adapter…`. Immediately executed commands
  take no ellipsis.
- **CLI flag in the label** when it teaches: config labels carry the flag,
  e.g. `Context Size (-c)`, `CPU Threads (-t)`, `Lock Memory in RAM
  (--mlock)`. Terminology stays identical across toolbar, menu, dialog,
  and docs — one term per thing.
- **Feedback copy:** name the object and the outcome (`Downloading…`,
  `Test Request Failed`, `No server running`). Errors say what happened
  and what to do next. No exclamation marks, no "successfully", no
  apology filler.
- **Numbers:** mono font, units attached (`128K`, percentages, `…/s`
  speeds, byte sizes via `format_bytes`).

## Components

Built on GPUI Kit (`Button`, `Input`, `Select`, `Slider`, `Progress`,
`Tag`, `Icon`) and wrapped by `llama-manager-rs/src/ui/mod.rs`. Reuse the
wrapper; do not rebuild an approximation per screen.

| Component | Source | Pattern / states |
|---|---|---|
| Sidebar nav item | `nav_button` (main.rs) | Icon (`xsmall`, Lucide) + `xs` medium label. Active: white 12% fill, white 28% border, foreground text. Hover: `listHover` fill. Selected state is a fill, never a leading-edge bar |
| Topbar status pill | `status_pill` | 6px dot + `xs` medium label, pill radius. Active: green tint (12% fill, 35% border, green dot/text). Inactive: raised fill, muted dot. Label states the count: `No server running`, `2 running · 1 loading` |
| `Stop all` | topbar `btn` | `small` + `danger` variant, disabled when nothing runs. The only danger-styled chrome button |
| Primary action | `btn()` + variants | `text_xs` base. Near-white `primary` for the main commit (`Start server`); `ghost` for quiet inline/icon actions; `danger` for destructive commits. Disabled via `btn_disableable` |
| Card | `surface_card` | 18px padding, 14px gap, 10px radius, 1px border |
| Card header | `surface_header` | Icon + `sm` semibold title, `xs` muted description (min 220px lane), optional trailing action |
| Metric box | `metric_box` | `xs` semibold muted label, `sm` semibold value, `xs` muted sub; min height 148px; equal-width flex lanes |
| Badge | `accent_badge` / `success_badge` / `neutral_badge` | Small `Tag`. Neutral by default; green only for a true success/active classification |
| Field frame | `clean_input` / `clean_select` | `#1F1F1F` fill, 6px radius, `borderInput` at rest → `textSecondary` + white ring when focused. Label above (`xs` medium), help text below |
| Switch | `clean_switch` | 36×20px track, 16px thumb. Checked: near-white track, dark thumb. Unchecked: `#3F3F3F` track, gray thumb. Spring on the thumb |
| Table | `table_container` / `table_header_row` / `table_row` | 8px radius, 1px border, `#1F1F1F` body, `#272727` header. Header: `xs` semibold muted. Rows: `xs` foreground, 12px/10px padding, hairline between rows (none after last) |
| Toast | `status_toast` | Icon + colored `xs` semibold title + muted message, close X, floating shadow. Kinds: Success `#22C55E`, Info `#60A5FA`, Warning `#F59E0B`, Error `#EF4444` — icon **and** color, never color alone |
| Download toast | `download_progress_toast` | Title + % chip (mono) + cancel X, filename truncated, `Progress` bar, mono speed and byte totals |
| Diagnostics card | `troubleshoot_report_card` | Card + inset `#1F1F1F` mono log block + `Dismiss` |
| Log viewer | `ui/logs.rs` | Target design (ADR 0002, implementation pending): full-height unified stream of app + all server instances in receive-time order. Toolbar: All/App/Server segment with store counts, search, level filter. Mono `xs` rows: receive time, source label (`App`/`Server`, or `:port` + short model name when several instances have lines), `WARN`/`ERROR` chip, muted category, message. Copy/Save/Clear act on the filtered view (raw text), follow-at-bottom with Jump to latest, footer shows shown/total lines |
| GPU memory bar | overview | `accentGreen` fill on `raised` track, 3px radius; green reserved here and in charts |
| Instance tabs / stats | overview | Instance switcher rows + expandable Statistics panel (Esc closes, focus handled in main render) |

States required on every interactive element: rest, hover, pressed,
selected/checked, focused (visible), disabled (lower emphasis, no hover
response), loading (label swaps to the in-progress verb, e.g.
`Checking…`; duplicate submission prevented), error (named near the
control it belongs to).

## Do's and Don'ts

**Do**

- Resolve every color through `ui::theme` helpers or `cx.theme()` semantic
  tokens. Add a named token in `theme.rs` when a role is missing.
- Spend emphasis: one clear focal point per surface. Hierarchy first
  (size, weight, spacing, hairlines), color last.
- Use `Button` for every in-app command; `ghost` when it should read
  quietly. Reserve the near-white `primary` for the one main commit.
- Keep the green `#17B88B` for active status, charts, and GPU bars.
- Pair status color with a dot, icon, or text label.
- Let the region that scrolls own its scrollbar; keep the page itself
  still.
- Keep copy in the shared lexicon: same verb, same term, everywhere.

**Don't / Never**

- **Never** recreate the Playground page or any in-app chat. Chat is the
  llama.cpp WebUI behind `Open WebUI`.
- **Never** scatter raw hex/`rgb(...)` in feature code. Raw values belong
  in `theme.rs` (or the audited exceptions listed in Known Gaps).
- **Never** use green as decoration, button fill, or selection fill.
- **Never** encode meaning by color alone.
- **Never** nest filled cards in cards, stack shadows on static surfaces,
  or add a second anchored-surface style for popovers/menus.
- **Never** mark selection with a leading-edge bar or one-sided border;
  use the item's own fill/weight.
- **Never** use a `Link`-styled in-app command. Navigation and commands are
  Buttons/nav rows; external resources (WebUI, docs, Explorer) are actions
  that leave the app.
- **Never** hide the only path to an action behind hover. Primary actions
  stay visible with text labels; icon-only buttons are for familiar
  symbols (close, copy) and need an accessible name.
- **Never** invent a radius, spacing, or shadow value at a call site when a
  token above covers the role.

## Known Gaps

Documented from the current code — these are open questions and
inconsistencies to resolve, not rules:

1. **No light theme.** `apply_llama_dark_theme` forces `ThemeMode::Dark`.
   There are no light-mode tokens; do not assume one can be derived by
   inverting these values.
2. **Brand intent is inferred, not declared.** Mood, logo/brand marks, and
   target-user tone were not specified by the product owner before this
   file. The direction above describes the shipped UI; confirm or correct
   it deliberately.
3. **Raw colors outside `theme.rs`.** `ui/mod.rs` hardcodes badge and toast
   greens/blues (`#10B981`, `#34D399`, `#22C55E`, `#60A5FA`, `#F59E0B`,
   `#EF4444`), switch thumbs (`#101010`, `#8A8A8A`), and neutral badge
   tones. Three different success greens coexist (`#17B88B` accent,
   `#34D399` badge, `#22C55E` toast) with overlapping jobs — unify into
   named semantic tokens.
4. **Focus ring token is transparent.** `theme.colors.ring` is set to
   transparent black; visible focus currently exists only on fields
   (custom ring in `focused_field_frame`). Button/nav keyboard focus
   visibility is unaudited.
5. **No named spacing/radius tokens in Rust.** Layout uses `px(...)`
   literals (2–20px spacing, 2–12px radii) at call sites. This file
   normalizes them into tiers; the code does not enforce them yet.
6. **Typography is partially undefined.** Sans family and line heights are
   inherited GPUI Kit defaults (not recorded in the repo); mono is
   hardcoded `Consolas`, which has no defined fallback on Linux/macOS.
   The scale jumps from `base` to `2xl` with no `lg`/`xl` usage.
7. **Motion values are inherited.** Only the switch spring and the 4s
   toast dismissal are app-visible; easing/duration tokens live in the
   library theme and reduced-motion preference is not handled.
8. **Copy casing is mixed.** Sentence case (`Start server`) and Title Case
   (`Save Configuration`, `Use Backend`) both appear. Pick one rule.
9. **Fixed sidebar, no collapse.** 232px sidebar has no narrow-window
   behavior; minimum window width (960px) is the only responsive contract.
10. **Accessibility not audited.** Icon-only buttons, tooltip coverage,
    keyboard order, and focus restoration after overlays have no recorded
    checklist results. `textMuted` on `card` at 4.92:1 passes AA for
    normal text but fails for large-scale-only assumptions — keep it at
    `xs` metadata sizes only.
11. **Status pill uses green for any running state**, including
    loading-only states (`N running · M loading` still renders active).
    Whether loading needs its own color is undecided.

