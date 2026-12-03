//! Acceptance of spec 0005, slice S3: one controller drives every creature,
//! from the regard of its entity toward each species (C9 to C12, C21).
//!
//! The old room of the fixed map, with x to the east and y to the south;
//! the character starts at (1, 1). The hall spans x 9 to 28 and y 1 to 7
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

use ash_core::draw::{self, Purpose};
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::perception::{self, ChangeKind, Disposition, Outcome};
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;

use seed::seed_where;
use strike::strikes;

/// The seeds of a claim that holds on every seed: whatever the draws pick,
/// hit or miss, the claim stands.
const ANY_SEEDS: core::ops::Range<u64> = 0..32;

/// The waits of the character, 50 each, in a run of the two creatures. The
/// neutral creature acts at speed 2, the being hostile by nature at speed 1
/// (C34). Both start 19 moves or more from the character.
const WAITS: usize = 10;

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

/// The acts of `entity`, in order.
fn outcomes_of(world: &World, entity: EntityId) -> Vec<Outcome> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity)
        .filter_map(|change| match change.kind {
            ChangeKind::Act(outcome) => Some(outcome),
            ChangeKind::Death
            | ChangeKind::Condition(_)
            | ChangeKind::Disposition { .. }
            | ChangeKind::Arrival(_)
            | ChangeKind::HitPoints { .. } => None,
        })
        .collect()
}

/// Whether `outcome` is an attack on `target`, a hit or a miss.
fn attacks(outcome: Outcome, target: EntityId) -> bool {
    matches!(outcome, Outcome::Hit(struck) | Outcome::Missed(struck) if struck == target)
}

/// The disposition that `viewer` perceives of `entity`.
fn disposition(world: &World, viewer: EntityId, entity: EntityId) -> Option<Disposition> {
    perception::snapshot(world, viewer)
        .entities
        .into_iter()
        .find(|perceived| perceived.entity == entity)
        .unwrap_or_else(|| panic!("{viewer:?} does not perceive {entity:?}"))
        .disposition
}

/// Two creatures in the hall, far from the character on the start tile: a
/// neutral creature at (20, 2), created first, which holds `regard` toward
/// the being hostile by nature, and a being hostile by nature east of it.
/// The neutral creature acts at speed 2, the being hostile by nature at
/// speed 1 (C34). After the character's wait at zero, each acts at zero,
/// the neutral one first (R8).
fn two_creatures(seed: u64, regard: Regard) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let authored = Species::NeutralCreature
        .parameters()
        .with_regard(Species::BeingHostileByNature, regard);
    let striker = world.create_entity(authored, at(20, 2), Controller::Simulation);
    let hostile = Species::BeingHostileByNature.parameters();
    let struck = world.create_entity(hostile, at(21, 2), Controller::Simulation);
    (world.start(), striker, struck)
}

