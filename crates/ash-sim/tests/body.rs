//! Acceptance of spec 0008, slice S2: parts replace the hit points (B1 to
//! B10, B13, B25, B33 to B36, B38, B39).
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the first character of every world starts at (1, 1). The doors at (8, 4)
//! and (4, 5) lead to the rest of the 30 by 20 map
//! (`crates/ash-sim/tests/fixed_map.rs`):
//!
//! ```text
//!   012345678
//! 0 #########
//! 1 #.......#
//! 2 #....#..#
//! 3 #.....#.#
//! 4 #........
//! 5 ####.####
//! ```

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;
use ash_sim::action::Action;
use ash_sim::body::function::{self, Function};
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::body::{Body, PartState};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome, OwnHealth, PerceivedChange, PerceivedHealth};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/act.rs"]
mod act;
#[path = "perception/change.rs"]
mod change;
#[path = "draw/location.rs"]
mod location;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "perception/perceived_by.rs"]
mod perceived_by;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;

use act::act;
use change::change;
use location::lands_on;
use perceived::perceived;
use perceived_by::perceived_by;
use seed::seed_where;
use strike::strikes;

/// The tile east of the start tile, where the target of every duel stands.
const TARGET_TILE: TilePosition = TilePosition { x: 2, y: 1, z: 0 };

/// R6: the speed of an attacker that strikes ten times faster than its
/// target waits, so the target heals nothing between two blows.
const STRIKER_SPEED: u64 = 10;

/// Turns after which a rest that has not filled a body fails.
const MOST_TURNS: usize = 400;

/// Two entities side by side, both under a player's controller so that
/// neither acts on its own: the attacker on the start tile of every world,
/// and a target of `species` east of it. The test drives every turn.
fn duel(
    seed: u64,
    attacker_speed: u64,
    species: Species,
    target_speed: u64,
) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(attacker_speed));
    let attacker = setup.awaited();
    let target = setup.create_entity(
        species.parameters().with_speed(Speed::new(target_speed)),
        TARGET_TILE,
        Controller::Player,
    );
    (setup.start(), attacker, target)
}

/// The attacker of every duel. Ids do not depend on the seed, so a predicate
/// on the draws of the attacker reads it before its world exists.
fn attacker_of_a_duel() -> EntityId {
    let (_, attacker, _) = duel(0, 1, Species::Character, 1);
    attacker
}

