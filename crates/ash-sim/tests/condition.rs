//! Acceptance of spec 0002, slice S4: the character sees the fight.
//!
//! B35 holds four conditions. This target shows the two a body of nearly
//! whole blood reaches: unhurt and wounded. Badly wounded and dying read a
//! blood below half of its maximum, and every run here ends within a few
//! hits of the first, which leaves the target far above that: one wound
//! drains 3 blood of 20 over its whole life (B20).
//! `crates/ash-sim/tests/bleeding.rs` reaches both rows, where a character
//! bleeds to death and another perceives each row it passes.
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the character starts at (1, 1). The doors at (8, 4) and (4, 5) lead to
//! the rest of the 30 by 20 map (`crates/ash-sim/tests/fixed_map.rs`):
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
use ash_core::tile::Direction;
use ash_core::time::Time;
use ash_sim::action::Action;
use ash_sim::body::PartState;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome, PerceivedChange, PerceivedHealth};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "chase/chase.rs"]
mod chase;
#[path = "draw/location.rs"]
mod location;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "perception/perceived_by.rs"]
mod perceived_by;
#[path = "draw/seed.rs"]
#[expect(dead_code, reason = "this test needs several seeds, never one")]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "chase/strike_or_chase.rs"]
mod strike_or_chase;
#[path = "world/tile.rs"]
mod tile;
#[path = "world/world_with_creatures.rs"]
mod world_with_creatures;

use location::lands_on;
use perceived::perceived;
use perceived_by::perceived_by;
use seed::seeds_where;
use strike::strikes;
use strike_or_chase::strike_or_chase;
use tile::at;
use world_with_creatures::{setup_with_creatures, world_with_creatures};

/// Character turns after which a hunt that has not hit its target fails.
const HUNT_TURNS: usize = 2_000;

/// A6, B13, B37: whether, on `seed`, the first two hits of the character on
/// the hostile creature both land on its torso, which runs out of points at
/// the second and takes live from it, before the creature empties a carrier
/// of live of the character. Next to each other, the character strikes every
/// 50 and the creature every 100 (R6, C34), so the creature strikes at most
/// once more than the character.
fn the_hunt_ends_first(seed: u64, character: EntityId, hostile: EntityId) -> bool {
    if !(0..2).all(|hit| lands_on(seed, character, hit, BodyPlan::Quadruped) == Part::Torso) {
        return false;
    }
    let mut hits = 0;
    // A hunt strikes at most once a turn: a second hit later than
    // `HUNT_TURNS` strikes serves no hunt of the test.
    let strikes_of_a_hunt = 0..u64::try_from(HUNT_TURNS).expect("a count of turns");
    let Some(last) = strikes_of_a_hunt.into_iter().find(|&index| {
        hits += u64::from(strikes(seed, character, index));
        hits == 2
    }) else {
        return false;
    };
    // B6, B13: 2 hits empty the head of a biped and 3 its torso; no other
    // part of it carries live.
    let locations: Vec<Part> = (0..=last.saturating_add(1))
        .filter(|&index| strikes(seed, hostile, index))
        .enumerate()
        .map(|(hit, _)| {
            let hit = u64::try_from(hit).expect("a count of hits");
            lands_on(seed, hostile, hit, BodyPlan::Biped)
        })
        .collect();
    let landed = |part| locations.iter().filter(|&&on| on == part).count();
    landed(Part::Head) < 2 && landed(Part::Torso) < 3
}

/// B34, B35: the condition `viewer` perceives of `entity`, another entity.
fn condition_of(world: &World, viewer: EntityId, entity: EntityId) -> Condition {
    match perceived(world, viewer, entity).health {
        PerceivedHealth::Sensed(sensed) => sensed.condition,
        PerceivedHealth::Own(_) => panic!("{viewer:?} reads the numbers of {entity:?}"),
    }
}

