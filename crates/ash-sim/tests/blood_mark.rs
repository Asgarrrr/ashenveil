//! Acceptance of spec 0008, slice S7: the blood on the floor (B20, B24,
//! R13, D4, D11).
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
//!
//! Every world is a duel: the attacker on the start tile strikes the torso
//! of the target east of it at time 0, so the target bleeds from 0 to 300
//! (B20). The target moves at speed 1, so each of its steps costs 100 and
//! its first three steps come at 0, 100 and 200, while its wound bleeds.

use ash_core::entity::EntityId;
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::body::mark::BloodMark;
use ash_sim::body::plan::Part;
use ash_sim::perception::{ChangeKind, Outcome};
use ash_sim::species::Species;
use ash_sim::world::World;

#[path = "world/aim.rs"]
mod aim;
#[path = "world/duel.rs"]
mod duel;
#[path = "perception/outcomes.rs"]
mod outcomes;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "perception/perceived_by.rs"]
mod perceived_by;
#[path = "draw/seed.rs"]
mod seed;
#[path = "world/stranger_after.rs"]
mod stranger_after;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;
#[path = "world/turns.rs"]
mod turns;

use Direction::{East, NorthEast, South, West};
use aim::aim_east;
use duel::{STRIKER_SPEED, TARGET_TILE, attacker_of_a_duel, duel, own};
use outcomes::outcomes_of;
use perceived_by::perceived_by;
use seed::seed_where;
use stranger_after::stranger_after;
use strike::strikes;
use tile::at;
use turns::act_as;

/// R6: the speed of the target, at which a step costs 100.
const TARGET_SPEED: u64 = 1;

/// B20: the time the wound of a hit at 0 stops.
const STOPS: u64 = 300;

/// Turns after which a run through an ellipsis fails instead of hanging.
/// The attacker waits for 5 at a time.
const MOST_TURNS: usize = 20_000;

/// The duel of a seed where the first `hits` attacks of its attacker hit,
/// after the attacker struck the torso of the target of `species` at 0
/// (B26). The world, the attacker and the target, whose turn at 0 comes next.
fn bleeding_duel(species: Species, hits: u64) -> (World, EntityId, EntityId, u64) {
    let attacker = attacker_of_a_duel();
    let seed = seed_where(|seed| (0..hits).all(|index| strikes(seed, attacker, index)));
    let (mut world, attacker, target) = duel(seed, STRIKER_SPEED, species, TARGET_SPEED);
    assert_eq!(act_as(&mut world, attacker, aim_east(Part::Torso)), 0);
    assert!(own(&world, target).drain.bleeds(), "seed {seed}");
    (world, attacker, target, seed)
}

/// The tiles of every blood mark `viewer` perceives in its snapshot, in its
/// order.
fn marks(world: &World, viewer: EntityId) -> Vec<TilePosition> {
    world
        .snapshot(viewer)
        .blood_marks
        .into_iter()
        .map(|mark| mark.position)
        .collect()
}

/// B24: each blood mark `viewer` perceived as it was left, in order: the
/// time, the entity whose step left it and its tile.
fn marks_left(world: &World, viewer: EntityId) -> Vec<(u64, EntityId, TilePosition)> {
    perceived_by(world, viewer)
        .into_iter()
        .filter_map(|change| match change.kind {
            ChangeKind::BloodMark(BloodMark { position }) => {
                Some((change.time.units(), change.entity, position))
            }
            _ => None,
        })
        .collect()
}

/// The target of a bleeding duel steps south, northeast, then east, at 0,
/// 100 and 200: it leaves (2, 1), (2, 2) and (3, 1), and stands on (4, 1).
fn three_steps() -> (World, EntityId, EntityId) {
    let (mut world, attacker, target, _) = bleeding_duel(Species::Character, 1);
    for (time, direction) in [(0, South), (100, NorthEast), (200, East)] {
        assert_eq!(act_as(&mut world, target, Action::Move(direction)), time);
    }
    (world, attacker, target)
}

/// B24: one mark on each tile the bleeding target left, none on the tile it
/// stands on, and the snapshot lists them row by row from the north, each
/// row from the west, whatever the order they were left in.
#[test]
fn a_bleeding_character_that_steps_three_times_leaves_three_marks_on_the_tiles_it_left() {
    let (world, _, target) = three_steps();

    assert_eq!(world.position(target), at(4, 1));
    assert_eq!(marks(&world, target), [TARGET_TILE, at(3, 1), at(2, 2)]);
}

/// B24: an entity that bleeds leaves blood, whatever its species: a bleeding
/// quadruped creature marks the tile it leaves, as a character does.
#[test]
fn a_bleeding_creature_leaves_a_mark_on_the_tile_it_left() {
    let (mut world, attacker, target, _) = bleeding_duel(Species::NeutralCreature, 1);
    act_as(&mut world, target, Action::Move(East));

    assert_eq!(marks(&world, attacker), [TARGET_TILE]);
    assert_eq!(marks_left(&world, attacker), [(0, target, TARGET_TILE)]);
}

