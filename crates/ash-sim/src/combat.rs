//! Attacks between entities, their hit points and their condition (A1 to
//! A10). The module `death` holds what a lethal hit changes.

use alloc::vec::Vec;

use core::num::NonZeroU64;

use ash_core::draw::{self, Draws, Purpose};
use ash_core::entity::EntityId;
use ash_core::tile::Direction;

use crate::body::Part;
use crate::death;
use crate::effect::Effect;
use crate::perception::{ChangeKind, Disposition, Outcome, PerceivedChange, Perception};
use crate::regard::MemoryOfAHarm;
use crate::species::Species;
use crate::world::World;

/// A6: the percentage of attacks that hit.
const HIT_CHANCE: u64 = 70;

/// The range a hit chance is a part of.
const PERCENT: NonZeroU64 = NonZeroU64::new(100).unwrap();

/// A6: the hit points a hit removes.
const DAMAGE: u32 = 3;

/// The hit points of an entity (A7). An embodied entity has at least one:
/// at zero it dies and leaves the world (A8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Health {
    pub(crate) current: u32,
    pub(crate) max: u32,
}

impl Health {
    /// A7: all the `hit_points` an entity has, which it starts with (C34).
    pub(crate) fn full(hit_points: u32) -> Self {
        Self {
            current: hit_points,
            max: hit_points,
        }
    }

    /// These hit points less `damage`, never below zero.
    pub(crate) fn damaged(self, damage: u32) -> Self {
        Self {
            current: self.current.saturating_sub(damage),
            ..self
        }
    }

    /// A10: the condition these hit points show. A product that saturates
    /// is above every `max`, like the product it stands for.
    pub(crate) fn condition(self) -> Condition {
        if self.current == self.max {
            Condition::Unhurt
        } else if self.current.saturating_mul(4) < self.max {
            Condition::Dying
        } else if self.current.saturating_mul(2) < self.max {
            Condition::BadlyWounded
        } else {
            Condition::Wounded
        }
    }
}

/// What a character perceives of another entity's hit points (A10): a kind,
/// never a number (R18). It derives from `Health` and is never stored (F6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    /// All of its hit points.
    Unhurt,
    /// Fewer than all of them.
    Wounded,
    /// Fewer than half of them.
    BadlyWounded,
    /// Fewer than a quarter of them.
    Dying,
}

/// A1: whether the move of `mover` toward `direction` is an attack on the
/// entity there: `mover` is a character, and it perceives that entity as a
/// hostile creature. A creature's move never is (A13).
pub(crate) fn move_attacks(
    world: &World,
    perception: &Perception<'_>,
    mover: EntityId,
    direction: Direction,
) -> bool {
    let to = perception.position(mover).step(direction);
    world.species(mover) == Species::Character
        && perception
            .occupant(to)
            .and_then(|occupant| perception.disposition(occupant))
            == Some(Disposition::Hostile)
}

/// The outcome of `attacker` striking toward `direction`, which the rules
/// allowed. One draw for the purpose attack decides it, from the handle of
/// the attacker (A6, C42).
pub(crate) fn attack(
    world: &World,
    attacker: EntityId,
    direction: Direction,
    draws: &mut Draws,
) -> Outcome {
    let to = world.position(attacker).step(direction);
    // Under whole-map perception (R16), the target the rules allowed is
    // there.
    let Some(target) = world.occupant(to) else {
        ash_core::invariant!("{attacker:?} attacks {to:?}, which no entity holds")
    };
    if draws.subject() != attacker {
        ash_core::invariant!(
            "{attacker:?} strikes with the draws of {:?}",
            draws.subject()
        );
    }
    // PROTOTYPE 0010: a wounded arm halves the hit chance of its owner.
    let chance = if world.body(attacker).is_wounded(Part::Arm) {
        HIT_CHANCE / 2
    } else {
        HIT_CHANCE
    };
    if draw::below(draws.next(Purpose::Attack), PERCENT) < chance {
        Outcome::Hit(target)
    } else {
        Outcome::Missed(target)
    }
}

