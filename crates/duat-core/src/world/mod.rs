//! One hour of the night, advanced in fixed steps.

mod arms;
mod bosses;
mod event;
mod foes;
mod grid;
mod hazards;
mod player;
mod servants;
mod shots;
mod spawner;
mod tutor;

use std::collections::VecDeque;

use glam::Vec2;

pub use arms::{Arm, Swing};
pub use event::{BurstKind, Event, HitKind, Loot};
pub use foes::{Foe, Mood};
pub use hazards::{Ring, Stream, Threat, ThreatKind, Zone, ZoneKind};
pub use player::{DASH_COOLDOWN, Healing, Player};
pub use servants::Servant;
pub use shots::{Bolt, BoltLook, Shot, ShotMotion};
pub use spawner::Mark;
pub use tutor::{LIGHT_RADIUS, Lesson, Tutor};

use crate::content::difficulties::{self, DifficultyDef, difficulty};
use crate::content::foes::FoeKind;
use crate::content::heroes::{Gift, HeroId};
use crate::content::hours::{self, HourDef, Omen, PRACTICE};
use crate::content::jars::Jar;
use crate::content::relics::Power;
use crate::content::weapons::WeaponId;
use crate::rng::Rng;
use crate::stats::{Stat, Stats};
use grid::Grid;
use spawner::Spawner;

/// Steps per second. The simulation never sees a different time step.
pub const STEPS_PER_SECOND: u32 = 60;
pub const DT: f32 = 1.0 / STEPS_PER_SECOND as f32;

/// When the sun boat comes, as a share of the countdown.
const BOAT_VISITS: [f32; 2] = [0.12, 0.6];
/// Seconds from the call of the boss to the boat, and between two more visits.
const BOAT_WAITS: f32 = 5.0;
const BOAT_RETURNS: f32 = 30.0;

/// Seconds between the end of an hour and the next screen.
const DAWN_SECONDS: f32 = 1.7;
const FALL_SECONDS: f32 = 2.2;

/// What the player asks for in one step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Direction to walk. Longer vectors are cut to length one.
    pub steer: Vec2,
    /// Turns to sand and gathers again a few paces ahead.
    pub dash: bool,
}

/// A weapon in a slot. `rank` runs from 0 to 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Held {
    pub weapon: WeaponId,
    pub rank: u8,
}

/// Everything a mummy takes into an hour.
#[derive(Clone, Debug)]
pub struct Loadout {
    pub hero: HeroId,
    pub stats: Stats,
    pub arms: Vec<Held>,
    pub powers: [u8; Power::COUNT],
    /// Powers that each canopic jar grants, zero to two.
    pub jar_powers: [u8; 4],
    /// Deaths that the hero can still survive in this run.
    pub lives: u8,
}

impl Loadout {
    pub fn has(&self, power: Power) -> bool {
        self.powers[power as usize] > 0
    }

    pub fn jar(&self, jar: Jar, power: u8) -> bool {
        self.jar_powers[jar as usize] >= power
    }

    pub fn gift(&self) -> Gift {
        self.hero.def().gift
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Fight,
    /// The hour is over. Foes are sand and loot flies to the mummy.
    Dawning(f32),
    Fallen(f32),
    Done,
}

/// What the run takes out of the hour.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gains {
    pub gold: i32,
    pub ka: f32,
    pub chests: u8,
    pub slain: u32,
    pub foes: Vec<(FoeKind, u32)>,
    pub ammit_slain: bool,
    pub ankh_broken: bool,
    pub damage: Vec<f32>,
    pub health_lost: f32,
    /// Health restored, by its source.
    pub healed: [f32; Healing::COUNT],
}

/// The boat of the sun. Standing in its light speeds attacks and mends linen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Barque {
    pub pos: Vec2,
    pub prev: Vec2,
    pub radius: f32,
    /// Zero when it is not in the arena, one at full light.
    pub glow: f32,
    age: f32,
    span: f32,
    from: Vec2,
    heading: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pickup {
    pub loot: Loot,
    pub pos: Vec2,
    pub prev: Vec2,
    pub age: f32,
    /// Speed toward the mummy once it is caught.
    pull: f32,
}

