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
status: "Target design specification; implementation must be brought into alignment with these tokens."
colors:
  background: "#191919"        # app canvas
  sidebar: "#1F1F1F"           # persistent navigation surface
  card: "#272727"              # cards, toasts, secondary surfaces
  input: "#1F1F1F"             # text fields, select fields, table body, inset regions
  raised: "#303030"            # hover fill, chips, progress tracks, menus, secondary button fill
  listHover: "#303030"         # hovered nav item, list row, ghost button (same value as raised)
  step: "#404040"              # selected fill, switch track at rest, hover on raised
  listActive: "#404040"        # selected nav item, tab, or row (same value as step)
  pressed: "#4F4F4F"           # pressed fill, selected option in a menu
  primary: "#FCFCFC"           # principal action surface
  primaryHover: "#EDEDED"
  primaryActive: "#DDDDDD"
  onPrimary: "#191919"         # text and icons on primary
  foreground: "#FCFCFC"        # primary text
  textSecondary: "#B8B8B8"     # secondary text and labels
  textMuted: "#949494"         # metadata, placeholders, inactive text
  border: "#353535"            # structural borders and hairlines (cards, tables, sidebar, topbar)
  borderInput: "#4F4F4F"       # border of anything you type in or press: fields, selects, secondary buttons, menus, + Add
  focusRing: "#B8B8B8"         # visible keyboard and field focus indicator
  focusRingGlow: "rgba(250, 250, 250, 0.18)"
  accentGreen: "#17B88B"       # the only green: active status, success, charts, GPU bars
  accentGreenSoft: "rgba(23, 184, 139, 0.14)"
  accentGreenBorder: "rgba(23, 184, 139, 0.35)"
  warning: "#E0A84E"           # the only amber: warning text, icons, toast
  warningSoft: "rgba(224, 168, 78, 0.14)"
  warningBorder: "rgba(224, 168, 78, 0.35)"
  negative: "#D43D42"          # destructive button fill
  negativeHover: "#BC3438"
  negativeActive: "#A52C30"
  negativeText: "#FF6B6E"      # error text, error icon, error badge label, error toast
  negativeSoft: "rgba(212, 61, 66, 0.16)"
  negativeBorder: "rgba(212, 61, 66, 0.40)"
  info: "#60A5FA"              # informational toast and badge
  infoSoft: "rgba(96, 165, 250, 0.14)"
  infoBorder: "rgba(96, 165, 250, 0.35)"
typography:
  sans: "platform default UI font (inherited from the GPUI Kit theme; not set in app code)"
  mono: "Consolas"
  weights:
    regular: "default"
    medium: "labels, nav items, buttons, values"
    semibold: "titles, field values, table headers, badge labels"
  scale:
    xs: "body workhorse: nav, labels, fields, buttons, badges, tables, toasts, logs"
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
  field: "6px"          # buttons, fields, selects, nav items, badges, menu options
  card: "8px"           # menus, tables, metric boxes, endpoint box, hardware box
  surface: "10px"       # surface_card, toasts, log viewer shell
  largeSurface: "12px"  # overview detail and statistics panels
  pill: "full"          # status pill and its dot only
borders:
  width: "1px"
  style: "solid"
elevation:
  base: "flat; separation by surface tone and 1px borders, no shadow"
  toast: "0 6px 16px rgba(0,0,0,0.45)"
  focus: "1px focusRing border plus 0 0 0 1.5px focusRingGlow"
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

> Target design specification. The visual direction is a layered, neutral dark desktop interface with a near-white primary action and one consistent emerald status accent. Source references: `llama-manager-rs/src/ui/theme.rs`, `llama-manager-rs/src/ui/mod.rs`, and `llama-manager-rs/src/main.rs`. These files describe where the implementation lives; this document defines the target. When the two disagree, update the implementation or record an explicit design decision rather than silently changing tokens.

## Overview

- **Product:** Llama Manager — a desktop application for managing and running `llama.cpp` backends, `.gguf` models, and `llama-server` instances.
- **Style:** dark, neutral, layered, dense, and technical. Surface depth comes from the `#191919` canvas, `#1F1F1F` sidebar and inset fields, and `#272727` cards. Near-white is reserved for the primary action and text. Emerald is reserved for active/success states and data accents.
- **Platform:** Windows x64 desktop first; Linux/macOS support is incomplete. Follow desktop conventions: persistent sidebar, visible keyboard focus, region-owned scrolling, dense data tables. This is not a responsive web or mobile layout.
- **Primary task:** install or select a backend, choose a model and GPU settings, configure a server, start it, monitor its state and logs, stop it, and open the llama.cpp WebUI.
- **Product boundary:** chat is not part of this product. Chat belongs to the llama.cpp WebUI, opened through `Open WebUI`. Never add an in-app chat surface.
- **Design priority:** information hierarchy first, surface separation second, color emphasis last. Avoid decorative color, gradients, ambient glow, and motion that compete with operational data.

