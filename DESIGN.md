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
  background: "#141414"       # app canvas
  sidebar: "#1C1C1C"           # persistent navigation surface
  card: "#242424"              # cards, popovers, secondary surfaces
  input: "#181818"             # text fields, table body, inset regions
  raised: "#2E2E2E"            # raised neutral fills, progress tracks, chips
  step: "#3F3F3F"              # switch track at rest and stronger neutral step
  listHover: "#383838"         # hovered list row
  listActive: "#434343"        # selected list row
  primary: "#FAFAFA"           # principal action surface
  primaryHover: "#EDEDED"
  primaryActive: "#DDDDDD"
  onPrimary: "#141414"         # text and icons on primary
  foreground: "#FCFCFC"        # primary text
  textSecondary: "#B8B8B8"     # secondary text and labels
  textMuted: "#949494"         # metadata, placeholders, inactive text
  border: "#3E3E3E"            # structural borders and hairlines
  borderInput: "#6A6A6A"       # input border at rest
  focusRing: "#D4D4D4"         # visible keyboard/input focus indicator
  focusRingGlow: "rgba(250, 250, 250, 0.14)"
  accentGreen: "#17B88B"       # active status, success, charts, GPU bars
  accentGreenSoft: "rgba(23, 184, 139, 0.14)"
  accentGreenBorder: "rgba(23, 184, 139, 0.35)"
  warning: "#E0A84E"
  negative: "#D43D42"          # destructive button fill
  negativeText: "#FF6B6E"      # error text, error icon, error badge label
  toastInfo: "#60A5FA"
  toastWarning: "#F59E0B"
  toastError: "#FF6B6E"
  toastSuccess: "#17B88B"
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
  fieldFocus: "0 0 0 2px focusRingGlow, with a 1px focusRing border"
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

> Target design specification for the Hybrid palette. The intended visual direction is a layered, neutral dark desktop interface with a near-white primary action and one consistent emerald status accent.
>
> Source references: `llama-manager-rs/src/ui/theme.rs`, `llama-manager-rs/src/ui/mod.rs`, and `llama-manager-rs/src/main.rs`. These files describe the implementation locations; this document defines the target. When implementation and this specification disagree, update the implementation or record an explicit design decision rather than silently changing tokens.

## Overview

- **Product:** Llama Manager — a desktop application for managing and running `llama.cpp` backends, `.gguf` models, and `llama-server` instances.
- **Style:** dark, neutral, layered, dense, and technical. Surface depth comes from the `#141414` canvas, `#1C1C1C` sidebar, `#242424` cards, and `#181818` inset fields. Near-white is reserved for the primary action and focus treatment. Emerald is reserved for active/success states and data accents.
- **Platform:** Windows x64 desktop first; Linux/macOS support is incomplete. Follow desktop conventions: persistent sidebar, visible keyboard focus, region-owned scrolling, dense data tables, and predictable window sizing. This is not a responsive web or mobile layout.
- **Primary task:** install or select a backend, choose a model and GPU settings, configure a server, start it, monitor its state and logs, stop it, and open the llama.cpp WebUI.
- **Product boundary:** chat is not part of this product. Chat belongs to the llama.cpp WebUI, opened through `Open WebUI`. Never add an in-app chat surface.
- **Design priority:** information hierarchy first, surface separation second, color emphasis last. Avoid decorative color, gradients, ambient glow, and motion that compete with operational data.

## Design Principles

1. **Use layered neutrals, not one repeated surface.** The sidebar, workspace, cards, and inputs have distinct surface roles. Do not collapse them back into a single `#272727` surface.
2. **Keep primary actions neutral.** `Start server` and other principal commits use near-white. Green is not a primary-button color.
3. **Give semantic colors one job.** Emerald means active/success/data accent; amber means warning; red means error or destructive action; blue means informational feedback.
4. **Make state visible without relying on color alone.** Pair status color with text and/or an icon. Selected rows use a fill and weight; focus uses a visible ring.
5. **Prefer compact, stable layouts.** This is an operational desktop tool. Use short rows, clear labels, tables when comparing data, and truncation for long values.
6. **Keep shared behavior shared.** Use the wrappers and components in `ui/mod.rs`; do not create slightly different button, field, toast, or badge implementations per screen.