/// Linen torn off by a hit. Walking over it gives part of the health back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scrap {
    pub pos: Vec2,
    pub prev: Vec2,
    pub amount: f32,
    pub age: f32,
    pub span: f32,
}

#[derive(Clone, Debug)]
pub struct World {
    pub hour: u8,
    pub time: f32,
    /// Time at which the boss comes. The practice yard sets it late.
    pub seconds: f32,
    pub phase: Phase,
    /// The arena is the rectangle from `-half` to `half`.
    pub half: Vec2,
    pub load: Loadout,
    pub player: Player,
    pub arms: Vec<Arm>,
    pub servants: Vec<Servant>,
    pub foes: Vec<Foe>,
    pub shots: Vec<Shot>,
    pub bolts: Vec<Bolt>,
    pub zones: Vec<Zone>,
    pub threats: Vec<Threat>,
    pub rings: Vec<Ring>,
    pub marks: Vec<Mark>,
    pub pickups: Vec<Pickup>,
    pub scraps: Vec<Scrap>,
    pub streams: Vec<Stream>,
    pub barque: Barque,
    pub wind: Vec2,
    /// Seconds left of the darkness that Apep brings.
    pub eclipse: f32,
    pub gains: Gains,
    /// What happened in the last step. Every step starts with an empty list.
    pub events: Vec<Event>,
    def: &'static HourDef,
    tutor: Option<Tutor>,
    difficulty: &'static DifficultyDef,
    rng: Rng,
    grid: Grid,
    spawner: Spawner,
    /// Path of the head of Apep, newest first. The coils follow it.
    trail: VecDeque<Vec2>,
    next_id: u32,
    clocks: Clocks,
    /// Health that Life steal may still restore. It fills up again slowly.
    steal_left: f32,
}

/// Timers of the relic powers.
#[derive(Clone, Debug, Default)]
struct Clocks {
    spit: f32,
    tempest: f32,
    storm: f32,
    pits: f32,
    feast: f32,
}

impl World {
    /// `ammit` sends the eater of hearts into this hour.
    pub fn new(hour: u8, number: u8, load: Loadout, ammit: bool, mut rng: Rng) -> Self {
        let def = hours::hour(hour);
        let difficulty = difficulty(number);
        let half = match hour {
            0..=3 => Vec2::new(700.0, 470.0),
            4..=8 => Vec2::new(780.0, 520.0),
            _ => Vec2::new(860.0, 570.0),
        };
        let spawner = Spawner::new(hour, def, difficulty, ammit, &mut rng);
        let streams = if def.omen == Some(Omen::Flood) {
            hazards::lay_streams(half, &mut rng)
        } else {
            Vec::new()
        };
        let mut world = Self::empty(hour, def, difficulty, half, load, rng);
        world.spawner = spawner;
        world.streams = streams;
        world.call_servants();
        world
    }

    /// The yard of the tutorial. Its clock stands still until the last lesson.
    pub fn practice(load: Loadout, rng: Rng) -> Self {
        let half = Vec2::new(560.0, 380.0);
        let mut world = Self::empty(1, &PRACTICE, &difficulties::PRACTICE, half, load, rng);
        world.seconds = f32::INFINITY;
        world.tutor = Some(Tutor::new(Lesson::Walk));
        world
    }

    fn empty(
        hour: u8,
        def: &'static HourDef,
        difficulty: &'static DifficultyDef,
        half: Vec2,
        load: Loadout,
        rng: Rng,
    ) -> Self {
        Self {
            hour,
            time: 0.0,
            seconds: def.seconds,
            phase: Phase::Fight,
            half,
            player: Player::new(&load),
            arms: arms::seat_arms(&load),
            servants: Vec::new(),
            foes: Vec::new(),
            shots: Vec::new(),
            bolts: Vec::new(),
            zones: Vec::new(),
            threats: Vec::new(),
            rings: Vec::new(),
            marks: Vec::new(),
            pickups: Vec::new(),
            scraps: Vec::new(),
            streams: Vec::new(),
            barque: Barque::hidden(),
            wind: Vec2::ZERO,
            eclipse: 0.0,
            gains: Gains { damage: vec![0.0; load.arms.len()], ..Gains::default() },
            events: Vec::new(),
            load,
            def,
            tutor: None,
            difficulty,
            rng,
            grid: Grid::default(),
            spawner: Spawner::asleep(),
            trail: VecDeque::new(),
            next_id: 1,
            clocks: Clocks::default(),
            steal_left: 1.0,
        }
    }