/// A11: what the attack of `attacker` that ended in `outcome` changes after
/// its hit or its miss, in order: what a hit does to its target, then the
/// memory of the harm. A target that dies of the attack remembers nothing.
/// Any other outcome changes nothing more: a bump is no harm (C10).
pub(crate) fn struck(
    world: &World,
    attacker: EntityId,
    outcome: Outcome,
    draws: &mut Draws,
) -> Vec<Effect> {
    let (target, mut effects) = match outcome {
        Outcome::Hit(target) => (target, hit(world, target, draws)),
        Outcome::Missed(target) => (target, Vec::new()),
        Outcome::Stepped(_) | Outcome::Waited | Outcome::Bumped(_) => return Vec::new(),
    };
    let died = effects
        .iter()
        .any(|effect| matches!(effect, Effect::Remove { entity } if *entity == target));
    if !died {
        effects.push(harmed(world, attacker, target));
    }
    effects
}

/// C10 to C12: what an attack of `attacker` on `target`, which lives on,
/// leaves. `target` remembers the harm: the species of `attacker` and the
/// time. From then on it regards that species as a threat. No disposition
/// changes at the attack: the intention of `target` changes at its next
/// turn (C7).
fn harmed(world: &World, attacker: EntityId, target: EntityId) -> Effect {
    Effect::Remember {
        entity: target,
        memory: MemoryOfAHarm {
            species: world.species(attacker),
            time: world.clock(),
        },
    }
}

/// A6, A8 to A11: what a hit on `target` changes, in order. The target
/// loses 3 hit points. At zero it dies, a character or a creature alike,
/// with the effects of a death (D1). A character that lives on perceives
/// its hit points, then a target that lives on in another condition is
/// perceived in it, both at the time of the hit.
fn hit(world: &World, target: EntityId, draws: &mut Draws) -> Vec<Effect> {
    let before = world.health(target);
    let health = before.damaged(DAMAGE);
    let mut effects = alloc::vec![Effect::Damage {
        entity: target,
        health,
    }];
    // PROTOTYPE 0010: every hit draws its location, lethal or not, so that
    // the count of location draws equals the count of hits.
    let part = located(draws);
    if health.current == 0 {
        effects.extend(death::effects(world, target));
        return effects;
    }
    // After the death check: a wound written after `Remove` would crash in
    // `apply`, which finds no embodied entity to write it on.
    effects.push(Effect::Wound {
        entity: target,
        body: world.body(target).wounded(part),
    });
    // Perceived only when the part was whole: the rule compares the body
    // before and after by hand, as `perceived_health` does for hit points.
    if !world.body(target).is_wounded(part) {
        effects.push(Effect::Perceive(PerceivedChange {
            time: world.clock(),
            entity: target,
            kind: ChangeKind::Wound(part),
        }));
    }
    effects.extend(perceived_health(world, target, before, health));
    effects
}

/// PROTOTYPE 0010: the part a hit lands on, each as likely as the others.
fn located(draws: &mut Draws) -> Part {
    const PARTS: NonZeroU64 = NonZeroU64::new(4).unwrap();
    match draw::below(draws.next(Purpose::Location), PARTS) {
        0 => Part::Head,
        1 => Part::Torso,
        2 => Part::Arm,
        _ => Part::Leg,
    }
}

/// A9 to A11, H6: what is perceived of `entity`, which lives on, when its
/// hit points go from `before` to `after`, in order, at the time of the
/// turn. A character perceives its own new hit points, then every other
/// character perceives its new condition, if it changed.
pub(crate) fn perceived_health(
    world: &World,
    entity: EntityId,
    before: Health,
    after: Health,
) -> impl Iterator<Item = Effect> {
    let perceived = |kind| {
        Effect::Perceive(PerceivedChange {
            time: world.clock(),
            entity,
            kind,
        })
    };
    let Health { current, max } = after;
    let hit_points = (world.species(entity) == Species::Character)
        .then(|| perceived(ChangeKind::HitPoints { current, max }));
    let condition = (after.condition() != before.condition())
        .then(|| perceived(ChangeKind::Condition(after.condition())));
    hit_points.into_iter().chain(condition)
}

#[cfg(test)]
mod tests;
