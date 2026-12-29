# Development plan

Research date: 2026-12-27. OpenRGB facts were read from the source of tag
`release_1.1` (commit `8e16de27`). Hardware identities were read from this PC
with read-only Windows queries and from the running OpenRGB 1.1 server.

## 1. Feasibility

| Component | Identity on this PC | Route | Verdict |
| --- | --- | --- | --- |
| MSI PRO B850M-A WIFI PZ | MS-7E78, HID `0DB0:0076` | Own adapter (`src-tauri/src/rgb/msi_board.rs`) | 761-byte Mystic Light controller, see M4e |
| Gigabyte RTX 5070 Ti EAGLE ICE | PCI `10DE:2C05`, subsystem `1458:4182` | Own adapter (`src-tauri/src/rgb/gigabyte_gpu.rs`) | RGB Fusion 2 Blackwell, I2C `0x75`, see M4e |
| G.Skill Trident Z5 RGB | `F5-6000J3636F16G`, 2 modules | MSI Center service | Working, confirmed by the user |
| Ocypus L24 Pro fans and pump | No identity of their own | Motherboard JARGB 1 and JARGB 3 (reported by the user) | **Confirmed working**, lit completely |
| Logitech PRO 2 LIGHTSPEED mouse | USB `046D:C543` | Own HID++ client (`src-tauri/src/mouse`) | Lighting, DPI and buttons, see M4d and M4e; not in the original spec |
| Ocypus L24 Pro LCD | USB serial `33C3:7789`, currently COM3 | Own adapter (`src-tauri/src/ocypus`) | Protocol known and implemented; pictures and animations confirmed on the display by the user |

### Motherboard and ARGB