## Design Principles

1. **Layered neutrals, not one repeated surface.** Canvas, sidebar and inset fields, and cards have distinct tones. Do not collapse them into a single surface.
2. **Few grays, one rule each.** Neutral steps are few and each has one job: `#303030` is hover and raised, `#404040` is selected, `#4F4F4F` is pressed and the border of anything interactive, and `#353535` is the structural hairline. Do not add a new gray when one of these covers the role.
3. **Keep primary actions neutral.** `Start server` and other principal commits use near-white. Green is never a primary-button color.
4. **Give semantic colors one job.** Emerald means active/success/data; amber means warning; red means error or destructive action; blue means informational feedback. Each has exactly one hue in the whole app.
5. **Make state visible without relying on color alone.** Pair status color with a dot, icon, and/or text label. Selected items use a fill and weight; focus uses a visible ring.
6. **Prefer compact, stable layouts.** Short rows, clear labels, tables for comparison, truncation for long values.
7. **Keep shared behavior shared.** Use the wrappers in `ui/mod.rs`; do not create slightly different button, field, toast, or badge implementations per screen.

## Colors

Dark-only palette. Use semantic tokens in `ui::theme` or shared theme helpers; feature code must not introduce ad hoc color values.

### Surface palette

| Token | Value | Role |
|---|---|---|
| `background` | `#191919` | App canvas and main workspace background |
| `sidebar` | `#1F1F1F` | Persistent navigation surface |
| `card` | `#272727` | Cards, toasts, secondary panels |
| `input` | `#1F1F1F` | Text and select fields, inset log blocks, inset table body |
| `raised` / `listHover` | `#303030` | Hover fill (nav, rows, ghost buttons), chips, progress tracks, menu surface, secondary button fill |
| `step` / `listActive` | `#404040` | Selected nav item, tab, or row; unchecked switch track; hover on a raised fill |
| `pressed` | `#4F4F4F` | Pressed fill; selected option inside a menu |

### Text, border, and interaction palette

| Token | Value | Role |
|---|---|---|
| `foreground` | `#FCFCFC` | Primary text and important values |
| `textSecondary` | `#B8B8B8` | Secondary text, labels, descriptions; text on hovered or selected fills |
| `textMuted` | `#949494` | Metadata, placeholders, inactive nav labels, table headers (on `background`, `sidebar`, `card`, `input` only) |
| `primary` | `#FCFCFC` | Principal action surface; neutral on purpose |
| `primaryHover` / `primaryActive` | `#EDEDED` / `#DDDDDD` | Hovered and pressed primary action |
| `onPrimary` | `#191919` | Text and icons on the primary surface |
| `border` | `#353535` | Structural hairlines: cards, tables, sidebar, topbar, separators |
| `borderInput` | `#4F4F4F` | Border of anything you type in or press: fields, selects, secondary buttons, menus, `+ Add` |
| `focusRing` | `#B8B8B8` | Visible keyboard and field focus indicator |
| `focusRingGlow` | `rgba(250, 250, 250, 0.18)` | Soft outer focus emphasis; never the only focus indicator |

### Semantic palette

Each semantic color has one solid value and a soft/border pair for badges and pills (soft fill 14–16%, border 35–40%).

| Token | Value | Role |
|---|---|---|
| `accentGreen` | `#17B88B` | Running/active status, success, charts, GPU memory bars, success badge and toast |
| `accentGreenSoft` / `accentGreenBorder` | `rgba(23,184,139,.14)` / `rgba(23,184,139,.35)` | Active/success pill and badge fill and border |
| `warning` | `#E0A84E` | Warning text, icons, badge, toast |
| `warningSoft` / `warningBorder` | `rgba(224,168,78,.14)` / `rgba(224,168,78,.35)` | Warning badge fill and border |
| `negative` | `#D43D42` | Destructive button fill: `Stop`, `Stop all`, `Uninstall` |
| `negativeHover` / `negativeActive` | `#BC3438` / `#A52C30` | Hovered and pressed destructive button |
| `negativeText` | `#FF6B6E` | Error text, error icon, error badge label, error toast |
| `negativeSoft` / `negativeBorder` | `rgba(212,61,66,.16)` / `rgba(212,61,66,.40)` | Error badge fill and border |
| `info` | `#60A5FA` | Informational toast and badge |
| `infoSoft` / `infoBorder` | `rgba(96,165,250,.14)` / `rgba(96,165,250,.35)` | Info badge fill and border |

