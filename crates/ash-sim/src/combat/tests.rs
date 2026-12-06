use ash_core::entity::Speed;
use ash_core::tile::TilePosition;
use ash_core::time::Time;

use super::*;
use crate::action::{self, Action};
use crate::body::PartState;
use crate::body::blood::Blood;
use crate::controller::Choice;
use crate::controller::Controller;
use crate::world::World;

/// B1, B6, B19, B38: the characters are the biped with 20 blood, both
/// creatures the quadruped with 16, and each is created whole. The numbers
/// are the design's: a changed one must fail here.
#[test]
fn a_character_is_a_whole_biped_with_20_blood_and_a_creature_a_whole_quadruped_with_16() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::BeingHostileByNature
            .parameters()
            .with_speed(Speed::new(1)),
        TilePosition { x: 2, y: 1, z: 0 },
        Controller::Simulation,
    );

    for (entity, plan, blood) in [
        (character, BodyPlan::Biped, 20),
        (creature, BodyPlan::Quadruped, 16),
    ] {
        let store = world.store();
        assert_eq!(store.body_plan(entity), plan);
        assert_eq!(
            store.body(entity).blood(),
            Blood {
                current: blood,
                max: blood
            }
        );
        assert!(store.body(entity).is_whole(plan), "{entity:?}");
    }
}

/// B8, B25: the first strike of the character hits on a seed whose first
/// attack draw leaves 69, and misses on one that leaves 70. The hit removes
/// 3 points from the part its location draw names, and the miss none.
#[test]
fn a_hit_removes_3_points_from_the_part_its_location_draw_names_and_a_miss_none() {
    let (creature, character) = (Species::NeutralCreature, Species::Character);
    let striker = World::new(0, Speed::new(1)).awaited();
    // B6: the torso holds 6 points in the quadruped and 8 in the biped.
    for (species, plan, remainder, left) in [
        (creature, BodyPlan::Quadruped, 69, 3),
        (creature, BodyPlan::Quadruped, 70, 6),
        (character, BodyPlan::Biped, 69, 5),
        (character, BodyPlan::Biped, 70, 8),
    ] {
        let seed = seed_striking_the_torso(striker, remainder, plan);
        let mut world = World::new(seed, Speed::new(1));
        let east = TilePosition { x: 2, y: 1, z: 0 };
        let parameters = species.parameters().with_speed(Speed::new(1));
        let controller = match species {
            Species::Character => Controller::Player,
            Species::BeingHostileByNature | Species::NeutralCreature => Controller::Simulation,
        };
        let target = world.create_entity(parameters, east, controller);

        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

        let body = world.store().body(target);
        assert_eq!(
            body.points(plan, Part::Torso),
            left,
            "seed {seed}, {species:?}"
        );
        // B8: the hit removes the points of one part and of no other.
        for planned in plan.parts() {
            if planned.part() != Part::Torso {
                assert_eq!(
                    body.points(plan, planned.part()),
                    planned.maximum(),
                    "seed {seed}, {species:?}, {:?}",
                    planned.part()
                );
            }
        }
    }
}

/// B35, B38: unhurt only for a whole body, wounded in any other state. The
/// rows badly wounded and dying read the blood, which falls at the events of
/// a body: `crates/ash-sim/tests/bleeding.rs` reaches them.
#[test]
fn a_whole_body_is_unhurt_and_a_body_short_of_one_point_is_wounded() {
    for plan in BodyPlan::ALL {
        let whole = Body::whole(plan, 20);
        assert_eq!(condition(plan, whole), Condition::Unhurt, "{plan:?}");
        for planned in plan.parts() {
            assert_eq!(
                condition(plan, whole.hit(plan, planned.part())),
                Condition::Wounded,
                "{plan:?}, {:?}",
                planned.part()
            );
        }
    }
}

/// F4: the rule decides what a hit changes. `resolve` returns the new state
/// of the part, the sign of a body that starts to bleed and the change of
/// condition, after the hit (B36); `apply` only writes them.
#[test]
fn the_resolution_of_a_hit_returns_the_part_state_and_the_condition_change() {
    let mut world = World::new(0, Speed::new(1));
    let attacker = world.awaited();
    // A draw that leaves 69 hits (A6), and a location draw that names the
    // torso of the quadruped (B25).
    let seed = seed_striking_the_torso(attacker, 69, BodyPlan::Quadruped);
    let mut draws = Draws::of_unit_test(seed, attacker);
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
            action: Action::attack(Direction::East),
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
    // B9, B35: 3 of the 6 points of a quadruped torso is hurt, the wound
    // makes it bleed (B20, B22), and the body is no longer whole. The target
    // is a creature, so it perceives no number of its own (B33).
    assert_eq!(
        perceived,
        [
            PerceivedChange {
                time: world.clock(),
                entity: attacker,
                kind: ChangeKind::Act(Outcome::Hit {
                    target,
                    part: Part::Torso
                }),
            },
            PerceivedChange {
                time: world.clock(),
                entity: target,
                kind: ChangeKind::PartState {
                    part: Part::Torso,
                    state: PartState::Hurt
                },
            },
            PerceivedChange {
                time: world.clock(),
                entity: target,
                kind: ChangeKind::Bleeds(true),
            },
            PerceivedChange {
                time: world.clock(),
                entity: target,
                kind: ChangeKind::Condition(Condition::Wounded),
            },
        ]
    );
}

