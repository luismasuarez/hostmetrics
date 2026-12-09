---
version: alpha
name: "Obsidian Dashboard"
description: "High-density dark technical dashboard interface with a 12-column grid, modular cards, area charts, and vibrant electric purple accents."
colors:
  primary: "#6345FF"
  on-primary: "#FFFFFF"
  primary-hover: "#4E33D8"
  secondary: "#8C5FFF"
  tertiary: "#3B82F6"
  info: "#3B82F6"
  info-strong: "#2F6FE0"
  success: "#10B981"
  warning: "#F59E0B"
  error: "#EF4444"
  neutral: "#0B0C10"
  surface: "#12131A"
  surface-elevated: "#181922"
  border: "#232530"
  on-surface: "#FFFFFF"
  text-subtle: "#9CA3AF"
  text-alt: "#A1A1AA"
  text-muted: "#6B7280"
typography:
  display:
    fontFamily: "Inter, 'Plus Jakarta Sans', system-ui, sans-serif"
    fontSize: "36px"
    fontWeight: 700
    lineHeight: 1.2
    letterSpacing: "-0.02em"
  lead:
    fontFamily: "Inter, 'Plus Jakarta Sans', system-ui, sans-serif"
    fontSize: "18px"
    fontWeight: 500
    lineHeight: 1.4
  body:
    fontFamily: "Inter, 'Plus Jakarta Sans', system-ui, sans-serif"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: 1.5
  label:
    fontFamily: "Inter, 'Plus Jakarta Sans', system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 500
    lineHeight: 1.0
    letterSpacing: "0em"
rounded:
  sm: "8px"
  md: "12px"
  full: "9999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "16px"
  lg: "20px"
  xl: "32px"
  gutter: "24px"
  card: "20px"
  gap: "20px"
components:
  page:
    backgroundColor: "{colors.neutral}"
    textColor: "{colors.on-surface}"
    padding: "0px"
  button-primary:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.sm}"
    padding: "10px 16px"
  button-primary-hover:
    backgroundColor: "{colors.primary-hover}"
    textColor: "{colors.on-primary}"
  card:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.on-surface}"
    rounded: "{rounded.md}"
    padding: "{spacing.card}"
  nav:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text-subtle}"
  footer:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text-subtle}"
  badge-success:
    backgroundColor: "{colors.success}"
    textColor: "{colors.neutral}"
    rounded: "{rounded.full}"
    padding: "4px 12px"
  badge-warning:
    backgroundColor: "{colors.warning}"
    textColor: "{colors.neutral}"
    rounded: "{rounded.full}"
    padding: "4px 12px"
  badge-info:
    backgroundColor: "{colors.info-strong}"
    textColor: "{colors.on-primary}"
    rounded: "{rounded.full}"
    padding: "4px 12px"
  input:
    backgroundColor: "{colors.surface-elevated}"
    textColor: "{colors.on-surface}"
    rounded: "{rounded.full}"
    padding: "12px 20px"
    height: "44px"
  divider:
    backgroundColor: "{colors.border}"
    height: "1px"
  icon-muted:
    textColor: "{colors.text-muted}"
    size: "16px"
  icon-info:
    textColor: "{colors.info}"
    size: "16px"
  tooltip:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text-alt}"
    rounded: "{rounded.md}"
    padding: "8px 12px"
---

# Obsidian Dashboard

Any agent that reads this file builds a dark technical dashboard interface featuring a fixed vertical sidebar, top search bar, breadcrumb navigation, and a 12-column responsive grid housing high-density metric KPI cards, area charts, and radial gauge meters with electric purple accents.

## Overview

1. **Base surface** `#0B0C10` — never lighter gray or generic white.
2. **Depth** built via layered cards (`#12131A`), thin borders (`#232530`), and subtle translucent purple glows (`rgba(99, 69, 255, 0.15)`) — never heavy drop shadows.
3. **Type** structured across clear hierarchy using Inter/Plus Jakarta Sans: headings in bold 700 weight, body in 400 weight with high contrast, and muted labels in `#9CA3AF`.
4. **One primary accent** `#6345FF`: used strictly for active navigation states, primary buttons, progress indicators, and chart area fills; never for full background flooding.
5. **Air & Rhythm** maintained via strict container padding and 20px card spacing on desktop layouts.
6. **Signature** fixed-width 260px vertical sidebar with structured nested navigation items and user profile header.

## Colors

Each token, its job, and the contrast that makes it legal:

- **Primary (`#6345FF`):** Primary buttons, active navigation, progress rings, chart fills. White on it is 5.49:1 — legal for normal text at any size.
- **Primary Hover (`#4E33D8`):** Hover and pressed fill for primary buttons and active nav items. White on it is 7.53:1. This is the only hover fill.
- **Secondary (`#8C5FFF`):** Gradient stops, chart line strokes, ambient glows. White on it is 4.04:1 — large text and icons only (≥24px, or ≥18.66px bold). Normal-size filled badges use dark text `#0B0C10` on this fill (4.84:1).
- **Tertiary / Info (`#3B82F6`):** Info icons, legends and secondary chart series; 5.04:1 as text or icon stroke on `#12131A`. White on it is 3.68:1 — large text and icons only.
- **Info Strong (`#2F6FE0`):** Fill for normal-size info badges. White on it is 4.70:1 — legal for normal text.
- **Success (`#10B981`):** Status dot and success icon. White on it is 2.54:1 — never white text. Pair a dot with a `#9CA3AF` label, or use dark text `#0B0C10` on the fill (7.71:1).
- **Warning (`#F59E0B`):** Warning dot and icon. Dark text `#0B0C10` on the fill is 9.10:1; never white text.
- **Error (`#EF4444`):** Destructive actions and error states. White on it is 3.76:1 — large text and icons only; dark text `#0B0C10` on the fill is 5.19:1.
- **Neutral (`#0B0C10`):** The deep foundation background.
- **Surface (`#12131A`):** Card and panel background, always with a 1px `#232530` border.
- **Surface Elevated (`#181922`):** Input fields, chips and nested containers.
- **Border (`#232530`):** The 1px outline on every card, input and divider.
- **On-Surface (`#FFFFFF`):** High-emphasis headings and metric values; 18.52:1 on `#12131A`.
- **Text Subtle (`#9CA3AF`):** Readable secondary copy, breadcrumbs, table headers and axis labels; 7.30:1 on `#12131A`. `#A1A1AA` is an allowed alternate at 7.23:1.
- **Text Muted (`#6B7280`):** Decoration only — tick marks, dividers, disabled icon strokes; 3.83:1 on `#12131A`. Never readable text.

## Typography

Self-hosted Inter or Plus Jakarta Sans. Degradation path: system-ui, -apple-system, sans-serif with proportional letter-spacing adjustments (`-0.02em` for headings, `0` for body).

| Token | Use |
|---|---|
| `display` | Page titles and primary section headers (`36px`, weight 700) |
| `lead` | Section subtitles and card headers (`18px`, weight 500) |
| `body` | Regular metric descriptions and data items (`14px`, weight 400) |
| `label` | Secondary metadata, table headers, breadcrumbs and axis markers (`12px`, weight 500, sentence case, letter-spacing 0) |

Casing: sentence case for page titles, section headers, navigation items, labels and breadcrumbs. Uppercase appears only on status badges (an `ACTIVE` pill), never on headings, table headers or body copy.

## Layout

Body max-width: 1400px centered. Sidebar: fixed 260px on desktop. Main content: flex-1. Page padding: 32px horizontal (`spacing.xl`), 24px vertical (`spacing.gutter`). Card grid gap: 20px (`spacing.gap`). Card padding: 20px (`spacing.card`).

Breakpoints: Desktop (`≥ 1024px`), Tablet (`768px` to `1023px`), Mobile (`< 768px`). At tablet and mobile, the sidebar collapses into a hamburger menu or top drawer, and the 2-column card grid collapses to a single column.

## Elevation & Depth

Hierarchy is built via tonal separation: flat dark fills (`#12131A`) nested on top of `#0B0C10`, outlined with thin 1px borders (`#232530`). Ambient blur glows (`blur(20px) rgba(99,69,255,0.15)`) sit behind active interactive charts. Cards and static surfaces never cast a shadow. Tooltips, dropdowns and popovers may use exactly one shadow: `0 10px 25px -5px rgba(0,0,0,0.5)`.

## Shapes

Corner language: strictly rounded rectangles. Cards use `12px` (`rounded.md`), buttons use `8px` (`rounded.sm`), badges and pills use `9999px` (`rounded.full`). Sharp 0px corners are forbidden across all internal UI components.

## Motion & Micro-interaction

Curve: `ease-out` with 120ms duration for state changes; 260ms `cubic-bezier(0.2,0,0,1)` for surface enters. Interactive elements transition background color and border brightness on hover. Reduced-motion media query disables all transition animations.

## Voice & Content Strategy

- **Tone:** Authoritative, technical, concise, professional. No conversational filler or casual slang.
- **Capitalization:** Sentence case for page titles, section headers, navigation items, breadcrumbs and table rows; uppercase only on status badges.
- **Terminology:** Use canonical technical terms (Node status, memory allocation, storage capacity, worker threads); avoid vague marketing names.
- **Action labels:** Verb phrase naming the outcome ("Execute batch update", "Terminate active sessions", "Export audit logs"); never "OK" or "Submit".
- **Empty, loading and error states:** Explicit status messages with immediate corrective action buttons.
- **Numbers, dates and units:** Tabular figures for all metrics; units attached with a space (`12 GB`, `70%`, `01-05`).

## Components

