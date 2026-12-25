# Valoria Weather · Noël 0.4.4

**[Download the Windows x64 ZIP for LARP](https://github.com/Biscuitfr/Valoria-Weather/releases/download/v0.4.4/Valoria-Noel-0.4.4-LARP-Windows-x64.zip)** · [Guide en français](LISEZ-MOI.md) · [Release notes](https://github.com/Biscuitfr/Valoria-Weather/releases/tag/v0.4.4)

Snow falls in the world of GTA VI, settles on streets, grass, trees and vehicles, and fills in footprints and tire tracks. Adjust ground coverage separately from snowfall, give your car and traffic different levels of grip, or choose how often your character slips and falls.

[BSC](https://gta6-mods.fr/en/profile/bsc/) adapted [Dynamic Weather & Seasons 0.9.1](https://github.com/kGierek/dynamic-weather-seasons/tree/de89393d33cc0749a40e6a33c4bc740c3f1cddd1) by lagman (kGierek). This is an unofficial story mode mod. It runs without Menyoo or ReShade.

## Install on LARP

Tested with **GTA VI 1.0.2.1, LarpMoreBetter 0.8.1 and the VISE ViceHook bridge** on Windows x64. Other launchers and game builds are unverified for this version. The [older VODKA beta](https://github.com/Biscuitfr/Valoria-Weather/releases/tag/v0.4.0-beta.1) is still available.

1. Close the game. Download [Valoria-Noel-0.4.4-LARP-Windows-x64.zip](https://github.com/Biscuitfr/Valoria-Weather/releases/download/v0.4.4/Valoria-Noel-0.4.4-LARP-Windows-x64.zip) and extract it outside the game folder. GitHub’s automatic source archives require compilation.
2. Check that the active LARP installation has a working VISE setup with `bin/ViceHook.dll`. The loader is installed separately. Set `weather_fix = false` in `lmb.toml` and disable conflicting weather mods, including other copies of Dynamic Weather & Seasons.
3. If upgrading, back up your ASI and `bin/ValoriaNoelNatif.ini` outside LARP. Move any old `bin/scripts/ValoriaFetes.luau` out of the scripts folder. The F7 decorations have been retired.
4. Copy only **`bin/plugins/ValoriaNoelNatif.asi`** into LARP’s **`bin/plugins`** folder. Keep the existing INI to preserve your settings.
5. Start story mode in free roam. Allow about 30 seconds outside for the first snow cover to appear. Press **F12** or **RB/R1 + D-pad left** to open the menu.

The menu starts in French. To switch to English, close the game after the first launch, set `menu_language = en` in `bin/ValoriaNoelNatif.ini` and restart. Preset notifications remain in French.

## Controls

On the **Valoria Noël** page use the number row above the letters. **1** selects light powder, **2** Christmas snow and **3** a blizzard. **0** turns off snow and suspends the sliding effects. Navigate with the arrows, Enter and Backspace.

| F12 setting | What it changes |
| --- | --- |
| Falling snow → Ground density | Visual coverage from 25% to 200%. 100% preserves the previous look. Terrain and collision height stay unchanged. |
| Falling snow → Snowfall amount | How many flakes fall. Reduce this or snowfall distance to improve performance. |
| Cars and water → Snow grip / Traffic grip | Independent settings for the player and up to 12 nearby NPC cars. Lower grip means more sliding. |
| Cars and water → Slip on foot / Slip chance | Slip intensity and the chance per five seconds of eligible movement. Slipping starts off on fresh installations. |
| Cars and water → Fall chance | Off or 10–100% per slip. The default is 25%. The game can decline a fall. |
| Cars and water → Icy water | Reduces ocean waves. Water remains liquid. |

## Troubleshooting and removal

Snow coverage is visual and follows map-wide conditions. Some sheltered surfaces may remain snowy. Tracks and vegetation coverage vary by location. If F12 or the snow does not appear, check `bin/vise.log` and `bin/ValoriaNoelNatif.log`, then confirm the weather fix is off. [Report an issue](https://github.com/Biscuitfr/Valoria-Weather/issues/new) with your game and loader versions, location, preset and relevant log lines. Remove private paths before sharing.

To uninstall, close the game and move the ASI out of the plugins folder. Restore your previous weather settings. To roll back, restore your backed-up files.

[Build from source](BUILD.md) · [Credits and changes](CHANGES.md) · [GPL-3.0-or-later](LICENSE) · [Third-party notices](THIRD-PARTY.txt)
