# Valoria Weather · Noël 0.4

**[Download the Windows x64 beta](https://github.com/Biscuitfr/Valoria-Weather/releases/download/v0.4.0-beta.1/Valoria-Noel-Natif-0.4-Windows-x64.zip)** · [Guide en français](LISEZ-MOI.md) · [Release notes](https://github.com/Biscuitfr/Valoria-Weather/releases/tag/v0.4.0-beta.1) · [Report a bug](https://github.com/Biscuitfr/Valoria-Weather/issues/new)

Snow for GTA VI story mode on Windows x64. Walk across a snowy street, double back in a car and watch fresh snow fill in the tracks. Snow falls in the game world and settles on terrain, grass, trees, roofs and vehicles. No Menyoo or ReShade dependency.

[BSC](https://gta6-mods.fr/en/profile/bsc/) adapted [Dynamic Weather & Seasons 0.9.1](https://github.com/kGierek/dynamic-weather-seasons/tree/de89393d33cc0749a40e6a33c4bc740c3f1cddd1) by lagman (kGierek). This edition adds Christmas presets and keyboard shortcuts. The upstream project supplies the weather and snow effects.

| Game | Launcher | Plugin loader | Mode |
| --- | --- | --- | --- |
| GTA VI 1.0.2.1 | VODKA | [ViceHook 0.14.2](https://github.com/0x000NULL/vicehook) | Story mode, free roam |

## Installation

These are the versions used during development. Other builds are unverified.

1. Download [Valoria-Noel-Natif-0.4-Windows-x64.zip](https://github.com/Biscuitfr/Valoria-Weather/releases/download/v0.4.0-beta.1/Valoria-Noel-Natif-0.4-Windows-x64.zip). GitHub's automatic source archives require compilation.
2. Close the game. Back up your mod settings. Enable native mods and make sure the active VODKA `mods` folder contains `ViceHook.dll`. Install ViceHook separately if needed.
3. In VODKA under **Fixes**, switch **Dynamic Weather Fix** off. **Rain Fix** can stay on. Disable other weather controllers, including Dynamic Weather & Seasons, DWSSnow and VarIableWeather. Disable older Valoria snow filters.
4. Copy only `mods/ValoriaNoelNatif.asi` from the ZIP into that same `mods` folder, next to `ViceHook.dll`. Keep the rest of the archive outside the game.
5. Start story mode and wait about 30 seconds outside in free roam. The first shader build may pause the game briefly. A new configuration starts on preset **2**. Missions keep their own weather by default.

The menu starts in French. To switch to English, close the game after the first launch, set `menu_language = en` in `mods/ValoriaNoelNatif.ini` and restart. The preset messages remain in French.

## Controls

Press **F12** or **RB/R1 + D-pad left** to toggle the menu. On the **Valoria Noël** page use the number row above the letters. Use the arrow keys to navigate, Enter to confirm and Backspace to go back.

| Key | Preset | Snowfall | Cover strength |
| --- | --- | --- | --- |
| 0 | Off | None | Off |
| 1 | Poudreuse | Light | 100% |
| 2 | Noël | Heavy | 125% |
| 3 | Blizzard | Intense | 150% |

The percentages control rendering strength. Footprints and tire tracks are surface effects. Collision depth and vehicle handling stay unchanged. Vegetation coverage and tracks are experimental. Flicker may still occur.

## Troubleshooting and removal

- **No menu** — Check that `mods/ViceHook.log` lists the ASI. Restart fully after changing plugins.
- **No snow** — Check Dynamic Weather Fix again and select 2. Look for `ground cover built` in `mods/ValoriaNoelNatif.log`.
- **No footprints** — Enable footprints and keep tire tracks at low or higher. Test on a snowy road in free roam.
- **Low frame rate** — Reduce flake count and snowfall distance.
- **Reporting a bug** — Include the game build, ViceHook version, preset, location and a short clip if possible. Save the relevant log lines before restarting and remove any private paths.

To uninstall, close the game and remove `ValoriaNoelNatif.asi`. Optionally remove its matching `.ini`, `.log` and `.season` files. Restore your previous weather settings.

## Source and credits

[Build from source](BUILD.md) · [Credits and changes](CHANGES.md) · [GPL-3.0-or-later](LICENSE) · [Third-party notices](THIRD-PARTY.txt)
