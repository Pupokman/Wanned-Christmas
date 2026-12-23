<div align="center">
  <p><a href="README.md">Русский</a>　·　<b>English</b></p>
  <img src="docs/images/logo.png" width="100" alt="Wanned winter logo">
  <h1>Wanned Christmas</h1>
  <p><b>A free, lightweight Christmas Elf alternative for Windows 10 and 11, built with Rust</b></p>
  <p>
    <a href="https://github.com/Pupokman/Wanned-Christmas/releases/download/v1.2.0/Wanned-Christmas-1.2-Setup-x64.exe"><b>Download installer · x64</b></a>　·　
    <a href="https://github.com/Pupokman/Wanned-Christmas/releases/download/v1.2.0/Wanned-Christmas-1.2-Portable-x64.zip"><b>Download portable ZIP · x64</b></a>　·　
    <a href="https://github.com/Pupokman/Wanned-Christmas/releases/tag/v1.2.0">Release 1.2</a>
  </p>
  <a href="https://github.com/Pupokman/Wanned-Christmas/releases/tag/v1.2.0"><img src="docs/images/demo.gif" width="800" alt="Snowfall and lights over a winter bay"></a>
  <p><a href="https://github.com/Pupokman/Wanned-Christmas/releases/download/v1.2.0/Wanned-Christmas-1.2-Demo.mp4">Download the demo · MP4 · 42 seconds · English and Russian captions</a></p>
</div>

Choose a tree, hang lights along your screen and let snow drift with the wind. Turn each effect on or off independently. Everything runs locally without ads, telemetry, music or sound effects. Your wallpaper stays as it is until you choose to change it.

## What’s new in 1.2

[Watch the demo on GitHub](https://github.com/Pupokman/Wanned-Christmas/releases/tag/v1.2.0)

- **0:03 · Snowflakes** — choose a single shape, mix any of the 16 shapes or enable them all. Switching to one shape preserves your custom mix.
- **0:12 · Garlands** — choose any combination of the four edges. Set the inset, length and position separately on each edge. Shorten a strand to give it room to move.
- **0:21 · Wire and drops** — adjust the wire color, opacity, thickness, sag and loop spacing. Hang stars at different heights or set the drop length to zero for round lights directly on the wire.
- **0:30 · Countdown** — choose New Year, January 7 or December 25, then pick a corner and one of four styles. The card updates once a minute and shows a greeting on the holiday.

The app and installer use Russian if the Windows display language is Russian or Belarusian. All other languages default to English. Override this in **System → Language**.

## Get started

1. Install for your account or extract the portable ZIP and run `WannedChristmas.exe`. Requires Windows 10 version 1703 or later, or Windows 11, x64.
2. Drag your tree across the desktop and use the scroll wheel to resize it. Turn on **Lock tree** to let clicks pass through it.
3. Open **Garlands → All four sides**. Adjust density from 25% to 250% independently of bulb size. Use **Lighting** for separate color, brightness, speed and animation settings for the tree lights, star and garlands.
4. Select **Done** to leave the decorations running. Click **W** in the tray or press <kbd>Ctrl</kbd> + <kbd>Alt</kbd> + <kbd>F10</kbd> to reopen settings. Right-click **W** for quick controls and **Exit**.

## Gallery

[![Choose a tree and preview it against a winter scene](docs/images/trees-en.png)](docs/images/trees-en.png)

<details>
<summary><b>See all 16 trees</b></summary>

![All tree designs](docs/images/gallery.png)

</details>

| Six garland styles | Lighting and animation |
| --- | --- |
| [![Garlands](docs/images/garlands-en.png)](docs/images/garlands-en.png) | [![Lighting](docs/images/lights-en.png)](docs/images/lights-en.png) |
| **Strand placement** | **Wire and drops** |
| [![Edge settings](docs/images/placement-en.png)](docs/images/placement-en.png) | [![Wire settings](docs/images/wire-en.png)](docs/images/wire-en.png) |
| **Snow and wind** | **Countdown and extra effects** |
| [![Snow and wind](docs/images/snow-en.png)](docs/images/snow-en.png) | [![Countdown](docs/images/effects-en.png)](docs/images/effects-en.png) |

[![Select any mix of snowflake shapes](docs/images/flakes-en.png)](docs/images/flakes-en.png)

Screenshots and video use the app’s renderer without the Windows title bar.

## Performance

The app uploads snowflake images through Direct3D 11 and moves them using DirectComposition. The tree and garlands use small separate windows. Closing settings releases preview buffers and thumbnails. Turn off snow, cursor trails and animated lights to stop frame timers.

**System → Low-power display mode** applies a preset for low-powered displays. You can fine-tune each setting afterwards.

| Setting | Default | Low-power mode |
| --- | ---: | ---: |
| Snowflakes | 48 | 24 |
| Snow | 15 FPS | 10 FPS |
| Lighting | Up to 6 FPS | Up to 3 FPS |
| Top garland | Animated | Steady |

To measure app usage, close settings, wait a minute and right-click **W → Performance and display**. Check GPU and Desktop Window Manager usage separately in Task Manager. If snow is missing, try compatibility mode, which supports up to 48 flakes at 15 FPS.

## Settings and updates

- Use Tab to focus a slider, arrow keys to adjust it and Home or End to jump to a limit. Esc goes back or closes settings.
- Choose one monitor in **System**. Disable full-screen pause to keep decorations visible over full-screen windows.
- Enable or disable **Start with Windows** in **System**. For manual startup without the settings window, run `WannedChristmas.exe --tray`.
- Both packages share `%LOCALAPPDATA%\WannedChristmas\settings.ini`. Exit before updating. When moving the app, disable startup for the old copy first and enable it again afterwards. Uninstalling keeps your settings.

The binaries are unsigned. [Check SHA-256 hashes](https://github.com/Pupokman/Wanned-Christmas/releases/download/v1.2.0/SHA256SUMS.txt) before running a download.

[User guide](README-EN.txt) · [Build instructions in Russian](BUILD.md) · [Third-party notices](ThirdParty.txt) · [Report a bug](https://github.com/Pupokman/Wanned-Christmas/issues)

Wanned Christmas is an independent project. It uses no code or artwork from Christmas Elf.