- **Primary CTA**: `{colors.primary}` (`#6345FF`) background, `{colors.on-primary}` text, 8px radius (`rounded.sm`), 10px 16px padding, `min-height: 44px`. Hover switches to `{colors.primary-hover}` (`#4E33D8`).
- **Search input**: `{colors.surface-elevated}` (`#181922`) pill, `{rounded.full}` radius, 1px `{colors.border}`, height 44px, 12px 20px padding, `{colors.on-surface}` text, `{colors.text-subtle}` placeholder.
- **Quiet link**: Transparent background, `{colors.text-subtle}` text, hover underline with `{colors.on-surface}`.
- **Label Tag**: `{colors.text-subtle}` text, `label` token — 12px, weight 500, sentence case, letter-spacing 0.
- **Chip**: `{colors.surface-elevated}` background, 1px `{colors.border}` border, `{rounded.full}` radius, 4px 12px padding.
- **Status badge**: `{rounded.full}`, 4px 12px padding. `{colors.neutral}` label on `{colors.success}` (7.71:1) and `{colors.warning}` (9.10:1); `{colors.on-primary}` label on `{colors.info-strong}` (4.70:1). This is the only uppercase text in the system.
- **Divider**: 1px `{colors.border}` line, full width, no margin.
- **Tooltip**: `{colors.surface}` panel, `{colors.text-alt}` text, `{rounded.md}` radius, 8px 12px padding, shadow `0 10px 25px -5px rgba(0,0,0,0.5)`.
- **Muted icon**: 16px outline icon in `{colors.text-muted}`, disabled or decorative only.
- **Info icon**: 16px outline icon in `{colors.info}` (5.04:1 on `#12131A`), sits beside card titles.
- **Card**: `{colors.surface}` background, 1px `{colors.border}` border, `{rounded.md}` 12px radius, `{spacing.card}` 20px padding.
- **Nav**: Fixed 260px left sidebar, `{colors.surface}`, each item `min-height: 44px`; active item filled with `{colors.primary}` at 20% tint (`rgba(99,69,255,0.2)`) and a `{colors.on-surface}` label.
- **Metric grid**: 12-column CSS grid with explicit `{spacing.gap}` 20px gap; cards span 3 columns each on desktop, full width on mobile.
- **Footer**: Bottom metadata block on `{colors.surface}`, copyright and links in `{colors.text-subtle}`.
- **Prose**: Body text and headings in `{colors.on-surface}`.

## Marketing Banner Composition

The marketing composition is a separate full-bleed banner (1600×512) built from the same tokens: a dark composite panel with a radial wash from `#12131A` to `#0B0C10`, a phone-frame mockup on one side, and a single large white headline (36px, weight 700) on the other. It sits outside the app shell; do not merge it into the dashboard layout.

## Do's and Don'ts

**Do**:
- Use deep obsidian backgrounds (`#0B0C10`) across the entire viewport.
- Maintain a strict 1px border on all card surfaces.
- Apply tabular figures to all numeric resource metrics.
- Keep electric purple strictly for primary actions and active states.
- Ensure all micro-labels pass 4.5:1 contrast against dark backgrounds.
- Keep layout responsive with a collapsing sidebar on mobile.

**Don't**:
- Use light-mode themes or bright saturated non-purple primary colors.
- Add heavy drop shadows or shadows on cards and static surfaces.
- Leave interactive elements without explicit hover states.
- Use vague action labels like "Click here" or "Submit".
- Mix inconsistent corner radii across sibling cards.
- Omit unit markers on resource usage metrics.
- Use `#6B7280` for readable text; it is decoration-only at 3.83:1.
- Set white text on a success or warning fill.

## Page Order

```
[Sidebar / Nav] -> [Topbar / Search] -> [Breadcrumbs] -> [Page Title Header] -> [Metric KPI Cards Grid] -> [Area Charts & Donut Gauges] -> [Footer]
```

## Accessibility

- Focus rings must use a 2px solid `#6345FF` outline with 2px offset.
- All icon-only buttons must include an aria-label attribute.
- Color alone must never be used to convey critical error or active states.
- Target size for clickable elements must be at least 44x44px.
- Contrast ratio for body text against surface background must exceed 7:1 (`#FFFFFF` is 18.52:1, `#9CA3AF` is 7.30:1).
- White text on `#8C5FFF`, `#3B82F6` and `#EF4444` is allowed only at large sizes (≥24px, or ≥18.66px bold).

## Agent Brief

```
Read DESIGN.md in full and build a dark technical dashboard interface for resource monitoring.
Do not invent styles, sections or components outside that file.
Order: [Sidebar / Nav] -> [Topbar / Search] -> [Breadcrumbs] -> [Page Title Header] -> [Metric KPI Cards Grid] -> [Area Charts & Donut Gauges] -> [Footer].
Use only the front-matter tokens, the roles in ## Typography and the recipes in ## Elevation & Depth and ## Components.
Copy: Authoritative, technical, concise, professional.
Deliver a single index.html + styles.css. Generate the CSS custom properties with
`npx @google/design.md export --format css-tailwind DESIGN.md` instead of retyping values.
Before finishing, check ## Do's and Don'ts and ## Accessibility and report which rules you could not meet.
```
