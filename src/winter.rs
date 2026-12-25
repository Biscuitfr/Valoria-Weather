//! Optional driving and sea-state effects. Only called by the ViceHook script.
use crate::{settings as s, snow::native, vh::Api};
use std::sync::Mutex;

type Entity = [u64; 2];
const PLAYER: u64 = 0x6471F11FF69D8A77;
const USING: u64 = 0xE5D157829F6B52FE;
const SEAT: u64 = 0x8F49AC9944BF22DD;
const EXISTS: u64 = 0xD1F0E9882BD42914;
const DEAD: u64 = 0x18AFB44582A4E077;
const SUBMERGED: u64 = 0x53BB98DC221A3EDA;
const WHEELS: u64 = 0xD69AB11FF2A2EE6A;
const MODEL: u64 = 0x6DEF2C9A2589560C;
const CAR: u64 = 0x53852E42645E00E9;
const FRICTION: u64 = 0x080B82B65DBB2DCF;
const BEAUFORT: u64 = 0x077EC09603F21411;
const WAVES: u64 = 0x72311B09CC69CACF;
const CUTSCENE: u64 = 0x5729033625EDA6F2;
const LOADING: u64 = 0x6F9A64F38E2B40A7;
const FADED: u64 = 0x20D007B80AB8D37F;
const MINUS_ONE: u64 = u32::MAX as u64;

trait Game {
    fn request_fall(&self, _ped: Entity) -> bool {
        false
    }
    fn has(&self, id: u64) -> bool;
    fn vehicles(&self, _out: &mut [Entity]) -> usize {
        0
    }
    fn call(&self, id: u64, args: &[u64]) -> u64;
    fn entity_value(&self, id: u64, args: &[u64]) -> Entity;
    fn yes(&self, id: u64, args: &[u64]) -> bool {
        self.call(id, args) as u8 != 0
    }
    fn exists(&self, e: Entity) -> bool {
        e != [0; 2] && self.yes(EXISTS, &e)
    }
    fn driven_car(&self) -> Option<Entity>
    where
        Self: Sized,
    {
        let p = self.entity_value(PLAYER, &[]);
        if !self.exists(p) || self.yes(DEAD, &p) {
            return None;
        }
        let v = self.entity_value(USING, &[p[0], p[1], 0]);
        if !self.exists(v) || self.entity_value(SEAT, &[v[0], v[1], MINUS_ONE]) != p {
            return None;
        }
        (car_model(self, v) && self.yes(WHEELS, &v) && !self.yes(SUBMERGED, &v)).then_some(v)
    }
    fn friction(&self, v: Entity, factor: f32) {
        self.call(FRICTION, &[v[0], v[1], factor.to_bits().into()]);
    }
}
// Build 1.0.2.1: PED::_REQUEST_RAGDOLL_FOR_PED takes a two-cell ped and
// a descriptor, not the positional parameters from previous games.
// https://hexm.net/gta6-nativedb/ped/set_ped_to_ragdoll/
const REQUEST_FALL: u64 = 0x54B629567F80CD9A;
const FALL_ODDS: [u32; 6] = [0, 10, 25, 50, 75, 100];
#[repr(C, align(16))]
struct FallParams {
    kind: u32,
    min_ms: u32,
    max_ms: u32,
    reserved: [u32; 61],
}
impl FallParams {
    fn brief() -> Self {
        Self {
            kind: 0x4349E22B,
            min_ms: 650,
            max_ms: 1100,
            reserved: [0; 61],
        }
    }
}

impl Game for Api {
    fn request_fall(&self, ped: Entity) -> bool {
        // The script-thread call consumes the padded RELAX descriptor synchronously.
        // Leave the game in control of eligibility and recovery.
        let mut params = FallParams::brief();
        self.yes(
            REQUEST_FALL,
            &[ped[0], ped[1], std::ptr::from_mut(&mut params) as u64],
        )
    }
    fn vehicles(&self, out: &mut [Entity]) -> usize {
        Api::vehicles(self, out)
    }
    fn has(&self, id: u64) -> bool {
        self.has_native(id)
    }
    fn call(&self, id: u64, args: &[u64]) -> u64 {
        self.native(id, args)
    }
    fn entity_value(&self, id: u64, args: &[u64]) -> Entity {
        assert!(matches!(id, PLAYER | USING | SEAT | POS | VEL | CLOSEST));
        // SAFETY: these SDK signatures return two cells (Entity or Vector3). This runs on the script thread.
        unsafe { self.two_cells(id, args) }
    }
}

