# Build guide

For whoever builds this into the existing app (React 19, Tailwind CSS 4, shadcn/ui).

## Files

| File | Use |
| --- | --- |
| `assets/Handoff/prototype.html` | The whole prototype in one file, works offline. Add for example `#page=fans` or `#page=home&scene=partial&active=red` to open one state |
| `assets/Handoff/theme.css` | The color recipes. **The source of all accent shades**; copy it as it is |
| `assets/Handoff/tailwind.css` | `@theme inline` block that turns the tokens into utilities |
| `tokens.css`, `tokens.json` | Spacing, radii, type, shadows, durations, and the resolved colors for two sample accents |
| `components/src/` | Readable source of every component and page in React |
| `components/src/app.css` | All component styles, with their hover, focus and disabled rules |
| `fonts/` | Onest in four parts. Bundle them; the license is in `assets/Handoff` |

Load `tokens.css` first and `theme.css` after it, so the live recipes win over the sample values.

## Take over, and replace

Take over: the CSS, the layout, the texts, `FanCurve` with `limit()`, `Lamps`, the state names. Replace: the sample data in `data.js`, the timers in `app.jsx` that stand in for devices, and the simple Select, Dialog, Slider, Switch and Tabs, which should be the Radix parts of shadcn/ui with these styles. The prototype is written for React 18; nothing in it conflicts with 19.

## Window

- The title bar is our own (`TitleBar`): set `decorations: false`, keep the shadow and the rounded corners of Windows. The window opens at 1200 × 780 including the bar.
- The empty part carries `data-tauri-drag-region`. Buttons call minimize, toggle maximize, and hide. Read the maximized and focused state from the window events, because Windows can change them too.
- Keep what a normal title bar gives for free: resizing at the edges, the snap layouts when pointing at Maximize (Windows needs `HTMAXBUTTON` as the hit test there), the window menu on right click and with Alt + Space, Alt + F4. If snap layouts cannot be made to work, say so before shipping.
- When maximized, make sure the bar is not cut off at the top edge of the screen.
- The app sets three things on the root element: `--windows-accent`, `--glass` (0 to 1) and, when transparency is off, `data-window="solid"`.
- Use the acrylic effect of Windows behind a transparent WebView. In the previews a blurred picture stands in for it.
- The layout reacts to the width of `.app` through container queries at 1040, 1500 and 2200 px. Checked from 900 × 600 to 3840 × 2100, every page, without cut or overflowing content. Sizes are CSS pixels, so the scaling of Windows (125%, 150%, 200%) works by itself.

## Language

- Settings offers Same as Windows, English, Українська and Русский. Only the choice is designed; **the texts have to be translated**, and languages without texts must not be listed.
- "Same as Windows" falls back to English. A change takes effect at once, also in the tray menu.
- Move all texts out of the components first, with proper plural forms. Leave names of themes, devices, files and the terms DPI, BIOS, Smooth and Steam as they are.
- Ukrainian and Russian run up to a third longer. Buttons grow with their text and rows wrap; do not set fixed widths on them. Number and date format follow the language.

## Accent recipes

- Below lightness 0.61 a fill takes white text and is held at 0.512 or darker; above that it takes near-black text. That keeps button text at 4.5:1 or more.
- Checked by calculation for 344 accents (24 hues, two saturations, seven lightnesses, black, white, grays, Windows blue and gold) over a white, a gray and a black backdrop and in the solid window.
- Gray, black and white accents work: the interface turns neutral.

## Order of work

1. Tokens, fonts, rail and the shared parts (`Button` to `CommitLine`).
2. Home and Themes with `Lamps`. Applying needs one event per zone: confirmed or failed.
3. The four tabs of a theme.
4. Fans, Devices, Mouse, Wallpapers, Settings.
5. States, checked against the group *States*.

## Limits of the prototype

File pickers, Steam, wallhaven.cc and the recording of a shortcut do nothing. Animated pictures are still. Search inside the GIF dialog does not filter. The window buttons only change their look, and the language does not change the texts.