/// B33: the points of `part` of `entity` and its maximum, as `entity` alone
/// reads them (R18).
fn own_points(world: &World, entity: EntityId, part: Part) -> (u32, u32) {
    match perceived(world, entity, entity).health {
        PerceivedHealth::Own(own) => match own.body.part(part) {
            Some(points) => (points.current, points.max),
            None => panic!("the plan of {entity:?} holds no {part:?}"),
        },
        PerceivedHealth::Sensed(_) => panic!("{entity:?} reads no numbers of its own"),
    }
}

/// B38: whether `entity` reads every part and the blood of its own body at
/// their maximum.
fn is_whole(world: &World, entity: EntityId) -> bool {
    match perceived(world, entity, entity).health {
        PerceivedHealth::Own(own) => {
            own.blood.current >= own.blood.max
                && own
                    .body
                    .parts()
                    .all(|(_, points)| points.current >= points.max)
        }
        PerceivedHealth::Sensed(_) => panic!("{entity:?} reads no numbers of its own"),
    }
}

/// True when `change` is a hit of `attacker` on `target`, on whatever part
/// its location draw named (B36).
fn is_hit(change: PerceivedChange, attacker: EntityId, target: EntityId) -> bool {
    change.entity == attacker
        && matches!(change.kind, ChangeKind::Act(Outcome::Hit { target: struck, .. }) if struck == target)
}

/// The index of each change of condition among the changes `character`
/// perceived.
fn condition_changes(world: &World, character: EntityId) -> Vec<usize> {
    perceived_by(world, character)
        .iter()
        .enumerate()
        .filter(|(_, change)| matches!(change.kind, ChangeKind::Condition(_)))
        .map(|(index, _)| index)
        .collect()
}

/// The character chases and strikes `target` until a strike hits. Returns
/// the index of that hit among the changes the character perceived, and
/// its time. `None` when the character dies first, or when no strike hits
/// in `HUNT_TURNS` turns.
fn hunt_until_hit(
    world: &mut World,
    character: EntityId,
    target: EntityId,
) -> Option<(usize, Time)> {
    for _ in 0..HUNT_TURNS {
        let action = strike_or_chase(world, perceived(world, character, target).position);
        let seen = perceived_by(world, character).len();
        let time = world.clock();
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
        if !world.is_embodied(character) {
            return None;
        }
        if is_hit(perceived_by(world, character)[seen], character, target) {
            return Some((seen, time));
        }
    }
    None
}

#[test]
fn the_first_hit_moves_a_creature_from_unhurt_to_wounded_perceived_right_after_the_hit() {
    // The seeds where the character hits each creature before the hostile
    // one kills it: a predicate on the run.
    let seeds: [u64; 24] = seeds_where(|seed| {
        (0..2).all(|prey| {
            let (mut world, character, creatures) = world_with_creatures(seed);
            hunt_until_hit(&mut world, character, creatures[prey]).is_some()
        })
    });
    let mut hunts_with_a_miss_first = 0;
    for seed in seeds {
        // The hostile creature, then the neutral one: an attack strikes
        // either (A3), and both follow the plan of a quadruped (B6).
        for prey in 0..2 {
            let (mut world, character, creatures) = world_with_creatures(seed);
            let target = creatures[prey];
            let other = creatures[1 - prey];
            // A10, B35: a whole body is unhurt.
            for creature in creatures {
                assert_eq!(
                    condition_of(&world, character, creature),
                    Condition::Unhurt,
                    "seed {seed}, prey {prey}"
                );
            }

            let (hit, time) = hunt_until_hit(&mut world, character, target)
                .unwrap_or_else(|| panic!("seed {seed}, prey {prey}: no hit"));

            // A10, A11, B35, B36: the body is no longer whole, so it shows
            // the condition wounded. The state of the part the hit named
            // comes right after the hit, and the condition right after it,
            // both at the time of the hit. A single hit leaves every part of
            // a quadruped hurt or out of use (B6, B9), so the state always
            // changes; which part the draw named is the claim of `body.rs`.
            let changes = perceived_by(&world, character);
            let state = changes.get(hit + 1).copied();
            assert!(
                state.is_some_and(|state| (state.time, state.entity) == (time, target)
                    && matches!(state.kind, ChangeKind::PartState { .. })),
                "seed {seed}, prey {prey}: {state:?}"
            );
            // B20, B34: the hit opened a wound, so the bleeding comes
            // between the state of the part and the condition.
            assert_eq!(
                changes.get(hit + 2),
                Some(&PerceivedChange {
                    time,
                    entity: target,
                    kind: ChangeKind::Bleeds(true),
                }),
                "seed {seed}, prey {prey}"
            );
            assert_eq!(
                changes.get(hit + 3),
                Some(&PerceivedChange {
                    time,
                    entity: target,
                    kind: ChangeKind::Condition(Condition::Wounded),
                }),
                "seed {seed}, prey {prey}"
            );
            // It is the only one the character perceives: no miss changes a
            // condition, and the character never perceives its own (A9).
            assert_eq!(
                condition_changes(&world, character),
                [hit + 3],
                "seed {seed}, prey {prey}"
            );
            let missed_first = changes[..hit]
                .iter()
                .any(|change| change.kind == ChangeKind::Act(Outcome::Missed(target)));
            hunts_with_a_miss_first += usize::from(missed_first);

            // A10: the character perceives the creature it struck as
            // wounded, and the other as before.
            assert_eq!(
                condition_of(&world, character, target),
                Condition::Wounded,
                "seed {seed}, prey {prey}"
            );
            assert_eq!(
                condition_of(&world, character, other),
                Condition::Unhurt,
                "seed {seed}, prey {prey}"
            );
        }
    }
    // The hunts differ: some miss before they hit.
    assert!(hunts_with_a_miss_first > 0);
}

