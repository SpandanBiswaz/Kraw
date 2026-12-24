# Kraw

An open-source, ultra-lightweight **Windows edge utility drawer** written in pure Rust.  
No Tauri, no WebView2, no Electron — just GPU-accelerated native UI targeting **< 35 MB idle RAM**.

## Features

- **Edge-Docked Arrow Handle:** Subtle, always-on-top frameless handle (`WS_EX_TOOLWINDOW`, hidden from Alt+Tab and taskbar) docked by default on the **right screen edge, 40% down**. ~30% opacity when idle, brightening on hover, draggable to snap to any edge (`Left`, `Right`, `Top`, `Bottom`).
- **Acrylic Slide-Out Drawer:** Flush dark matte charcoal glass panel (`#141414` / `#1A1A1A`) with razor red (`#FF1F1F` / `#FF3D3D`) accents, Windows Acrylic blur (`window-vibrancy`), ease-out cubic slide animation (~180ms), and auto-hide on click outside.
- **Built-in Instant Tools:**
  - **Translator:** Debounced HTTP translation via `ureq`.
  - **Calculator:** Instant offline math evaluation via `meval`.
  - **Time Converter:** Offline timezone conversion via `chrono` + `chrono-tz`.
- **System Integration:** Tray icon menu (*Reset Position*, *Launch at Startup*, *Quit*), `HKCU` Windows auto-launch, and edge position persistence at `%APPDATA%/Kraw/config.json`.

## Architecture

```text
kraw/
├── Cargo.toml
├── LICENSE
├── README.md
├── AGENTS.md
├── site/
│   └── index.html       # Single-page landing & direct download site (kraw.pages.dev)
└── src/
    ├── main.rs          # Entry point, window flags, subsystem setup
    ├── config.rs        # Edge position persistence (%APPDATA%/Kraw/config.json)
    ├── ui/
    │   ├── mod.rs
    │   ├── handle.rs    # Draggable edge arrow handle
    │   └── drawer.rs    # Acrylic blur slide-out panel & animation
    ├── system/
    │   ├── mod.rs
    │   ├── tray.rs      # System tray icon & menu (Reset Position, Startup, Quit)
    │   └── startup.rs   # HKCU Windows auto-launch registration
    └── tools/
        ├── mod.rs
        ├── translator.rs     # Debounced translation via ureq
        ├── calculator.rs     # Instant offline math via meval
        └── time_converter.rs # Offline timezone conversion via chrono-tz
```

## Build Instructions

> **Note:** Release binary compilation is intentionally held until architecture and visual review are complete. When we build, the Windows app icon and system tray icon will use a cropped `.ico` version of [`assets/kraw-logo.jpg`](assets/kraw-logo.jpg).

```powershell
# Debug check (Windows)
cargo check

# Optimized release build
cargo build --release
```

The release profile optimizes for minimal binary size and memory footprint (`opt-level = "z"`, `lto = true`, `strip = true`).

## Landing Page Deployment

The static single-page site lives in `site/index.html` and deploys to Cloudflare Pages:

```powershell
npx wrangler pages deploy site --project-name=kraw
```

## License

[MIT](LICENSE) © 2026 Spandan Biswas