## Colors

Dark-only palette. Hex values below are the approved Hybrid target. Use semantic tokens in `ui::theme` or the shared theme helpers; feature code must not introduce ad hoc color values.

### Surface palette

| Token | Value | Role |
|---|---|---|
| `background` | `#141414` | App canvas and main workspace background |
| `sidebar` | `#1C1C1C` | Persistent navigation surface; distinct from canvas and cards |
| `card` | `#242424` | Cards, popovers, secondary panels, toast surface |
| `input` | `#181818` | Text/select fields, inset log blocks, table body where an inset treatment is needed |
| `raised` | `#2E2E2E` | Raised neutral fills, progress tracks, neutral chips and compact controls |
| `step` | `#3F3F3F` | Unchecked switch track and stronger neutral step |
| `listHover` | `#383838` | Hovered list/table row |
| `listActive` | `#434343` | Selected list/table row |

### Text and interaction palette

| Token | Value | Role |
|---|---|---|
| `foreground` | `#FCFCFC` | Primary text and important values |
| `textSecondary` | `#B8B8B8` | Secondary text, labels, descriptions, table content of lower emphasis |
| `textMuted` | `#949494` | Metadata, placeholders, inactive labels, table headers; use only where the contrast remains sufficient |
| `primary` | `#FAFAFA` | Principal action surface; neutral on purpose |
| `primaryHover` | `#EDEDED` | Hovered primary action |
| `primaryActive` | `#DDDDDD` | Pressed primary action |
| `onPrimary` | `#141414` | Text and icons placed on the primary surface |
| `border` | `#3E3E3E` | Structural hairlines: cards, tables, sidebar, topbar, separators |
| `borderInput` | `#6A6A6A` | Resting input/select border |
| `focusRing` | `#D4D4D4` | Visible keyboard and field focus indicator |
| `focusRingGlow` | `rgba(250, 250, 250, 0.14)` | Soft outer focus emphasis; never use as the only focus indicator |

### Semantic palette

| Token | Value | Role |
|---|---|---|
| `accentGreen` | `#17B88B` | Running/active status, success, charts, GPU memory bars |
| `accentGreenSoft` | `rgba(23, 184, 139, 0.14)` | Subtle active/success surface tint |
| `accentGreenBorder` | `rgba(23, 184, 139, 0.35)` | Border for active/success pills and badges |
| `warning` | `#E0A84E` | Warning labels, icons, and warning text |
| `negative` | `#D43D42` | Destructive button fill: `Stop`, `Stop all`, `Uninstall` |
| `negativeText` | `#FF6B6E` | Error text, error icons, and error badge labels |
| `toastSuccess` | `#17B88B` | Success toast accent; same semantic green as `accentGreen` |
| `toastInfo` | `#60A5FA` | Informational toast accent |
| `toastWarning` | `#F59E0B` | Warning toast accent |
| `toastError` | `#FF6B6E` | Error toast accent; same semantic red as `negativeText` |

### Color rules

- **Primary actions are near-white.** Use `primary` for the main commit on a screen, such as `Start server` or `Save Configuration`. Use the dark `onPrimary` foreground. Do not use emerald for primary buttons.
- **Emerald is semantic, not decorative.** Use `accentGreen` for running/active status, success, charts, GPU memory bars, and related status dots. Do not use it for generic decoration, selected-row fills, or primary action buttons.
- **Red has separate surface and text roles.** Use `negative` for destructive button backgrounds with white text. Use `negativeText` for error copy and error labels on dark surfaces. Do not reuse the danger fill as small red text.
- **Neutral selection is independent of the primary action.** Use `listActive` for selected rows. Do not use white or green row fills.
- **Do not invent additional success greens.** `#17B88B` is the single success/active green. Do not reintroduce `#22C55E`, `#34D399`, or `#10B981` for overlapping success roles.
- **Status is never color alone.** A status pill includes a dot or icon and a readable text label. Toasts include an icon and a title.
- **No gradients or ambient glow.** The focus glow is a local accessibility treatment, not a decorative page effect.

### Contrast and accessibility audit

Ratios below use WCAG relative luminance calculations on the stated solid hex colors. They are reference checks, not a claim that every screen or every state has been fully audited.

