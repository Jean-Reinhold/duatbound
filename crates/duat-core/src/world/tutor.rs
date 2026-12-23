//! The lessons of the practice yard. A lesson sets up what it needs, and then
//! it waits until the player has done it, however long that takes.

use std::f32::consts::TAU;

use glam::Vec2;

use super::{BurstKind, DT, Event, Loot, Pickup, Threat, ThreatKind, World};
use crate::content::foes::FoeKind;

/// Things to learn, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    /// Walk to the lights.
    Walk,
    /// Get close to enemies, so that the weapon attacks.
    Fight,
    /// Pick up what they drop.
    Gold,
    Dash,
    /// Leave the marked circles before they burst.
    Danger,
    /// Pick up the linen that a hit tears off.
    Linen,
    /// Stay in the light of the sun boat.
    Boat,
    /// Survive until the clock runs out.
    Clock,
    /// Defeat the boss, which ends the hour.
    Boss,
}

impl Lesson {
    pub const ALL: [Self; 9] = [
        Self::Walk,
        Self::Fight,
        Self::Gold,
        Self::Dash,
        Self::Danger,
        Self::Linen,
        Self::Boat,
        Self::Clock,
        Self::Boss,
    ];

    /// How often the player does it. The boat counts seconds.
    pub const fn goal(self) -> u8 {
        match self {
            Self::Walk | Self::Fight | Self::Gold | Self::Danger | Self::Boat => 3,
            Self::Dash | Self::Linen => 2,
            Self::Clock | Self::Boss => 1,
        }
    }
}

/// Lights of the first lesson. All of them fit on a narrow screen.
const LIGHTS: [Vec2; 3] =
    [Vec2::new(225.0, 20.0), Vec2::new(30.0, -170.0), Vec2::new(-205.0, 70.0)];
pub const LIGHT_RADIUS: f32 = 46.0;

/// Seconds between a lesson and the next one.
const REST: f32 = 1.7;

#[derive(Clone, Copy, Debug)]
pub struct Tutor {
    pub lesson: Lesson,
    done: f32,
    /// Seconds until the next lesson, once this one is learned.
    rest: Option<f32>,
    /// Seconds since the lesson began, or since its last step.
    clock: f32,
}

impl Tutor {
    pub(super) const fn new(lesson: Lesson) -> Self {
        Self { lesson, done: 0.0, rest: None, clock: 0.0 }
    }

    /// Steps of the lesson that are done.
    pub fn count(&self) -> u8 {
        self.done as u8
    }

    pub fn is_learned(&self) -> bool {
        self.rest.is_some()
    }
}

impl World {
    /// The tutor of the practice yard. The hours of a night have none.
    pub fn tutor(&self) -> Option<&Tutor> {
        self.tutor.as_ref()
    }

    /// The place that the lesson is about.
    pub fn lesson_target(&self) -> Option<Vec2> {
        let tutor = self.tutor.filter(|tutor| !tutor.is_learned())?;
        let here = self.player.pos;
        let nearest =
            |a: &Vec2, b: &Vec2| a.distance_squared(here).total_cmp(&b.distance_squared(here));
        match tutor.lesson {
            Lesson::Walk => LIGHTS.get(usize::from(tutor.count())).copied(),
            Lesson::Fight => self.foes.iter().map(|foe| foe.pos).min_by(nearest),
            Lesson::Gold => self.pickups.iter().map(|pickup| pickup.pos).min_by(nearest),
            Lesson::Linen => self.scraps.iter().map(|scrap| scrap.pos).min_by(nearest),
            Lesson::Boat => self.barque.is_here().then_some(self.barque.pos),
            Lesson::Boss => self.boss().map(|boss| boss.pos),
            Lesson::Dash | Lesson::Danger | Lesson::Clock => None,
        }
    }

    /// Runs at the end of a step, when all events of the step are known.
    pub(super) fn teach(&mut self) {
        let Some(mut tutor) = self.tutor else { return };
        tutor.clock += DT;
        if let Some(left) = &mut tutor.rest {
            *left -= DT;
            if *left <= 0.0 {
                tutor = self.next_lesson(tutor.lesson);
            }
        } else {
            let before = tutor.count();
            tutor.done += self.learned(tutor.lesson);
            if tutor.count() > before {
                tutor.clock = 0.0;
                self.events.push(Event::LessonStep);
            }
            if tutor.count() >= tutor.lesson.goal() {
                tutor.rest = Some(REST);
                self.events.push(Event::LessonDone);
            } else {
                self.set_up(&tutor);
            }
        }
        self.tutor = Some(tutor);
    }