Toasts reuse these tokens: Success `accentGreen`, Info `info`, Warning `warning`, Error `negativeText`. There are no separate `toast*` colors.

### Color rules

- **Primary actions are near-white.** Use `primary` with `onPrimary` text for the main commit on a screen. Never emerald.
- **Emerald is semantic, not decorative.** Never use it for decoration, selected-row fills, or button fills.
- **Red has separate surface and text roles.** `negative` is for button fills with white text. `negativeText` is for copy and labels on dark surfaces. Do not use the button fill as small red text.
- **Neutral selection is independent of the primary action.** Selected nav items, tabs, and rows use `step`. Do not use white or green fills.
- **One hue per meaning.** Do not reintroduce `#34D399`, `#10B981`, `#22C55E` (green), `#F59E0B` (amber), `#E5484D` or `#EF4444` (red), or `#D4D4D4` / `#FAFAFA` (near-white).
- **Status is never color alone.** A status pill or badge includes a dot or icon and a readable text label. Toasts include an icon and a title.
- **No gradients or ambient glow.** The focus glow is a local accessibility treatment.

### Contrast and accessibility audit

Ratios use WCAG relative luminance on the stated solid hex colors. They are reference checks, not a claim that every screen or state has been audited.

| Pairing | Contrast | Intended use |
|---|---:|---|
| `foreground` on `background` | **17.14:1** | Primary text on canvas |
| `foreground` on `card` | **14.56:1** | Primary text on cards |
| `foreground` on `step` | **10.1:1** | Selected nav item or tab label |
| `textSecondary` on `background` | **8.86:1** | Secondary text on canvas |
| `textSecondary` on `card` | **7.53:1** | Secondary labels on cards |
| `textSecondary` on `raised` | **6.65:1** | Hovered nav label, ghost button |
| `textMuted` on `background` | **5.80:1** | Metadata |
| `textMuted` on `card` | **4.92:1** | Metadata on cards (the floor) |
| `textMuted` on `raised` | **4.35:1** | Below 4.5:1: do not use; switch to `textSecondary` on hover |
| `onPrimary` on `primary` | **17.14:1** | Primary button label |
| white on `negative` | **4.62:1** | Destructive button label |
| `accentGreen` on `card` | **5.88:1** | Status and chart accents |
| `warning` on `card` | **7.02:1** | Warning text and badge label |
| `negativeText` on `card` | **5.39:1** | Error text and badge label |
| `info` on `card` | **5.88:1** | Info badge label |
| `borderInput` on `input` | **2.01:1** | Field boundary (below 3:1, see Known Gaps) |

## Typography

- **Sans:** platform-default UI font inherited from the GPUI Kit theme. Do not hardcode a product font without a theme-level decision.
- **Mono:** `Consolas` for numbers, paths, speeds, percentages, byte sizes, command flags, and log lines. Never for prose.
- **Hierarchy:**
  - `2xl` medium — hero metrics only (generation speed, tok/s).
  - `base` semibold — topbar page title only.
  - `sm` semibold — sidebar brand title and card section titles; `sm` also for metric values entering detail.
  - `xs` — default workhorse for navigation, labels, fields, buttons, tables, descriptions, toasts, and logs.
  - `xs` semibold — table headers, metric labels, badge labels, toast titles.
- **Alignment:** numeric values and right-column measurements right-align or use mono. Prose and identifiers left-align. Long values truncate within fixed lanes.
- **Line height:** inherit GPUI Kit helper defaults.

## Layout

