//! Attacks between entities, their hit points and their condition (A1 to
//! A10). The module `death` holds what a lethal hit changes.

use alloc::vec::Vec;

use core::num::NonZeroU64;

use ash_core::draw::{self, Draws, Purpose};
use ash_core::entity::EntityId;
use ash_core::tile::Direction;

use crate::controller::Disposition;
use crate::death;
use crate::effect::Effect;
use crate::perception::{ChangeKind, Outcome, PerceivedChange, Perception};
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
    if draw::below(draws.next(Purpose::Attack), PERCENT) < HIT_CHANCE {
        Outcome::Hit(target)
    } else {
        Outcome::Missed(target)
    }
}

/// A11: what the attack of `attacker` that ended in `outcome` changes after
/// its hit or its miss, in order: what a hit does to its target, then the
/// memory of the harm and the change of disposition it causes. A target
/// that dies of the attack remembers nothing and keeps its disposition. Any
/// other outcome changes nothing more: a bump is no harm (C10).
pub(crate) fn struck(world: &World, attacker: EntityId, outcome: Outcome) -> Vec<Effect> {
    let (target, mut effects) = match outcome {
        Outcome::Hit(target) => (target, hit(world, target)),
        Outcome::Missed(target) => (target, Vec::new()),
        Outcome::Stepped(_) | Outcome::Waited | Outcome::Bumped(_) => return Vec::new(),
    };
    let died = effects
        .iter()
        .any(|effect| matches!(effect, Effect::Remove { entity } if *entity == target));
    if !died {
        effects.extend(harmed(world, attacker, target));
    }
    effects
}

/// C10 to C12, A4: what an attack of `attacker` on `target`, which lives
/// on, leaves. `target` remembers the harm: the species of `attacker` and
/// the time. From then on it regards that species as a threat. A creature
/// neutral to the characters that a character harms turns hostile,
/// perceived at the time of the attack. Any other harm changes no
/// disposition, and a character has none (C37).
fn harmed(world: &World, attacker: EntityId, target: EntityId) -> Vec<Effect> {
    let species = world.species(attacker);
    let mut effects = alloc::vec![Effect::Remember {
        entity: target,
        memory: MemoryOfAHarm {
            species,
            time: world.clock(),
        },
    }];
    let neutral =
        Perception::whole_map(world, attacker).disposition(target) == Some(Disposition::Neutral);
    if species == Species::Character && neutral {
        effects.push(Effect::Perceive(PerceivedChange {
            time: world.clock(),
            entity: target,
            kind: ChangeKind::Disposition {
                toward: attacker,
                disposition: Disposition::Hostile,
            },
        }));
    }
    effects
}

