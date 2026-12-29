# Unified RGB Control

A Windows desktop app that aims to control PC RGB lighting and the Ocypus cooler
LCD from one place. Built with Tauri 2, React, TypeScript and Rust.

**Status: early prototype.** The app finds the supported devices, sets their
color and brightness, and switches between profiles. A profile can include a picture
for the Ocypus display, and lighting effects for all devices or each one. See [DEVELOPMENT_PLAN.md](DEVELOPMENT_PLAN.md) for the
research, risks and milestones, and [PROJECT_SPEC.md](PROJECT_SPEC.md) for the goals.

## Requirements

- Windows 10 or 11 with the WebView2 runtime (included in Windows 11)
- Node.js 22.22 or newer
- Rust stable, MSVC toolchain ([rustup.rs](https://rustup.rs))
- Visual Studio or Build Tools with **Desktop development with C++**
- Optional: [OpenRGB](https://openrgb.org/releases.html) 1.0 or newer with its SDK server
  started, for devices this app cannot control itself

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

Closing the window keeps the app in the tray. A click on the tray icon opens a quick
panel with the themes; quit from there or from the icon's menu. The
installed app can start with Windows, hidden in the tray (Settings). Turn on "Apply the
last profile when the app starts" on the Profiles page to get your colors back.

## Languages

The app speaks English, Ukrainian and Russian. The English text is the name of a text:
`t('Try again')`. Its translations are in `src/i18n/uk.ts` and `src/i18n/ru.ts`, and
TypeScript complains about a text that is missing there. Rust always answers in English,
so that the log stays readable; its messages are translated by `errorText` when they are
shown. A new message of Rust belongs into `errors` of both files.

## Releases

The installed app looks at the releases of this repository when it starts and every six
hours, and installs a new one after a click on **Update now**.

1. Add the new version to the top of `src/changelog.json` in all languages and commit it.
2. `node scripts/release.mjs 0.3.0` sets the version, commits and tags.
3. Push the branch and the tag. GitHub Actions builds, signs and publishes the installer.

The updater only accepts installers signed with the key whose public half is in
`tauri.conf.json`. The private key is the repository secret `TAURI_SIGNING_PRIVATE_KEY`.
Without it, installed apps can never be updated again, so keep a copy in a safe place and
never commit it. The installer has no paid certificate, so Windows warns about an unknown
publisher.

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
| `src-tauri/src/rgb` | MSI board, graphics card, memory, keyboard, and the OpenRGB client |
| `src-tauri/src/ocypus` | Ocypus display driver |
| `src-tauri/src/mouse` | Lighting, DPI and buttons of the Logitech mouse |
| `src-tauri/src/profiles` | Profile storage |
| `src-tauri/src/desktop` | Wallpaper, lock screen and colors of Windows |
| `src-tauri/src/wallpapers` | Saved wallpapers, Steam Workshop and Wallhaven search |
| `src-tauri/src/fans` | Fan curves, and the Windows service that passes them on to MSI Center |
| `src-tauri/src/overlay.rs`, `src-tauri/src/system.rs` | Text on the display, system readings |

## Known limitations

- Of graphics cards, only the Gigabyte RTX 5070 Ti Eagle OC ICE is supported without
  OpenRGB. OpenRGB is optional: if its SDK server runs, its other devices are listed too.
- Of MSI boards, only the PRO B850M-A WIFI PZ is supported. Its headers cannot tell how
  many LEDs are connected, so enter that on the Devices page. The first time, the app
  takes the counts that are set in OpenRGB. Effects on the headers are drawn by this app
  and end with it.
- Fans can be controlled on the motherboard MSI PRO B850M-A WIFI PZ. This goes through
  MSI Center, which has to be installed, and a small Windows service of this app
  (`UnifiedRgbFanHelper`), because MSI Center only listens to administrators. Allow it
  once on the Fans page, and remove it there before uninstalling the app. The
  temperature of the processor and the fan speeds come the same way, some seconds late.
- Memory lighting goes through MSI Center, which has to be installed. Allow it once on
  the dashboard.
- The NuPhy Air75 V3 changes its light only on the USB cable in wired mode. It keeps the
  color afterwards, also on the wireless dongle.
- Of Logitech mice, only the PRO 2 LIGHTSPEED on its receiver is supported, not
  on its cable. DPI and buttons are not stored in the mouse, so without this app it uses its own settings after
  it was switched off and on. If the app is killed instead of quit, buttons with a
  keyboard, media or DPI action do nothing until then. Windows does not pass keyboard
  actions on to programs that run as administrator. Quit G HUB, it changes the same
  settings.
- The display can be used by one program at a time: quit Ocypus Display, including
  its tray icon, before applying a profile with a picture.
- The picture is shown only while this app runs. GIF and WebP can be animated
  (up to 900 frames and 64 MB). WebM videos are converted to an animated WebP when they
  are added: the first minute, without sound, at 15 to 30 frames per second.
- The LCD Display page can search for GIFs and pictures. The GIFs are the animated
  previews of the Steam Workshop, mostly 128 to 256 pixels wide, so they look soft on
  the display. The pictures come from wallhaven.cc. Both sites are only contacted while
  the search is open.
- Text and live readings can be placed over the picture on the LCD Display page: CPU
  load, RAM usage, load, temperature and memory usage of an NVIDIA card, and usage and
  temperature of the disk Windows is on. The temperatures of the CPU, the RAM and the
  motherboard are missing because Windows does not give them without a kernel driver.

- The window takes the accent color and the transparency setting of Windows. How
  translucent it is can be changed on the Settings page. Windows
  only blurs what is behind the window while it is in use. The app is always dark.
- A profile can also change the look of Windows: the desktop picture, a Wallpaper
  Engine wallpaper that moves over it, the lock screen picture, the accent color, dark or light mode, and
  transparency. Windows offers no official way to set the last three, so they are
  written where its Settings app keeps them.
- The Wallpapers page keeps a copy of every picture you choose, so the originals can
  be deleted. It also searches the Steam Workshop and wallhaven.cc; these sites are
  only contacted when you open their tab, and only results without adult content are
  requested. Workshop wallpapers need Wallpaper Engine and a subscription in Steam.
- For the taskbar replacement [Smooth](https://github.com/fursonek/smooth), a profile
  can set theme, accent color and transparency. Smooth reads its settings only when it
  starts, so it is restarted when they differ.

Profiles are stored in `%APPDATA%\io.github.unified-rgb-control`. Settings has Export and
Import for everything the app stores, for example to move to a new Windows. OpenRGB, MSI
Center, Wallpaper Engine and Smooth and their own settings are not included, except for
the LED counts of headers.
