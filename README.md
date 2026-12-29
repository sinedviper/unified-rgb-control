# Unified RGB Control

English | [Українська](README.uk.md) | [Русский](README.ru.md)

One Windows app for the whole look of a PC: RGB lighting, the LCD of an Ocypus cooler,
wallpapers, Windows colors and fans. Everything is saved in **themes**, and one click
switches all of it.

**[Download the newest version](https://github.com/sinedviper/unified-rgb-control/releases/latest)**
for Windows 10 or 11, in English, Ukrainian and Russian.

![The Home page with the active theme, all themes and the state of the PC](docs/screenshots/home.png)

*The screenshots show example themes and readings.*

> **The list of supported devices is short.** The app was made for one PC and supports
> [exactly these models](#supported-devices). Other devices only work through OpenRGB.

## Contents

- [What the app does](#what-the-app-does)
- [Supported devices](#supported-devices)
- [Installation](#installation)
- [Good to know](#good-to-know)
- [Your data and the internet](#your-data-and-the-internet)
- [Development](#development)

## What the app does

### Home

Shows the active theme with its display picture and the light of every device, switches
between themes, and shows the state of the PC: temperature and load of the processor and
graphics card, memory, disks, and the speed of the fans and the pump.

### Themes

A theme holds the lights, the display picture, the look of Windows and a fan profile.
Each part is optional: what a theme does not set stays as it is. The last theme is
applied by itself when the app starts, which can be turned off.

![The Themes page with four themes](docs/screenshots/themes.png)

#### Lighting

Set a color, a brightness or an effect for all devices, for one device, or for a part of
it such as one fan header or the side lights of the keyboard. The app only offers effects
that the device can really show. Changes are visible at once and are kept when you save
them to the theme. Your favorite colors stay in a palette.

![The effects of the keyboard on the Lighting tab](docs/screenshots/lighting.png)

#### Display

An editor for the 640 × 480 display of the cooler:

- PNG, JPEG, BMP and WebP pictures, animated GIF and WebP, and MP4, MOV,
  MKV and WebM videos of up to a minute
- A search for GIFs, videos and pictures
- The visible part of the picture can be chosen
- Up to 20 layers with your own text or live readings, such as temperatures, load, and
  the speed of the fans and the pump

![The editor for the display of the cooler](docs/screenshots/display.png)

#### Windows

- **Desktop picture**, set in Windows itself
- **Moving wallpaper** from Wallpaper Engine over that picture, with its own volume. The
  picture is seen whenever Wallpaper Engine does not run
- **Lock screen**, as a picture. One can be taken from a moving wallpaper
- Dark or light mode, accent color and transparency
- Theme, accent color and transparency of the taskbar replacement
  [Smooth](https://github.com/fursonek/smooth), if it is installed

![The Windows tab with desktop picture, moving wallpaper and lock screen](docs/screenshots/windows.png)

### Wallpapers

Keeps a copy of every picture you add, so the originals can be deleted. It lists the
wallpapers of Wallpaper Engine, and finds new ones in the Steam Workshop and on
wallhaven.cc. Without Wallpaper Engine on the PC, everything about it is hidden.

![The Wallpapers page](docs/screenshots/wallpapers.png)

### Fans

Ready profiles (Silent, Balanced, Performance), the curves set in MSI Center or Gigabyte
Control Center, and your own profiles. Each fan runs at a fixed speed or follows the temperature of the processor. The
processor fan and the pump have a lowest speed and always reach 100% by 95 °C.

![The Fans page with the curve of the processor fan](docs/screenshots/fans.png)

### Devices

Shows what was found and what needs your attention. Here you enter how many LEDs are
connected to the board, allow the control of memory lighting, and restart a cooler display
that stays black.

![The Devices page](docs/screenshots/devices.png)

### Mouse

Up to five DPI levels, and a new job for each side button: another mouse button, DPI, media
keys, a keyboard shortcut, or nothing. Buttons that are replaced by a cap can be marked.

![DPI levels and buttons of the mouse](docs/screenshots/mouse.png)

### Settings

Start with Windows, language, transparency of the window, updates, and a backup of
everything in one file.

![The Settings page](docs/screenshots/settings.png)

### Tray

Closing the window keeps the app in the tray. A click on its icon opens a small panel to
switch the theme and see the temperatures. Quit the app there or from the icon's menu.

![The panel of the tray](docs/screenshots/panel.png)

## Supported devices

| Device | Model | What works | Needs |
| --- | --- | --- | --- |
| Cooler display | Ocypus Sigma L24 Pro LCD | Pictures, animations, text and readings | |
| Motherboard | MSI PRO B850M-A WIFI PZ | Light of the three JARGB headers | |
| Motherboard | Gigabyte B550M AORUS ELITE AX | Its five light headers | |
| Fans and pump | on the MSI board | Speed, curves, CPU temperature | MSI Center |
| Fans | on the Gigabyte board | Speed, curves, CPU temperature | Gigabyte Control Center |
| Memory | Modules that MSI Center can light, tried with G.Skill | Color, effects | MSI Center |
| Memory | Corsair Vengeance RGB Pro | Color, effects | iCUE, with its SDK turned on |
| Graphics card | Gigabyte RTX 5070 Ti Eagle OC ICE | Color, effects | |
| Keyboard | NuPhy Air75 V3 | Keys and side lights | USB cable, wired mode |
| Keyboard | Logitech G Pro (wired) | Color, 20 effects | |
| Mouse | Logitech PRO 2 LIGHTSPEED | Color, DPI, buttons | Its receiver |
| Mouse | Logitech G903 | Color, effects, battery | Its receiver |
| Others | [Supported by OpenRGB](https://openrgb.org/devices.html) | What OpenRGB offers | OpenRGB 1.0 or newer with its SDK server started |

Optional: Wallpaper Engine for moving wallpapers, Smooth for the look of the taskbar.

## Installation

1. Download `unified-rgb-control-…-setup.exe` from the
   [newest release](https://github.com/sinedviper/unified-rgb-control/releases/latest)
   and run it. Windows warns about an unknown publisher, because the installer has no paid
   certificate.
2. Quit other programs that control the same devices: Ocypus Display including its tray
   icon, and Logitech G HUB. Keep MSI Center or Gigabyte Control
   Center installed for memory and fans.
3. Open **Devices** and check what was found. Enter the number of LEDs for each header of
   the board.
4. For memory lighting and fans, allow the access once. Windows asks for administrator
   rights.
5. Set your lights under **Themes** and save them as a theme.

The app looks for new versions by itself and installs them after a click on **Update now**.
The settings can let it download them in the background. Before uninstalling it, remove the fan service on the Fans page.

## Good to know

- **Display:** only one program can use it at a time, and Ocypus Display closes this app to
  get it. The picture is shown while this app runs. When you quit, the display shows its
  logo. It goes dark when the PC sleeps or shuts down. If it stays black, use **Restart
  the display** on the Devices page.
- **Animations** can have up to 900 frames and 64 MB. Videos are shown without sound at 15
  to 30 frames per second. GIFs from the search are small previews, so they look soft.
- **Corsair memory:** iCUE shows its own colors again when this app quits. Keep the app in
  the tray, or set the same color in iCUE.
- **Motherboard:** effects are drawn by this app and end with it.
- **Fans:** a small Windows service (`UnifiedRgbFanHelper`) passes the settings on to MSI
  Center or Gigabyte Control Center, which only listen to administrators. The temperature of the processor and the
  fan speeds come the same way, some seconds late.
- **Keyboard:** the light can only be changed on the USB cable. The keyboard keeps it
  afterwards, also on its wireless dongle. Bluetooth and the dongle offer no control.
- **Mouse:** DPI and buttons are not stored in the mouse. Without this app it uses its own
  settings after it was switched off and on. If the app is killed instead of quit, buttons
  with a keyboard, media or DPI action do nothing until then. Keyboard actions do not reach
  programs that run as administrator.
- **Lock screen:** Windows only allows a picture there.
- **Windows colors:** there is no official way to set accent color, mode and transparency,
  so the app writes them where the Settings app of Windows keeps them.
- **Window:** always dark. Windows only blurs what is behind it while it is in use.

## Your data and the internet

Themes and pictures stay on your PC, in `%APPDATA%\io.github.unified-rgb-control`. There is
no account and no usage statistics. The app contacts:

- **GitHub** when it starts and every six hours, to look for updates
- **Steam Workshop** and **wallhaven.cc** only while you use their search. Only results
  without adult content are requested

**Settings → Export** puts themes, pictures, wallpapers, colors and settings into one file,
for example to move to a new Windows. The settings of OpenRGB, MSI Center, Wallpaper Engine
and Smooth are not part of it.

## Development

Built with Tauri 2, React, TypeScript and Rust. [DEVELOPMENT_PLAN.md](DEVELOPMENT_PLAN.md)
has the research, risks and protocols, [PROJECT_SPEC.md](PROJECT_SPEC.md) the goals.

You need:

- Node.js 22.22 or newer
- Rust stable, MSVC toolchain ([rustup.rs](https://rustup.rs))
- Visual Studio or Build Tools with **Desktop development with C++**
- The WebView2 runtime, included in Windows 11

Do not install the PawnIO driver before reading risk R2 in the development plan.

### Run and build

```powershell
npm install
npm run tauri dev      # desktop app with hot reload
npm run tauri build    # installer in src-tauri/target/release/bundle/nsis
```

If `cargo` is not found, reopen the terminal or IDE after installing Rust.
`npm run dev` alone serves the UI in a browser, where it shows a "backend is not
running" error by design.

### Checks

```powershell
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

### Layout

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
| `src-tauri/src/fans` | Fan curves, and the Windows service that passes them on to the program of the board |
| `src-tauri/src/overlay.rs`, `src-tauri/src/system.rs` | Text on the display, system readings |

### Languages

The app speaks English, Ukrainian and Russian. The English text is the name of a text:
`t('Try again')`. Its translations are in `src/i18n/uk.ts` and `src/i18n/ru.ts`, and
TypeScript complains about a text that is missing there. Rust always answers in English,
so that the log stays readable; its messages are translated by `errorText` when they are
shown. A new message of Rust belongs into `errors` of both files.

### Releases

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