/// `actor` takes `action` at its next turn, every other entity waiting until
/// then (H1). The time it acted at. The bound fails by assertion instead of
/// hanging when a death leaves no turn of `actor` to come (B22, D1).
#[track_caller]
fn act_as(world: &mut World, actor: EntityId, action: Action) -> Time {
    for _ in 0..MOST_TURNS {
        if world.awaited() == actor {
            let time = world.clock();
            assert_eq!(world.submit(action), Ok(()));
            return time;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("{MOST_TURNS} turns bring no turn of {actor:?}")
}

/// B33: the numbers of the body of `entity`, which only its own controller
/// receives (R18). Test evidence, as the offers of a creature are.
fn own(world: &World, entity: EntityId) -> OwnHealth {
    match perceived(world, entity, entity).health {
        PerceivedHealth::Own(own) => own,
        PerceivedHealth::Sensed(_) => panic!("{entity:?} reads no numbers of its own"),
    }
}

/// B2: the current points of `part` of `entity`.
fn points(world: &World, entity: EntityId, part: Part) -> u32 {
    points_of(&own(world, entity), part)
}

fn points_of(own: &OwnHealth, part: Part) -> u32 {
    match own.body.part(part) {
        Some(points) => points.current,
        None => panic!("the plan of this body holds no {part:?}"),
    }
}

/// B38: whether every part and the blood of `own` are at their maximum.
fn is_whole(own: &OwnHealth) -> bool {
    own.blood.current >= own.blood.max
        && own
            .body
            .parts()
            .all(|(_, points)| points.current >= points.max)
}

/// B33: the numbers `entity` perceived of its own body, in order.
fn own_numbers(world: &World, entity: EntityId) -> Vec<OwnHealth> {
    perceived_by(world, entity)
        .into_iter()
        .filter_map(|change| match change.kind {
            ChangeKind::Health(own) if change.entity == entity => Some(own),
            _ => None,
        })
        .collect()
}

/// B34: what `viewer` perceived of the body of `entity`, in order. A number
/// of it stays in the list, so a test that expects none asserts R18 instead
/// of defining it away.
fn signs_of(world: &World, viewer: EntityId, entity: EntityId) -> Vec<PerceivedChange> {
    perceived_by(world, viewer)
        .into_iter()
        .filter(|change| {
            change.entity == entity
                && matches!(
                    change.kind,
                    ChangeKind::Condition(_)
                        | ChangeKind::PartState { .. }
                        | ChangeKind::Bleeds(_)
                        | ChangeKind::Health(_)
                )
        })
        .collect()
}

/// B9, B34: the state `viewer` perceives of `part` of `entity`.
fn state(world: &World, viewer: EntityId, entity: EntityId, part: Part) -> PartState {
    match perceived(world, viewer, entity).health {
        PerceivedHealth::Sensed(sensed) => match sensed.body.part(part) {
            Some(signs) => signs.state,
            None => panic!("the plan of {entity:?} holds no {part:?}"),
        },
        PerceivedHealth::Own(_) => panic!("{viewer:?} reads the numbers of {entity:?}"),
    }
}

/// B25: a plain hit lands on the part its draw names, and takes 3 points
/// from it. Every character that perceives the attack perceives the part,
/// and the struck character alone perceives its new numbers (B33, B36).
#[test]
fn a_plain_hit_lands_on_the_part_its_draw_names() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| {
        strikes(seed, striker, 0) && lands_on(seed, striker, 0, BodyPlan::Biped) == Part::Torso
    });
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);

    let hit = act_as(&mut world, attacker, Action::Attack(Direction::East));

    // B6, B8: the torso of a biped holds 8 points, and a hit removes 3.
    let struck = own(&world, target);
    assert_eq!(
        (points_of(&struck, Part::Torso), 8),
        (5, struck.body.part(Part::Torso).expect("a torso").max)
    );
    for (part, points) in struck.body.parts() {
        if part != Part::Torso {
            assert_eq!(points.current, points.max, "{part:?}");
        }
    }
    // B6, B19: the blood of a character is 20, and the wound the hit opened
    // has drained none of it yet (B21).
    assert_eq!((struck.blood.current, struck.blood.max), (20, 20));

    // B36: the hit names the part, and both characters perceive it.
    let named = act(
        hit.units(),
        attacker,
        Outcome::Hit {
            target,
            part: Part::Torso,
        },
    );
    assert!(perceived_by(&world, attacker).contains(&named));
    assert!(perceived_by(&world, target).contains(&named));

    // B33: the struck character perceives its own numbers and nothing else
    // of itself.
    assert_eq!(
        signs_of(&world, target, target),
        [change(hit.units(), target, ChangeKind::Health(struck))]
    );
    // B9, B35: twice 5 is more than 8, so the torso is still unhurt and no
    // state of a part is perceived; the body is no longer whole, so the
    // condition becomes wounded.
    assert_eq!(
        state(&world, attacker, target, Part::Torso),
        PartState::Unhurt
    );
    // B20, B34: the hit opened a wound, so the body bleeds, a sign that comes
    // before the condition.
    assert_eq!(
        signs_of(&world, attacker, target),
        [
            change(hit.units(), target, ChangeKind::Bleeds(true)),
            change(
                hit.units(),
                target,
                ChangeKind::Condition(Condition::Wounded)
            ),
        ]
    );
}

/// B9, B34: a second hit on the torso leaves it hurt, and another character
/// perceives the new state of the part and no number.
#[test]
fn a_hit_that_leaves_a_part_hurt_shows_its_state_and_no_number() {
    let striker = attacker_of_a_duel();
    let seed = seed_where(|seed| {
        (0..2).all(|index| {
            strikes(seed, striker, index)
                && lands_on(seed, striker, index, BodyPlan::Biped) == Part::Torso
        })
    });
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);

    let first = act_as(&mut world, attacker, Action::Attack(Direction::East));
    let second = act_as(&mut world, attacker, Action::Attack(Direction::East));

    // B9: twice 2 is 8 or less, so the torso of 8 points is hurt.
    assert_eq!(points(&world, target, Part::Torso), 2);
    assert_eq!(
        state(&world, attacker, target, Part::Torso),
        PartState::Hurt
    );
    assert_eq!(
        signs_of(&world, attacker, target),
        [
            change(first.units(), target, ChangeKind::Bleeds(true)),
            change(
                first.units(),
                target,
                ChangeKind::Condition(Condition::Wounded)
            ),
            change(
                second.units(),
                target,
                ChangeKind::PartState {
                    part: Part::Torso,
                    state: PartState::Hurt,
                }
            ),
        ]
    );
}

