PanelBoss is a tool for designing front panels for Eurorack modules and 19" rack equipment. See the [manual](https://github.com/olafont/PanelBoss/blob/master/docs/MANUAL.md) for how to use it.

## Downloads

| File | For |
|---|---|
| `PanelBoss-…-macos-universal.zip` | macOS 11 or later, Apple silicon and Intel |
| `PanelBoss-…-windows-x86_64.zip` | Windows 10 or later, 64-bit |
| `PanelBoss-…-linux-x86_64.tar.gz` | Linux, 64-bit (built on Ubuntu 22.04) |

## Installing

**macOS.** Unzip and drag `PanelBoss.app` to Applications. The app is not notarised by Apple, so the first launch is blocked: open System Settings › Privacy & Security and click **Open Anyway**, or run `xattr -dr com.apple.quarantine /Applications/PanelBoss.app` in Terminal.

**Windows.** Unzip and run `PanelBoss.exe`. The program is not signed, so SmartScreen may warn: click **More info**, then **Run anyway**.

**Linux.** Unpack and run `./panelboss`. File dialogs use the desktop portal (`xdg-desktop-portal`), which most desktops provide.

PanelBoss is developed and tested on macOS. The Windows and Linux builds pass the automated tests but have not been tried by hand.

Copyright © 2026 Olivier Lafont. Released under the GNU General Public License, version 3 or later.
