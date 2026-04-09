# NeoDashboard (Windows)

Gesture-based app switcher overlay for Windows. Transparent always-on-top window with 3D app icons controlled by hand tracking via webcam.

## Architecture

- **overlay/** — Tauri v2 app (Rust backend + HTML/JS frontend)
  - `overlay/dist/index.html` — Single-file frontend: Three.js (orthographic) + MediaPipe Hands
  - `overlay/src-tauri/` — Rust backend: app listing, icon extraction, activation, window management
- **demo/** — Standalone browser demo (no Tauri needed, no app switching)

## How it works

1. Transparent overlay window floats on top of all apps (including fullscreen)
2. Webcam + MediaPipe detects hand gestures
3. Open hand → show app icons (with real extracted exe icons)
4. Point index finger at an icon → dwell ~1s → activates that app
5. Icons auto-refresh every 5s to match running apps (max 8)
6. Hands off screen → icons hide
7. Zone hysteresis prevents flickering at icon boundaries

## Stack

- **Frontend**: Three.js (orthographic camera) + MediaPipe Hands (CDN) — single HTML file, no build step
- **Backend**: Tauri v2 + Rust — Windows-only, no cross-platform cfg guards
- **Hand tracking**: MediaPipe Hands via CDN, modelComplexity 0, confidence 0.8/0.7
- **IPC**: `window.__TAURI_INTERNALS__.invoke()` — direct Tauri v2 IPC, no npm packages needed

## Setup

```powershell
git clone https://github.com/NeoSynaptics/NeoDashboardWindowsOS.git
cd NeoDashboardWindowsOS\overlay
powershell -ExecutionPolicy Bypass -File setup.ps1
# Or manually:
npm install
npx tauri dev        # dev mode
npx tauri build      # production .exe
```

Prerequisites: Rust (`rustup`), Node.js, Visual Studio Build Tools (C++ workload).

## Windows implementation details

- **App listing**: PowerShell `Get-Process` filtered by `MainWindowTitle -ne ''`, grouped by ProcessName
- **Icon extraction**: `System.Drawing.Icon.ExtractAssociatedIcon()` — batched in a single PowerShell call for all apps, converted to PNG, base64-encoded
- **App activation**: `SetForegroundWindow` + `ShowWindow` via P/Invoke (works over fullscreen apps)
- **Overlay**: Tauri `alwaysOnTop` + periodic `set_always_on_top(true)` re-assertion
- **Click-through**: `set_ignore_cursor_events` — overlay doesn't capture mouse clicks
- **Window sizing**: Auto-sizes to full screen width on startup

## Commands

- `cd overlay && npx tauri dev` — development mode with hot-reload
- `cd overlay && npx tauri build` — production build (.exe)

## Key files

- `overlay/dist/index.html` — ALL frontend code (Three.js, MediaPipe, gestures, Tauri IPC)
- `overlay/src-tauri/src/commands/mod.rs` — Rust commands: get_running_apps (with icon extraction), activate_app, raise_overlay
- `overlay/src-tauri/src/lib.rs` — Tauri setup, window sizing
- `overlay/src-tauri/tauri.conf.json` — Window config (transparent, always-on-top, no decorations)

## Gesture detection

- **isPointing()**: Index finger extended, other 3 curled (at least 2 of 3)
- **isOpenHand()**: 3+ fingers extended
- **Zone selection**: Screen divided into vertical slices, one per app
- **Dwell**: 30 frames (~1s) of pointing at same zone triggers launch
- **Hysteresis**: Finger sticks to current zone on boundaries (70% threshold)
- **Cooldown**: 1.5s between launches, launched flag prevents burst-firing

## Notes

- Camera permission required on first run
- Real app icons extracted from .exe files via System.Drawing
- Apps without extractable icons fall back to colored letter squares
- NeoDashboard itself is filtered from the app list
- Fire-and-forget IPC with 3s timeout prevents freezes
- Keyboard fallback: press 1-8 to activate the corresponding app
