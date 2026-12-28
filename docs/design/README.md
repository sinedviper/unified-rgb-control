The app has one idea: **a theme is a whole look of the PC**. It holds the lights of all devices, the picture on the cooler display, the look of Windows and, if wanted, a fan profile. Everything in this system exists to make that look easy to see, change and switch.

Start with the **Prototype** component to click through the app. *Concept*, *Motion* and *Build guide* are the further sections.

## Words

- Say **theme**, never profile, for the whole look. **Profile** belongs to fans only.
- Use sentence case, and speak to the user as "you". Short sentences, no exclamation marks, no emoji.
- Name what happens: "Apply", "Save to theme", "Delete Red Night". Never "OK" or "Submit".
- A message says what happened, the likely cause and one action: "Red Night is on, but the keyboard did not answer. Air75 V3 is probably asleep. Press a key to wake it, then try again."
- An unknown value is a dash. Never write 0 for unknown, and never hide a device that is asleep.

## Light

- Light is drawn only as **lamps**, one per zone, from stored data. See `Lamps`. Nothing else glows, pulses or decorates.
- Dark lamp: off, or no answer yet. Dashed outline: asleep, held by another program or missing.
- The panel of the active theme on Home carries a still wash of that theme's color, brightest at the display. No other panel has a gradient.

## Color

- Set `--windows-accent` on the root element. All shades follow from it; never write an accent hex anywhere else.
- `primary` fills the one main button per view and switches that are on. Its text is always `primary-foreground`, which turns white or near black by itself.
- `primary-line` draws lines and icons: the fan curve, slider fill, selected tab, check marks. **Never set text in it.** Text is `foreground` or `muted-foreground`.
- Selected things never rely on the accent alone: they also get a check mark, heavier text or an outline.
- `ring` is white for every accent, so focus and selection never look alike.
- Errors and deleting use the **hatched tile** with an octagon or a bin, in pale clay (`destructive`). The hatch is used for nothing else, so a red accent cannot be mistaken for danger. There is no red button, not even Close in the title bar: it turns white on hover.
- Readings are not colored by value. The app does not know which temperature is bad for this hardware.

## Surfaces

- Windows blurs what is behind the window; the app only tints it. `background` tints the window, `rail` and `card` lie on it, `popover` is always opaque.
- Panels are dark tints, never white ones. This is what keeps text readable over a bright window.
- At 40% transparency over a white window, `muted-foreground` has at least 5.4:1 on `background` and 8:1 on `card`, for every accent tested. At 100% only text on panels stays readable, so keep the note under the slider.
- For a solid window set `data-window="solid"` on the root element. The layout does not change.
- Panels have a hairline `border` and no shadow. `shadow-pop` is for menus and messages, `shadow-dialog` for dialogs.
- Never put a panel inside a panel. Divide rows with hairlines.

## Type

- One bundled font, **Onest**: Latin and Cyrillic in one voice, with real tabular figures. Names in other scripts fall back to Segoe UI and Yu Gothic UI.
- Styles: `theme-name` only for the active theme on Home, `title` per page, `heading` per panel, `body`, `label`, `small`, `caption`. Nothing is smaller than 12 px.
- All live numbers use tabular figures and keep their place while they change.

## Layout

- Title bar of 36 px across the window, rail of 104 px, then the page. The rail is wide enough for its labels in Ukrainian and Russian. Page padding `space-6`, gaps between panels `space-4`.
- Below 1040 px: padding `space-5`, theme names shorter, effects in four columns, layers and settings of the display editor stacked on one side.
- From 1500 px: larger display on Home, nine effects in a row, more wallpapers per row. From 2200 px the content stops at 2000 px and stays in the middle. Settings and forms stop at 820 to 900 px; do not stretch them.
- Each page has one thing that is larger than the rest: the theme on Home, the curve on Fans, the canvas on Display.

## Icons

Lucide, 16 px in text and buttons, 20 px in the rail, stroke 1.75. An icon without a word needs an accessible name and a tooltip. The app icon in the title bar is cut from a screenshot; replace it with the original file.

## Pictures

The pictures in the previews are made for this system. They stand in for the user's own pictures and are not part of the app.
