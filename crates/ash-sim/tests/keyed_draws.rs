//! Acceptance of spec 0005, slice S1: keyed draws (ADR 0006).

use ash_core::draw::Purpose;
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::{Action, Refused};
use ash_sim::controller::Controller;
use ash_sim::perception::{self, ChangeKind, Outcome};
use ash_sim::world::World;

/// Any seed: the claims of the long run hold whatever the draws.
const SEED: u64 = 0;

/// The time units of the long run.
const RUN_UNITS: u64 = 5_000;

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

/// A character at (1, 1) and a hostile creature east of it, all at speed 2:
/// each strike costs 50 (A5). With `last`, a
/// second hostile creature, created last, stands south-east of the
/// character. Each creature has one character to strike, so it draws only
/// for the purpose attack.
fn fight(seed: u64, last: bool) -> (World, EntityId, EntityId, Option<EntityId>) {
    let mut world = World::new(seed, Speed::new(2));
    let character = world.awaited();
    let creature = world.create_entity(Speed::new(2), at(2, 1), Controller::Aggression);
    let last = last.then(|| world.create_entity(Speed::new(2), at(2, 2), Controller::Aggression));
    (world, character, creature, last)
}

/// The outcomes of the acts of `entity` stamped before `time`, in order.
fn acts_before(world: &World, entity: EntityId, time: u64) -> Vec<Outcome> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity && change.time.units() < time)
        .filter_map(|change| match change.kind {
            ChangeKind::Act(outcome) => Some(outcome),
            _ => None,
        })
        .collect()
}

fn is_attack(outcome: Outcome) -> bool {
    matches!(outcome, Outcome::Hit(_) | Outcome::Missed(_))
}

/// C42, ADR 0006: the creature created last draws between the others, at
/// zero and at 50. The character strikes twice, and both creatures strike
/// it. Its third turn falls at 100. Every earlier act before then comes
/// before any death the last creature can cause: each earlier entity acts
/// on the same draws in both worlds.
#[test]
fn a_creature_created_last_changes_no_draw_of_the_earlier_entities() {
    for seed in 0..32 {
        let (mut alone, character, creature, _) = fight(seed, false);
        let (mut joined, .., last) = fight(seed, true);
        let last = last.expect("the last creature");
        for world in [&mut alone, &mut joined] {
            for _ in 0..2 {
                assert_eq!(
                    world.submit(Action::Attack(Direction::East)),
                    Ok(()),
                    "seed {seed}"
                );
            }
        }

        for entity in [character, creature] {
            let acts = acts_before(&alone, entity, 100);
            assert!(!acts.is_empty(), "seed {seed}, {entity:?}");
            assert_eq!(
                acts_before(&joined, entity, 100),
                acts,
                "seed {seed}, {entity:?}"
            );
        }
        let between = acts_before(&joined, last, 100);
        assert!(
            between.iter().copied().all(is_attack) && between.len() == 2,
            "seed {seed}: {between:?}"
        );
    }
}

/// ADR 0006, clause 6: a refusal consumes no index.
#[test]
fn a_refused_move_or_attack_leaves_every_count_as_it_was() {
    let (mut world, character, creature, _) = fight(SEED, false);
    assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
    assert_eq!(world.draw_count(character, Purpose::Attack), 1);
    assert_eq!(world.draw_count(creature, Purpose::Attack), 1);
    let before = world.clone();

    // North of (1, 1) is a wall: no move there, and no entity to strike.
    for refused in [
        Action::Move(Direction::North),
        Action::Attack(Direction::North),
    ] {
        assert_eq!(world.submit(refused), Err(Refused), "{refused:?}");
        assert_eq!(world, before, "{refused:?}");
    }
}

/// The skeleton world from `SEED` for `RUN_UNITS`: the character strikes
/// whenever it may and waits otherwise. A death of the character ends the
/// run at the arrival of its stranger, 10 000 later.
fn long_run() -> World {
    let mut world = World::skeleton(SEED);
    while world.clock().units() < RUN_UNITS {
        let attack = world
            .offers()
            .into_iter()
            .map(|offer| offer.action)
            .find(|action| matches!(action, Action::Attack(_)));
        assert_eq!(world.submit(attack.unwrap_or(Action::Wait)), Ok(()));
    }
    world
}

/// ADR 0006, clause 4: a test build of the world crashes when a run consumes
/// one key twice. The run must draw for both purposes it uses.
#[test]
fn over_5_000_time_units_of_the_skeleton_world_no_key_is_consumed_twice() {
    let start = World::skeleton(SEED);
    let character = start.awaited();
    let entities: Vec<EntityId> = perception::snapshot(&start, character)
        .entities
        .into_iter()
        .map(|perceived| perceived.entity)
        .collect();

    let world = long_run();

    let consumed = |purpose| -> u64 {
        entities
            .iter()
            .map(|&entity| world.draw_count(entity, purpose))
            .sum()
    };
    assert!(consumed(Purpose::Roam) > 0, "no roam was drawn");
    assert!(consumed(Purpose::Attack) > 0, "no attack was drawn");
}

/// ADR 0006, clause 3: a count is the number of draws its subject consumed
/// for its purpose. Over the long run, each attack consumes one draw of its
/// attacker for the purpose attack. Each other act of a creature is a roam
/// among the wait and at least one move: one draw for the purpose roam. With
/// one character, no creature picks among attacks, and the character never
/// roams.
#[test]
fn over_the_long_run_each_count_is_the_number_of_draws_of_its_purpose() {
    let start = World::skeleton(SEED);
    let character = start.awaited();
    let creatures: Vec<EntityId> = perception::snapshot(&start, character)
        .entities
        .into_iter()
        .map(|perceived| perceived.entity)
        .filter(|&entity| entity != character)
        .collect();

    let world = long_run();

    let counts = |entity| Purpose::ALL.map(|purpose| world.draw_count(entity, purpose));
    let acts_where = |entity, wanted: fn(Outcome) -> bool| -> u64 {
        let acts = acts_before(&world, entity, u64::MAX);
        u64::try_from(acts.into_iter().filter(|&outcome| wanted(outcome)).count())
            .expect("a count of acts")
    };
    assert!(
        acts_where(character, is_attack) > 0,
        "the character never struck"
    );
    assert_eq!(counts(character), [acts_where(character, is_attack), 0, 0]);
    for creature in creatures {
        let roams = acts_where(creature, |outcome| !is_attack(outcome));
        assert!(roams > 0, "{creature:?} never roamed");
        assert_eq!(
            counts(creature),
            [acts_where(creature, is_attack), roams, 0],
            "{creature:?}"
        );
    }
}

/// The seed and the command log replay the long run, its draw counts
/// included.
#[test]
fn the_long_run_replays_identically_from_its_seed_and_its_command_log() {
    let world = long_run();
    let mut replay = World::skeleton(SEED);
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay, world);
}