| Pairing | Contrast | Intended use |
|---|---:|---|
| `foreground` on `background` | **17.96:1** | Primary body text on canvas |
| `foreground` on `card` | **15.13:1** | Primary text on cards |
| `textSecondary` on `card` | **7.83:1** | Secondary labels and descriptions |
| `textMuted` on `card` | **5.12:1** | Metadata and table headers |
| `onPrimary` on `primary` | **17.65:1** | Primary button label/icon |
| `accentGreen` on `background` | **7.25:1** | Status and chart accents on canvas |
| `accentGreen` on `card` | **6.11:1** | Status and chart accents on cards |
| `warning` on `background` | **8.67:1** | Warning text on canvas |
| White on `negative` | **4.62:1** | Label on destructive button |
| `negativeText` on `card` | **5.60:1** | Error message on card |
| `negativeText` on `raised` | **4.90:1** | Error label on raised chip |
| `borderInput` against `input` | **3.28:1** | Resting field boundary against its fill |
| `borderInput` against `card` | **2.87:1** | Field boundary against surrounding card; slightly below 3:1 |
| `focusRing` against `input` | **11.98:1** | Focus indicator against field fill |
| `listHover` against `card` | **1.32:1** | Custom visual distinction for hover state |
| `listActive` against `card` | **1.57:1** | Custom visual distinction for selected state |

- Normal text requires at least **4.5:1** for WCAG AA. Large text and non-text controls have different criteria; do not apply a text threshold indiscriminately.
- The `borderInput` value meets 3:1 against the input fill (`#181818`) but is approximately 2.87:1 against the surrounding card (`#242424`). Keep this limitation visible in the audit; do not claim the field boundary meets 3:1 against both adjacent surfaces. If a strict 3:1 boundary is required across both sides, review the token and update the approved palette deliberately.
- Hover and selected row ratios are visual design targets, not WCAG pass/fail thresholds. Always test the actual row text and focus indicator independently.
- Use `textMuted` for small metadata only when the rendered background is one of the audited dark surfaces. Do not lower its contrast or place it on a lighter surface without rechecking.
- Recalculate contrast when opacity, compositing, or a different surface changes the final rendered color. A translucent tint does not have the same contrast as its source hex color.

## Typography

- **Sans:** platform-default UI font inherited from the GPUI Kit theme. The app does not currently override the family; do not hardcode a product font without a theme-level decision.
- **Mono:** `Consolas` for numbers, paths, model identifiers where alignment matters, speeds, percentages, byte sizes, command flags, and log lines. Never use mono for prose paragraphs.
- **Hierarchy:**
  - `2xl` medium — hero metrics only, such as generation speed and tok/s.
  - `base` semibold — topbar page title only.
  - `sm` semibold — sidebar brand title; `sm` medium/semibold for card section titles and metric values entering detail.
  - `xs` — default workhorse for navigation, labels, fields, buttons, tables, descriptions, toasts, and logs.
  - `xs` semibold — table headers, metric labels, badge labels, and toast titles.
- **Alignment:** numeric values and right-column measurements right-align or use mono. Prose and identifiers left-align. Long values truncate within fixed lanes rather than pushing adjacent controls.
- **Case:** UI copy is product English and sentence case. See Voice & Content Strategy.
- **Line height:** inherit GPUI Kit helper defaults; do not add per-screen line-height overrides without a design need.

## Layout