    pub fn def(&self) -> &'static HourDef {
        self.def
    }

    /// Seconds until the boss comes.
    pub fn seconds_left(&self) -> f32 {
        (self.seconds - self.time).max(0.0)
    }

    /// The clock ran out. The boss of the hour fights, or it is about to rise.
    pub fn is_boss_time(&self) -> bool {
        self.def.boss.is_some() && self.time >= self.seconds
    }

    pub fn is_done(&self) -> bool {
        self.phase == Phase::Done
    }

    pub fn boss(&self) -> Option<&Foe> {
        self.foes.iter().find(|foe| foe.kind.def().boss && foe.kind != FoeKind::ApepCoil)
    }

    /// True when the mummy unravelled in this hour.
    pub fn is_lost(&self) -> bool {
        self.player.health <= 0.0
    }

    pub fn step(&mut self, input: Input) {
        self.events.clear();
        self.remember_positions();
        match &mut self.phase {
            Phase::Fight => self.fight(input),
            Phase::Dawning(left) => {
                *left -= DT;
                if *left <= 0.0 {
                    self.gather_all();
                    self.phase = Phase::Done;
                    return;
                }
                self.move_player(input);
                self.move_loot(true);
                self.move_barque();
            }
            Phase::Fallen(left) => {
                *left -= DT;
                if *left <= 0.0 {
                    self.phase = Phase::Done;
                    return;
                }
                self.move_bolts();
            }
            Phase::Done => {}
        }
    }

    fn fight(&mut self, input: Input) {
        self.time += DT;
        self.steal_left = (self.steal_left + STEAL_PER_SECOND * DT).min(1.0);
        self.eclipse = (self.eclipse - DT).max(0.0);
        self.move_barque();
        self.move_player(input);
        self.spawn();
        let mut grid = std::mem::take(&mut self.grid);
        grid.rebuild(self.half, self.foes.iter().map(|foe| foe.pos));
        self.grid = grid;
        self.drive_arms();
        self.drive_servants();
        self.move_shots();
        self.drive_foes();
        self.move_bolts();
        self.run_hazards();
        self.run_powers();
        self.move_loot(false);
        self.bury_the_slain();
        self.teach();
        // A boss ends its hour itself, when it falls.
        let timed = self.def.boss.is_none();
        if self.phase == Phase::Fight && timed && self.time >= self.seconds {
            self.end_hour();
        }
    }

    fn remember_positions(&mut self) {
        self.player.prev = self.player.pos;
        self.barque.prev = self.barque.pos;
        for arm in &mut self.arms {
            arm.prev = arm.pos;
        }
        for foe in &mut self.foes {
            foe.prev = foe.pos;
        }
        for shot in &mut self.shots {
            shot.prev = shot.pos;
        }
        for bolt in &mut self.bolts {
            bolt.prev = bolt.pos;
        }
        for servant in &mut self.servants {
            servant.prev = servant.pos;
        }
        for pickup in &mut self.pickups {
            pickup.prev = pickup.pos;
        }
        for scrap in &mut self.scraps {
            scrap.prev = scrap.pos;
        }
    }

    /// Turns every living foe to sand and lets the loot fly.
    fn end_hour(&mut self) {
        for foe in self.foes.drain(..) {
            self.events.push(Event::Crumbled { kind: foe.kind, at: foe.pos, radius: foe.radius });
        }
        self.shots.clear();
        self.bolts.clear();
        self.threats.clear();
        self.rings.clear();
        self.marks.clear();
        self.zones.clear();
        self.eclipse = 0.0;
        self.wind = Vec2::ZERO;
        self.events.push(Event::HourEnds);
        self.phase = Phase::Dawning(DAWN_SECONDS);
    }

    fn fresh_id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    fn clamp(&self, at: Vec2, margin: f32) -> Vec2 {
        let limit = self.half - Vec2::splat(margin);
        at.clamp(-limit, limit)
    }

    /// The mummy stands in the light of the sun boat.
    fn in_sunlight(&self) -> bool {
        let barque = &self.barque;
        barque.glow > 0.3 && barque.pos.distance(self.player.pos) < barque.radius
    }

    /// Strength of the sun on the mummy, from zero to one, or two for Merit.
    pub fn sunlight(&self) -> f32 {
        let horizon = self.load.has(Power::HorizonLight) && self.time < 12.0;
        let base: f32 = if self.in_sunlight() || horizon {
            1.0
        } else if self.load.has(Power::CarriedLight) {
            0.5
        } else {
            0.0
        };
        if self.load.gift() == Gift::Lamplighter { base * 2.0 } else { base }
    }

    fn move_barque(&mut self) {
        let barque = &mut self.barque;
        if barque.glow > 0.0 || barque.age > 0.0 {
            barque.age += DT;
            let along = barque.age / barque.span;
            let reach = (self.half.x + 260.0) * 2.0;
            let sway = Vec2::new(0.0, (along * 9.0).sin() * 46.0);
            barque.pos = barque.from + Vec2::new(barque.heading * reach * along, 0.0) + sway;
            let fade = (along.min(1.0 - along) * barque.span).clamp(0.0, 1.0);
            barque.glow = if self.eclipse > 0.0 { 0.0 } else { fade };
            if along >= 1.0 {
                *barque = Barque::hidden();
            }
            return;
        }
        if self.tutor.is_some() {
            // It comes when the lesson needs it.
            return;
        }
        let late = self.time - self.seconds - BOAT_WAITS;
        let due = if late >= 0.0 {
            late % BOAT_RETURNS < DT
        } else {
            BOAT_VISITS.iter().any(|visit| {
                let at = visit * self.seconds;
                self.time >= at && self.time < at + DT
            })
        };
        if due {
            let heading = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
            let y = self.rng.range(-0.5, 0.5) * self.half.y;
            self.call_barque(heading, y);
        }
    }

    /// Sends the sun boat through the arena along a height.
    fn call_barque(&mut self, heading: f32, y: f32) {
        let slow = if self.load.has(Power::SlowBarque) { 1.6 } else { 1.0 };
        let wide = if self.load.gift() == Gift::Lamplighter { 1.4 } else { 1.0 };
        let from = Vec2::new(-heading * (self.half.x + 260.0), y);
        self.barque = Barque {
            pos: from,
            prev: from,
            radius: 165.0 * wide,
            glow: 0.0,
            age: DT,
            span: 13.0 * slow,
            from,
            heading,
        };
        self.events.push(Event::BarqueComes);
    }

    fn drop_loot(&mut self, loot: Loot, at: Vec2) {
        let pos = at + self.rng.ring(4.0, 26.0);
        let pos = self.clamp(pos, 16.0);
        self.pickups.push(Pickup { loot, pos, prev: at, age: 0.0, pull: 0.0 });
    }

    /// Drops rings that add up to `amount`, in as few pieces as the values allow.
    fn drop_gold(&mut self, mut amount: i32, at: Vec2) {
        for value in [20, 5, 1] {
            while amount >= value {
                self.drop_loot(Loot::Gold(value), at);
                amount -= value;
            }
        }
    }

    fn move_loot(&mut self, all: bool) {
        let target = self.player.pos;
        let far = if self.load.jar(Jar::Qebehsenuef, 1) { 2.0 } else { 1.0 };
        let catch = if all { f32::INFINITY } else { 92.0 * far };
        let mut index = 0;
        while index < self.pickups.len() {
            let pickup = &mut self.pickups[index];
            pickup.age += DT;
            let to = target - pickup.pos;
            let distance = to.length();
            if pickup.pull > 0.0 || (distance < catch && pickup.age > 0.25) {
                pickup.pull = (pickup.pull + 1500.0 * DT).clamp(160.0, 1400.0);
                let travel = pickup.pull * DT;
                if distance <= travel + 14.0 {
                    let taken = *pickup;
                    self.pickups.swap_remove(index);
                    self.take(taken);
                    continue;
                }
                pickup.pos += to / distance * travel;
            }
            index += 1;
        }
        self.move_scraps(far);
    }

    fn move_scraps(&mut self, far: f32) {
        let target = self.player.pos;
        let crawl = self.load.has(Power::ScrapsReturn);
        let mut index = 0;
        while index < self.scraps.len() {
            let scrap = &mut self.scraps[index];
            scrap.age += DT;
            let to = target - scrap.pos;
            let distance = to.length();
            if (crawl && scrap.age > 0.5) || (scrap.age > 0.3 && distance < 46.0 * far) {
                scrap.pos += to.normalize_or_zero() * (240.0 * DT).min(distance);
            }
            if distance < 30.0 && scrap.age > 0.3 {
                let amount = scrap.amount;
                self.scraps.swap_remove(index);
                self.rewrap(amount);
                continue;
            }
            if scrap.age >= scrap.span {
                self.scraps.swap_remove(index);
                continue;
            }
            index += 1;
        }
    }

    fn take(&mut self, pickup: Pickup) {
        match pickup.loot {
            Loot::Gold(value) => self.gains.gold += value,
            Loot::Bread => self.heal(4.0, Healing::Bread),
            Loot::Chest => self.gains.chests = self.gains.chests.saturating_add(1),
        }
        self.events.push(Event::Picked { loot: pickup.loot, at: pickup.pos });
    }

    fn gather_all(&mut self) {
        while let Some(pickup) = self.pickups.pop() {
            self.take(pickup);
        }
    }

    /// Damage factor from the state of the mummy, on top of the stats.
    fn fury(&self) -> f32 {
        let full = self.player.health / self.player.max_health;
        let mut fury = 1.0;
        if self.load.gift() == Gift::Unravelled {
            fury += 1.0 - full.clamp(0.0, 1.0);
        }
        if self.load.has(Power::FullHealthPower) && full > 0.8 {
            fury *= 1.2;
        }
        fury
    }

    /// Attack speed factor, with the sun and the lotus.
    fn attack_speed(&self) -> f32 {
        let lotus = if self.player.lotus > 0.0 { 0.3 } else { 0.0 };
        self.load.stats.attack_speed_factor() * (1.0 + 0.25 * self.sunlight() + lotus)
    }

    fn range(&self) -> f32 {
        self.load.stats.range_factor()
    }

    fn magic(&self) -> f32 {
        self.load.stats.power(Stat::Magic) * self.fury()
    }

    fn strength(&self) -> f32 {
        self.load.stats.power(Stat::Strength) * self.fury()
    }
}

const STEAL_PER_SECOND: f32 = 0.5;

impl Barque {
    fn hidden() -> Self {
        Self {
            pos: Vec2::new(0.0, -5000.0),
            prev: Vec2::new(0.0, -5000.0),
            radius: 0.0,
            glow: 0.0,
            age: 0.0,
            span: 1.0,
            from: Vec2::ZERO,
            heading: 1.0,
        }
    }

    pub fn is_here(&self) -> bool {
        self.age > 0.0
    }

    /// One when it sails to the right, minus one when it sails to the left.
    pub fn heading(&self) -> f32 {
        self.heading
    }
}

/// Signed difference between two angles, in `-PI..=PI`.
pub(crate) fn angle_between(from: f32, to: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let turn = (to - from).rem_euclid(TAU);
    if turn > PI { turn - TAU } else { turn }
}

/// Distance from a point to the segment between `a` and `b`.
pub(crate) fn distance_to_segment(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let along = b - a;
    let length = along.length_squared();
    let t = if length > 0.0 { ((point - a).dot(along) / length).clamp(0.0, 1.0) } else { 0.0 };
    point.distance(a + along * t)
}