/// A6, B46: an attack hits when `draw % 100 < 70`. It consumes one draw of
/// its attacker for the purpose attack (C42), and a hit draws its location
/// once for the purpose hit location: a miss draws none.
#[test]
fn an_attack_hits_when_its_one_draw_leaves_less_than_70_and_a_hit_draws_its_location() {
    let mut world = World::new(0, Speed::new(1));
    let attacker = world.awaited();
    let east = TilePosition { x: 2, y: 1, z: 0 };
    let creature = Species::NeutralCreature
        .parameters()
        .with_speed(Speed::new(1));
    let target = world.create_entity(creature, east, Controller::Simulation);

    for (remainder, outcome, drawn) in [
        (
            69,
            Outcome::Hit {
                target,
                part: Part::Torso,
            },
            &[(Purpose::Attack, 0..1), (Purpose::HitLocation, 0..1)][..],
        ),
        (70, Outcome::Missed(target), &[(Purpose::Attack, 0..1)][..]),
    ] {
        let seed = seed_striking_the_torso(attacker, remainder, BodyPlan::Quadruped);
        let mut draws = Draws::of_unit_test(seed, attacker);

        assert_eq!(
            attack(world.store(), attacker, Direction::East, None, &mut draws),
            outcome,
            "remainder {remainder}"
        );
        let consumed: Vec<_> = draws
            .consumed()
            .filter(|(_, indices)| !indices.is_empty())
            .collect();
        assert_eq!(consumed, drawn, "remainder {remainder}");
    }
}

/// C33, C39, spec 0005 S7, amendment 8: an attack, hit or miss, writes the
/// time of the last attack of its attacker, whatever its target. Its target
/// gains none. The attack comes after a wait, so its time is not zero. A
/// hit that kills its target writes it too: the second of two hits on one
/// live carrier of the neutral creature (B13).
#[test]
fn an_attack_hit_or_miss_writes_the_time_of_the_last_attack_of_its_attacker() {
    let striker = World::new(0, Speed::new(1)).awaited();
    for remainder in [69, 70] {
        let seed = seed_striking_the_torso(striker, remainder, BodyPlan::Quadruped);
        let mut world = World::new(seed, Speed::new(1));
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

        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

        let last_attack = |entity| world.store().own_state(entity).last_attack();
        assert_eq!(last_attack(attacker), Some(time), "remainder {remainder}");
        assert_eq!(last_attack(target), None, "remainder {remainder}");
        assert_ne!(time, Time::ZERO);
    }

    // B6, B8, B13: the head of a quadruped holds 4 points and its torso 6,
    // so two hits on one of them take it out of use and live becomes
    // nothing. No other part of that plan kills in two hits.
    let kills = |seed| {
        let first = lands_on(seed, striker, 0, BodyPlan::Quadruped);
        (0..2).all(|index| {
            draw::below(draw::draw(seed, Purpose::Attack, striker, index), PERCENT) < HIT_CHANCE
        }) && matches!(first, Part::Head | Part::Torso)
            && lands_on(seed, striker, 1, BodyPlan::Quadruped) == first
    };
    let seed = (0..10_000)
        .find(|&seed| kills(seed))
        .expect("a seed below 10 000 hits one live carrier twice");
    // B38: the healing time of a creature is 20, so both act ten times
    // faster than a base cost and the target regains no point between the
    // two blows.
    let mut world = World::new(seed, Speed::new(FAST));
    let attacker = world.awaited();
    let target = world.create_entity(
        Species::NeutralCreature
            .parameters()
            .with_speed(Speed::new(FAST)),
        TilePosition { x: 2, y: 1, z: 0 },
        Controller::Player,
    );
    let mut times = Vec::new();
    for _ in 0..2 {
        while world.awaited() != attacker {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        times.push(world.clock());
        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
    }

    assert!(!world.is_embodied(target));
    assert_ne!(times[0], times[1]);
    assert_eq!(
        world.store().own_state(attacker).last_attack(),
        Some(times[1])
    );
}

/// R6: a speed at which a base cost of 100 is paid in 10 time units.
const FAST: u64 = 10;

/// B25: the part the hit number `index` of `attacker` lands on, in a target
/// of `plan`, on the world of `seed`. Only a hit draws a location, so
/// `index` counts the hits of `attacker`, never its attacks.
fn lands_on(seed: u64, attacker: EntityId, index: u64, plan: BodyPlan) -> Part {
    let drawn = draw::draw(seed, Purpose::HitLocation, attacker, index);
    plan.part_of_a_hit(draw::below(drawn, plan.total_weight()))
}

/// The first seed whose first draw for the attacks of `attacker` leaves
/// `remainder` modulo 100 and whose first hit location names the torso of
/// `plan`. Ids do not depend on the seed.
fn seed_striking_the_torso(attacker: EntityId, remainder: u64, plan: BodyPlan) -> u64 {
    (0..10_000)
        .find(|&seed| {
            draw::below(draw::draw(seed, Purpose::Attack, attacker, 0), PERCENT) == remainder
                && lands_on(seed, attacker, 0, plan) == Part::Torso
        })
        .unwrap_or_else(|| panic!("no seed below 10 000 leaves {remainder} on a torso"))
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

    let _ = attack(
        world.store(),
        attacker,
        Direction::NorthEast,
        None,
        &mut draws,
    );
}