- **Shell:** fixed 232px sidebar plus main workspace. The topbar is 56px high and carries the page title on the leading side and run-state pill plus `Stop all` on the trailing side.
- **Window:** default 1160×760; minimum 960×640 (`window_min_size`). Below the default size, regions may shrink and scroll. No primary action may become unreachable.
- **Scrolling:** the content region owns its vertical scrolling (`overflow_y_scrollbar`) with 20px content padding. The Logs view is full-height and owns its own scroll region; do not make the entire window scroll when a child region is intended to scroll.
- **Density:** compact-to-medium. This is a professional data tool: short rows, small type, tables for comparisons, and enough spacing to separate logical groups. Density changes apply to a whole region, not a single isolated control.
- **Spacing rhythm:** 2px for optical/detail alignment; 4px inside a control group; 6–8px between tightly related controls; 10–12px inside compact rows and tables; 14px between card contents; 16px between blocks; 20px page padding. Related < grouped < section.
- **Cards:** `surface_card` uses 18px padding, 14px internal gap, 10px radius, 1px border, and `card` (`#242424`) fill. Do not nest a filled card inside another filled card. A nested region uses spacing and a hairline or inset treatment instead.
- **Surface hierarchy:** app canvas (`background`) → sidebar (`sidebar`) and cards (`card`) → inset fields/regions (`input`) or raised chips/tracks (`raised`). Do not reverse this hierarchy casually.
- **Sidebar footer:** hardware summary (Platform / GPU / Backend / VRAM) is a persistent compact surface at the bottom of the sidebar. Keep labels muted and values readable; use mono for hardware numbers.
- **Toasts:** bottom-right floating stack, 360px wide, 20px inset, maximum 4 visible. `push_toast` drops the oldest when the limit is reached. Download progress uses the same stack.
- **Responsive behavior at minimum width:** the content region scrolls vertically; metric boxes flex and truncate; the sidebar stays fixed. There is no collapsed-sidebar mode unless explicitly implemented and documented.

## Spacing

Use the spacing scale in the front matter. Prefer shared values over one-off pixel literals.

| Token | Value | Use |
|---|---:|---|
| `2px` | 2px | Optical alignment, tiny icon/text gaps |
| `4px` | 4px | Tight control grouping |
| `6px` | 6px | Label/control and compact item gaps |
| `8px` | 8px | Related controls and compact navigation rows |
| `10px` | 10px | Compact row and inset spacing |
| `12px` | 12px | Table horizontal padding and compact sections |
| `14px` | 14px | Card internal gap and metric padding rhythm |
| `16px` | 16px | Between content blocks |
| `20px` | 20px | Page/content padding |

- `cardPadding`: 18px.
- `cardGap`: 14px.
- `pagePadding` / `contentPadding`: 20px.
- `metricPadding`: 14px.
- `tablePaddingX`: 12px; `tableHeaderPadY`: 8px; `tableRowPadY`: 10px.
- Do not add arbitrary spacing values when a listed token covers the same role. If a repeated new value is needed, add it here first.

## Elevation & Depth

- **Base surfaces are flat.** Separate canvas, sidebar, cards, and inset regions through surface tone and 1px borders. Cards, tables, and panels do not cast shadows.
- **Floating layer:** toasts use `0 6px 16px rgba(0,0,0,0.45)`. Do not apply this shadow to static cards.
- **Focus layer:** focused fields and keyboard-focusable controls use a visible `focusRing` border/outline plus the subtle `focusRingGlow`. Focus must remain visible even when the glow is not perceptible; the glow is not the sole indicator.
- **Popovers/menus/selects:** use the shared `card` surface (`#242424`) with the standard border and radius. Do not invent a second anchored-surface style.
- **No decoration:** no ambient glows, gradients, stacked shadows, or translucent blur panels in the app workspace.

## Shapes

Finite radius scale:

| Token | Value | Used for |
|---|---:|---|
| `bar` | 2px | GPU memory bar segments and small color swatches |
| `barTrack` | 3px | Progress/GPU bar tracks |
| `field` | 6px | Inputs, selects, switch-adjacent frames, diagnostics inset |
| `navItem` | 6px | Sidebar navigation rows |
| `card` | 8px | Metric boxes, tables, sidebar hardware box, compact settings rows |
| `surface` | 10px | `surface_card`, toasts, log viewer shell |
| `largeSurface` | 12px | Overview detail/statistic panels |
| `pill` | full | Status pills and their small status dots only |

- Nested radii stay visually concentric: inner radius is approximately outer radius minus the gap.
- A filled child carries its own radius; do not rely on parent clipping alone.
- Buttons use GPUI Kit `Button` geometry at `xsmall`, `small`, or default sizes through `btn()`. Do not hand-size each call site.
- `rounded_full()` is reserved for pills and circles. Nothing else becomes a capsule.

## Motion & Micro-interaction

