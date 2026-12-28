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

- Keep the normal title bar of Windows. A custom one would only win 32 px and costs snap layouts.
- The app sets three things on the root element: `--windows-accent`, `--glass` (0 to 1) and, when transparency is off, `data-window="solid"`.
- Use the acrylic effect of Windows behind a transparent WebView. In the previews a blurred picture stands in for it.
- The layout reacts to the width of `.app` through container queries at 1040 and 1500 px.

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

File pickers, Steam, wallhaven.cc and the recording of a shortcut do nothing. Animated pictures are still. Search inside the GIF dialog does not filter.