- **Shell:** fixed 232px sidebar plus main workspace. The topbar is 56px high with the page title on the leading side and run-state pill plus `Stop all` on the trailing side.
- **Window:** default 1160×760; minimum 960×640. Below the default, regions shrink and scroll. No primary action may become unreachable.
- **Scrolling:** the content region owns vertical scrolling with 20px padding. The Logs view is full-height and owns its own scroll region.
- **Density:** compact-to-medium. Density changes apply to a whole region, not a single control.
- **Spacing rhythm:** 2px optical; 4px inside a control group; 6–8px between tightly related controls; 10–12px inside compact rows and tables; 14px between card contents; 16px between blocks; 20px page padding. Related < grouped < section.
- **Cards:** `surface_card` uses 18px padding, 14px gap, 10px radius, 1px `border`, `card` fill. No nested filled cards; a nested region uses spacing plus a hairline or an `input` inset.
- **Surface hierarchy:** `background` → `sidebar` and `card` → `input` inset or `raised` chips and tracks.
- **Sidebar footer:** hardware summary (Platform / GPU / Backend / VRAM) is a compact bordered box at the bottom of the sidebar, labels muted, values mono.
- **Toasts:** bottom-right floating stack, 360px wide, 20px inset, maximum 4 visible; the oldest is dropped.
- **At minimum width:** content scrolls vertically; metric boxes flex and truncate; the sidebar stays fixed.

## Spacing

Use the scale in the front matter. Prefer shared values over one-off pixel literals.

| Token | Use |
|---|---|
| `2px` | Optical alignment, tiny icon/text gaps |
| `4px` | Tight control grouping |
| `6px` | Label/control and compact item gaps |
| `8px` | Related controls, compact navigation rows |
| `10px` | Compact row and inset spacing |
| `12px` | Table horizontal padding, compact sections |
| `14px` | Card internal gap, metric padding |
| `16px` | Between content blocks |
| `20px` | Page/content padding |

Card padding 18px; card gap 14px; table padding 12px horizontal, 8px header vertical, 10px row vertical. Do not add arbitrary spacing when a listed token covers the role.

## Elevation & Depth

- **Base surfaces are flat.** Separate canvas, sidebar, cards, and insets by surface tone and 1px borders. No shadows on cards, tables, or panels.
- **Floating layer:** toasts only, `0 6px 16px rgba(0,0,0,0.45)`.
- **Focus layer:** every keyboard-focusable control shows a 1px `focusRing` border or outline plus the `focusRingGlow` spread. Focus must stay visible even if the glow is not perceptible.
- **Menus and selects:** a `raised` (`#303030`) surface, 1px `borderInput` border, 8px radius. Do not invent a second anchored-surface style.
- **No decoration:** no glows, gradients, stacked shadows, or blur panels.

## Shapes

| Token | Value | Used for |
|---|---|---|
| `bar` | 2px | GPU memory bar segments, small swatches |
| `barTrack` | 3px | Progress and GPU bar tracks |
| `field` | 6px | Buttons, text fields, selects, sidebar nav items, badges, menu options |
| `card` | 8px | Menus, tables, metric boxes, endpoint box, sidebar hardware box, compact settings rows |
| `surface` | 10px | `surface_card`, toasts, log viewer shell |
| `largeSurface` | 12px | Overview detail and statistics panels |
| `pill` | full | Status pill and its 6px dot only |

- Nested radii stay visually concentric: inner ≈ outer minus the gap. One documented exception: menu options use 6px inside the 8px menu so they match fields.
- A filled child carries its own radius; do not rely on parent clipping.
- Buttons use the 6px `field` radius at every size (`xsmall`, `small`, default) so a button beside a field looks like part of the same system.
- `rounded_full()` is reserved for the status pill and circles. Nothing else becomes a capsule, including badges.

## Motion & Micro-interaction

- **Restraint is the rule.** Motion exists only where it communicates a state change. The switch thumb uses the theme `spring_move` token. Other transitions are immediate.
- **Hover:** immediate, subtle fill change. No scaling, bouncing, or glow.
- **Toasts:** appear for meaningful status or download feedback, auto-dismiss after 4 seconds, can be closed manually. Do not toast a result already visible on screen.
- **New motion:** use theme motion tokens, remain interruptible, never be required to understand state.
- **Reduced motion:** where platform support exists, keep state feedback immediate.

## Voice & Content Strategy