#[test]
fn the_lethal_hit_adds_no_condition_change() {
    let (_, character, [hostile, _]) = world_with_creatures(0);
    let seeds: [u64; 24] = seeds_where(|seed| the_hunt_ends_first(seed, character, hostile));
    for seed in seeds {
        let (mut world, character, [hostile, _]) = world_with_creatures(seed);

        let (first, _) = hunt_until_hit(&mut world, character, hostile)
            .unwrap_or_else(|| panic!("seed {seed}: no first hit"));
        let (lethal, time) = hunt_until_hit(&mut world, character, hostile)
            .unwrap_or_else(|| panic!("seed {seed}: no lethal hit"));

        // A8, A11: the death follows the lethal hit, at the same time.
        assert_eq!(
            perceived_by(&world, character).get(lethal + 1),
            Some(&PerceivedChange {
                time,
                entity: hostile,
                kind: ChangeKind::Death,
            }),
            "seed {seed}"
        );
        // The creature changed condition once, after its first hit, the
        // state of the part it landed on and the bleeding it opened: a dead
        // creature has no condition.
        assert_eq!(
            condition_changes(&world, character),
            [first + 3],
            "seed {seed}"
        );
    }
}

#[test]
fn the_snapshot_of_a_character_holds_its_own_numbers_and_the_condition_of_the_others() {
    let (mut world, first, creatures) = setup_with_creatures(0);
    let second = world.create_entity(
        Species::Character.parameters(),
        at(4, 4),
        Controller::Player,
    );
    let world = world.start();

    // A9, A10, B33, B34: the numbers of the character the snapshot is for,
    // and of no other entity: not of the other character, not of the awaited
    // one. B38: every body is whole, so every condition is unhurt.
    assert_eq!(world.awaited(), first);
    for (viewer, other) in [(first, second), (second, first)] {
        assert!(is_whole(&world, viewer), "{viewer:?}");
        for entity in creatures.into_iter().chain([other]) {
            assert_eq!(
                condition_of(&world, viewer, entity),
                Condition::Unhurt,
                "{viewer:?} perceives {entity:?}"
            );
        }
    }
}

/// R6: the speed of an attacker that strikes ten times faster than its
/// target waits, so the target heals nothing between two blows (B38).
const STRIKER_SPEED: u64 = 10;

/// The attacker and the target of `each_hit_on_a_character`: ids do not
/// depend on the seed, so a predicate on the draws reads them before its
/// world exists.
fn duel(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(STRIKER_SPEED));
    let attacker = world.awaited();
    let target = world.create_entity(
        Species::Character.parameters(),
        at(2, 1),
        Controller::Player,
    );
    (world.start(), attacker, target)
}