/// B24: at most one mark per tile. The third step leaves (2, 1) again, which
/// already holds one: no second mark, and no change of a mark left. A mark
/// never blocks: the second step ends on a marked tile.
#[test]
fn a_second_pass_over_a_marked_tile_leaves_no_second_mark() {
    let (mut world, attacker, target, _) = bleeding_duel(Species::Character, 1);
    for direction in [East, West, East] {
        act_as(&mut world, target, Action::Move(direction));
    }

    assert_eq!(
        outcomes_of(&world, target),
        [East, West, East].map(Outcome::Stepped)
    );
    assert_eq!(marks(&world, target), [TARGET_TILE, at(3, 1)]);
    assert_eq!(
        marks_left(&world, attacker),
        [(0, target, TARGET_TILE), (100, target, at(3, 1))]
    );
}

/// B20, B24: the wound stops at 300, so a step after it leaves no mark,
/// while the step before it left one.
#[test]
fn an_entity_whose_wounds_have_stopped_leaves_no_mark() {
    let (mut world, _, target, _) = bleeding_duel(Species::Character, 1);
    act_as(&mut world, target, Action::Move(East));
    while world.clock().units() < STOPS {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    assert!(!own(&world, target).drain.bleeds());
    act_as(&mut world, target, Action::Move(East));

    assert_eq!(world.position(target), at(4, 1));
    assert_eq!(marks(&world, target), [TARGET_TILE]);
}

/// R13, B24: a bump leaves no tile, so the bleeding target that bumps into
/// the attacker leaves no mark. The attacker does not bleed, so its own step
/// leaves none either.
#[test]
fn neither_a_bump_nor_the_step_of_an_entity_that_does_not_bleed_leaves_a_mark() {
    let (mut world, attacker, target, _) = bleeding_duel(Species::Character, 1);
    act_as(&mut world, target, Action::Move(West));
    act_as(&mut world, attacker, Action::Move(South));

    assert_eq!(outcomes_of(&world, target), [Outcome::Bumped(attacker)]);
    assert!(!own(&world, attacker).drain.bleeds());
    assert_eq!(
        outcomes_of(&world, attacker).last(),
        Some(&Outcome::Stepped(South))
    );
    assert_eq!(marks(&world, attacker), []);
    assert_eq!(marks_left(&world, attacker), []);
}

/// B24, D4: every character perceives every mark, in its snapshot and as it
/// is left: the change right after the step that left it, at its time.
#[test]
fn every_character_perceives_every_mark_in_its_snapshot_and_as_it_is_left() {
    let (world, attacker, target) = three_steps();
    let left = [
        (0, target, TARGET_TILE),
        (100, target, at(2, 2)),
        (200, target, at(3, 1)),
    ];

    for viewer in [attacker, target] {
        assert_eq!(marks(&world, viewer), [TARGET_TILE, at(3, 1), at(2, 2)]);
        assert_eq!(marks_left(&world, viewer), left, "{viewer:?}");
        let changes = perceived_by(&world, viewer);
        for (time, entity, position) in left {
            let mark = changes
                .iter()
                .position(|change| change.kind == ChangeKind::BloodMark(BloodMark { position }))
                .expect("the mark was perceived");
            let step = changes[mark - 1];
            assert_eq!(
                (step.time.units(), step.entity),
                (time, entity),
                "{viewer:?}"
            );
            assert!(
                matches!(step.kind, ChangeKind::Act(Outcome::Stepped(_))),
                "{viewer:?}: {step:?}"
            );
        }
    }
}

/// The target of a bleeding duel steps east at 0 and leaves (2, 1). The
/// attacker steps onto that tile, then strikes the head of the target twice
/// and kills it (B8, B13), and waits until the stranger of the target
/// arrives (D9). The world, the attacker, the dead target and the seed.
fn a_mark_and_a_death() -> (World, EntityId, EntityId, u64) {
    let (mut world, attacker, target, seed) = bleeding_duel(Species::Character, 3);
    act_as(&mut world, target, Action::Move(East));
    act_as(&mut world, attacker, Action::Move(East));
    act_as(&mut world, attacker, aim_east(Part::Head));
    act_as(&mut world, attacker, aim_east(Part::Head));
    assert!(!world.is_embodied(target), "seed {seed}");
    for _ in 0..MOST_TURNS {
        if world.stranger_of(target).is_some() {
            return (world, attacker, target, seed);
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("seed {seed}: {MOST_TURNS} turns bring no stranger");
}

/// B24, D4, D11: no effect removes a mark, so it outlives the entity that
/// left it, and the stranger that arrives after that death perceives it in
/// its snapshot, as every other character does. The attacker stood on it.
#[test]
fn a_mark_outlives_the_entity_that_left_it_and_a_stranger_perceives_it() {
    let (world, attacker, target, _) = a_mark_and_a_death();
    let stranger = stranger_after(&world, target);

    assert_eq!(world.position(attacker), TARGET_TILE);
    assert_eq!(marks(&world, stranger), [TARGET_TILE]);
    assert_eq!(marks(&world, attacker), [TARGET_TILE]);
}

/// F6: the marks are saved state. A world built from the same seed, given
/// the same commands, is the same world, its marks included.
#[test]
fn a_world_replays_identically_from_its_seed_and_its_command_log() {
    let (run, attacker, _, seed) = a_mark_and_a_death();
    let (mut replay, ..) = duel(seed, STRIKER_SPEED, Species::Character, TARGET_SPEED);
    for &action in run.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }

    assert_eq!(marks(&replay, attacker), [TARGET_TILE]);
    assert_eq!(replay, run);
}
