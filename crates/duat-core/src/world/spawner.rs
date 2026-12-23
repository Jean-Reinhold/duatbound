//! Decides who comes out of the sand, when, and where.

use glam::Vec2;

use super::foes::Foe;
use super::{DT, Event, World};
use crate::content::difficulties::DifficultyDef;
use crate::content::foes::FoeKind;
use crate::content::hours::HourDef;
use crate::rng::Rng;

/// Seconds between the mark in the sand and the foe.
const MARK_SECONDS: f32 = 0.85;
const BOSS_MARK_SECONDS: f32 = 1.6;

/// A place where a foe is about to rise.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    pub kind: FoeKind,
    pub at: Vec2,
    pub gilded: bool,
    pub age: f32,
    pub delay: f32,
}

#[derive(Clone, Debug)]
pub(super) struct Spawner {
    wait: f32,
    /// Times of the gilded foes, latest first.
    gilded: Vec<f32>,
    /// Bosses that still have to come, with their time.
    bosses: Vec<(FoeKind, f32)>,
}

impl Spawner {
    pub fn new(
        hour: u8,
        def: &HourDef,
        difficulty: &DifficultyDef,
        ammit: bool,
        rng: &mut Rng,
    ) -> Self {
        let extra = if hour > 1 && def.boss.is_none() { difficulty.extra_elites } else { 0 };
        let mut gilded: Vec<f32> =
            (0..def.elites + extra).map(|_| rng.range(0.2, 0.75) * def.seconds).collect();
        gilded.sort_by(|a, b| b.total_cmp(a));
        let mut bosses: Vec<(FoeKind, f32)> =
            def.boss.map(|kind| (kind, 1.2)).into_iter().collect();
        if ammit {
            bosses.push((FoeKind::Ammit, def.seconds * 0.16));
        }
        Self { wait: 0.3, gilded, bosses }
    }

    /// Sends nobody until it wakes.
    pub fn asleep() -> Self {
        Self { wait: f32::INFINITY, gilded: Vec::new(), bosses: Vec::new() }
    }

    pub fn wake(&mut self) {
        self.wait = 0.3;
    }
}

impl World {
    pub(super) fn spawn(&mut self) {
        self.raise_marks();
        let def = self.def();
        let time = self.time;

        if let Some(index) = self.spawner.bosses.iter().position(|(_, at)| time >= *at) {
            let (kind, _) = self.spawner.bosses.swap_remove(index);
            let at = self.place(330.0, 460.0);
            self.events.push(Event::BossComes(kind));
            self.marks.push(Mark { kind, at, gilded: false, age: 0.0, delay: BOSS_MARK_SECONDS });
        }
        if self.spawner.gilded.last().is_some_and(|at| time >= *at) {
            self.spawner.gilded.pop();
            if let Some(kind) = self.choose(def, true) {
                let at = self.place(260.0, 460.0);
                self.mark(kind, at, true);
            }
        }

        // The last second brings nobody new.
        if self.foes.len() + self.marks.len() >= def.crowd || self.seconds_left() < 1.5 {
            return;
        }
        let along = (1.0 - self.seconds_left() / def.seconds).max(0.0);
        let ramp = 0.65 + 0.7 * along;
        self.spawner.wait -= DT * def.rate * ramp * self.difficulty.spawn_rate;
        if self.spawner.wait > 0.0 {
            return;
        }
        self.spawner.wait += self.rng.range(0.7, 1.3);
        let Some(kind) = self.choose(def, false) else { return };
        let (few, many) = kind.def().pack;
        let count = few + self.rng.below(usize::from(many - few) + 1) as u8;
        let center = self.place(240.0, 560.0);
        for _ in 0..count {
            let scatter = if count > 1 { self.rng.ring(8.0, 58.0) } else { Vec2::ZERO };
            let at = self.clamp(center + scatter, 26.0);
            self.mark(kind, at, false);
        }
    }

    fn choose(&mut self, def: &HourDef, gilded: bool) -> Option<FoeKind> {
        // A gilded locust would be a joke at the expense of the player.
        let weight = |kind: FoeKind, weight: f32| {
            if gilded && kind == FoeKind::Locust { 0.0 } else { weight }
        };
        let index = self.rng.weighted(def.foes.iter().map(|&(kind, w)| weight(kind, w)))?;
        Some(def.foes[index].0)
    }

    /// A place in the arena at a fair distance from the mummy.
    pub(super) fn place(&mut self, inner: f32, outer: f32) -> Vec2 {
        let from = self.player.pos;
        for _ in 0..12 {
            let at = from + self.rng.ring(inner, outer);
            if at == self.clamp(at, 30.0) {
                return at;
            }
        }
        // Cornered: use the far side of the arena.
        self.clamp(-from.signum() * self.half * 0.7, 30.0)
    }

    pub(super) fn mark(&mut self, kind: FoeKind, at: Vec2, gilded: bool) {
        self.marks.push(Mark { kind, at, gilded, age: 0.0, delay: MARK_SECONDS });
    }

    fn raise_marks(&mut self) {
        let mut index = 0;
        while index < self.marks.len() {
            self.marks[index].age += DT;
            let mark = self.marks[index];
            if mark.age < mark.delay {
                index += 1;
                continue;
            }
            self.marks.swap_remove(index);
            self.raise(mark);
        }
    }

    fn raise(&mut self, mark: Mark) {
        let id = self.fresh_id();
        let foe = Foe::new(id, mark.kind, mark.at, mark.gilded, self.hour, self.difficulty);
        self.foes.push(foe);
        if mark.kind == FoeKind::Apep {
            self.raise_coils(mark.at);
        }
    }
}