- **Restraint is the rule.** Motion exists only where it communicates a state change. The switch thumb uses the GPUI Kit spring motion token (`spring_move`). Other app transitions remain immediate unless a shared motion token is deliberately introduced.
- **Hover:** row and button hover states are immediate, subtle state changes. No hover scaling, bouncing, or glow.
- **Toasts:** appear for meaningful status/download feedback, auto-dismiss after 4 seconds, and can be closed manually. Do not toast a result already clearly visible on the current surface.
- **New motion:** use GPUI Kit theme motion tokens, remain interruptible, and never be required to understand state. Do not scatter one-off durations/easings across feature code.
- **Reduced motion:** where platform/accessibility preference support is available, avoid nonessential movement and keep state feedback immediate.

## Voice & Content Strategy

- **Language:** UI copy is English. Prefer sentence case: `Start server`, `Open WebUI`, `Save configuration`. Technical names preserve their conventional spelling: `llama-server`, `GGUF`, `VRAM`, `WebUI`, `LoRA`.
- **Nouns for destinations, verbs for commands.** Sidebar destinations are short nouns: `Overview`, `Models`, `Configuration`, `Console Logs`, `Releases`, `Settings`. Buttons name the result in 1–3 words: `Start server`, `Stop`, `Stop all`, `Save configuration`, `Install`, `Browse…`, `Open WebUI`, `Copy`, `Clear`.
- **Ellipsis (`…`):** use on commands that open a dialog or need more input, such as `Browse…`, `Link…`, `Add LoRA adapter…`. Immediately executed commands take no ellipsis.
- **CLI flags:** include a flag in the label when it teaches or helps identify the underlying option, e.g. `Context size (-c)`, `CPU threads (-t)`, `Lock memory in RAM (--mlock)`.
- **Terminology:** one term per concept across toolbar, menu, dialog, and docs. Do not alternate between synonyms for the same setting.
- **Feedback copy:** name the object and outcome, e.g. `Downloading…`, `Test request failed`, `No server running`. Errors explain what happened and the next useful action. Avoid exclamation marks, “successfully,” and apology filler.
- **Numbers:** use mono for technical values and attach units consistently (`128K`, percentages, `…/s`, byte sizes via `format_bytes`).

## Components

Build on GPUI Kit (`Button`, `Input`, `Select`, `Slider`, `Progress`, `Tag`, `Icon`) and the shared wrappers in `llama-manager-rs/src/ui/mod.rs`. Reuse the wrapper; do not recreate an approximation per screen.

