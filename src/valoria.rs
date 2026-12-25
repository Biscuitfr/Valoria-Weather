//! Valoria Noël 0.4.4 • 25 December 2026 • GPL-3.0-or-later.
//! Local profiles for Dynamic Weather & Seasons 0.9.1.
//! Only the snow controls are changed by an in-game profile.
use crate::settings::{self as s, step, value};

fn select(i: usize, n: u8) {
    step(i, i32::from(n) - i32::from(value(i)));
}

pub(crate) fn first_run() {
    // French, ocean palette, story seasons and clock, no remote update check.
    for (i, n) in [
        (s::LANGUAGE, 2),
        (s::COLOURS, 2),
        (s::MODE, 0),
        (s::FLOW, 0),
        (s::WEATHERS_FROM, 0),
        (s::SNOW_MISSIONS, 0),
        (s::CHECK_UPDATES, 0),
        (s::SNOW_FAR, 2),
        (s::DRY_SEA, 1),
    ] {
        select(i, n);
    }
    apply(2);
}

pub(crate) fn apply(mode: u8) -> &'static str {
    // Disable the calendar override as well: 0 must work on Christmas Day.
    select(s::CHRISTMAS, 0);
    if mode == 0 {
        select(s::SNOW, 0);
        select(s::SNOW_GROUND, 0);
        tracing::info!("Valoria: neige arretee");
        return "Neige désactivée";
    }
    let (kind, amount, cover, label) = match mode {
        1 => (1, 0, 3, "Poudreuse - chute légère"),
        3 => (3, 2, 5, "Blizzard - chute intense"),
        _ => (2, 1, 4, "Noël - empreintes et flocons"),
    };
    for (i, n) in [
        (s::SNOW_DRY, 8),
        (s::SNOW_RAIN, 8),
        (s::SNOW_GROUND, 1),
        (s::SNOW_TYPE, kind),
        (s::SNOW_AMOUNT, amount),
        (s::SNOW_STRENGTH, cover),
        (s::FOOTPRINTS, 1),
        (s::MARKS, 1),
        (s::SNOW_CARS, 1),
        (s::POWDER, 1),
        (s::TRACKS_CARS, 0),
        (s::NEVER_BARE, 0),
        (s::BUBBLE, 1),
        (s::BUBBLE_RADIUS_SNOWING, 1),
        (s::BUBBLE_STAY_SNOWING, 2),
        (s::YOUR_TRACKS_SNOWING, 6),
        (s::YOUR_TRACKS_STAY, 5),
        (s::BLOOD, 0),
    ] {
        select(i, n);
    }
    if value(s::TRACKS) == 0 {
        select(s::TRACKS, 1);
    }
    select(s::SNOW, 2);
    tracing::info!("Valoria: {label}");
    label
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valoria_first_start_and_modes() {
        let _lock = s::tests::ONE.lock().unwrap_or_else(|e| e.into_inner());
        s::reset();
        first_run();
        let ini = s::tests::ini();
        for row in [
            "menu_language = fr",
            "falling_snow = every season",
            "snow_on_the_ground = on",
            "snow_instead_of_rain = 100%",
            "snow_in_dry_weather = 100%",
            "snowfall_distance = 54 m",
            "snow_in_missions = off",
            "check_updates = off",
            "snow_strength = 125%",
            "footprints = on",
            "snow_grip = off",
            "npc_grip = off",
            "foot_slip = off",
            "icy_water = off",
            "snow_on_cars = on",
            "tire_tracks = low",
            "your_tracks_snowing = 2 minutes",
            "bubble_stay_snowing = 5 min",
            "season_mode = vanilla seasons",
        ] {
            assert!(ini.lines().any(|l| l == row), "{row} missing in {ini}");
        }
        select(s::GROUND_DENSITY, 6);
        select(s::FALL_CHANCE, 3);
        select(s::SNOW_GRIP, 4);
        select(s::ICY_WATER, 1);
        select(s::CHRISTMAS, 1);
        apply(0);
        assert!(value(s::SNOW) == 0 && value(s::SNOW_GROUND) == 0 && !s::snow().christmas);
        select(s::TRACKS, 0);
        for n in [1, 3, 2] {
            apply(n);
            assert_eq!(value(s::SNOW_TYPE), n);
            assert_eq!((value(s::GROUND_DENSITY),value(s::FALL_CHANCE)),(6,3));
            assert!(s::tests::ini().lines().any(|l| l == "snow_grip = 60%"));
            assert!(s::tests::ini().lines().any(|l| l == "icy_water = on"));
            assert_eq!(value(s::SNOW), 2);
            assert_eq!(value(s::SNOW_GROUND), 1);
            assert_eq!(value(s::FOOTPRINTS), 1);
            assert_ne!(value(s::TRACKS), 0);
            assert_eq!(value(s::SNOW_MISSIONS), 0);
        }
        s::reset();
    }
}