    fn next_lesson(&mut self, last: Lesson) -> Tutor {
        let lesson = Lesson::ALL[last as usize + 1];
        if lesson == Lesson::Clock {
            self.seconds = self.time + self.def.seconds;
            self.spawner.wake(self.def.boss);
        }
        Tutor::new(lesson)
    }

    /// What the player did for the lesson in this step.
    fn learned(&self, lesson: Lesson) -> f32 {
        let count = |wanted: fn(&Event) -> bool| {
            self.events.iter().filter(|event| wanted(event)).count() as f32
        };
        match lesson {
            Lesson::Walk => {
                let light = self.lesson_target();
                let there = light.is_some_and(|at| at.distance(self.player.pos) < LIGHT_RADIUS);
                f32::from(u8::from(there))
            }
            Lesson::Fight => count(|event| matches!(event, Event::Slain { .. })),
            Lesson::Gold => {
                count(|event| matches!(event, Event::Picked { loot: Loot::Gold(_), .. }))
            }
            Lesson::Dash => count(|event| matches!(event, Event::Dashed { .. })),
            Lesson::Danger if count(|event| matches!(event, Event::Hurt { .. })) > 0.0 => 0.0,
            Lesson::Danger => {
                count(|event| matches!(event, Event::Burst { kind: BurstKind::Slam, .. }))
            }
            Lesson::Linen => count(|event| matches!(event, Event::Rewrapped { .. })),
            Lesson::Boat if self.in_sunlight() => DT,
            Lesson::Boat => 0.0,
            Lesson::Clock => f32::from(u8::from(self.is_boss_time())),
            Lesson::Boss => count(|event| matches!(event, Event::BossFalls { .. })),
        }
    }

    /// Brings what the lesson needs, as often as it is missing.
    fn set_up(&mut self, tutor: &Tutor) {
        let here = self.player.pos;
        // There is always room toward the middle of the yard.
        let inward = (-here).normalize_or(Vec2::X);
        let left = tutor.lesson.goal() - tutor.count();
        match tutor.lesson {
            Lesson::Fight if self.foes.is_empty() && self.marks.is_empty() => {
                for index in 0..left {
                    let turn = f32::from(index) * TAU / f32::from(left);
                    let at = here + inward.rotate(Vec2::from_angle(turn)) * 210.0;
                    self.mark(FoeKind::Scarab, self.clamp(at, 30.0), false);
                }
            }
            Lesson::Gold if self.pickups.is_empty() => {
                for index in 0..left {
                    let pos = here + inward * (140.0 + 44.0 * f32::from(index));
                    let pos = self.clamp(pos, 30.0);
                    let loot = Loot::Gold(20);
                    self.pickups.push(Pickup { loot, pos, prev: pos, age: 0.0, pull: 0.0 });
                }
            }
            Lesson::Danger if self.threats.is_empty() && tutor.clock > 1.0 => {
                self.threaten(Threat {
                    kind: ThreatKind::Slam,
                    at: here,
                    radius: 78.0,
                    age: 0.0,
                    delay: 1.6,
                    damage: 4.0,
                });
            }
            Lesson::Linen if self.scraps.is_empty() && tutor.clock > 1.8 => {
                // The ferryman throws a pot, and he does not miss.
                self.events.push(Event::Burst { kind: BurstKind::Jar, at: here, radius: 44.0 });
                self.player.guard = 0.0;
                self.hurt(9.0, here + inward * 60.0);
                for scrap in &mut self.scraps {
                    scrap.span = f32::INFINITY;
                }
            }
            Lesson::Boat if !self.barque.is_here() => {
                let heading = if here.x > 0.0 { -1.0 } else { 1.0 };
                let room = self.half.y * 0.5;
                self.call_barque(heading, here.y.clamp(-room, room));
            }
            _ => {}
        }
    }
}
