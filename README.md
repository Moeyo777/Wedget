<img src="docs/icon.png" width="96" alt="Wedget logo">

# Wedget: a widget bar for the left edge of your Windows screen

Skip a song. Turn down one loud app. Check the hourly weather. Start a focus timer.

It's all on one translucent glass bar. Pick from 33 widgets, then drag them into order.

And it stays out of your way:

- Hides during full-screen games and videos, then comes back
- Lets clicks around it reach the window behind
- Stays light: redraws only when something on screen changes

Free for Windows 11. No account, no tracking, no admin rights needed.

Download the latest installer from [**Releases**](https://github.com/Moeyo777/Wedget/releases/latest).

![Wedget widget picker](docs/picker.png)

**The name** blends *widget* and *wedge*: small widgets wedged into the edge of your screen.

## Features

- **The bar:** each widget you pick appears as an icon with its name, stacked from top to bottom on a translucent glass bar.
  - Wide widgets such as music, volume and graphs open a larger panel beside the bar when you click their icon.
- **33 widgets in six groups:**
  - **Clock and date:** clock, seconds clock, big clock, flip clock, analog clock, date, this week, and progress through the day, month and year.
  - **Weather:** today and 3 days, current conditions, hourly, daily, details, wind, and sunrise and sunset.
  - **Media:** now playing, with previous, play/pause and next.
  - **Apps and files:** favorite apps, downloads and recent files.
  - **System:** volume and sound output, per-app volume, quick settings (Wi-Fi, Bluetooth, night light), battery, CPU graph, CPU ring, storage and network.
  - **Productivity:** timer, stopwatch, focus (Pomodoro) and a water reminder.
- **Korean and English:** follows your Windows display language.

## How to use

Right-click the bar to open its menu.

| To | Do this |
|---|---|
| Add or remove widgets | Right-click → **Choose widgets** |
| Reorder widgets | Right-click → **Rearrange**, then drag the icons |
| Go back to the default order | Right-click → **Reset order** |
| Hide for now | Tray icon → **Hide** (it shows again the next time Wedget starts) |
| Quit | Right-click or tray icon → **Quit Wedget** |

## Install

1. Download `wedget-x.x.x-setup.exe` from [Releases](https://github.com/Moeyo777/Wedget/releases/latest) and run it.
   - No administrator rights are needed. It installs for your user account only.
   - A portable `.zip` is also available if you'd rather not install.
2. If **Windows protected your PC** appears, click **More info → Run anyway**.
   Wedget isn't code-signed yet, so Windows shows this for new apps.
3. To start Wedget with Windows, tick **Start Wedget when Windows starts** during setup.

## Settings file

Your widget choices and order are saved in `%APPDATA%\wedget\config.json`.

## Privacy

- For the weather, only your **latitude and longitude** (or the **city name you type**) are sent to Open-Meteo.
- Your location comes from Windows location permission. If you don't allow it, Wedget uses a city you choose instead.
- Nothing else leaves your computer. There are no accounts and no tracking.

## Known limitations

- Officially supported on Windows 11. Windows 10 22H2 may work but hasn't been tested.
- City search understands only 17 major Korean city names written in Korean (`서울`, `부산` …). For other places, use the English name (`Gimhae`).
- If your taskbar is set to hide automatically, maximized windows are treated as full screen, so Wedget hides behind them.

## Build from source

You need [Rust](https://rustup.rs).

```powershell
cd app
cargo build --release
```

The app is built to `app\target\release\wedget.exe`. To build the installer, install [Inno Setup 7](https://jrsoftware.org/isinfo.php) and run `app\installer\build.ps1`.

## Built with

- [Rust](https://www.rust-lang.org), [egui / eframe](https://github.com/emilk/egui) and the Windows API ([windows-rs](https://github.com/microsoft/windows-rs))
- Fonts: [Pretendard](https://github.com/orioncactus/pretendard) and [SUIT](https://github.com/sun-typeface/SUIT) (SIL Open Font License)
- Weather data by [Open-Meteo.com](https://open-meteo.com/) ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/))
- Installer: [Inno Setup](https://jrsoftware.org/isinfo.php)

## License

No license has been chosen yet. You're welcome to read the code, but copying, modifying or redistributing it needs permission.