fn support(g: &impl Game, ids: &[u64]) -> bool {
    if let Some(id) = ids.iter().find(|&&id| !g.has(id)) {
        tracing::warn!("winter: missing native {id:#018x}, skipping dependent effect");
        return false;
    }
    true
}

#[derive(Default)]
struct Winter {
    supported: Option<(bool, bool, bool, bool)>,
    traffic: Traffic,
    steps: Steps,
    car: Option<Entity>,
    calm: bool,
    refresh_sea: bool,
}
impl Winter {
    #[cfg(test)]
    fn tick(&mut self, g: &impl Game, cover: bool, grip: u8, water: bool) {
        self.run(g, cover, grip, water, Motion::default());
    }
    fn run(&mut self, g: &impl Game, cover: bool, grip: u8, water: bool, m: Motion) {
        let factor = tire(grip);
        if !cover || m.foot == 0 {
            self.steps.reset();
        }
        if self.car.is_none()
            && self.traffic.adjusted.is_empty()
            && !self.calm
            && (!cover || (factor.is_none() && !water && m.npc == 0 && m.foot == 0))
        {
            self.traffic.nearby.clear();
            self.traffic.next = 0;
            return;
        }
        let (drive_ok, sea_ok, npc_ok, foot_ok) = *self.supported.get_or_insert_with(|| {
            let ready = support(g, &[LOADING, FADED, CUTSCENE]);
            (
                ready
                    && support(
                        g,
                        &[
                            PLAYER, USING, SEAT, EXISTS, DEAD, SUBMERGED, WHEELS, MODEL, CAR,
                            FRICTION,
                        ],
                    ),
                ready && support(g, &[BEAUFORT, WAVES]),
                ready
                    && support(
                        g,
                        &[
                            TIMER, PLAYER, POS, DEAD, EXISTS, SEAT, MODEL, CAR, HUMAN, MISSION,
                            WHEELS, SUBMERGED, FRICTION,
                        ],
                    ),
                ready
                    && support(
                        g,
                        &[
                            TIMER, PLAYER, DEAD, EXISTS, FOOT, AIR, FALL, JUMP, CLIMB, RAGDOLL,
                            SUBMERGED, INTERIOR, VALID_ROOM, VEL, SET_VEL, WALK, RUN, SPRINT,
                        ],
                    ),
            )
        });
        if !drive_ok && !sea_ok && !npc_ok && !foot_ok {
            return;
        }
        // Never resolve or modify entities while the world is being replaced.
        if g.yes(LOADING, &[]) || g.yes(FADED, &[]) {
            self.refresh_sea = self.calm;
            self.steps.reset();
            self.traffic.next = 0;
            return;
        }
        let active = cover && !g.yes(CUTSCENE, &[]);
        let next = if active && drive_ok && factor.is_some() {
            g.driven_car()
        } else {
            None
        };
        if self.car != next {
            if let Some(old) = self.car.filter(|&old| g.exists(old)) {
                g.friction(old, 1.0);
            }
            self.car = next;
            tracing::info!("winter: snow grip active = {}", next.is_some());
        }
        let npc = active && npc_ok && m.npc > 0;
        let walk = active && foot_ok && m.foot > 0;
        if npc || walk || !self.traffic.adjusted.is_empty() {
            let p = if npc || walk {
                g.entity_value(PLAYER, &[])
            } else {
                [0; 2]
            };
            let live = g.exists(p) && !g.yes(DEAD, &p);
            let now = if live { g.call(TIMER, &[]) as u32 } else { 0 };
            self.traffic
                .update(g, p, now, if live && npc { tire(m.npc) } else { None });
            if live && walk {
                self.steps.tick(g, p, now, m.foot, m.chance, m.fall)
            } else {
                self.steps.reset();
            }
        } else {
            self.steps.reset();
            self.traffic.next = 0;
        }
        // Refresh on each driving frame so the override also works for frame-local handling.
        if let (Some(v), Some(f)) = (next, factor) {
            g.friction(v, f);
        }
        let calm = active && sea_ok && water;
        if self.calm != calm || self.refresh_sea {
            self.refresh_sea = false;
            // Beaufort 0 (glassy calm), or -1 and disabled for weather control.
            g.call(BEAUFORT, if calm { &[0, 1] } else { &[MINUS_ONE, 0] });
            let amplitude: f32 = if calm { 0.06 } else { 1.0 };
            g.call(WAVES, &[amplitude.to_bits().into()]);
            self.calm = calm;
            tracing::info!("winter: icy water active = {calm}");
        }
    }
}