/// B10: a hit on a part out of use removes no points, and still names it.
#[test]
fn a_hit_on_a_part_out_of_use_removes_no_points() {
    const LEGS: [Part; 4] = [
        Part::FrontRightLeg,
        Part::FrontLeftLeg,
        Part::RearRightLeg,
        Part::RearLeftLeg,
    ];
    let striker = attacker_of_a_duel();
    let on_one_leg = |seed: u64| {
        let first = lands_on(seed, striker, 0, BodyPlan::Quadruped);
        (0..2).all(|index| strikes(seed, striker, index))
            && LEGS.contains(&first)
            && lands_on(seed, striker, 1, BodyPlan::Quadruped) == first
    };
    let seed = seed_where(on_one_leg);
    let leg = lands_on(seed, striker, 0, BodyPlan::Quadruped);
    // B38: the healing time of a creature is 20, so the waiting entity must
    // wait in steps of less than that to regain no point between the blows.
    let (mut world, attacker, target) =
        duel(seed, STRIKER_SPEED, Species::NeutralCreature, STRIKER_SPEED);

    let first = act_as(&mut world, attacker, Action::Attack(Direction::East));
    // B6, B8: a leg of a quadruped holds 2 points, and a hit removes 3.
    assert_eq!(points(&world, target, leg), 0);
    let second = act_as(&mut world, attacker, Action::Attack(Direction::East));

    assert_eq!(points(&world, target, leg), 0);
    assert_eq!(state(&world, attacker, target, leg), PartState::OutOfUse);
    let named = |time: Time| act(time.units(), attacker, Outcome::Hit { target, part: leg });
    let perceived = perceived_by(&world, attacker);
    assert!(perceived.contains(&named(first)));
    assert!(perceived.contains(&named(second)));
}

/// B13: an entity dies when the value of live is nothing. The head and the
/// torso carry live, all of them, so either part out of use kills.
#[test]
fn an_entity_dies_when_a_carrier_of_live_goes_out_of_use() {
    // B6, B8: the head of a biped holds 4 points and its torso 8, so two
    // hits take the head out of use and three the torso.
    for (part, hits) in [(Part::Head, 2_u64), (Part::Torso, 3)] {
        let striker = attacker_of_a_duel();
        let seed = seed_where(|seed| {
            (0..hits).all(|index| {
                strikes(seed, striker, index)
                    && lands_on(seed, striker, index, BodyPlan::Biped) == part
            })
        });
        let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, Species::Character, 1);

        let mut lethal = Time::ZERO;
        for _ in 0..hits {
            lethal = act_as(&mut world, attacker, Action::Attack(Direction::East));
        }

        // D1, D2: the entity leaves the world and its corpse lies on its
        // tile, and every character perceives the death.
        assert!(!world.is_embodied(target), "{part:?}");
        let corpses = world.snapshot(attacker).corpses;
        assert_eq!(
            corpses
                .iter()
                .map(|corpse| corpse.position)
                .collect::<Vec<_>>(),
            [TARGET_TILE],
            "{part:?}"
        );
        assert!(
            perceived_by(&world, attacker).contains(&change(
                lethal.units(),
                target,
                ChangeKind::Death
            )),
            "{part:?}"
        );
    }
}

/// B5: no single hit kills an unhurt body, in either plan.
#[test]
fn no_single_hit_kills_an_unhurt_body_in_either_plan() {
    for plan in BodyPlan::ALL {
        // B13: live reads the states of its carriers, never the blood.
        let whole = Body::whole(plan, 0);
        for planned in plan.parts() {
            let hit = whole.hit(plan, planned.part());
            assert!(
                !function::value(plan, hit, Function::Live).is_nothing(),
                "{plan:?}, {:?}",
                planned.part()
            );
        }
    }
}

/// B39: the seed whose first hit of the attacker lands on the torso of a
/// biped and whose second lands on one of its legs.
fn healing_seed() -> u64 {
    const LEGS: [Part; 2] = [Part::RightLeg, Part::LeftLeg];
    let striker = attacker_of_a_duel();
    seed_where(|seed| {
        (0..2).all(|index| strikes(seed, striker, index))
            && lands_on(seed, striker, 0, BodyPlan::Biped) == Part::Torso
            && LEGS.contains(&lands_on(seed, striker, 1, BodyPlan::Biped))
    })
}

