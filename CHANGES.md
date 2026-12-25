# Valoria Noël 0.4.4 · LARP

- Removed the decorations companion script and F7 shortcut. The ASI is the only required Valoria module.
- Added an independent terrain density control with a default of 100% and preserved the original material checks.
- Added an optional short fall after a slip, with per-slip probability, state checks and tests. The native interface is documented in [HexM](https://hexm.net/gta6-nativedb/ped/set_ped_to_ragdoll/).
- The package version 0.9.1 refers to the upstream Rust backend.

# Valoria Noël 0.4.3 · LARP preview

- New individual traffic and player friction settings, gradual lateral slides and probability on foot.
- Reworked Valoria Fêtes to use street nodes and walkway placements. Removed the experimental ice platforms and body props from 0.4.2.
- Included Rust and Luau sources, regression tests and updated controls. Package version 0.9.1 refers to the upstream Rust backend.

# Valoria Noël 0.4.1 · 25 December 2026

- Added optional driver friction and calm ocean controls under Snow / Cars and water, with translations and saved preferences. Both start off.
- Added script-thread game calls and simulation tests in src/winter.rs, two-cell entity reads in src/vh.rs and a snow readiness flag in src/snow/native.rs.
- The effects follow map-wide snow cover. Water stays liquid. These options remain available in 0.4.4.

## Valoria Noël 0.4 · 24 December 2026

This is an unofficial modified version of [Dynamic Weather & Seasons 0.9.1](https://github.com/kGierek/dynamic-weather-seasons/tree/de89393d33cc0749a40e6a33c4bc740c3f1cddd1) by lagman (kGierek). Valoria adaptation by [BSC](https://gta6-mods.fr/en/profile/bsc/).

### Initial Valoria changes

- `src/valoria.rs` adds a first-run profile, three snowfall presets, a snow-off shortcut that also disables the calendar override, and a profile test.
- `src/lib.rs` separates the plugin name, settings, log and season state from the upstream plugin and loads the Christmas preset for a fresh installation.
- `src/menu.rs` opens the snow page first and handles the top-row keys 0–3 while that page is open.
- `src/settings.rs` and `src/lang/*.txt` adapt file references and labels.
- The public build uses the Windows MSVC target with compiler path remapping. The Rust package retains the upstream version 0.9.1. The Valoria release number is shown separately in game.

## Credits and history

- **lagman (kGierek)** developed Dynamic Weather & Seasons, including its seasons, weather controls, menu, native snow, footprints and tire tracks. The original build was adapted from [larp-weather-fix](https://github.com/sov87/larp-weather-fix) by **sov87** in December 2026.
- **maxdoorman** worked on the LarpCity weather fix (PR #3715). **SixEyedVixen** reviewed the weather code and contributed fixes.
- **Enlil** and **KetcappDev** contributed the Rain Fix.
- The **VODKA project** supplied the game address table in `src/hooks.rs`.
- Thanks to the authors of **ViceHook** and **MinHook**.

Distributed under [GPL-3.0-or-later](LICENSE). See [THIRD-PARTY.txt](THIRD-PARTY.txt) for additional notices.
