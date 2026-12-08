---
name: "ClearNoise Studio System"
description: "A precision dark-mode design system for local AI audio engineering and speech enhancement desktop software."
---

## Overview

ClearNoise Studio System embodies the precision, clarity, and restraint of modern native audio workstations and developer productivity tools. Designed for audio engineers, podcasters, and researchers working in extended sessions, the interface prioritizes low eye strain, crisp typographic hierarchy, and immediate legibility of dense technical controls.

The visual language is **Minimalist & Technical**: deep neutral charcoal-slate surfaces paired with hairline borders, restrained electric blue accents for active states and enhanced audio waveforms, and zero decorative clutter, glassmorphism, or excessive gradients.

## Colors

The palette is strictly dark-mode, anchored by deep neutral slate-charcoal grounds (`#10131A` and `#0B0E15`) rather than pure black to prevent text halation. Electric blue (`#2563EB` primary action, `#4D8EFF` waveform/signal accent) directs attention to active processing, playback, and primary CTAs, while semantic status colors (`success`, `warning`, `error`) are reserved exclusively for engine readiness, processing states, and cancellation/error feedback.

- **Primary & Accent:** Electric blue signals active audio enhancement, primary actions, and the processed waveform.
- **Surfaces:** Four stepped neutral tiers (`surface-container-lowest` through `surface-container-highest`) separate the sidebar, main workspace, waveform canvas, and control panels without heavy shadows.
- **Borders:** Subtle `outline-variant` (`#2B303C`) hairline borders define panel boundaries cleanly.

```yaml
colors:
  primary: "#2563EB"
  on-primary: "#FFFFFF"
  primary-container: "#1E3A8A"
  on-primary-container: "#DBEAFE"
  accent: "#4D8EFF"
  on-accent: "#0B0E15"
  secondary: "#B1C6F9"
  on-secondary: "#182F59"
  secondary-container: "#304671"
  on-secondary-container: "#D8E2FF"
  success: "#22C55E"
  on-success: "#052E16"
  warning: "#F59E0B"
  on-warning: "#451A03"
  error: "#EF4444"
  on-error: "#1C1C1C"
  error-container: "#7F1D1D"
  on-error-container: "#FEE2E2"
  background: "#0B0E15"
  on-background: "#E1E2EC"
  surface: "#10131A"
  on-surface: "#E1E2EC"
  surface-container-lowest: "#0B0E15"
  surface-container-low: "#151821"
  surface-container: "#191C26"
  surface-container-high: "#222633"
  surface-container-highest: "#2C3140"
  on-surface-variant: "#94A3B8"
  outline: "#64748B"
  outline-variant: "#2B303C"
  waveform-original: "#475569"
  waveform-enhanced: "#4D8EFF"
```

## Typography

ClearNoise uses **Schibsted Grotesk** for sharp, geometric workspace headings and navigation titles, **Commissioner** for compact, legible desktop UI controls and labels, and **Spline Sans Mono** for timestamps, sample rates, bitrates, file sizes, and processing metrics (`tabular-nums`).

Icons: Lucide

