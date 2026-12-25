---
name: llama-manager
description: "Desktop control panel for llama.cpp backends, .gguf models, and llama-server instances."
source:
  theme: "src/ui/theme.rs (apply_llama_dark_theme)"
  sharedWidgets: "src/ui/mod.rs"
  shell: "src/main.rs (render, main)"
mode: dark-only
platforms:
  primary: "Windows x64 desktop"
  secondary: "Linux, macOS (incomplete)"
status: "Target design specification; implementation must be brought into alignment with these tokens."
colors:
  background: "#191919"
  sidebar: "#1F1F1F"
  card: "#272727"
  input: "#1F1F1F"
  raised: "#303030"
  listHover: "#303030"
  step: "#404040"
  listActive: "#404040"
  pressed: "#4F4F4F"
  primary: "#FCFCFC"
  primaryHover: "#EDEDED"
  primaryActive: "#DDDDDD"
  onPrimary: "#191919"
  foreground: "#FCFCFC"
  textSecondary: "#B8B8B8"
  textMuted: "#949494"
  border: "#353535"
  borderInput: "#4F4F4F"
  focusRing: "#B8B8B8"
  focusRingGlow: "rgba(250, 250, 250, 0.18)"
  accentGreen: "#17B88B"
  accentGreenSoft: "rgba(23, 184, 139, 0.14)"
  accentGreenBorder: "rgba(23, 184, 139, 0.35)"
  warning: "#E0A84E"
  warningSoft: "rgba(224, 168, 78, 0.14)"
  warningBorder: "rgba(224, 168, 78, 0.35)"
  negative: "#D43D42"
  negativeHover: "#BC3438"
  negativeActive: "#A52C30"
  negativeText: "#FF6B6E"
  negativeSoft: "rgba(212, 61, 66, 0.16)"
  negativeBorder: "rgba(212, 61, 66, 0.40)"
  info: "#60A5FA"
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
  field: "6px"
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

<!-- impeccable:design-map -->
Name: llama-manager
Colors: background #191919, sidebar #1F1F1F, card #272727, input #1F1F1F, raised #303030, listHover #303030, step #404040, listActive #404040, pressed #4F4F4F, primary #FCFCFC, primaryHover #EDEDED, primaryActive #DDDDDD, onPrimary #191919 (+22 more in the frontmatter)
Spacing: scale ["2px", "4px", "6px", "8px", "10px", "12px", "14px", "16px", "20px"], cardPadding 18px, cardGap 14px, pagePadding 20px, metricPadding 14px, tablePaddingX 12px, tableHeaderPadY 8px (+1 more in the frontmatter)
Elevation:
- Base surfaces are flat.
- Floating layer: toasts only, 0 6px 16px rgba(0,0,0,0.45).
- Focus layer: every keyboard-focusable control shows a 1px focusRing border or outline plus the focusRingGlow spread.
- Menus and selects: a raised (#303030) surface, 1px borderInput border, 8px radius.
- No decoration: no glows, gradients, stacked shadows, or blur panels.
Do:
- Resolve colors through `ui::theme` helpers or `cx.theme()` semantic tokens.
- Treat this file as the source of truth.
- Spend emphasis through hierarchy, weight, spacing, and surface tone before adding color.
- Use `Button` for every in-app command.
- Use `#303030` for hover, `#404040` for selected, `#4F4F4F` for pressed and interactive borders.
- Keep emerald `#17B88B` for active/success states, charts, and GPU/data indicators.
- Pair status color with a dot, icon, and/or text label.
- Let the region that scrolls own its scrollbar.
- Keep copy in the shared lexicon.
- Check keyboard focus, disabled/loading states, and text contrast when adding a component.
Components (4): Buttons, Badges, Other components, Required component states
Map: src/ui/theme.rs
Map: src/ui/mod.rs
Map: src/main.rs
Map: src/ui/logs.rs
Full: .impeccable/design-full.md (read a section when you need its detail)
