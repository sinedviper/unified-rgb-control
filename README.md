# Unified RGB Control

A Windows desktop app that aims to control PC RGB lighting and the Ocypus cooler
LCD from one place. Built with Tauri 2, React, TypeScript and Rust.

**Status: early prototype.** The app lists the devices OpenRGB finds and sets their
color and brightness. Effects, profiles and the LCD are not implemented yet. See [DEVELOPMENT_PLAN.md](DEVELOPMENT_PLAN.md) for the
research, risks and milestones, and [PROJECT_SPEC.md](PROJECT_SPEC.md) for the goals.

## Requirements

- Windows 10 or 11 with the WebView2 runtime (included in Windows 11)
- Node.js 22.22 or newer
- Rust stable, MSVC toolchain ([rustup.rs](https://rustup.rs))
- Visual Studio or Build Tools with **Desktop development with C++**

- [OpenRGB](https://openrgb.org/releases.html) 1.0 or newer, running with its SDK
  server started

Do not install the PawnIO driver before reading risk R2 in the development plan.

## Run and build

```powershell
npm install
npm run tauri dev      # desktop app with hot reload
npm run tauri build    # installer in src-tauri/target/release/bundle/nsis
```

If `cargo` is not found, reopen the terminal or IDE after installing Rust.
`npm run dev` alone serves the UI in a browser, where it shows a "backend is not
running" error by design.

## Checks

```powershell
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Layout

| Path | Contents |
| --- | --- |
| `src/pages`, `src/features`, `src/components` | UI (`components/ui` is shadcn/ui) |
| `src/stores`, `src/services` | State and the single bridge to Rust |
| `src-tauri/src/commands` | Commands the UI can call |
| `src-tauri/src/devices` | Device model, adapter interface and registry |
| `src-tauri/src/rgb/openrgb`, `src-tauri/src/ocypus` | OpenRGB client, and a placeholder for the LCD |

## Known limitations

- OpenRGB must keep running; the app controls devices through it.
- ARGB headers light only as many LEDs as are configured for them in OpenRGB.
- RAM is not listed, because OpenRGB cannot reach it without PawnIO.
- The LCD protocol is undocumented; the app sends nothing to the display.
