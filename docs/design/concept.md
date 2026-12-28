# Concept

The old app was sorted by hardware and technique: ten pages, five of which asked again which theme they meant. The new one is sorted by what you came to do: **switch a theme, change a theme, or check the PC.**

## Navigation

| Now | Before |
| --- | --- |
| **Home** | Dashboard: theme, switching, light of every device, readings |
| **Themes** | Profiles |
| Themes, one theme: **Lighting** | Lighting |
| Themes, one theme: **Display** | LCD Display |
| Themes, one theme: **Windows** | Windows |
| Themes, one theme: **Fans** | the list "Themes" at the end of Fans |
| **Wallpapers** | Wallpapers |
| **Fans** | Fans: profiles, curves, service |
| **Devices** | Devices, the Integrations of the Dashboard, and Mouse |
| **Settings** | Settings |

Six entries instead of ten. The four parts of a theme are tabs under one theme name, so the question "which theme?" is asked once. Wallpapers stays a page of its own because it is a collection you browse; it opens with the theme you edited last.

## Making and switching a theme

1. **Set the lights.** Open Lighting of the active theme and change what you like. The devices follow at once.
2. **Keep them.** "New theme" on Home or Themes takes the lights that are on now and asks only for a name.
3. **Add the rest.** You land on Display to choose a picture, then Windows and Fans. All of it can be skipped; "Do not change" is always there.
4. **Switch.** One click on a theme on Home. Lamps come on one by one as the devices confirm, then the accent of Windows and of the app moves to the new color. If one device does not answer, the theme is on all the same, and the message offers to try that device again.

## When does a change take effect?

Pages differ, because the hardware does. The design says so in one place, with the same words (`CommitLine`).

| Where | What happens | What you see |
| --- | --- | --- |
| Display, Windows, Fans tab | At once, and saved | "Changes apply at once and are saved in Red Night" |
| The same, theme not active | Saved only | "Your PC changes when you apply it", and Apply |
| Lighting | On the devices at once, not saved | Bar: Undo changes, Save to theme |
| Fan curves | Nothing yet | Bar: Discard, Save, Save and use |
| Smooth | Nothing yet | "Not in use yet", Apply to Smooth |

## Decided

- **Lighting of a theme that is not active** asks to apply that theme first. Lights are always edited live, on the devices.
- **Undo changes** in Lighting is part of the design. It sends the lights saved in the theme to the devices again, and shows the unsaved bar until they have answered. If a device does not answer, use the same message as after applying a theme.

## What is different, and please check

- **Motherboard** is the last block of the readings, and fans that report 0 rpm are left out there, as today. The Fans page shows all five.
- **Integrations** are called Connections and live on Devices. Those that need something come first, above the devices.
- **Effect lists** of all devices except the Air75 V3 are placeholders. Fill them from the devices.
- The built-in fan profiles other than MSI Center show **sample curves**.

## Ideas, not part of the design

- **Tray panel** (`TrayPanel`): switch a theme and see three readings without opening the window.
- Keys 1 to 9 on Home apply the first nine themes.