/// The duel of B39 on `seed`, before any command. Both at speed 1: the
/// target waits 50 time units at a time, so it regains no point before the
/// second blow, and the attacker, unhurt, never heals.
fn healing_duel(seed: u64) -> (World, EntityId, EntityId) {
    duel(seed, 1, Species::Character, 1)
}

/// `healing_duel` played to its two hits: the torso of the target at 5 of 8
/// and the leg the draw named at 1 of 4.
fn struck_on_the_torso_and_a_leg(seed: u64) -> (World, EntityId, Part) {
    let striker = attacker_of_a_duel();
    let leg = lands_on(seed, striker, 1, BodyPlan::Biped);
    let (mut world, attacker, target) = healing_duel(seed);
    for _ in 0..2 {
        act_as(&mut world, attacker, Action::Attack(Direction::East));
    }
    assert_eq!(
        (
            points(&world, target, Part::Torso),
            points(&world, target, leg)
        ),
        (5, 1)
    );
    (world, target, leg)
}

/// H8: every entity waits until the body of `target` is whole (B38).
#[track_caller]
fn rest_to_a_whole_body(world: &mut World, target: EntityId) {
    for _ in 0..MOST_TURNS {
        if is_whole(&own(world, target)) {
            return;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("{MOST_TURNS} turns leave the body of {target:?} short of whole");
}

/// B39: the blood takes every point before any part, then the point goes to
/// the part that misses the most points, the first in plan order among
/// equals.
#[test]
fn a_wait_heals_the_part_that_misses_the_most_first_in_plan_order() {
    let (mut world, target, leg) = struck_on_the_torso_and_a_leg(healing_seed());
    let struck = own_numbers(&world, target).len();

    rest_to_a_whole_body(&mut world, target);

    let numbers: Vec<OwnHealth> = own_numbers(&world, target)
        .into_iter()
        .skip(struck)
        .collect();
    let parts = |own: &OwnHealth| (points_of(own, Part::Torso), points_of(own, leg));
    // B20, B39: the two wounds drain blood, and no part takes a point back
    // while the blood is short of its maximum.
    assert!(
        numbers
            .iter()
            .all(|own| own.blood.current == own.blood.max || parts(own) == (5, 1)),
        "{:?}",
        numbers
            .iter()
            .map(|own| (parts(own), own.blood.current))
            .collect::<Vec<_>>()
    );
    // The torso misses 2 and the leg 3, so the leg takes the first point;
    // then the torso wins the tie at 2 and 2 by plan order, and so on.
    let regained = numbers
        .iter()
        .map(parts)
        .fold(Vec::new(), |mut order, points| {
            if order.last() != Some(&points) {
                order.push(points);
            }
            order
        });
    assert_eq!(
        regained,
        [(5, 1), (6, 1), (6, 2), (7, 2), (7, 3), (8, 3), (8, 4)]
    );
}

/// H5, B40: waiting time adds up only while the body is not whole, so a
/// wait of a whole body changes no number.
#[test]
fn a_whole_body_stops_adding_up_waiting_time() {
    let (mut world, target, _) = struck_on_the_torso_and_a_leg(healing_seed());
    rest_to_a_whole_body(&mut world, target);
    let waiting = |world: &mut World| {
        // The bound fails by assertion instead of hanging when a death
        // leaves no turn of the target to come (B22, D1).
        for _ in 0..MOST_TURNS {
            if world.awaited() == target {
                return world.turn(target).map(|turn| turn.waiting_time);
            }
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        panic!("{MOST_TURNS} turns bring no turn of {target:?}")
    };
    let before = waiting(&mut world);
    let numbers = own_numbers(&world, target).len();

    assert_eq!(world.submit(Action::Wait), Ok(()));

    assert_eq!(waiting(&mut world), before);
    assert_eq!(own_numbers(&world, target).len(), numbers);
}

/// The hit locations and the healing order of this slice replay from the
/// seed and the command log alone (ADR 0006).
#[test]
fn the_run_replays_identically() {
    let seed = healing_seed();
    let (mut world, target, _) = struck_on_the_torso_and_a_leg(seed);
    rest_to_a_whole_body(&mut world, target);

    let (mut replay, _, _) = healing_duel(seed);
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }

    assert_eq!(replay.perceived_changes(), world.perceived_changes());
    assert_eq!(replay, world);
}