```yaml
typography:
  display-lg:
    fontFamily: "Schibsted Grotesk"
    fontSize: 36px
    fontWeight: 700
    lineHeight: 42px
    letterSpacing: -0.5px
  display-lg-mobile:
    fontFamily: "Schibsted Grotesk"
    fontSize: 28px
    fontWeight: 700
    lineHeight: 34px
    letterSpacing: -0.25px
  headline-lg:
    fontFamily: "Schibsted Grotesk"
    fontSize: 22px
    fontWeight: 600
    lineHeight: 28px
    letterSpacing: -0.25px
  headline-md:
    fontFamily: "Schibsted Grotesk"
    fontSize: 16px
    fontWeight: 600
    lineHeight: 22px
    letterSpacing: 0px
  title-sm:
    fontFamily: "Commissioner"
    fontSize: 14px
    fontWeight: 600
    lineHeight: 20px
    letterSpacing: 0px
  body-md:
    fontFamily: "Commissioner"
    fontSize: 13px
    fontWeight: 400
    lineHeight: 18px
    letterSpacing: 0px
  body-sm:
    fontFamily: "Commissioner"
    fontSize: 12px
    fontWeight: 400
    lineHeight: 16px
    letterSpacing: 0px
  label-lg:
    fontFamily: "Commissioner"
    fontSize: 13px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0px
  label-sm:
    fontFamily: "Commissioner"
    fontSize: 11px
    fontWeight: 500
    lineHeight: 14px
    letterSpacing: 0.25px
  mono-md:
    fontFamily: "Spline Sans Mono"
    fontSize: 12px
    fontWeight: 500
    lineHeight: 16px
    letterSpacing: 0px
  mono-sm:
    fontFamily: "Spline Sans Mono"
    fontSize: 11px
    fontWeight: 400
    lineHeight: 14px
    letterSpacing: 0px
```

## Layout & Spacing

The layout is desktop-first, optimized for a **1440×900** native application window with zero unnecessary scrolling. A fixed-width left sidebar (`240px`) houses application navigation and version info, while the main workspace uses a fluid CSS Grid with compact `16px` gutters and `20px` outer padding. A `4px` base spacing unit ensures tight, consistent alignment across sliders, transport bars, and metadata strips.

```yaml
spacing:
  xs: 4px
  sm: 8px
  md: 12px
  lg: 16px
  xl: 20px
  2xl: 24px
  section: 32px
```

## Elevation & Depth

Hierarchy relies on **tonal surface steps and 1px hairline borders** (`outline-variant`) rather than drop shadows or blur effects. The sidebar sits on `surface-container-lowest`, the main canvas on `surface`, and interactive cards/panels on `surface-container-low` and `surface-container`. Glassmorphism and backdrop blurs are strictly avoided.

## Shapes

All interactive controls, panels, and cards use crisp, restrained corner radii between **8px and 12px**: `8px` (`DEFAULT`) for buttons, inputs, and segmented controls, and `12px` (`md`) for workspace panels and the waveform visualizer container.

```yaml
rounded:
  sm: 6px
  DEFAULT: 8px
  md: 12px
  lg: 12px
  full: 9999px
```

## Motion & Micro-interaction

Interactions are immediate and mechanical. Hover and focus transitions resolve in `100ms`, while progress bar updates and waveform playhead movement are smooth and linear. No decorative looping animations are used.

```yaml
motion:
  state-change:
    duration: 100ms
    delay: 0ms
    timingFunction: ease-out
  panel-transition:
    duration: 150ms
    delay: 0ms
    timingFunction: cubic-bezier(0.2, 0, 0, 1)
```

## Voice & Content Strategy

Copy is **technical, concise, and direct**. Interface labels use Title Case for navigation items and primary buttons (`Audio Workspace`, `Enhance Audio`, `Save File`) and Sentence case for descriptions and status messages (`Remove background noise and enhance your recordings.`). Audio metadata and progress figures always use `tabular-nums` with explicit units (`48 kHz`, `24-bit`, `02:14`, `18.4 MB`).

## Components

Component implementations live as individual HTML sticker sheet files in
`components/`. Each file contains the canonical, styled HTML components with
`<!-- COMPONENT: name -->` comment markers. Read each file before use.

- **Button** → `@components/button.html` — `button-primary`, `button-icon`, `button-with-icon`
- **Card** → `@components/card.html` — `card-elevated`, `card-action`, `card-interactive`, `card-interactive-2`
- **Slider** → `@components/slider.html` — `slider-continuous`, `slider-discrete`, `slider-range`
- **Tabs** → `@components/tabs.html` — `tabs-horizontal`, `tabs-with-icon`
- **Typography** → `@components/typography.html` — `typography-display`, `typography-body`, `typography-label`