- Support was added in [MR 3559](https://gitlab.com/CalcProgrammer1/OpenRGB/-/merge_requests/3559)
  and is included in 1.1. Zones: JAF, JARGB 1, JARGB 2, JARGB 3.
- The only mode offered is `Direct`. There are no hardware effects, so Breathing,
  Rainbow and the rest must be rendered by this app and streamed.
- The running server reports every JARGB header as a linear zone of up to 240
  individually coloured LEDs. (An earlier version of this plan concluded from the
  source that each header takes one colour. That was wrong.)
- Only configured LEDs are written. The sizes are currently 1, 2 and 3 for JARGB
  1, 2 and 3; they must match the real LED counts before per-LED effects make sense.

### GPU

- Reported modes: Static, Direct, Pulse, Flash, Double Flash and Color Cycle. One
  LED zone ("Side"), brightness 1-10.
- An earlier report of `Direct` misbehaving on the non-ICE Eagle OC is closed
  ([#4820](https://gitlab.com/CalcProgrammer1/OpenRGB/-/issues/4820)); re-test it.

### Keyboard

NuPhy Air75 V3 (`src-tauri/src/rgb/nuphy.rs`), over the USB cable (`19F5:1028`).

- Commands come from [nuphyctl](https://github.com/fldc/nuphyctl) and NuPhy's web app.
  Used: session handshake `0xEE`, `GetBase` `0xA0`, `GetLightState` `0xD5`,
  `SetLightState` `0xD6`. Never keymap, reset or firmware commands.
- The header's last byte selects a set of settings. Set 1 is the one that is lit in
  Windows mode, which `GetBase` reports as 1. Set 0 for Mac mode is an inference.
- Confirmed on the hardware: the color changes, and stays on the dongle without cable.
- The dongle (`19F5:2620`) answers the handshake but refuses all reads tried, and
  NuPhy's web app lists it apart from keyboards. No writes were tried through it.
- Writing all settings stores the brightness but shows the full color. The brightness
  has to be written once more on its own (offset 1), about 100 ms later. Set 2 is what is shown now.
- The session key is shared by all programs, so it is renewed before every operation.
- The side lights are a zone of their own (offset 9, no direction byte). Reads ignore
  the offset, so both lights are always read together.

- Battery: no command for the charge is known. NuPhy's web app shows it only for the
  WH80, not for this keyboard. The app only tells that the cable is connected.
  The WH80 has other commands (`GetFunc` 5), which must not be sent to this keyboard.
  Its receivers report the charge by themselves (`FA FB 07 .. status percent`). The Air75
  dongle sent nothing in 90 s with the keyboard on its cable, nor in 200 s in which the
  cable was plugged in and out. The HID descriptors of both have no battery.
  Over Bluetooth, Windows reads the standard battery service.
- Battery of the Logitech mouse: HID++ feature `0x1004`, function 1 (read only). Read on
  the hardware: 32%, not charging. On the cable: 43%, charging, external power.
- On its cable the mouse is another USB device (`046D:C09A`, channel `FF43:0302`, address
  `FF`) and does not answer through the receiver. The app looks for the cable every 5 s in
  the device list of Windows and then goes on there with the same features.

### RAM

**Chosen: through the MSI Center service** (`src-tauri/src/rgb/msi_memory.rs`).

- MSI's public Mystic Light SDK 1.0.0.08 lists only the motherboard on this PC, not
  the memory, and needs administrator rights.
- MSI Center itself stores all lighting in `SettingData` under
  `HKLM\SOFTWARE\WOW6432Node\MSI\MSI Center\Component\Mystic Light\LED`. Its service
  `LEDKeeper2.exe` reacts when that value changes, but only if `ML_UI_Apply` is
  `True`. It then applies the entries whose numbers `SyncStatus` lists before the
  `|` and sets `ML_UI_Apply` to `False`. Read from the service's code and
  confirmed here: it answered after 94 ms and its log names only the memory.
- The adapter selects only the memory, waits for that answer, and puts the previous
  settings back if there is none.
- Entry: `T01,DRAM MSI,G Skill Intl,T,<style>,<r>,<g>,<b>,F,0,0`; style 6 is Steady.
- Undocumented, so an MSI update can change it. The adapter refuses any other format.
- Both modules share one color. MSI Center has to stay installed.
- Writing needs a one-time permission: the user's account may set values in this one
  key. It can be removed on the dashboard.
- Open: first color change from this app on the real modules.

The alternative, not used, is OpenRGB:


- OpenRGB detects ENE memory by probing the bus, not by part number, so support
  can only be confirmed by running it. A Trident Z5 RGB kit is reported working
  on another MSI AM5 board
  ([#5748](https://gitlab.com/CalcProgrammer1/OpenRGB/-/issues/5748)).
- Requires the PawnIO driver and OpenRGB running as administrator.

### Ocypus LCD

- The device reports itself as `MONITOR` and uses Windows' standard `usbser`
  driver. It is a serial port, not HID or WinUSB as the spec assumed.
- Model "TXW818-NV3052C-3.5inch-hor", 640x480, firmware 4.6, according to the vendor
  software's saved settings on this PC.
- The protocol was read from the scripts of the installed Ocypus Display 1.0.76.
  No vendor code is copied into this repository.
  - Command: `55 AA`, u16 total length, key, payload, u16 sum of all bytes before it.
  - `06` returns model, size and firmware as JSON. `11` starts streaming and is
    repeated every 1.5 s. `FF D9 FF D9` ends a stream.
  - Picture: u32 length, JPEG (at most 80 KB, 4:2:0), u16 sum of all bytes before it.
- **Never implement** `0C` firmware update, `20` region and `23` serial
  number.
- `01` restarts the display. It was sent alone once and ignored; right after a stream it
  works: the display leaves USB two seconds later and comes back. The vendor software
  does this whenever it quits. It brought back a display that answered and took frames
  but stayed black, so the Devices page has a button for it, and quitting does it too.
- `14` with `00 00` is standby, which turns the screen off until the next stream. Used
  before sleep and shutdown. It has to come some time after `FF D9 FF D9`. `03` sets the
  brightness, sent after each connection.
- Do not run Ocypus Display next to this app: it kills the program that holds the port.
- The driver asks for the model first and refuses anything it does not know.
- Only one program can hold the port. The COM number can change, so the device is
  found by VID/PID.

## 2. OpenRGB SDK

- TCP, `127.0.0.1:6742`, little-endian binary packets with a 16-byte `ORGB` header.
  OpenRGB must be installed and its SDK server running.
- OpenRGB 1.0 and 1.1 use **protocol 6**. Differences that break older clients:
  - devices are addressed by unique 32-bit ID instead of list index;
  - the server acknowledges packets with a status code;
  - `mode_value` and `led_value` are gone from the data blocks.
- The server acknowledges a mode change with OK even when it ignores it, so the
  adapter reads the device back after changing the mode.
- `rgb/openrgb` contains a small client that supports protocol 6 only and rejects
  older servers with a clear message.
- OpenRGB is GPL-2.0-or-later. The app talks to it over a socket; do not copy its
  source into this repository.

## 3. Technical risks

| # | Risk | Handling |
| --- | --- | --- |
| R1 | **Closed: the board responds on this PC.** The concern was that it may be detected but not light up, as reported and still open for the close sibling PRO B850M-A WIFI on Linux ([#5693](https://gitlab.com/CalcProgrammer1/OpenRGB/-/issues/5693)) and the X870E Carbon on Windows ([#5748](https://gitlab.com/CalcProgrammer1/OpenRGB/-/issues/5748)). | Tested in OpenRGB's GUI on 2026-12-27. |
| R2 | **DDR5 SPD corruption.** An open thread ([#4934](https://gitlab.com/CalcProgrammer1/OpenRGB/-/issues/4934)) collects reports of memory vanishing after a rescan or sleep, failed warm reboots and, at worst, a PC that will not boot. The reporter's kit had no problem on an MSI B850 board. ENE detection does write to the SMBus. | Leave RAM out until the rest works. Then follow the RAM procedure below. |
| R3 | Rescanning is a trigger named in R2. | "Refresh" in this app re-reads the server's list. It must not send `REQUEST_RESCAN_DEVICES` without an explicit warning. |
| R4 | MSI Center, `Mystic_Light_Service` and `LightKeeperService` are running here and may fight over the same controller. | Detect and warn. Never stop services without the user's consent. |
| R4a | Colors sent through OpenRGB can stay invisible after MSI Center has changed the board: OpenRGB prepares the board only at its start or when a zone is resized. Likely cause of fans not changing once: they change again since the fix. The board does not answer reads of its setup, so the cause itself is unproven. | Before a change, the adapter changes the LED count of one zone and changes it back, which makes OpenRGB send the setup again. |
| R5 | Software effects stop when the app closes, and `Direct` streaming adds bus traffic. | Run in the tray, limit the frame rate, measure per device. |
| R6 | `SaveMode` writes to device memory. | Do not use it until there is a clear need. |
| R7 | The LCD protocol comes from reading the vendor's software, not from documentation, and Ocypus Display holds the port while it runs. | Send only the three harmless commands listed in section 1, and only when a profile with a picture is active. |
| R8 | OpenRGB needs admin rights for RAM only. | Keep this app unprivileged; OpenRGB can run as its own service. |

### RAM procedure (only with the user's explicit go-ahead)

1. Check whether the BIOS offers SPD write protection and turn it on. Save the SPD
   contents of both modules with a read-only tool.
2. Before PawnIO is installed, turn these detectors off in OpenRGB, under Supported
   Devices: Corsair Vengeance RGB DRAM, HyperX DRAM, Kingston Fury DDR4 and DDR5
   DRAM, Patriot Viper, Patriot Viper Steel, T-Force Xtreem DDR4 DRAM. OpenRGB
   accesses the SPD hub if any one of them is on
   (`DetectionManager::IsAnyDimmDetectorEnabled`). Also turn off Corsair DRAM and
   Gigabyte RGB Fusion 2 DRAM, which probe other bus addresses. Keep ENE SMBus DRAM.
3. Stop MSI Center's lighting services, which could use the bus at the same time.
4. Install PawnIO, shut down fully and start again. OpenRGB detects once at start; do not
   use its rescan. Confirm that the SPD is still readable.
5. Test a warm reboot, then sleep and wake, checking the SPD each time. Stop at
   the first anomaly.

## 4. Architecture

```
React pages → features → Zustand store → services/backend.ts
                                              │ Tauri IPC
commands/ → devices/AdapterRegistry → DeviceAdapter
                                        ├─ rgb/gigabyte_gpu → NVIDIA driver → I2C
                                        ├─ rgb/openrgb   → OpenRGB SDK server, optional
                                        ├─ rgb/msi_board → USB → fans and pump
                                        └─ ocypus        → serial port → LCD
```

- `services/backend.ts` is the only frontend file that calls Rust.
- `DeviceAdapter` is the only interface the rest of the backend knows.
- Adapters report capabilities (modes, zones, ranges) and the UI renders controls
  from those, so unsupported effects never appear.
- `profiles` stores profiles in `profiles.json` and pictures as PNG in the app data
  folder. Devices are stored by name, because OpenRGB IDs change on restart.
- `background` gives the window the accent color and the transparency of Windows: it
  checks the registry every second and tells the page (`useWindowLook`). All colors in
  `index.css` come from that accent. By default the page covers 60% of the blurred
  background, so that gray text stays readable over a white window.
- `desktop` changes the look of Windows: `IDesktopWallpaper`, `LockScreen`, the
  registry for accent color, mode and transparency, the command line of Wallpaper
  Engine, and the settings file of Smooth 0.6.0.
  A profile has a picture and a moving wallpaper. The picture is set first, so that it
  is there whenever Wallpaper Engine is not. Old profiles had one of the two.
- `mouse` talks HID++ to the Logitech receiver on its own thread, next to OpenRGB.
- `overlay` draws layers on display frames, `system` reads load and temperature.
- `rgb/msi_board` sends colors on its own thread. `rgb/animation` draws its effects.
- Folders are created when they get code, not in advance.

## 5. Milestones

### M0: Foundation (done)

Tauri 2, React and Rust project, dark shell, navigation, empty dashboard.

### M1: OpenRGB connection (done)

- Protocol 6 client, device list, connection states and errors in the UI. The list
  is re-read every 3 seconds, which also handles reconnection.
- Verified: unit tests for truncated and oversized packets; the app shows the same
  devices, zones and modes as an independent probe of the server.
- Open: a warning about conflicting software (R4), and a check with the real
  OpenRGB being closed and reopened (so far only covered by unit tests).

### M2: Colour control (the spec's "first result", mostly done)

- Done: static colour, off and brightness for one zone, one device or everything.
  Devices whose fixed-colour mode has no brightness setting are dimmed by sending a
  darker colour; the chosen colour is remembered only while the app runs.
- Verified: colours set in the app on the GPU and motherboard were read back from
  the server, including different colours and brightness on JARGB 1 and JARGB 3.
  The user confirmed that colours change. Needs the user's eyes: dimming and
  "Turn off".
- Open: LED count per header, opt-out per device.
- RAM is controlled through the MSI Center service (section 1). Profiles include it.

### M3: Effects (done, looks to be confirmed by the user)

- Each device offers the effects it has. "All devices" offers only those that every
  device has. On this PC that is breathing: the memory has no color cycle, the mouse
  nothing but breathing and color cycle.
- GPU and mouse: their own effects. The mouse stores every change, so it must never get
  streamed frames. Keyboard: NuPhy's own effects, speed 0-4. "Rainbow" is NuPhy's wave
  band; the side lights cycle colors instead. Memory: MSI Center styles, no speed.
- MSI board: only `Direct`, so this app streams frames, which are not stored. OpenRGB
  needed about 365 ms per frame (four reports of about 90 ms). This app now sends only
  headers in use, about 3 frames per second, hence slow effects. MSI Center has effects for the board,
  but how it selects them is undocumented, so they are not used.
- Verified on this PC: every device accepted every effect it offers and got its color
  back. How the effects look has not been confirmed.
- After several effects in a row, the MSI Center service needed 6.3 s instead of 0.1 s
  for each memory change, also for fixed colors. Cause unknown; the app waits up to 12 s.

### M4: Profiles (done)

- Done: four starting themes, save current lighting, rename, delete, picture for the
  display, optional apply on start. A damaged file is set aside, not lost.
- Verified on the hardware: saving the lighting, applying a theme and going back
  restored every device and zone exactly.
- Profiles store effects too.

### M4b: Wallpapers (done)

- Library: `pictures/wallpaper-<hash>` in the app data folder. Files stay until the
  user deletes them, which also takes them out of all profiles. The file that Windows
  shows is deleted once it shows another one. Wallpaper Engine wallpapers can be taken
  off the list; their files are left to Steam.
- Static pictures: the documented Wallhaven API, `purity=100` only. It has three
  categories, so the topics are searches for its tags.
- Steam Workshop: `IPublishedFileService/QueryFiles` answers 403 without a key. So the
  result numbers are read from the public search page and the details come from
  `GetPublishedFileDetails`, which needs no key. If Valve changes the page, the search
  reports an error; the way out is a Steam Web API key of the user.
- Subscribing is left to Steam (`steam://url/CommunityFilePage/<id>`), because there is
  no public API for it. Not yet tried: subscribing from the app until it is installed.

### M4c: Backup (done)

- One ZIP file: `backup.json` (palette, autostart, LED counts), `profiles.json` and the
  pictures. Import checks everything first, then saves the current state as
  `before-import.zip` in the app data folder, so it can be undone.
- LED counts of the MSI board are replaced. In OpenRGB they are only set for headers that
  have none; it saves them itself (`ProcessRequest_RGBController_ResizeZone`).
- Verified with a copy of the user's data in a separate test app. The file dialogs and
  restoring LED counts on the real board have not been tried.

### M4d: Mouse (done)

- OpenRGB switches the mouse to host mode for the lighting. In this mode it ignores the
  DPI and buttons of its onboard profile, so they are sent by this app: DPI with feature
  `0x2202` (as in Solaar), buttons with `0x8110` (as in `cvuchener/hidpp`).
- The mouse can map a button to another mouse button or hide it. For keyboard, media and
  DPI actions the button is hidden and its events are read by the app.
- Both are forgotten when the mouse is switched off, so they are sent again when it
  reports back, and checked every minute.
- The onboard memory is only read, never written. Its profile format 7 is not covered by
  libratbag or Solaar.
- Left, right and middle button cannot be changed.
- Verified on this PC: the mouse accepts DPI and button map and reads them back. A
  sleeping mouse gets the answer "resource error" from the receiver.
- The user confirmed that DPI and buttons work. Still open: which physical button has
  which number, so the page only shows numbers.

### M4e: Replacing OpenRGB (done)

OpenRGB is optional now and only used for devices this app does not know. Protocol facts
come from its source code; no code was copied, because it is GPL.

- Mouse: feature `0x8071`. Read from the real mouse: one zone with off, static,
  breathing and color cycle. The app takes control, sends the effect, and like OpenRGB
  switches the lights off after the time set in the mouse (5 minutes) without use.
- A sleeping mouse stays in the device list. It gets its color when it wakes up
  (`0x1D4B`) or is used again (event 1 of `0x8071`). After waking up the color is sent
  twice, because OpenRGB also sends the last one it knows.
- The mouse stores each effect it is sent, as with OpenRGB and G HUB, so nothing is
  streamed to it.
- On its USB cable the mouse has another address. Only reading was tested there so far.
- MSI board: a setup report `0x50` with a row for each light, whose last byte is the LED
  count, then a report `0x51` with the colors for each header. Measured: 38 ms for the
  setup, 92 ms per header. Only headers that changed are sent. The controller stores
  nothing. Many boards share its USB ID, so the name of the board is checked first.
- The setup is sent again before a change, because of R4a, and after the PC slept.
- LED counts are stored in `profiles.json`. The first time they are read from OpenRGB.
- The OpenRGB adapter hides the mouse and this board. For other MSI boards it no longer
  offers effects drawn by this app.
- Graphics card: the I2C functions of the NVIDIA driver, port 1, address `0x75`, 64
  bytes per command. No administrator rights needed. The PCI and subsystem numbers have
  to match, and the controller has to answer `01 01 01` to `0x10`, as in OpenRGB's
  detection. Colors and effects use `0x12`. `0x13`, which stores them, is left out, so
  the card shows its stored color again after it lost power.
- The controller takes at most nine changes per second, so changes are spaced.

### Second PC (tested there over SSH)

- Gigabyte B550M AORUS ELITE AX (`rgb/gigabyte_board.rs`): ITE controller `048D:5702`, 64-byte
  feature reports, as in OpenRGB. Effects run in the controller. Commands that store something
  (`33`, `34`, `47`, `5E`) are never sent. Only used if Windows reports exactly this board.
- Logitech G Pro keyboard (`rgb/logitech_keyboard.rs`): `046D:C339`, HID++ features `8070` (own
  effects) and `8080` (colors of keys, 40 ms for a picture). After its light button it
  accepts effects without showing them, unless software control (`8070` function 8) is on
  while they are sent. They stay when the control is given back. Nothing is stored.
- Logitech G903 (receiver `046D:C53A`, cable `C086`/`C091`): lighting and battery only, in
  `mouse/hidpp.rs`. This one has `8070` with two lights, other versions `8071`. The battery is
  `1001` (voltage, so the percentage is an estimate). DPI, buttons and host mode are left
  alone. Open: whether its lights go off when it is not used.
- Corsair CMW16GX4M2C3000C15 memory (`rgb/icue_memory.rs`): through the official iCUE SDK, which
  shows four modules as one device with 40 lights. iCUE has to run. It does not answer a
  user who is signed in over SSH. Corsair's license forbids passing the library on, so the app
  downloads it from Corsair and checks its SHA-256. No access to the SMBus (see R2).
- CPU load comes from `GetSystemTimes`, because the performance counters failed there. The
  temperature of the Ryzen comes from Gigabyte Control Center, see Fans.
- iCUE keeps nothing: the colors of the app lie above its own and vanish when the app ends.
  So the active theme is applied at every start.
- Fields of `profiles.json` must never be renamed: an older version could not read the file
  and put it aside as `profiles.damaged.json`, which looked like lost themes.
- RTX 3080 Ti Founders Edition: OpenRGB lists it with NVIDIA Illumination. Not started.
- The USB list also shows `33C3:7789`, the ID of the Ocypus display.
- Gigabyte Control Center, iCUE and G HUB are installed there and may change the same lights.

### M5: Ocypus LCD (picture implemented)

- Verified: unit tests for packets and pictures; a clear message while Ocypus
  Display holds the port.
- Verified on the display: it reports its model and accepts 15 s of pictures without
  errors (`cargo test real_display -- --ignored`). The largest frames (about 70 KB)
  take 26 ms each, so animations can run at up to about 38 frames per second.
- Animated GIF and WebP are implemented.
- WebM videos: the WebView decodes them frame by frame and the frontend joins the frames
  to an animated WebP, so no video library is needed and everything else stays the same.
  Verified in a test copy with VP9 videos of 6 to 38 s and one without a length; takes
  1.4 to 1.6 times as long as the video. How they look on the display is not confirmed.
- The user confirmed that it works on the real display.
- The visible area of a picture can be chosen in the shape of the display.
- Search for GIFs and pictures: GIF sites such as Giphy need an API key, so the GIFs are
  Workshop previews with the type `image/gif`. Downloads are only taken from the picture
  servers of Steam and Wallhaven. Verified with real searches in an isolated test copy;
  not confirmed on the display yet.
- Text and system readings are layers over the picture, stored per profile. Readings
  come from `sysinfo` and NVML. In an isolated test copy, the display accepted frames
  with layers without errors; how they look on it is not confirmed yet.
- Names of the motherboard and the memory come from the SMBIOS tables. Space and
  temperature of the disks come from Windows without administrator rights. The SSD of
  this PC answers the general temperature query with error 1117, so the NVMe health log
  is read first.
- Open: temperatures of the CPU, the memory and the motherboard, which need a kernel
  driver.

- MP4, MOV and MKV videos are taken apart by `mediabunny` and go the same way as WebM.
- Second display (firmware 2.9): it hung with error 121 while it was in use. The restart command
  could not be sent anymore either, so only cutting the power is known to help. The app
  tries one restart, then says so. Since then it waits 33 ms after every picture like the
  vendor software; whether that prevents it is not known.

### Fans on the Gigabyte B550M (through Gigabyte Control Center)

- Its service is reached with .NET Remoting (`ipc://GigabyteEngine/...`), only by
  administrators. The helper runs `fans/gigabyte.ps1`, which loads the libraries that are
  installed with it; nothing of Gigabyte is passed on.
- It writes an empty configuration if a curve has less than 3 points or does not end at
  full speed, so 8 points are always sent and read back. The curves from before are kept in
  `gigabyte-curves.json` next to the helper and can be restored.
- Verified there: temperature and speeds; SYS Fan 1 went from 852 to about 1610 rpm, and the
  curve was restored unchanged. The CPU header is limited to at least 50% because of the
  water cooling.

### Fans (through MSI Center)

- MSI Center's service `CC_Engine_x64.exe` controls the fans. It takes UTF-16 text
  through the pipe `MSI_CC_Engine` and answers `Success`:
  `SetSmartFAN;<header>;<°C>;<%>;` with four points. Read from its log and from the code
  of its client `API_Kernel.dll`; not encrypted, but only administrators may open it.
- Headers of this board: 1 CPU Fan 1, 2 PUMP SYS Fan 1, 4 to 6 SYS Fan 1 to 3. The curves
  follow the CPU temperature.
- Verified on the PC: SYS Fan 1 was set to 70% for 10 s and back, which the user heard.
  The user confirmed that the Fans page works.
- These commands do not change what MSI Center has stored (`CW_Data` in the registry),
  so its curves can always be restored. MSI Center sets them again when it starts, so the
  app sends its own several times after a start and after sleep.
- `fans/helper.rs` is a service running as the system from `Program Files`. It only
  accepts curves that pass `fans/curve.rs`: at least 50% for the pump and 20% for the
  others, and 100% at 95 °C or earlier for the pump and the CPU fan.
- The sensors of MSI Center (`Global\SharedMemory_CC_Engine`, JSON, administrators only)
  are only refreshed between `DC_Launch` and `DC_Close`, which its window sends too. The
  helper sends them while the app or the display shows the values, and leaves out
  `DC_Close` while that window (`DCv2.exe`) is open. Verified: this does not change the
  fan curves. Not tested together with the open window.
- PawnIO was considered and is not needed for this. It would also give the CPU
  temperature, but how BattlEye and others treat it is not documented.

### M6: Integration and polish

- Done: tray, single instance, autostart (current user's `Run` key, `--hidden`). The
  start profile waits up to 3 minutes for devices, each gets its color once.
- The title bar is drawn by the page. `title_bar.rs` puts an empty window over Maximize,
  because Windows shows its snap layouts only over a window that answers `HTMAXBUTTON`.
- The updater quits the app the normal way first (`background::shut_down`), and the
  installer asks a running app to quit with `--quit`: killing the app in the middle of a
  frame can hang the display until its power is cut.
- The tray panel asks the main window to apply a theme, which knows about unsaved lights.
- Giphy is left out: its rules forbid storing the GIFs, which the display needs.
- Places of the mouse buttons come from the drawing in Logitech's quick start guide.
  That buttons 4 and 5 are the left ones follows from their order, not from a test.
- To do: user docs.
- Verify: clean install and uninstall; sleep and wake; no MSI or Ocypus software
  running.

## 6. Checks for every milestone

```powershell
npm run build
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Then run `npm run tauri dev` and go through the affected screens.
