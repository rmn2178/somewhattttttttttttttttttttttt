<p align="center"><img src="docs/images/banner.webp" width="100%" alt="The bar over three wallpapers: its glass takes their colours while the pill shows music, a message and the volume"></p>
<h1 align="center">whattttttt</h1>
<p align="center">A shell for Windows 11: a floating bar of glass islands, and one pill that grows into whatever you need.</p>

This repository builds **Smooth**, a native Rust program that takes the place of the taskbar, the Start menu, Alt+Tab and the quick
settings. No browser engine, no background service, no account. It is based on [Smooth](https://github.com/fursonek/smooth) by its
contributors.

> **Early software.** Expect rough edges. Start with `smooth.exe --try`, which runs beside the normal taskbar and changes nothing.

## Get it

Download `smooth.exe` from the [latest release](https://github.com/rmn2178/whattttttt/releases/latest). It needs Windows 11 on x64.

| Command | What it does |
|---|---|
| `smooth.exe --try` | runs beside the Windows taskbar, takes no keys |
| `smooth.exe` | replaces the taskbar |
| `smooth.exe --install` | copies it to your programs, with a shortcut |
| `smooth.exe --quit` | ends it |
| `smooth.exe --restore` | brings the Windows taskbar back |
| `smooth.exe --uninstall` | removes it |

The file is not signed, so Windows may warn about it the first time.

## What you get

![Dark theme: quick settings, home panel and Start above the bar](docs/images/dark.jpg)

- **A bar of islands:** apps with live window previews, date and weather, memory, processor, disks, network, AI plan limits, GitHub
  activity, screen time and wallpaper. Drag to reorder.
- **A pill in the middle:** music, timers, the next event, notifications, volume and login codes. Click it for the player, stash,
  to-do list and calendar.
- **Start and search** on the Windows key: apps, games, settings, files, sums and the web.
- **Clipboard history** on <kbd>Win</kbd>+<kbd>V</kbd>, and screenshots that fly into the pill, ready to drag out or draw on.
- **Alt+Tab** with live windows you can filter by typing.
- **Quick settings:** Wi-Fi, Bluetooth, sound, brightness, power mode, colour picker and notification-area icons.
- Dark and light themes taken from your wallpaper, English and Polish, keyboard control and screen reader support.

![The clipboard list and a screenshot in the pill](docs/images/clipboard.jpg)

| Keys | |
|---|---|
| <kbd>Win</kbd> | Start and search |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | that app on the bar; with <kbd>Shift</kbd> a new window |
| <kbd>Win</kbd>+<kbd>A</kbd> | quick settings |
| <kbd>Win</kbd>+<kbd>B</kbd> | notification-area icons |
| <kbd>Win</kbd>+<kbd>V</kbd> | clipboard history |
| <kbd>Alt</kbd>+<kbd>Tab</kbd> | windows |

Each of these can be handed back to Windows in the settings.

## Your taskbar comes back

The taskbar's state is written down before it is hidden. A second small process puts it back if Smooth quits, crashes or is killed.
No system file is changed, nothing is injected into other programs, and no administrator rights are needed.

## Updates and privacy

There is no telemetry and no account. A few times a day Smooth asks GitHub for a
[new release](https://github.com/rmn2178/whattttttt/releases); you can switch that off under *Settings → About*. Nothing is installed
until you click *Update now*.

Weather, GitHub activity, calendars and online AI limits use the network only after you switch them on. Clipboard history stays on
your computer. Settings and other data are in `%LOCALAPPDATA%\Smooth`.

## Custom limits

*Settings → AI limits → Something else* takes the path of a JSON file or an `https://` address:

```json
{
  "name": "Budget",
  "windows": [{ "label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200 }]
}
```

`used` is a percentage unless there is an `of`. `resets_at` (a date or Unix seconds) and `minutes` are optional. For several accounts,
give a list, or `{"accounts": [...]}`.

## Known limits

- Virtual desktops and Win+Tab stay with Windows.
- Night light and casting open the matching Windows page.
- While a program running as administrator is in front, the Windows key and Alt+Tab behave as usual.
- Touch screens, input method editors, exclusive full-screen games and ARM64 are untested.

## Build it

Install [Rust](https://rustup.rs) and the Visual Studio C++ build tools, then run `cargo build --release`. The program is in
`target\release`. See [CONTRIBUTING.md](CONTRIBUTING.md) to change it and [docs/DESIGN.md](docs/DESIGN.md) for how it works.

## Licence

[GNU GPL, version 3](LICENSE). The `motion`, `shapes` and `compose` crates can also be used under MIT or Apache 2.0. Weather data by
[Open-Meteo](https://open-meteo.com), CC BY 4.0. Not affiliated with or endorsed by Microsoft.