- **Language:** UI copy is English, sentence case: `Start server`, `Open WebUI`, `Save configuration`. Technical names keep their spelling: `llama-server`, `GGUF`, `VRAM`, `WebUI`, `LoRA`.
- **Nouns for destinations, verbs for commands.** Sidebar: `Overview`, `Models`, `Configuration`, `Console logs`, `Releases`, `Settings`. Buttons name the result in 1–3 words: `Start server`, `Stop`, `Stop all`, `Save configuration`, `Install`, `Browse…`, `Open WebUI`, `Copy`, `Clear`.
- **Ellipsis (`…`)** on commands that open a dialog or need more input: `Browse…`, `Link…`, `Add LoRA adapter…`.
- **CLI flags:** include the flag in the label when it helps: `Context size (-c)`, `CPU threads (-t)`, `Lock memory in RAM (--mlock)`.
- **Terminology:** one term per concept everywhere.
- **Feedback copy:** name the object and outcome: `Downloading…`, `Test request failed`, `No server running`. Errors say what happened and the next useful action. No exclamation marks, no "successfully", no apology filler.
- **Numbers:** mono, units attached (`128K`, percentages, `…/s`, byte sizes via `format_bytes`).

## Components

Build on GPUI Kit (`Button`, `Input`, `Select`, `Slider`, `Progress`, `Tag`, `Icon`) and the shared wrappers in `ui/mod.rs`. Reuse the wrapper; do not recreate an approximation per screen.

### Buttons

All buttons: 6px radius, `xs` medium label, heights from GPUI Kit `xsmall` / `small` / default via `btn()`. Disabled = 40% opacity, no hover or pressed response.

| Variant | Fill | Border | Label | Hover | Pressed | Use |
|---|---|---|---|---|---|---|
| Primary | `primary` `#FCFCFC` | none | `onPrimary` `#191919` | `#EDEDED` | `#DDDDDD` | The one main commit per screen: `Start server`, `Save configuration`, `Open WebUI` |
| Secondary | `raised` `#303030` | `borderInput` `#4F4F4F` | `foreground` | fill `#404040` | fill `#4F4F4F` | Everyday actions: `Copy`, `Send test request`, `Browse…`. Always visually below primary |
| Ghost | transparent | none | `textSecondary` | fill `#303030`, label `foreground` | fill `#404040` | Quiet inline and icon actions: `Clear`, close X |
| Danger | `negative` `#D43D42` | none | white | `#BC3438` | `#A52C30` | Destructive commits: `Stop`, `Stop all`, `Uninstall` |

### Badges

`accent_badge` / `success_badge` / `neutral_badge`: a small `Tag`, 6px radius, 20px high, 8px horizontal padding, `xs` semibold label, optional 6px dot. Neutral by default; use a semantic badge only for a true status classification, and always keep the text label.

| Variant | Fill | Border | Label and dot | Use |
|---|---|---|---|---|
| Neutral | `raised` `#303030` | `step` `#404040` | `textSecondary` | Default: context size, KV type, backend, version |
| Success | `accentGreenSoft` | `accentGreenBorder` | `accentGreen` | Running, ready, installed |
| Warning | `warningSoft` | `warningBorder` | `warning` | Loading, low memory, `WARN` |
| Error | `negativeSoft` | `negativeBorder` | `negativeText` | Failed, `ERROR` |
| Info | `infoSoft` | `infoBorder` | `info` | Update available, informational notes |

### Other components

