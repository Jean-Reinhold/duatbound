//! Beasts and spirits that hunt for the mummy.

use glam::Vec2;

use super::arms::Blow;
use super::{DT, World};
use crate::content::heroes::Gift;
use crate::content::relics::Power;
use crate::content::weapons::{Beast, Pattern};

/// Servants do not chase farther from the mummy than this.
const LEASH: f32 = 360.0;

#[derive(Clone, Copy, Debug)]
pub struct Servant {
    pub beast: Beast,
    pub pos: Vec2,
    pub prev: Vec2,
    pub vel: Vec2,
    pub facing: f32,
    /// One right after a bite, then down to zero.
    pub lunge: f32,
    wait: f32,
    seat: f32,
    /// Weapon slot that called it, or none for a relic.
    slot: Option<u8>,
}

const fn speed(beast: Beast) -> f32 {
    match beast {
        Beast::Jackal => 290.0,
        Beast::Cat => 330.0,
        Beast::Shabti => 165.0,
        Beast::Ba => 310.0,
    }
}

impl World {
    pub(super) fn call_servants(&mut self) {
        let extra = u8::from(self.load.gift() == Gift::TwinSouled);
        let mut called: Vec<(Beast, Option<u8>)> = Vec::new();
        for (slot, held) in self.load.arms.iter().enumerate() {
            if let Pattern::Servant { beast, count } = held.weapon.def().pattern {
                for _ in 0..count[usize::from(held.rank)] + extra {
                    called.push((beast, Some(slot as u8)));
                }
            }
        }
        for _ in 0..self.load.powers[Power::LoyalShabti as usize] {
            called.push((Beast::Shabti, None));
        }
        if self.load.has(Power::FaithfulBa) {
            called.push((Beast::Ba, None));
        }
        let count = called.len().max(1) as f32;
        for (index, (beast, slot)) in called.into_iter().enumerate() {
            let seat = index as f32 * std::f32::consts::TAU / count;
            let pos = self.player.pos + Vec2::from_angle(seat) * 60.0;
            self.servants.push(Servant {
                beast,
                pos,
                prev: pos,
                vel: Vec2::ZERO,
                facing: 1.0,
                lunge: 0.0,
                wait: 0.4,
                seat,
                slot,
            });
        }
    }

    pub(super) fn drive_servants(&mut self) {
        let mut servants = std::mem::take(&mut self.servants);
        let mut taken: Vec<u32> = Vec::with_capacity(servants.len());
        for servant in &mut servants {
            self.drive_servant(servant, &mut taken);
        }
        self.servants = servants;
    }

    fn drive_servant(&mut self, servant: &mut Servant, taken: &mut Vec<u32>) {
        let twin = self.load.gift() == Gift::TwinSouled;
        let hurry = if twin { 1.3 } else { 1.0 };
        servant.wait -= DT * self.attack_speed() * hurry;
        servant.lunge = (servant.lunge - DT * 5.0).max(0.0);
        let home = self.player.pos + Vec2::from_angle(servant.seat) * 62.0;

        let target = self.prey(servant.pos, taken);
        let (goal, touch) = match target {
            Some(index) => {
                let foe = &self.foes[index];
                taken.push(foe.id);
                (foe.pos, foe.radius + 15.0)
            }
            None => (home, 10.0),
        };
        let to = goal - servant.pos;
        let distance = to.length();
        let wanted = if distance > touch {
            to / distance * speed(servant.beast) * hurry * (distance / 60.0).clamp(0.35, 1.0)
        } else {
            Vec2::ZERO
        };
        servant.vel = servant.vel.lerp(wanted, 1.0 - (-10.0 * DT).exp());
        servant.pos = self.clamp(servant.pos + servant.vel * DT, 8.0);
        if servant.vel.x.abs() > 12.0 {
            servant.facing = servant.vel.x.signum();
        }
        if let Some(index) = target
            && distance <= touch + 6.0
            && servant.wait <= 0.0
        {
            servant.lunge = 1.0;
            let (blow, wait) = self.servant_blow(servant);
            servant.wait = wait;
            self.strike(index, &blow.toward(to.normalize_or(Vec2::X)));
        }
    }

    /// The nearest foe that no other servant hunts, or the nearest of all.
    fn prey(&self, from: Vec2, taken: &[u32]) -> Option<usize> {
        let free = self
            .foes
            .iter()
            .enumerate()
            .filter(|(_, foe)| {
                foe.can_be_seen()
                    && !taken.contains(&foe.id)
                    && foe.pos.distance(self.player.pos) < LEASH
            })
            .min_by(|(_, a), (_, b)| {
                a.pos.distance_squared(from).total_cmp(&b.pos.distance_squared(from))
            })
            .map(|(index, _)| index);
        free.or_else(|| self.nearest_foe(self.player.pos, from, LEASH))
    }

    /// The bite of a servant and the seconds until the next one.
    fn servant_blow(&self, servant: &Servant) -> (Blow, f32) {
        if let Some(slot) = servant.slot {
            let held = self.load.arms[usize::from(slot)];
            let def = held.weapon.def();
            return (self.weapon_blow(slot, def, held.rank), def.cooldown[usize::from(held.rank)]);
        }
        let base = 9.0 + 2.2 * f32::from(self.hour);
        match servant.beast {
            Beast::Shabti => (Blow::plain(base * 1.3 * self.strength(), 150.0), 0.9),
            _ => (Blow::plain(base * self.magic(), 30.0), 0.7),
        }
    }
}
