# Motion

The app runs beside games. **Nothing moves unless you did something or a device answered.** No loop runs while the window rests, and none runs while it is hidden.

| What | When | How | Reduced motion |
| --- | --- | --- | --- |
| Lamps come on | A device confirms while a theme is applied | From dark to its light, no fade; the order is the order of the answers | The same: it is information |
| Accent of the whole app | Windows reports the new accent | `--windows-accent` moves to the new color, `duration-sweep`, `ease-out`. All shades follow because the variable is registered with `@property` | Changes at once |
| Effect tile | Pointer over it, or keyboard focus | Canvas at 30 frames a second, at the chosen speed; stops on leaving | Still pose |
| Lamps of a theme card | Pointer over the card | As above | Still pose |
| Picture of a theme card | Pointer over the card | Animated picture plays; otherwise its first frame | First frame |
| Display editor | The editor is open and the window has focus | Animated picture plays | First frame, with a play button |
| Menu, dialog, message | Opens | Fades in and moves 6 px, `duration-base`, `ease-out`. Closes without animation | Appears at once |
| Commit bar | First change, and after saving | Slides up from the edge, `duration-base` | Appears at once |
| Switch, hover, press | Pointer or key | `duration-fast` to `duration-base` | Changes at once |
| Meters | New reading | Width, `duration-slow`. Numbers simply change | Changes at once |
| Turning ring | While waiting for an answer | One turn in 900 ms, only while something is really pending | Still ring; the text says what is going on |

## Rules

- Loading a page for the first time shows still skeletons, without shimmer. Refreshing keeps the old content until the new one is complete.
- A list does not animate its rows in. Tabs and pages change without a transition.
- Stop every canvas when the window is hidden, minimized or covered by a game in full screen (`document.visibilityState`, and the focus event of Tauri).
- Do not use `backdrop-filter`. Windows already blurs, and a second blur costs GPU time during a game.