| Component | Source / wrapper | Pattern and states |
|---|---|---|
| Sidebar nav item | `nav_button` in `main.rs` | Lucide `xsmall` icon plus `xs` medium label. Active: restrained neutral fill and border, foreground text. Inactive: muted text. Hover: `listHover` fill. No leading-edge selection bar. |
| Topbar status pill | `status_pill` | 6px dot plus `xs` medium label, full pill radius. Active/running: `accentGreenSoft` fill, `accentGreenBorder`, green dot/text. Inactive: raised fill and muted indicator. The label states counts, e.g. `No server running`, `2 running · 1 loading`. |
| `Stop all` | topbar `btn` | `small` + `danger` variant; disabled when nothing is running. The only persistent danger-styled topbar command. |
| Primary action | `btn()` + variants | `xs` label. Near-white `primary` for the main commit (`Start server`, `Save configuration`); `ghost` for quiet inline/icon actions; `danger` for destructive commits. Disabled via `btn_disableable`. |
| Secondary action | `btn()` + variants | Neutral raised/outlined treatment. It must remain visually below the primary action. |
| Card | `surface_card` | 18px padding, 14px gap, 10px radius, 1px border, `card` fill. No nested filled cards. |
| Card header | `surface_header` | Icon + `sm` semibold title, `xs` muted description, optional trailing action. Keep the content lane wide enough to prevent title/action collisions. |
| Metric box | `metric_box` | `xs` semibold muted label, `sm` semibold value, `xs` muted subtext; minimum height 148px; equal-width flex lanes. |
| Badge | `accent_badge` / `success_badge` / `neutral_badge` | Small `Tag`. Neutral by default. Emerald only for a true active/success classification. Use one semantic green token. |
| Field frame | `clean_input` / `clean_select` | `input` fill, 6px radius, `borderInput` at rest; focus uses `focusRing` plus `focusRingGlow`. Label above (`xs` medium), help text below. Disabled state must remain distinguishable from read-only. |
| Switch | `clean_switch` | 36×20px track with 16px thumb. Unchecked: `step` track and gray thumb. Checked: near-white track with dark thumb, consistent with the neutral primary interaction language. Green is reserved for status/data, not generic switch fill. Thumb uses spring motion. |
| Table | `table_container` / `table_header_row` / `table_row` | 8px radius, 1px border. Header uses `card` or a slightly raised neutral treatment; body may use `input` for inset tables. Header: `xs` semibold muted. Rows: `xs` foreground, 12px horizontal and 8–10px vertical padding, hairline between rows (none after last). Avoid vertical column rules unless data structure requires them. |
| Toast | `status_toast` | Icon + colored `xs` semibold title + muted message + close X, floating shadow. Kinds: Success `toastSuccess`, Info `toastInfo`, Warning `toastWarning`, Error `toastError`. Always use icon and title as well as color. |
| Download toast | `download_progress_toast` | Title + percentage chip (mono) + cancel X, truncated filename, progress bar, mono speed and byte totals. |
| Diagnostics card | `troubleshoot_report_card` | Standard card plus inset `input` mono log block and `Dismiss` action. |
| GPU memory bar | overview | `accentGreen` fill on a `raised` track, 3px radius. Use emerald for the data value, not unrelated decoration. |
| Instance tabs / stats | overview | Instance switcher rows plus expandable Statistics panel. Escape closes an open panel where appropriate; focus is restored to the invoking control. |
| Log viewer | `ui/logs.rs` | Target design (ADR 0002; implementation status must be verified): full-height unified stream of app and server instances in receive-time order. Toolbar: All/App/Server segment with counts, search, level filter. Mono `xs` rows: receive time, source label (`App`/`Server`, or `:port` plus short model name when multiple instances emit lines), `WARN`/`ERROR` chip, muted category, message. Copy/Save/Clear act on the filtered view as raw text; follow-at-bottom with Jump to latest; footer shows shown/total lines. |

### Required component states

Every interactive component defines the states relevant to its behavior:

- **Rest:** default appearance and content.
- **Hover:** subtle neutral feedback; no layout shift.
- **Pressed:** clear but restrained pressed treatment.
- **Selected/checked:** persistent state, not just hover styling.
- **Focused:** visible keyboard focus indicator; never rely on hover.
- **Disabled:** reduced emphasis, no hover response, and no accidental activation.
- **Loading:** label changes to the in-progress verb where appropriate (`Checking…`); duplicate submission is prevented.
- **Error:** message and state are placed near the control or content they belong to.

## Do's and Don'ts

### Do

- Resolve colors through `ui::theme` helpers or `cx.theme()` semantic tokens. Add a named token in `theme.rs` when a role is missing.
- Treat this file as the target source of truth for the visual system. If implementation differs, update implementation and tests or document an approved exception.
- Spend emphasis through hierarchy, weight, spacing, and surface tone before adding color.
- Use `Button` for every in-app command. Use `ghost` when an action should read quietly. Reserve near-white `primary` for the main commit.
- Keep emerald `#17B88B` for active/success states, charts, and GPU/data indicators.
- Pair status color with a dot, icon, and/or text label.
- Let the region that scrolls own its scrollbar; keep the shell stable.
- Keep copy in the shared lexicon: same verb and same term everywhere.
- Check keyboard focus, disabled/loading states, and text contrast when adding a component.

### Don't / Never

- **Never** recreate the Playground page or add in-app chat. Chat lives in the llama.cpp WebUI behind `Open WebUI`.
- **Never** scatter raw hex or `rgb(...)` values in feature code. Raw values belong in `theme.rs`, except for documented, unavoidable platform/system colors.
- **Never** use emerald as decoration, primary button fill, or selected-row fill.
- **Never** encode meaning by color alone.
- **Never** introduce a second success green for badges, toasts, charts, or status indicators.
- **Never** nest filled cards inside cards, stack shadows on static surfaces, or add a second anchored-surface style for popovers/menus.
- **Never** mark selection with a leading-edge bar or one-sided border; use the row's own fill and weight.
- **Never** use a link-styled in-app command. Navigation and commands are buttons/nav rows; external resources (WebUI, docs, Explorer) are actions that leave the app.
- **Never** hide the only path to an action behind hover. Primary actions stay visible with text labels. Icon-only buttons are for familiar symbols (close, copy) and require an accessible name/tooltip.
- **Never** invent a radius, spacing, or shadow value at a call site when a token above covers the role.
- **Never** claim WCAG compliance from a single contrast comparison. Check text against its rendered surface and control boundaries against each adjacent surface.