/// The character waits `waits` times.
fn wait(world: &mut World, waits: usize) {
    for _ in 0..waits {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
}

#[test]
fn a_creature_that_regards_the_species_of_another_as_a_threat_attacks_it_when_adjacent() {
    for seed in ANY_SEEDS {
        let (mut world, striker, struck) = two_creatures(seed, Regard::Threat);

        wait(&mut world, 1);

        let first = outcomes_of(&world, striker).first().copied();
        assert!(
            first.is_some_and(|outcome| attacks(outcome, struck)),
            "seed {seed}: {first:?}"
        );
    }
}

#[test]
fn with_the_default_regard_neither_creature_ever_attacks_the_other() {
    for seed in ANY_SEEDS {
        let (mut world, striker, struck) = two_creatures(seed, Regard::Indifferent);

        wait(&mut world, WAITS);

        for (entity, other) in [(striker, struck), (struck, striker)] {
            let outcomes = outcomes_of(&world, entity);
            assert!(!outcomes.is_empty(), "seed {seed}, {entity:?}");
            assert!(
                !outcomes.iter().any(|&outcome| attacks(outcome, other)),
                "seed {seed}, {entity:?}: {outcomes:?}"
            );
        }
    }
}

#[test]
fn the_struck_creature_remembers_the_harm_and_strikes_back_at_its_next_turn() {
    // C10: a hit and a miss are both a harm.
    let (_, striker, _) = two_creatures(0, Regard::Threat);
    let hit = seed_where(|seed| strikes(seed, striker, 0));
    let miss = seed_where(|seed| !strikes(seed, striker, 0));
    for seed in [hit, miss] {
        let (mut world, striker, struck) = two_creatures(seed, Regard::Threat);

        wait(&mut world, 1);

        // C11, C12: its first act after the harm, at zero, answers it.
        let outcomes = outcomes_of(&world, struck);
        assert!(
            outcomes
                .first()
                .is_some_and(|&outcome| attacks(outcome, striker)),
            "seed {seed}: {outcomes:?}"
        );
    }
}

#[test]
fn a_bumped_creature_does_not_strike_back() {
    // C10: a bump is no harm. The character bumps the neutral creature east
    // of it, which acts next, at zero, still neutral.
    for seed in ANY_SEEDS {
        let mut world = Setup::new(seed, Speed::new(1));
        let character = world.awaited();
        let neutral = Species::NeutralCreature.parameters();
        let creature = world.create_entity(neutral, at(2, 1), Controller::Simulation);
        let mut world = world.start();

        assert_eq!(world.submit(Action::Move(Direction::East)), Ok(()));

        assert_eq!(
            outcomes_of(&world, character),
            [Outcome::Bumped(creature)],
            "seed {seed}"
        );
        let outcomes = outcomes_of(&world, creature);
        assert!(
            !outcomes.iter().any(|&outcome| attacks(outcome, character)),
            "seed {seed}: {outcomes:?}"
        );
        assert_eq!(
            disposition(&world, character, creature),
            Some(Disposition::Neutral),
            "seed {seed}"
        );
    }
}

/// The narrow passage at (7, 3) holds a neutral creature, with a wall on
/// both of its sides. The hunter stands north of it and the second
/// character south. The hunter is created first, so of the two candidates
/// of the creature's target pick, in creation order, the hunter comes
/// first. The character every world starts with watches from the start
/// tile.
fn passage(seed: u64) -> (World, [EntityId; 2], EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let character = Species::Character.parameters();
    let hunter = world.create_entity(character, at(7, 2), Controller::Player);
    let neutral = Species::NeutralCreature.parameters();
    let creature = world.create_entity(neutral, at(7, 3), Controller::Simulation);
    let second = world.create_entity(character, at(7, 4), Controller::Player);
    (world.start(), [hunter, second], creature)
}

/// A precondition, not the claim: the first draw of `creature` for the
/// purpose target designates the second of two candidates, in creation
/// order.
fn the_draw_targets_the_second_created(seed: u64, creature: EntityId) -> bool {
    draw::draw(seed, Purpose::Target, creature, 0) % 2 == 1
}

#[test]
fn a_creature_that_a_character_strikes_regards_every_character_as_a_threat() {
    let (_, _, creature) = passage(0);
    let seed = seed_where(|seed| the_draw_targets_the_second_created(seed, creature));
    let (mut world, [hunter, second], creature) = passage(seed);
    let watcher = world.awaited();

    // The watcher waits, then the hunter strikes the creature south. The
    // creature acts next, at zero.
    wait(&mut world, 1);
    assert_eq!(world.awaited(), hunter);
    assert_eq!(world.submit(Action::Attack(Direction::South)), Ok(()));

    // C11: it recognizes no individual. It strikes the second character,
    // which never struck it. C5: only its target perceives it hostile.
    let outcomes = outcomes_of(&world, creature);
    assert!(
        outcomes
            .first()
            .is_some_and(|&outcome| attacks(outcome, second)),
        "{outcomes:?}"
    );
    for (viewer, expected) in [
        (watcher, Disposition::Neutral),
        (hunter, Disposition::Neutral),
        (second, Disposition::Hostile),
    ] {
        assert_eq!(
            disposition(&world, viewer, creature),
            Some(expected),
            "{viewer:?}"
        );
    }

    // The seed and the command log replay the run.
    let (mut replay, ..) = passage(seed);
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay, world);
}

#[test]
fn a_character_struck_by_a_character_shows_no_disposition() {
    // C37: whatever it remembers of the harm, hit or miss.
    for seed in ANY_SEEDS {
        let mut world = Setup::new(seed, Speed::new(1));
        let striker = world.awaited();
        let character = Species::Character.parameters();
        let struck = world.create_entity(character, at(2, 1), Controller::Player);
        let mut world = world.start();

        assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

        for viewer in [striker, struck] {
            assert_eq!(disposition(&world, viewer, struck), None, "seed {seed}");
        }
        assert!(
            world
                .perceived_changes()
                .iter()
                .all(|change| !matches!(change.kind, ChangeKind::Disposition { .. })),
            "seed {seed}"
        );
    }
}

/// C5, C37, spec 0005 S3: a harm by a creature changes no disposition
/// toward the characters.
#[test]
fn a_fight_between_two_creatures_changes_no_disposition() {
    let mut struck_and_alive = 0;
    for seed in ANY_SEEDS {
        let (mut world, neutral, hostile) = two_creatures(seed, Regard::Threat);
        let character = world.awaited();

        wait(&mut world, WAITS);

        assert!(
            world
                .perceived_changes()
                .iter()
                .all(|change| !matches!(change.kind, ChangeKind::Disposition { .. })),
            "seed {seed}"
        );
        // The being hostile by nature strikes back the neutral creature
        // (C11), which the character still perceives neutral while it lives.
        if world.is_embodied(neutral) {
            assert!(
                outcomes_of(&world, hostile)
                    .iter()
                    .any(|&outcome| attacks(outcome, neutral)),
                "seed {seed}"
            );
            assert_eq!(
                disposition(&world, character, neutral),
                Some(Disposition::Neutral),
                "seed {seed}"
            );
            struck_and_alive += 1;
        }
    }
    assert!(
        struck_and_alive > 0,
        "the neutral creature dies on every seed"
    );
}

#[test]
fn a_fight_between_two_creatures_replays_identically() {
    for seed in ANY_SEEDS {
        let (mut world, striker, struck) = two_creatures(seed, Regard::Threat);

        wait(&mut world, WAITS);

        // Each creature struck the other.
        let strikes_of = |entity, target| {
            outcomes_of(&world, entity)
                .into_iter()
                .filter(|&outcome| attacks(outcome, target))
                .count()
        };
        assert!(strikes_of(striker, struck) > 0, "seed {seed}");
        assert!(strikes_of(struck, striker) > 0, "seed {seed}");

        let (mut replay, ..) = two_creatures(seed, Regard::Threat);
        for &action in world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "seed {seed}: {action:?}");
        }
        assert_eq!(replay, world, "seed {seed}");
    }
}