#[test]
fn each_hit_on_a_character_shows_the_part_and_the_condition_to_the_other_and_its_numbers_to_itself()
{
    let mut misses = 0;
    // B25: on each of these seeds the first two hits of the attacker land on
    // the torso of the target. A miss between them draws no location, so the
    // misses stay free.
    let attacker = duel(0).1;
    let seeds: [u64; 8] = seeds_where(|seed| {
        (0..2).all(|hit| lands_on(seed, attacker, hit, BodyPlan::Biped) == Part::Torso)
    });
    for seed in seeds {
        // The attacker strikes the character east of it, which waits.
        let (mut world, attacker, target) = duel(seed);

        // B6, B8, B9, B35: the torso of a biped holds 8 points, less 3 at
        // each hit. Twice 5 is more than 8, so the part stays unhurt and the
        // body, no longer whole, turns wounded; twice 2 is 8 or less, so the
        // part turns hurt and the condition stays.
        // B20, B34: the first hit opens the only wound of the duel, so the
        // bleeding is a sign of that hit alone.
        let hits = [
            (
                5,
                vec![
                    ChangeKind::Bleeds(true),
                    ChangeKind::Condition(Condition::Wounded),
                ],
            ),
            (
                2,
                vec![ChangeKind::PartState {
                    part: Part::Torso,
                    state: PartState::Hurt,
                }],
            ),
        ];
        for (left, signs) in hits {
            let mut turns = 0;
            let time = loop {
                assert!(
                    turns < HUNT_TURNS,
                    "seed {seed}: no hit leaves {left} points in {HUNT_TURNS} turns"
                );
                turns += 1;
                if world.awaited() == target {
                    assert_eq!(world.submit(Action::Wait), Ok(()));
                    continue;
                }
                let seen = world.perceived_changes().len();
                let time = world.clock();
                assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
                // B23: an event of a body comes before the turns of its
                // time, so the time holds out the next loss of blood, which
                // the window after the attack would otherwise carry.
                let changes: Vec<PerceivedChange> = world.perceived_changes()[seen..]
                    .iter()
                    .filter(|change| change.time == time)
                    .copied()
                    .collect();
                if is_hit(changes[0], attacker, target) {
                    // A11, B33, B36: the hit, then the numbers of the target,
                    // then its sign, at the same time. No test builds the
                    // numbers, so the points are read beside the list.
                    assert_eq!(
                        changes[1].time, time,
                        "seed {seed}, {left} points left: {changes:?}"
                    );
                    assert!(
                        matches!(changes[1].kind, ChangeKind::Health(_))
                            && changes[1].entity == target,
                        "seed {seed}, {left} points left: {changes:?}"
                    );
                    assert_eq!(
                        changes[2..],
                        signs
                            .iter()
                            .map(|&kind| PerceivedChange {
                                time,
                                entity: target,
                                kind,
                            })
                            .collect::<Vec<_>>(),
                        "seed {seed}, {left} points left"
                    );
                    break time;
                }
                // A6: a miss changes nothing else.
                assert_eq!(
                    changes,
                    [PerceivedChange {
                        time,
                        entity: attacker,
                        kind: ChangeKind::Act(Outcome::Missed(target)),
                    }],
                    "seed {seed}"
                );

                misses += 1;
            };

            // A10, B34: the attacker perceives the condition, never a number.
            assert_eq!(
                condition_of(&world, attacker, target),
                Condition::Wounded,
                "seed {seed}, at {time:?}"
            );
            // A9, B33: the struck character perceives the points of its own
            // parts, as numbers.
            assert_eq!(
                own_points(&world, target, Part::Torso),
                (left, 8),
                "seed {seed}, at {time:?}"
            );
            // Nothing struck the attacker (A13).
            assert_eq!(
                condition_of(&world, target, attacker),
                Condition::Unhurt,
                "seed {seed}, at {time:?}"
            );
            assert!(is_whole(&world, attacker), "seed {seed}, at {time:?}");
        }
    }
    // The seeds differ: some strikes miss.
    assert!(misses > 0);
}
