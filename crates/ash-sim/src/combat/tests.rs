use ash_core::entity::Speed;
use ash_core::tile::TilePosition;
use ash_core::time::Time;

use super::*;
use crate::action::{self, Action};
use crate::controller::Choice;
use crate::controller::Controller;
use crate::world::World;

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
        world.store().health(character),
        Health {
            current: 10,
            max: 10
        }
    );
    assert_eq!(
        world.store().health(creature),
        Health { current: 6, max: 6 }
    );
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
            world.store().health(target),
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
    let mut draws = Draws::of_unit_test(seed_leaving(attacker, 69), attacker);
    // Hostile already, so the attack changes no disposition (A4).
    let target = world.create_entity(
        Species::BeingHostileByNature
            .parameters()
            .with_speed(Speed::new(1)),
        TilePosition { x: 2, y: 1, z: 0 },
        Controller::Simulation,
    );
    let perception = Perception::of(world.store(), attacker);

    let Ok(effects) = action::resolve(
        world.store(),
        &perception,
        attacker,
        Choice {
            action: Action::Attack(Direction::East),
            intention: None,
            ignored: Vec::new(),
        },
        &mut draws,
    ) else {
        panic!("the rules refuse the attack");
    };

    let perceived: Vec<PerceivedChange> = effects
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
        let mut draws = Draws::of_unit_test(seed, attacker);

        assert_eq!(
            attack(world.store(), attacker, Direction::East, &mut draws),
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

/// C33, C39, spec 0005 S7, amendment 8: an attack, hit or miss, writes the
/// time of the last attack of its attacker, whatever its target. Its target
/// gains none. The attack comes after a wait, so its time is not zero. A
/// hit that kills its target writes it too: the third of three hits on the
/// neutral creature, with 6 hit points; it heals between them.
#[test]
fn an_attack_hit_or_miss_writes_the_time_of_the_last_attack_of_its_attacker() {
    let striker = World::new(0, Speed::new(1)).awaited();
    for remainder in [69, 70] {
        let mut world = World::new(seed_leaving(striker, remainder), Speed::new(1));
        let attacker = world.awaited();
        // Under a player's controller, it stays next to the attacker.
        let target = world.create_entity(
            Species::NeutralCreature.parameters(),
            TilePosition { x: 2, y: 1, z: 0 },
            Controller::Player,
        );
        assert_eq!(world.submit(Action::Wait), Ok(()));
        while world.awaited() != attacker {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        let time = world.clock();

        assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

        let last_attack = |entity| world.store().own_state(entity).last_attack();
        assert_eq!(last_attack(attacker), Some(time), "remainder {remainder}");
        assert_eq!(last_attack(target), None, "remainder {remainder}");
        assert_ne!(time, Time::ZERO);
    }

    let hits = |seed| {
        (0..3).all(|index| {
            draw::below(draw::draw(seed, Purpose::Attack, striker, index), PERCENT) < HIT_CHANCE
        })
    };
    let seed = (0..10_000)
        .find(|&seed| hits(seed))
        .expect("a seed below 10 000 hits three times");
    let mut world = World::new(seed, Speed::new(1));
    let attacker = world.awaited();
    let target = world.create_entity(
        Species::NeutralCreature.parameters(),
        TilePosition { x: 2, y: 1, z: 0 },
        Controller::Player,
    );
    let mut times = Vec::new();
    for _ in 0..3 {
        while world.awaited() != attacker {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        times.push(world.clock());
        assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
    }

    assert!(!world.is_embodied(target));
    assert_ne!(times[1], times[2]);
    assert_eq!(
        world.store().own_state(attacker).last_attack(),
        Some(times[2])
    );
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

/// A3: the rules never allow an attack past a wall corner, so one that
/// reaches `attack` is a crash, not a strike (#37). The walls at (5, 2)
/// and (6, 3) meet between the two tiles.
#[test]
#[should_panic(expected = "which is not adjacent")]
fn an_attack_past_a_wall_corner_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let at = |x, y| TilePosition { x, y, z: 0 };
    let attacker = world.create_entity(
        Species::Character.parameters(),
        at(5, 3),
        Controller::Player,
    );
    world.create_entity(
        Species::NeutralCreature.parameters(),
        at(6, 2),
        Controller::Simulation,
    );
    let mut draws = Draws::of_unit_test(0, attacker);

    let _ = attack(world.store(), attacker, Direction::NorthEast, &mut draws);
}