| Component | Source / wrapper | Pattern and states |
|---|---|---|
| Sidebar nav item | `nav_button` in `main.rs` | Lucide `xsmall` icon plus `xs` medium label, 6px radius. Rest: `textMuted`. Hover: `#303030` fill, `textSecondary`. Selected: `#404040` fill, `foreground`, no border, no leading bar |
| Topbar status pill | `status_pill` | 6px dot plus `xs` medium label, full radius. Active: `accentGreenSoft` fill, `accentGreenBorder`, green dot and text. Inactive: `raised` fill, `border`, muted dot and text. Label states counts: `No server running`, `2 running · 1 loading` |
| `Stop all` | topbar `btn` | `small` danger; disabled when nothing runs; the only danger-styled chrome button |
| Card | `surface_card` | 18px padding, 14px gap, 10px radius, 1px `border`, `card` fill |
| Card header | `surface_header` | Icon + `sm` semibold title, `xs` muted description, optional trailing action |
| Metric box | `metric_box` | `xs` semibold muted label, `sm` semibold value, `xs` muted subtext; min height 148px; equal-width lanes |
| Field frame | `clean_input` / `clean_select` | `input` fill, 6px radius, 1px `borderInput` at rest. Focus: `focusRing` border plus `focusRingGlow`. Label above (`xs` medium), help text below. Disabled must differ from read-only |
| Select menu | `clean_select` popover | `raised` surface, 1px `borderInput`, 8px radius, 4px padding, 2px gap. Options 32px high, 6px radius, 8px padding. Hover: `#404040`. Selected: `#4F4F4F` with a check icon |
| Instance tab | overview | 8px radius. Rest: transparent. Hover: `#303030`. Selected: `#404040` with `border`. Dot: green when ready, amber when loading. `+ Add model` uses a 1px dashed `borderInput` outline, hover `#303030` |
| Endpoint box | overview detail | `input` fill, 1px `border`, 8px radius, mono URL, `Copy` (secondary) and `Open WebUI` (primary) inside |
| Switch | `clean_switch` | 36×20px track, 16px thumb. Unchecked: `#404040` track, `textMuted` thumb. Checked: `primary` track, `onPrimary` thumb. Green is not a switch fill |
| Table | `table_container` | 8px radius, 1px `border`. Header `card` fill, `xs` semibold muted. Body `input` fill. Rows 12px/10px padding, hairline between rows (none after last). Hover row `#303030`, selected row `#404040`. No vertical rules |
| Toast | `status_toast` | 10px radius, `card` fill, 1px `border`, floating shadow. Icon + colored `xs` semibold title + muted message + close X. Kinds: Success `accentGreen`, Info `info`, Warning `warning`, Error `negativeText` |
| Download toast | `download_progress_toast` | Title + mono percentage chip + cancel X, truncated filename, progress bar, mono speed and byte totals |
| Diagnostics card | `troubleshoot_report_card` | Standard card + inset `input` mono log block + `Dismiss` |
| GPU memory bar | overview | `accentGreen` fill on a `raised` track, 3px radius, 2px segments. Other instances `textSecondary`, system overhead `step` |
| Log viewer | `ui/logs.rs` | Full-height unified stream. Mono `xs` rows: time, source, `WARN` / `ERROR` badge, message. `[error]` lines `negativeText`, `[warn]` lines `warning`, `[info]` `foreground`, other `textMuted` |

### Required component states

Every interactive component defines the states that apply:

- **Rest:** default appearance.
- **Hover:** subtle neutral feedback; no layout shift.
- **Pressed:** clear but restrained.
- **Selected/checked:** a persistent fill, not just hover styling.
- **Focused:** visible ring; never rely on hover.
- **Disabled:** 40% emphasis, no hover response, no accidental activation.
- **Loading:** label swaps to the in-progress verb (`Checking…`); duplicate submission prevented.
- **Error:** message placed near the control it belongs to.

## Do's and Don'ts

### Do

- Resolve colors through `ui::theme` helpers or `cx.theme()` semantic tokens. Add a named token when a role is missing.
- Treat this file as the source of truth. If implementation differs, update the implementation and tests or document an approved exception.
- Spend emphasis through hierarchy, weight, spacing, and surface tone before adding color.
- Use `Button` for every in-app command. Reserve near-white `primary` for the main commit.
- Use `#303030` for hover, `#404040` for selected, `#4F4F4F` for pressed and interactive borders. Reuse them; do not add nearby grays.
- Keep emerald `#17B88B` for active/success states, charts, and GPU/data indicators.
- Pair status color with a dot, icon, and/or text label.
- Let the region that scrolls own its scrollbar.
- Keep copy in the shared lexicon.
- Check keyboard focus, disabled/loading states, and text contrast when adding a component.

### Don't / Never

- **Never** recreate the Playground page or add in-app chat.
- **Never** scatter raw hex or `rgb(...)` in feature code. Raw values belong in `theme.rs`.
- **Never** use emerald as decoration, a primary button fill, or a selected-row fill.
- **Never** encode meaning by color alone.
- **Never** introduce a second green, amber, red, or near-white. One hue per meaning.
- **Never** nest filled cards in cards, stack shadows on static surfaces, or add a second anchored-surface style.
- **Never** mark selection with a leading-edge bar or one-sided border.
- **Never** use a link-styled in-app command. Navigation and commands are buttons or nav rows; external resources are actions that leave the app.
- **Never** hide the only path to an action behind hover. Icon-only buttons are for familiar symbols (close, copy) and need an accessible name.
- **Never** put `textMuted` on `raised` or `step` fills; use `textSecondary`.
- **Never** make a badge or button a capsule. Only the status pill is full-radius.
- **Never** invent a radius, spacing, or shadow value at a call site when a token covers the role.
- **Never** claim WCAG compliance from a single contrast comparison. Check text against its rendered surface and control boundaries against each adjacent surface.