static STATE: Mutex<Option<Winter>> = Mutex::new(None);
pub(crate) fn frame(api: &Api) {
    let Ok(mut state) = STATE.try_lock() else {
        return;
    };
    state.get_or_insert_default().run(
        api,
        native::winter_ready() && s::value(s::SNOW_GROUND) != 0,
        s::value(s::SNOW_GRIP),
        s::value(s::ICY_WATER) != 0,
        Motion {
            npc: s::value(s::NPC_GRIP),
            foot: s::value(s::FOOT_SLIP),
            chance: s::value(s::SLIP_CHANCE),
            fall: s::value(s::FALL_CHANCE),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    const P: Entity = [0, 7];
    const V: Entity = [12, 4];
    struct Fake {
        vehicle: Entity,
        driver: Entity,
        missing: u64,
        flags: Vec<u64>,
        gone: Entity,
        calls: RefCell<Vec<(u64, Vec<u64>)>>,
    }
    impl Default for Fake {
        fn default() -> Self {
            Self {
                vehicle: V,
                driver: P,
                missing: 0,
                flags: vec![WHEELS],
                gone: [0; 2],
                calls: RefCell::default(),
            }
        }
    }
    impl Fake {
        fn writes(&self) -> Vec<(u64, Vec<u64>)> {
            self.calls
                .take()
                .into_iter()
                .filter(|(id, _)| matches!(*id, FRICTION | BEAUFORT | WAVES))
                .collect()
        }
    }
    impl Game for Fake {
        fn has(&self, id: u64) -> bool {
            id != self.missing
        }
        fn call(&self, id: u64, a: &[u64]) -> u64 {
            assert_ne!(id, self.missing);
            self.calls.borrow_mut().push((id, a.to_vec()));
            match id {
                EXISTS => u64::from(a != self.gone),
                MODEL => 0xFFFF_FFFF_1234_5678,
                CAR => u64::from(a == [0xFFFF_FFFF_1234_5678]),
                _ => u64::from(self.flags.contains(&id)),
            }
        }
        fn entity_value(&self, id: u64, a: &[u64]) -> Entity {
            match id {
                PLAYER => P,
                USING => {
                    assert_eq!(a, [0, 7, 0]);
                    self.vehicle
                }
                SEAT => {
                    assert_eq!(a, [self.vehicle[0], self.vehicle[1], MINUS_ONE]);
                    self.driver
                }
                _ => unreachable!(),
            }
        }
    }
    fn grip(v: Entity, factor: f32) -> (u64, Vec<u64>) {
        (FRICTION, vec![v[0], v[1], factor.to_bits().into()])
    }
    #[test]
    fn disabled_or_no_cover_never_calls_game() {
        let (mut w, g) = (Winter::default(), Fake::default());
        w.tick(&g, true, 0, false);
        w.tick(&g, false, 1, true);
        w.tick(&g, true, 255, false);
        assert!(g.calls.borrow().is_empty());
        assert!(w.supported.is_none());
    }
    #[test]
    fn levels_change_and_old_car_is_restored_first() {
        let (mut w, mut g) = (Winter::default(), Fake::default());
        for (i, f) in [(1, 0.9), (2, 0.8), (3, 0.7), (4, 0.6), (6, 0.4), (8, 0.2)] {
            w.tick(&g, true, i, false);
            assert_eq!(g.writes(), [grip(V, f)]);
        }
        g.vehicle = [12, 5];
        w.tick(&g, true, 1, false);
        assert_eq!(g.writes(), [grip(V, 1.0), grip(g.vehicle, 0.9)]);
        g.driver = [0, 8];
        w.tick(&g, true, 1, false);
        assert_eq!(g.writes(), [grip(g.vehicle, 1.0)]);
        w.tick(&g, true, 1, false);
        assert!(g.writes().is_empty());
    }
    #[test]
    fn exit_disabling_cover_and_invalid_handles() {
        let (mut w, mut g) = (Winter::default(), Fake::default());
        for (cover, level, vehicle) in [(false, 1, V), (true, 0, V), (true, 1, [0, 0])] {
            g.vehicle = V;
            w.tick(&g, true, 1, false);
            g.vehicle = vehicle;
            w.tick(&g, cover, level, false);
            assert_eq!(g.writes(), [grip(V, 0.9), grip(V, 1.)]);
        }
        g.vehicle = V;
        w.tick(&g, true, 1, false);
        g.gone = V;
        w.tick(&g, false, 0, false);
        assert_eq!(g.writes(), [grip(V, 0.9)]);
    }
    #[test]
    fn excluded_states_leave_handling_alone() {
        for flags in [
            vec![],
            vec![WHEELS, SUBMERGED],
            vec![WHEELS, DEAD],
            vec![WHEELS, CUTSCENE],
            vec![WHEELS, LOADING],
            vec![WHEELS, FADED],
        ] {
            let g = Fake {
                flags,
                ..Default::default()
            };
            Winter::default().tick(&g, true, 2, false);
            assert!(g.writes().is_empty());
        }
    }
    #[test]
    fn sea_changes_only_on_transition_and_is_independent_of_grip() {
        let (mut w, mut g) = (
            Winter::default(),
            Fake {
                missing: CAR,
                ..Default::default()
            },
        );
        w.tick(&g, true, 2, true);
        w.tick(&g, true, 2, true);
        assert_eq!(
            g.writes(),
            [
                (BEAUFORT, vec![0, 1]),
                (WAVES, vec![0.06f32.to_bits().into()])
            ]
        );
        g.flags.push(LOADING);
        w.tick(&g, false, 0, false);
        assert!(g.writes().is_empty());
        g.flags.clear();
        w.tick(&g, false, 0, true);
        w.tick(&g, false, 0, true);
        assert_eq!(
            g.writes(),
            [
                (BEAUFORT, vec![MINUS_ONE, 0]),
                (WAVES, vec![1f32.to_bits().into()])
            ]
        );
    }
    #[test]
    fn reapply_water_once_after_loading() {
        let (mut w, mut g) = (Winter::default(), Fake::default());
        w.tick(&g, true, 0, true);
        let first = g.writes();
        assert_eq!(first.len(), 2);
        g.flags.push(LOADING);
        w.tick(&g, true, 0, true);
        assert!(g.writes().is_empty());
        g.flags.clear();
        w.tick(&g, true, 0, true);
        w.tick(&g, true, 0, true);
        assert_eq!(g.writes(), first);
    }
    #[test]
    fn unavailable_wave_control_cannot_partially_override_ocean() {
        let g = Fake {
            missing: WAVES,
            ..Default::default()
        };
        Winter::default().tick(&g, true, 3, true);
        assert_eq!(g.writes(), [grip(V, 0.7)]);
    }
}

// Native time counts only simulation time. Never integrate elapsed wall time across a pause.
const TIMER: u64 = 0x582C0998B0981713;
const POS: u64 = 0x6C660BB25792A0F9;
const CLOSEST: u64 = 0xC9BAE7E4AD0BA2FC;
const HUMAN: u64 = 0x73934974EDACB3CB;
const MISSION: u64 = 0xB24B442EEC7E6F09;
const INTERIOR: u64 = 0xA89B909E4BE89767;
const VALID_ROOM: u64 = 0xA6086093FE83E4CE;
const FOOT: u64 = 0x4C80A64DFE011982;
const AIR: u64 = 0xB68DFF497791C813;
const FALL: u64 = 0x0E3B205C046D5EFD;
const JUMP: u64 = 0xFF5F4068312543A6;
const CLIMB: u64 = 0xB74019DCAC1734B0;
const RAGDOLL: u64 = 0xA7E3A4AAB81B1688;
const WALK: u64 = 0xD464F8E521B3E7B4;
const RUN: u64 = 0xE890D75D3AD79003;
const SPRINT: u64 = 0xD3F03E97A81BA832;
const VEL: u64 = 0x27306B56B7FA2D4E;
const SET_VEL: u64 = 0x91692E90E3664484;

fn pack(v: [f32; 3]) -> [u64; 2] {
    [
        u64::from(v[0].to_bits()) | (u64::from(v[1].to_bits()) << 32),
        u64::from(v[2].to_bits()),
    ]
}
fn vector(g: &impl Game, id: u64, e: Entity) -> Option<[f32; 3]> {
    let [a, b] = g.entity_value(id, &[e[0], e[1], if id == VEL { MINUS_ONE } else { 1 }]);
    let v = [a as u32, (a >> 32) as u32, b as u32].map(f32::from_bits);
    v.iter()
        .all(|n| n.is_finite() && n.abs() < 50000.)
        .then_some(v)
}
fn tire(index: u8) -> Option<f32> {
    if (1..=8).contains(&index) {
        Some((10 - index) as f32 / 10.)
    } else {
        None
    }
}
fn car_model(g: &impl Game, v: Entity) -> bool {
    // The LARP bridge uses the complete 64-bit model ID. Older loaders can return 32 bits.
    let m = g.call(MODEL, &v);
    m != 0 && g.yes(CAR, &[m])
}
#[derive(Default)]
struct Traffic {
    next: u32,
    nearby: Vec<Entity>,
    adjusted: Vec<Entity>,
    warned: bool,
}
impl Traffic {
    fn scan(&mut self, g: &impl Game, p: Entity) {
        self.nearby.clear();
        let Some([x, y, z]) = vector(g, POS, p) else {
            return;
        };
        let mut pool = [[0u64; 2]; 256];
        let mut count = g.vehicles(&mut pool).min(pool.len());
        // Some VISE bridges expose the vehicle listing function but cannot enumerate the world.
        if count == 0 && g.has(CLOSEST) {
            for dx in [-26., 0., 26.] {
                for dy in [-26., 0., 26.] {
                    let [a, b] = pack([x + dx, y + dy, z]);
                    let v = g.entity_value(CLOSEST, &[a, b, 25f32.to_bits().into(), 0, 70]);
                    if v != [0, 0] && !pool[..count].contains(&v) {
                        pool[count] = v;
                        count += 1;
                    }
                }
            }
        }
        let mut ranked = Vec::new();
        for &v in &pool[..count] {
            if !g.exists(v) {
                continue;
            }
            let Some([a, b, c]) = vector(g, POS, v) else {
                continue;
            };
            let d = (a - x).powi(2) + (b - y).powi(2) + (c - z).powi(2);
            if d < 58. * 58. && (z - c).abs() < 9. && car_model(g, v) && !g.yes(MISSION, &v) {
                let driver = g.entity_value(SEAT, &[v[0], v[1], MINUS_ONE]);
                if driver != p && g.exists(driver) && !g.yes(HUMAN, &driver) {
                    ranked.push((d, v));
                }
            }
        }
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.nearby
            .extend(ranked.into_iter().take(12).map(|(_, v)| v));
        if !self.warned && !self.nearby.is_empty() {
            self.warned = true;
            tracing::info!("winter: NPC cars nearby = {}", self.nearby.len());
        }
    }
    fn update(&mut self, g: &impl Game, p: Entity, now: u32, grip: Option<f32>) {
        if grip.is_none() {
            self.nearby.clear();
            self.next = 0;
        } else if self.next == 0 || now.wrapping_sub(self.next) as i32 >= 0 {
            self.scan(g, p);
            self.next = now.wrapping_add(480);
        }
        let mut next = Vec::new();
        if let Some(f) = grip {
            for &v in &self.nearby {
                if !g.exists(v) {
                    continue;
                }
                let driver = g.entity_value(SEAT, &[v[0], v[1], MINUS_ONE]);
                if driver == p
                    || !g.exists(driver)
                    || g.yes(HUMAN, &driver)
                    || g.yes(DEAD, &driver)
                    || !g.yes(WHEELS, &v)
                    || g.yes(SUBMERGED, &v)
                    || g.yes(MISSION, &v)
                {
                    continue;
                }
                g.friction(v, f);
                next.push(v);
            }
        }
        for &v in &self.adjusted {
            if !next.contains(&v) && g.exists(v) {
                g.friction(v, 1.);
            }
        }
        self.adjusted = next;
    }
}

#[derive(Default)]
struct Steps {
    ped: Entity,
    last: Option<u32>,
    walking: u32,
    random: u32,
    fall_pending: bool,
    remaining: u32,
    duration: u32,
    drift: [f32; 2],
    origin: [f32; 2],
}
impl Steps {
    fn reset(&mut self) {
        self.fall_pending = false;
        self.last = None;
        self.walking = 0;
        self.remaining = 0;
    }
    fn tick(&mut self, g: &impl Game, p: Entity, now: u32, strength: u8, chance: u8, fall: u8) {
        if p != self.ped {
            self.reset();
            self.ped = p;
        }
        let delta = self.last.replace(now).map_or(0, |t| now.wrapping_sub(t));
        if delta > 250 {
            self.remaining = 0;
            return;
        }
        if !g.yes(FOOT, &p)
            || [AIR, FALL, JUMP, CLIMB, RAGDOLL, SUBMERGED]
                .iter()
                .any(|id| g.yes(*id, &p))
        {
            self.reset();
            return;
        }
        let room = g.call(INTERIOR, &p) as u32;
        if room != 0 && room != u32::MAX && g.yes(VALID_ROOM, &[room.into()]) {
            self.reset();
            return;
        }
        let Some([x, y, z]) = vector(g, VEL, p) else {
            self.reset();
            return;
        };
        let speed = x.hypot(y);
        if !(0.65..=8.5).contains(&speed) || z.abs() > 0.85 {
            self.remaining = 0;
            return;
        }
        if self.remaining == 0 {
            if ![WALK, RUN, SPRINT].iter().any(|id| g.yes(*id, &p)) {
                return;
            }
            self.walking += delta;
            if self.walking < 5000 {
                return;
            }
            self.walking = 0;
            if self.random == 0 {
                self.random = now | 1;
            }
            self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
            let odds = [10, 25, 50, 75][usize::from(chance.min(3))];
            if (self.random >> 8) % 100 >= odds {
                return;
            }
            let level = f32::from(strength.min(4));
            let side = if self.random & 0x80000000 == 0 {
                1.
            } else {
                -1.
            };
            let lateral = side * level * 0.43 / speed;
            self.origin = [x, y];
            self.drift = [
                x * (1. + 0.036 * level) - y * lateral,
                y * (1. + 0.036 * level) + x * lateral,
            ];
            self.duration = 140 + u32::from(strength.min(4)) * 100;
            self.remaining = self.duration;
            let odds = FALL_ODDS.get(usize::from(fall)).copied().unwrap_or(0);
            self.random = self.random.wrapping_mul(1664525).wrapping_add(1013904223);
            self.fall_pending = odds > 0 && (self.random >> 8) % 100 < odds;
            tracing::info!("winter: slip on foot, level {}", strength);
        }
        // One short sideways drift with a fixed target, never cumulative acceleration.
        if x * self.origin[0] + y * self.origin[1] <= 0. {
            self.remaining = 0;
            return;
        }
        // Let the player visibly slide before the possible fall. Ineligibility,
        // changing player, disabling snow or leaving the ground cancels the attempt.
        if fall == 0 {
            self.fall_pending = false;
        }
        if self.fall_pending && self.remaining <= self.duration * 2 / 3 {
            self.fall_pending = false;
            if g.has(REQUEST_FALL) {
                if g.request_fall(p) {
                    tracing::info!("winter: short fall after slip accepted");
                    self.reset();
                    return;
                }
                tracing::info!("winter: game declined fall, continue slide");
            } else {
                tracing::warn!("winter: fall native unavailable, continue slide");
            }
        }
        let t = self.remaining as f32 / self.duration as f32;
        let [a, b] = pack([x + (self.drift[0] - x) * t, y + (self.drift[1] - y) * t, z]);
        g.call(SET_VEL, &[p[0], p[1], a, b]);
        self.remaining = self.remaining.saturating_sub(delta);
    }
}
#[derive(Clone, Copy, Default)]
struct Motion {
    npc: u8,
    foot: u8,
    chance: u8,
    fall: u8,
}

#[cfg(test)]
mod mobility {
    use super::*;
    use std::cell::RefCell;
    const ME: Entity = [100, 1];
    const NPC: Entity = [101, 2];
    const AUTO: Entity = [201, 3];
    struct Sim {
        driver: Entity,
        now: u32,
        outside: bool,
        flags: Vec<u64>,
        writes: RefCell<Vec<(u64, Vec<u64>)>>,
    }
    impl Default for Sim {
        fn default() -> Self {
            Self {
                driver: NPC,
                now: 0,
                outside: true,
                flags: vec![WHEELS, FOOT, WALK],
                writes: RefCell::default(),
            }
        }
    }
    impl Game for Sim {
        fn request_fall(&self, p: Entity) -> bool {
            self.writes.borrow_mut().push((REQUEST_FALL, p.to_vec()));
            true
        }
        fn vehicles(&self, out: &mut [Entity]) -> usize {
            out[0] = AUTO;
            1
        }
        fn has(&self, _: u64) -> bool {
            true
        }
        fn entity_value(&self, id: u64, a: &[u64]) -> Entity {
            match id {
                PLAYER => ME,
                SEAT => self.driver,
                POS => pack([1., 2., 3.]),
                VEL => {
                    assert_eq!(a[2], MINUS_ONE);
                    pack([2.0, 0., 0.12])
                }
                USING => {
                    if self.driver == ME {
                        AUTO
                    } else {
                        [0, 0]
                    }
                }
                _ => unreachable!(),
            }
        }
        fn call(&self, id: u64, a: &[u64]) -> u64 {
            match id {
                TIMER => self.now.into(),
                FRICTION | SET_VEL => {
                    self.writes.borrow_mut().push((id, a.to_vec()));
                    0
                }
                EXISTS | MODEL | CAR | VALID_ROOM => 1,
                HUMAN => (a == ME) as u64,
                INTERIOR => u64::from(!self.outside),
                _ => self.flags.contains(&id) as u64,
            }
        }
    }
    #[test]
    fn traffic_excludes_parked_mission_and_player_cars() {
        for d in [ME, [0; 2], NPC] {
            let mut s = Sim {
                driver: d,
                ..Sim::default()
            };
            if d == NPC {
                s.flags.push(MISSION);
            }
            Winter::default().run(
                &s,
                true,
                0,
                false,
                Motion {
                    npc: 4,
                    ..Default::default()
                },
            );
            assert!(s.writes.take().is_empty());
        }
    }
    #[test]
    fn driver_change_and_snow_off_restore_the_correct_grip() {
        let mut s = Sim::default();
        let mut w = Winter::default();
        let m = Motion {
            npc: 8,
            ..Default::default()
        };
        w.run(&s, true, 2, false, m);
        s.driver = ME;
        w.run(&s, true, 2, false, m);
        w.run(&s, false, 2, false, m);
        let got = s
            .writes
            .take()
            .into_iter()
            .map(|(id, v)| {
                assert_eq!(id, FRICTION);
                f32::from_bits(v[2] as u32)
            })
            .collect::<Vec<_>>();
        assert_eq!(got, [0.2, 1.0, 0.8, 1.0]);
    }
    #[test]
    fn traffic_restores_on_disable_and_driver_exit() {
        for exit in [true, false] {
            let mut s = Sim::default();
            let mut w = Winter::default();
            let mut m = Motion {
                npc: 5,
                ..Default::default()
            };
            w.run(&s, true, 0, false, m);
            if exit {
                s.driver = [0, 0];
            } else {
                m.npc = 0;
            }
            w.run(&s, true, 0, false, m);
            let writes = s.writes.take();
            assert_eq!(writes.len(), 2);
            assert_eq!(writes[1].1[2], u64::from(1f32.to_bits()));
        }
    }
    #[test]
    fn walking_slip_is_intermittent_bounded_and_preserves_vertical_speed() {
        let mut s = Sim::default();
        for level in 1..=4 {
            let mut steps = Steps {
                random: 1,
                ..Default::default()
            };
            for i in 0..50 {
                steps.tick(&s, ME, i * 100, level, 3, 0);
            }
            assert!(s.writes.borrow().is_empty());
            for i in 50..60 {
                steps.tick(&s, ME, i * 100, level, 3, 0);
            }
            let writes = s.writes.take();
            assert_eq!(writes.len(), level as usize + 2);
            for (id, v) in writes {
                assert_eq!(id, SET_VEL);
                assert_eq!(v[3], u64::from(0.12f32.to_bits()));
                assert!(f32::from_bits((v[2] >> 32) as u32).abs() <= level as f32 * 0.43 + 0.001);
            }
            s.flags.push(AIR);
            steps.tick(&s, ME, 6000, level, 3, 0);
            s.flags.pop();
            assert_eq!(steps.walking, 0);
        }
    }
    #[test]
    fn no_sliding_by_default_in_rooms_or_without_snow() {
        let mut s = Sim::default();
        for (out, cover, level) in [(true, true, 0), (false, true, 4), (true, false, 4)] {
            s.outside = out;
            let mut w = Winter::default();
            for i in 1..400 {
                s.now = i * 100;
                w.run(
                    &s,
                    cover,
                    0,
                    false,
                    Motion {
                        foot: level,
                        chance: 3,
                        fall: 5,
                        npc: 0,
                    },
                );
            }
            assert!(s.writes.take().is_empty());
        }
    }
    #[test]
    fn falling_requires_a_slip_and_respects_the_setting() {
        let g = Sim::default();
        for (chance, expected) in [(0, 0), (5, 1), (255, 0)] {
            let mut s = Steps {
                random: 1,
                ..Default::default()
            };
            for i in 0..=50 {
                s.tick(&g, ME, i * 100, 4, 3, chance);
            }
            assert_eq!(g.writes.take()[0].0, SET_VEL);
            for i in 51..=65 {
                s.tick(&g, ME, i * 100, 4, 3, chance);
            }
            let events = g.writes.take();
            assert_eq!(
                events.iter().filter(|(id, _)| *id == REQUEST_FALL).count(),
                expected
            );
            if expected == 1 {
                assert_eq!(events.last(), Some(&(REQUEST_FALL, ME.to_vec())));
            }
        }
    }

    #[test]
    fn cancel_fall_before_impact() {
        for flag in [AIR, FALL, JUMP, CLIMB, RAGDOLL, SUBMERGED, 0] {
            let mut g = Sim::default();
            let mut s = Steps {
                random: 1,
                ..Default::default()
            };
            for i in 0..=51 {
                s.tick(&g, ME, i * 100, 4, 3, 5);
            }
            assert!(s.fall_pending);
            g.flags.push(flag);
            s.tick(&g, ME, 5200, 4, 3, if flag == 0 { 0 } else { 5 });
            g.flags.pop();
            for i in 53..60 {
                s.tick(&g, ME, i * 100, 4, 3, 5);
            }
            assert!(g.writes.take().iter().all(|(id, _)| *id != REQUEST_FALL));
        }
    }
    #[test]
    fn fall_descriptor_and_menu_agree() {
        use crate::settings::{CHOICES, FALL_CHANCE};
        let p = FallParams::brief();
        assert_eq!(std::mem::size_of::<FallParams>(), 256);
        assert!(p.min_ms > 0 && p.min_ms < p.max_ms && p.max_ms < 2000);
        assert_eq!(CHOICES[FALL_CHANCE].choices.len(), FALL_ODDS.len());
        assert_eq!(FALL_ODDS[CHOICES[FALL_CHANCE].default as usize], 25);
    }
}
