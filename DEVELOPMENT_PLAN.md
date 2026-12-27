# Development plan

Research date: 2026-12-27. OpenRGB facts were read from the source of tag
`release_1.1` (commit `8e16de27`). Hardware identities were read from this PC
with read-only Windows queries and from the running OpenRGB 1.1 server.

## 1. Feasibility

| Component | Identity on this PC | Route | Verdict |
| --- | --- | --- | --- |
| MSI PRO B850M-A WIFI PZ | MS-7E78, HID `0DB0:0076` | OpenRGB, 761-byte Mystic Light controller | Listed by exact name, **confirmed working** by the user in OpenRGB |
| Gigabyte RTX 5070 Ti EAGLE ICE | PCI `10DE:2C05`, subsystem `1458:4182` | OpenRGB, RGB Fusion 2 Blackwell, I2C `0x75` | Exact ID match, **confirmed working** |
| G.Skill Trident Z5 RGB | `F5-6000J3636F16G`, 2 modules | OpenRGB, "ENE SMBus DRAM" | Likely, but carries the **most serious risk** (R2) |
| Ocypus L24 Pro fans and pump | No identity of their own | Motherboard JARGB 1 and JARGB 3 (reported by the user) | **Confirmed working**, lit completely |
| Logitech PRO 2 LIGHTSPEED mouse | USB `046D:C543` | OpenRGB | Detected; not in the original spec |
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

### RAM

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
- **Never implement** `01` restart, `0C` firmware update, `20` region and `23` serial
  number.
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
| R5 | Software effects stop when the app closes, and `Direct` streaming adds bus traffic. | Run in the tray, limit the frame rate, measure per device. |
| R6 | `SaveMode` writes to device memory. | Do not use it until there is a clear need. |
| R7 | The LCD protocol comes from reading the vendor's software, not from documentation, and Ocypus Display holds the port while it runs. | Send only the three harmless commands listed in section 1, and only when a profile with a picture is active. |
| R8 | OpenRGB needs admin rights for RAM only. | Keep this app unprivileged; OpenRGB can run as its own service. |

### RAM procedure (only with the user's explicit go-ahead)

1. Save the SPD contents of both modules with a read-only tool and check whether
   the BIOS offers SPD write protection.
2. In OpenRGB, disable every DRAM detector except `ENE SMBus DRAM`. The Corsair,
   HyperX, Kingston, Patriot and T-Force detectors go through a shared DDR5 path
   that writes a page register in the SPD hub.
3. Cold boot, detect once, then confirm the SPD is still readable in CPU-Z.
4. Test a warm reboot, then sleep and wake, checking the SPD each time. Stop at
   the first anomaly.

## 4. Architecture

```
React pages → features → Zustand store → services/backend.ts
                                              │ Tauri IPC
commands/ → devices/AdapterRegistry → DeviceAdapter
                                        ├─ rgb/openrgb   → OpenRGB SDK server → MSI, GPU, RAM
                                        └─ ocypus        → serial port → LCD
```

- `services/backend.ts` is the only frontend file that calls Rust.
- `DeviceAdapter` is the only interface the rest of the backend knows.
- Adapters report capabilities (modes, zones, ranges) and the UI renders controls
  from those, so unsupported effects never appear.
- `profiles` stores profiles in `profiles.json` and pictures as PNG in the app data
  folder. Devices are stored by name, because OpenRGB IDs change on restart.
- To come: `rgb/effects` (software renderer) and `system` (sensors, autostart).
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
- RAM joins here, through the procedure in section 3.

### M3: Effects

- Hardware modes as reported by each device; software renderer for `Direct`.
- Verify: colour maths unit tests; one hour of streaming with CPU use recorded.

### M4: Profiles (done, except effects)

- Done: four starting themes, save current lighting, rename, delete, picture for the
  display, optional apply on start. A damaged file is set aside, not lost.
- Verified on the hardware: saving the lighting, applying a theme and going back
  restored every device and zone exactly.
- Open: profiles store fixed colours only until M3.

### M5: Ocypus LCD (picture implemented)

- Verified: unit tests for packets and pictures; a clear message while Ocypus
  Display holds the port.
- Verified on the display: it reports its model and accepts 15 s of pictures without
  errors (`cargo test real_display -- --ignored`). The largest frames (about 70 KB)
  take 26 ms each, so animations can run at up to about 38 frames per second.
- Animated GIF and WebP are implemented.
- The user confirmed that it works on the real display.
- Open: sensor values.

### M6: Integration and polish

- Tray, Windows autostart, device loss handling, signed installer, user docs.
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