## Implementation Checklist

1. Update `apply_llama_dark_theme` and shared helpers to the surface hierarchy, interaction tokens, and the single hover (`#303030`), selected (`#404040`), and pressed (`#4F4F4F`) steps above.
2. Add named tokens for `sidebar`, `borderInput`, `focusRing`, `focusRingGlow`, `negativeHover`, `negativeActive`, `negativeText`, and the `*Soft` / `*Border` pairs.
3. Unify greens to `#17B88B`: remove `#10B981`, `#34D399`, `#22C55E`. Unify amber to `#E0A84E` (remove `#F59E0B`) and red to `#D43D42` / `#FF6B6E` (remove `#E5484D`, `#EF4444`). Remove `#D4D4D4` and `#FAFAFA`.
4. Rebuild `neutral_badge`, `success_badge`, and `accent_badge` from the badge table, and add warning, error, and info variants.
5. Make secondary, ghost, and danger buttons match the button table, with 6px radius at all sizes.
6. Update fields and selects to `input` fill, `borderInput` border, 6px radius; update the select menu to the `raised` surface with `#404040` hover and `#4F4F4F` selected.
7. Ensure every keyboard-focusable control (fields, buttons, nav items, tabs, menu options) has the visible focus treatment.
8. Switch checked styling uses the near-white track; unchecked uses `#404040`.
9. Replace nav selected styling (white 12% fill, 28% border) with the `#404040` fill.
10. Audit disabled, loading, hover, selected, and pressed states for buttons, nav items, fields, tables, and switches.
11. Recalculate contrast after actual UI compositing and verify screens at the minimum window size.
12. Update screenshots and tests; remove stale documentation of earlier palettes (`#181818` canvas, `#272727` sidebar, `#323232` raised, `#3A3A3A` border).

## Known Gaps and Decisions to Verify

1. **Implementation alignment:** source files may still contain earlier palettes. The tokens here are the target; verify actual values in `theme.rs` and shared widgets before treating the migration as complete.
2. **Input border contrast:** `borderInput` (`#4F4F4F`) is about 2.01:1 against the input fill and about 1.82:1 against the card, below the usual 3:1 target for a control boundary. This is a deliberate softer choice. The field also relies on a visible label and the focus ring. Raise the token (for example to `#6A6A6A`) if boundaries prove hard to see.
3. **Structural border is faint:** `border` (`#353535`) is about 1.22:1 against `card` and about 1.34:1 against `input`. Layers are separated mainly by surface tone; borders are supporting. `border` is deliberately a different value from the hover fill (`#303030`), so a hovered table row does not hide its row hairline. Do not raise `border` toward `#404040`, which is the selected fill.
4. **Button radius in code:** GPUI Kit `Button` radius is set by the library theme. Verify it renders at 6px and override at the theme level, not per call site.
5. **Badge radius and height:** `Tag` geometry is library-defined. Verify 6px radius and 20px height, or wrap it.
6. **Focus coverage:** field focus is specified; confirm button, nav, menu, and overlay focus in the actual GPUI widgets.
7. **Danger label contrast:** white on `negative` is 4.62:1, a thin margin. Do not lighten `negative`.
8. **Loading state in the status pill:** the pill uses green for any running state, including loading-only. Decide whether loading needs its own amber pill variant; until then the label (`2 running · 1 loading`) carries the meaning.
9. **Sans font and line height:** inherited GPUI Kit defaults; not specified in app code.
10. **Mono fallback:** `Consolas` has no defined fallback on Linux/macOS.
11. **Spacing and radius enforcement:** Rust call sites may still use raw `px(...)` literals. Add shared helpers where repetition justifies it.
12. **Motion and reduced motion:** verify reduced-motion support and avoid one-off transitions.
13. **Copy consistency:** normalize existing Title Case strings (`Save Configuration`, `Use Backend`) to sentence case unless they are proper names.
14. **Sidebar behavior:** the 232px sidebar is fixed with no collapsed mode; 960px minimum width is the layout contract.
15. **Accessibility audit:** verify icon-only accessible names, tooltips, keyboard order, focus restoration after dialogs, and status announcements. Contrast figures here do not replace an interaction audit.
16. **Light theme:** none exists; do not derive one by inverting these values.
17. **Brand assets:** logo geometry and brand guidelines are outside this document.
