# Islet

A notch for your Windows 11 desktop. Islet sits at the top of the screen as a small black notch; hover it (or press `Ctrl` + `Alt` + `Space`) and it opens into a panel of widgets.

**[Download Islet-setup.exe](https://github.com/EijiDev/Islet---Notch-App-For-Windows/releases/latest/download/Islet-setup.exe)** · Windows 11, 64-bit · 2.8 MB

> The installer isn't code-signed yet, so Windows SmartScreen may warn you. Choose **More info → Run anyway**.

## Features

- **13 tabs:** Home, System, Clipboard, Notes, Timers, Files, Battery, Weather, World clock, Ruler, Links, Message, Screen Time. Pin the ones you use to the dock.
- **Live activities:** while collapsed, the notch shows music, a running timer, charging, and volume or brightness changes.
- **6 accent themes** plus your own colour, and adjustable corner radius.
- **Stays on your PC:** notes, clipboard history and Screen Time are stored locally. Weather comes from [Open-Meteo](https://open-meteo.com/).
- **Light:** about 130 MB RAM while idle on a test PC; uses the WebView2 runtime that ships with Windows 11.

## Build from source

Requirements: Windows 11, [Node.js](https://nodejs.org/) 20+, [Rust](https://rustup.rs/) (stable, MSVC), and the [Tauri prerequisites](https://tauri.app/start/prerequisites/).

```sh
npm install
npm run tauri dev     # run with hot reload
npm run tauri build   # installer in src-tauri/target/release/bundle/nsis/
```

## Project layout

| Path | What's there |
| --- | --- |
| `src/island/` | The notch and panel (Svelte 5): widgets, live activities, dock |
| `src/settings/`, `src/onboarding/`, `src/ruler/` | The other windows |
| `src/lib/tokens.ts` | Design tokens and themes, the single source of the look |
| `src-tauri/src/` | Rust backend: window, media, battery, Screen Time, system stats |
| `docs/` | The landing page, deployed on Vercel (islet-notch.vercel.app) |

Built with [Tauri 2](https://tauri.app/) and [Svelte 5](https://svelte.dev/).