## Implementation Checklist

Use this checklist when bringing the Rust UI into alignment with this specification:

1. Update `apply_llama_dark_theme` and shared semantic theme helpers to use the Hybrid surface hierarchy and interaction tokens.
2. Add named tokens for `sidebar`, `focusRing`, `focusRingGlow`, `negativeText`, and the semantic toast colors if they are not already represented.
3. Update shared cards, fields, selects, tables, popovers, badges, and toasts to consume semantic tokens rather than hardcoded colors.
4. Unify all success/active greens to `#17B88B`; remove overlapping `#10B981`, `#22C55E`, and `#34D399` success treatments unless a documented non-success use requires them.
5. Separate destructive button fill (`negative`) from error text (`negativeText`).
6. Ensure fields and all keyboard-focusable controls have a visible focus indicator. Audit the field border against both its fill and its surrounding surface.
7. Verify switch checked styling uses the neutral near-white interaction treatment; do not use the success green for a generic boolean toggle.
8. Audit disabled, loading, hover, selected, and pressed states for buttons, nav items, fields, tables, and switches.
9. Recalculate contrast after actual UI compositing and verify representative screens at the minimum supported window size.
10. Update screenshots/tests and remove stale documentation that still describes the old `#181818` / `#272727` / `#323232` surface system as the target.

## Known Gaps and Decisions to Verify

This section tracks implementation and platform questions. It does not weaken the target rules above.

1. **Implementation alignment:** the source files may still contain the previous palette. The Hybrid tokens in this document are the target; verify the actual values in `theme.rs` and shared widgets before treating the migration as complete.
2. **Input border contrast:** `borderInput` (`#6A6A6A`) is 3.28:1 against the input fill but approximately 2.87:1 against the surrounding card. The approved Hybrid value is retained here; a strict 3:1 boundary against both adjacent surfaces would require a deliberate token adjustment.
3. **Focus coverage:** the field focus ring is specified, but button, nav, menu, and overlay keyboard-focus visibility must be checked in the actual GPUI widgets.
4. **Success color consolidation:** older implementations may still use `#10B981`, `#22C55E`, or `#34D399` for badges/toasts. Consolidate them to `#17B88B` where they represent the same success/active meaning.
5. **Sans font and line height:** both are inherited GPUI Kit defaults and are not fully specified in app code. Keep inheritance unless a deliberate cross-platform typography decision is made.
6. **Mono fallback:** `Consolas` is the current named mono font; verify a suitable platform fallback on Linux/macOS before claiming equivalent typography there.
7. **Spacing/radius enforcement:** values in this document normalize current usage, but Rust call sites may still use raw `px(...)` literals. Add shared helpers/tokens where repetition justifies it.
8. **Motion and reduced motion:** switch spring and toast dismissal are known behaviors. Verify support for reduced-motion preferences and avoid adding one-off transitions.
9. **Copy consistency:** use sentence case consistently. Existing Title Case strings such as `Save Configuration` should be normalized unless they are proper names.
10. **Sidebar behavior:** the 232px sidebar is fixed and has no collapsed mode. The minimum window width (960px) is the current layout contract; confirm that every supported screen remains usable at that size.
11. **Accessibility audit:** verify icon-only accessible names, tooltip coverage, keyboard order, focus restoration after dialogs/popovers, and status announcements. Contrast figures in this document do not replace an interaction/accessibility audit.
12. **Loading status semantics:** distinguish a running server from a loading-only state in the status pill. Do not show a green running state when no instance is actually ready unless the label makes the loading state explicit.
13. **Log viewer status:** the unified log viewer behavior is a target based on ADR 0002; confirm implementation status before presenting it as shipped behavior.
14. **Brand assets:** the visual system is defined, but logo geometry and any product-level brand guidelines are outside this document. The lambda mark should remain a compact product identifier, not a decorative accent.
