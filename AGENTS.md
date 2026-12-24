# AGENTS.md — Kraw Development Guide

## Core Principles

1. **Zero WebView / Pure Rust:** Do not add Tauri, WebView2, CEF, or Electron. Keep idle RAM strictly under **35 MB**.
2. **No Console Window:** Keep `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` at the top of `src/main.rs`.
3. **Minimal Dependencies:** Prefer lightweight synchronous crates (`ureq` over `reqwest`/`tokio`). Avoid pulling in async runtimes unless strictly necessary.
4. **Windows-First Native Feel:** Use `WS_EX_TOOLWINDOW` so the handle and drawer stay out of Alt+Tab and the taskbar, and apply Windows Acrylic blur via `window_vibrancy::apply_acrylic`.

## Visual Theme Tokens

| Token | Value | Usage |
| :--- | :--- | :--- |
| Base Surface | `#141414` / `#1A1A1A` | Drawer & landing page dark matte charcoal background |
| Glass Border | `rgba(255, 255, 255, 0.08)` | `1px` crisp panel border |
| Accent Primary | `#FF1F1F` | Razor red — active tab indicator, CTA, glow |
| Accent Light | `#FF3D3D` | Hover states, highlights, focus rings |
| Text Primary | `#F3F4F6` | Main UI text |
| Text Muted | `#9CA3AF` | Secondary labels, idle icons |
| Display Font | `Space Grotesk` | Headings, wordmark, tab labels |
| Mono Font | `JetBrains Mono` | Calculator output, timestamps, stats |

> **App & Tray Icon Note:** When compiling the release build, the Windows app icon and system tray icon will use a cropped `.ico` version of `assets/kraw-logo.jpg`.

## Default Layout & Motion

- **Starting Base Position:** `edge: Right`, `offset: 0.40` (40% down from top).
- **Handle Opacity:** `0.30` idle, brightening to `1.0` on hover.
- **Drawer Animation:** Ease-out cubic curve (`1 - (1 - t)^3`), duration `~180ms`.
- **Edge Snapping:** Dragging the handle snaps to the nearest screen edge (`Left`, `Right`, `Top`, `Bottom`) and persists to `%APPDATA%/Kraw/config.json`.

## Folder Layout

```text
src/
├── main.rs          # App entry, eframe options, Windows subsystem
├── config.rs        # EdgeConfig & JSON persistence
├── ui/
│   ├── mod.rs
│   ├── handle.rs    # Always-on-top draggable edge arrow
│   └── drawer.rs    # Acrylic blur slide-out panel & tab switcher
├── system/
│   ├── mod.rs
│   ├── tray.rs      # tray-icon setup & menu actions
│   └── startup.rs   # HKCU auto-launch toggle
└── tools/
    ├── mod.rs
    ├── translator.rs     # Debounced ureq HTTP translator
    ├── calculator.rs     # meval offline expression evaluator
    └── time_converter.rs # chrono-tz offline converter
```

## Website Rules

- `site/index.html` must remain a **single static HTML file** with inline CSS/JS.
- No React, no build steps, no multi-page routes.
- Direct download button must always point to:
  `https://github.com/SpandanBiswaz/Kraw/releases/latest/download/kraw.exe`