/// A6, A8 to A11: what a hit on `target` changes, in order. The target
/// loses 3 hit points. At zero it dies, a character or a creature alike,
/// with the effects of a death (D1). A character that lives on perceives
/// its hit points, then a target that lives on in another condition is
/// perceived in it, both at the time of the hit.
fn hit(world: &World, target: EntityId) -> Vec<Effect> {
    let before = world.health(target);
    let health = before.damaged(DAMAGE);
    let mut effects = alloc::vec![Effect::Damage {
        entity: target,
        health,
    }];
    if health.current == 0 {
        effects.extend(death::effects(world, target));
        return effects;
    }
    effects.extend(perceived_health(world, target, before, health));
    effects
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
mod tests {
    use ash_core::entity::Speed;
    use ash_core::tile::TilePosition;

    use super::*;
    use crate::action::{self, Action};
    use crate::controller::Controller;

    /// A7. The numbers are the design's: a changed one must fail here.
    #[test]
    fn a_character_starts_with_10_hit_points_and_a_creature_with_6() {
        let mut world = World::new(0, Speed::new(1));
        let character = world.awaited();
        let creature = world.create_entity(
            Species::BeingHostileByNature
                .parameters()
                .with_speed(Speed::new(1)),
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Simulation,
        );

        assert_eq!(
            world.health(character),
            Health {
                current: 10,
                max: 10
            }
        );
        assert_eq!(world.health(creature), Health { current: 6, max: 6 });
    }

    /// A6: the first strike of the character hits on a seed whose first
    /// draw for it leaves 69, and misses on one that leaves 70.
    #[test]
    fn a_hit_removes_3_hit_points_and_a_miss_none() {
        let (creature, character) = (Species::NeutralCreature, Species::Character);
        let striker = World::new(0, Speed::new(1)).awaited();
        let (hit, miss) = (seed_leaving(striker, 69), seed_leaving(striker, 70));
        for (seed, species, current, max) in [
            (hit, creature, 3, 6),
            (miss, creature, 6, 6),
            (hit, character, 7, 10),
            (miss, character, 10, 10),
        ] {
            let mut world = World::new(seed, Speed::new(1));
            let east = TilePosition { x: 2, y: 1, z: 0 };
            let parameters = species.parameters().with_speed(Speed::new(1));
            let controller = match species {
                Species::Character => Controller::Player,
                Species::BeingHostileByNature | Species::NeutralCreature => Controller::Simulation,
            };
            let target = world.create_entity(parameters, east, controller);

            assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

            assert_eq!(
                world.health(target),
                Health { current, max },
                "seed {seed}, {species:?}"
            );
        }
    }

    /// A10: unhurt at full, wounded below full, badly wounded below half,
    /// dying below a quarter. Each row is the last hit point of a condition
    /// or the first of the next.
    #[test]
    fn a_condition_is_unhurt_wounded_badly_wounded_or_dying_by_its_threshold() {
        use Condition::{BadlyWounded, Dying, Unhurt, Wounded};
        let conditions = [
            // A character: half of 10 is 5, a quarter is 2.5.
            (10, 10, Unhurt),
            (9, 10, Wounded),
            (5, 10, Wounded),
            (4, 10, BadlyWounded),
            (3, 10, BadlyWounded),
            (2, 10, Dying),
            (1, 10, Dying),
            // A creature: half of 6 is 3, a quarter is 1.5.
            (6, 6, Unhurt),
            (5, 6, Wounded),
            (3, 6, Wounded),
            (2, 6, BadlyWounded),
            (1, 6, Dying),
            // Exactly half and exactly a quarter are not below them.
            (4, 8, Wounded),
            (3, 8, BadlyWounded),
            (2, 8, BadlyWounded),
            (1, 8, Dying),
            // The one hit point of an entity that has no more is all of them.
            (1, 1, Unhurt),
            (1, 2, Wounded),
            // The widest hit points: no product wraps into a lower condition.
            (u32::MAX, u32::MAX, Unhurt),
            (u32::MAX - 1, u32::MAX, Wounded),
            (u32::MAX / 2 + 1, u32::MAX, Wounded),
            (u32::MAX / 2, u32::MAX, BadlyWounded),
            (u32::MAX / 4 + 1, u32::MAX, BadlyWounded),
            (u32::MAX / 4, u32::MAX, Dying),
        ];
        for (current, max, condition) in conditions {
            assert_eq!(
                Health { current, max }.condition(),
                condition,
                "{current} of {max}"
            );
        }
    }

    /// F4: the rule decides what a hit changes. `resolve` returns the change
    /// of condition, after the hit (A11); `apply` only writes it.
    #[test]
    fn the_resolution_of_a_hit_across_a_threshold_returns_the_condition_change() {
        let mut world = World::new(0, Speed::new(1));
        let attacker = world.awaited();
        // A draw that leaves 69 hits (A6).
        let draws = Draws::new(seed_leaving(attacker, 69), attacker, |_| 0);
        // Hostile already, so the attack changes no disposition (A4).
        let target = world.create_entity(
            Species::BeingHostileByNature
                .parameters()
                .with_speed(Speed::new(1)),
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Simulation,
        );
        let perception = Perception::whole_map(&world, attacker);

        let Ok(effects) = action::resolve(
            &world,
            &perception,
            attacker,
            Action::Attack(Direction::East),
            draws,
        ) else {
            panic!("the rules refuse the attack");
        };

        let perceived: Vec<PerceivedChange> = effects
            .in_order
            .into_iter()
            .filter_map(|effect| {
                if let Effect::Perceive(change) = effect {
                    Some(change)
                } else {
                    None
                }
            })
            .collect();
        // A6, A10: 3 of 6 hit points is below full and not below half.
        assert_eq!(
            perceived,
            [
                PerceivedChange {
                    time: world.clock(),
                    entity: attacker,
                    kind: ChangeKind::Act(Outcome::Hit(target)),
                },
                PerceivedChange {
                    time: world.clock(),
                    entity: target,
                    kind: ChangeKind::Condition(Condition::Wounded),
                },
            ]
        );
    }

    /// A6: an attack hits when `draw % 100 < 70`. It consumes one draw of
    /// its attacker for the purpose attack (C42).
    #[test]
    fn an_attack_hits_when_its_one_draw_leaves_less_than_70() {
        let mut world = World::new(0, Speed::new(1));
        let attacker = world.awaited();
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let creature = Species::NeutralCreature
            .parameters()
            .with_speed(Speed::new(1));
        let target = world.create_entity(creature, east, Controller::Simulation);

        for (remainder, outcome) in [(69, Outcome::Hit(target)), (70, Outcome::Missed(target))] {
            let seed = seed_leaving(attacker, remainder);
            let mut draws = Draws::new(seed, attacker, |_| 0);

            assert_eq!(
                attack(&world, attacker, Direction::East, &mut draws),
                outcome,
                "remainder {remainder}"
            );
            let consumed: Vec<_> = draws
                .consumed()
                .filter(|(_, indices)| !indices.is_empty())
                .collect();
            assert_eq!(consumed, [(Purpose::Attack, 0..1)], "remainder {remainder}");
        }
    }

    /// The first seed whose first draw for the attacks of `attacker` leaves
    /// `remainder` modulo 100. Ids do not depend on the seed.
    fn seed_leaving(attacker: EntityId, remainder: u64) -> u64 {
        (0..10_000)
            .find(|&seed| {
                draw::below(draw::draw(seed, Purpose::Attack, attacker, 0), PERCENT) == remainder
            })
            .unwrap_or_else(|| panic!("no seed below 10 000 leaves {remainder}"))
    }
}
