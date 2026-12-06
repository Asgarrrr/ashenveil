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

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_sim::action::Action;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome};
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/attacks.rs"]
mod attacks;
#[path = "draw/location.rs"]
mod location;
#[path = "perception/outcomes.rs"]
mod outcomes;
#[path = "perception/perceived_disposition.rs"]
mod perceived_disposition;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use attacks::attacks;
use location::lands_on;
use outcomes::outcomes_of;
use perceived_disposition::disposition;
use seed::{seed_where, seeds_where};
use strike::strikes;
use tile::at;

/// The seeds of a claim that holds on every seed: whatever the draws pick,
/// hit or miss, the claim stands.
const ANY_SEEDS: core::ops::Range<u64> = 0..32;

/// The waits of the character, 50 each, in a run of the two creatures. The
/// neutral creature acts at speed 2, the being hostile by nature at speed 1
/// (C34). Both start 19 moves or more from the character.
const WAITS: usize = 10;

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

/// The commands a run may take before it fails its test.
const COMMANDS: usize = 400;

/// Every awaited entity waits until `done`, at most `COMMANDS` times. A
/// condition that needs an entity to act again never holds once that entity
/// dies, so the bound fails the test by the name of what it awaited instead
/// of hanging it.
fn wait_until(world: &mut World, seed: u64, awaited: &str, mut done: impl FnMut(&World) -> bool) {
    for _ in 0..COMMANDS {
        if done(world) {
            return;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()), "seed {seed}");
    }
    assert!(
        done(world),
        "seed {seed}: no {awaited} within {COMMANDS} waits"
    );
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
/// character south. The character every world starts with watches from the
/// start tile.
fn passage(seed: u64) -> (World, [EntityId; 2], EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let character = Species::Character.parameters();
    let hunter = world.create_entity(character, at(7, 2), Controller::Player);
    let neutral = Species::NeutralCreature.parameters();
    let creature = world.create_entity(neutral, at(7, 3), Controller::Simulation);
    let second = world.create_entity(character, at(7, 4), Controller::Player);
    (world.start(), [hunter, second], creature)
}

/// B6, B13: whether the hunter of `passage` keeps the value of live through
/// the strikes of `creature` at zero and 50. Of the parts of a biped only the
/// head, which holds 4 points, runs out under two hits of 3, and no other
/// part it carries live with does: a hunter that takes any other pair of
/// locations acts again at 100.
fn the_hunter_lives(seed: u64, creature: EntityId) -> bool {
    let hits = (0..2)
        .filter(|&attack| strikes(seed, creature, attack))
        .count();
    (0..u64::try_from(hits).expect("a count of hits"))
        .filter(|&hit| lands_on(seed, creature, hit, BodyPlan::Biped) == Part::Head)
        .count()
        < 2
}

/// B12 to B17: whether the blow of the hunter of `passage` leaves every cost
/// and every sense of the creature unchanged. The torso of a quadruped
/// carries live and retain alone: a hit on its jaws, its head or a leg would
/// move the turns this script reads at fixed times, and one on its eyes,
/// which hold 1 point, would leave it sensing by contact alone (C14).
fn the_creature_is_unchanged(seed: u64, hunter: EntityId) -> bool {
    !strikes(seed, hunter, 0) || lands_on(seed, hunter, 0, BodyPlan::Quadruped) == Part::Torso
}

#[test]
fn a_creature_that_a_character_strikes_regards_every_character_as_a_threat() {
    // The claim needs the hunter to act at 100, so the seeds are those where
    // the creature's two strikes leave it alive, and where the blow of the
    // hunter changes nothing of the creature: a predicate on the draws.
    let (_, [any_hunter, _], any_creature) = passage(0);
    let seeds: [u64; 32] = seeds_where(|seed| {
        the_hunter_lives(seed, any_creature) && the_creature_is_unchanged(seed, any_hunter)
    });
    for seed in seeds {
        let (mut world, [hunter, second], creature) = passage(seed);
        let watcher = world.awaited();

        // The watcher waits, then the hunter strikes the creature south. The
        // creature acts next, at zero, and strikes the hunter, the most
        // urgent threat (C27).
        wait(&mut world, 1);
        assert_eq!(world.awaited(), hunter);
        assert_eq!(world.submit(Action::attack(Direction::South)), Ok(()));
        let outcomes = outcomes_of(&world, creature);
        assert!(
            outcomes
                .first()
                .is_some_and(|&outcome| attacks(outcome, hunter)),
            "seed {seed}: {outcomes:?}"
        );

        // At 100 the hunter steps north to (7, 1), 2 moves away, out of the
        // critical zone. The creature, at speed 2, acts at 0, 50 and 100.
        wait_until(&mut world, seed, "turn of the hunter at 100", |world| {
            world.clock().units() >= 100 && world.awaited() == hunter
        });
        assert_eq!(world.submit(Action::Move(Direction::North)), Ok(()));
        assert_eq!(world.position(hunter), at(7, 1), "seed {seed}");
        wait_until(&mut world, seed, "third act of the creature", |world| {
            outcomes_of(world, creature).len() >= 3
        });
        assert_eq!(world.clock().units(), 100, "seed {seed}");

        // C11: it recognizes no individual. At 100 it strikes the second
        // character, which never struck it. C5: only its target perceives it
        // hostile.
        assert!(
            outcomes_of(&world, second)
                .iter()
                .all(|&outcome| !attacks(outcome, creature)),
            "seed {seed}"
        );
        let outcomes = outcomes_of(&world, creature);
        assert!(attacks(outcomes[2], second), "seed {seed}: {outcomes:?}");
        for (viewer, expected) in [
            (watcher, Disposition::Neutral),
            (hunter, Disposition::Neutral),
            (second, Disposition::Hostile),
        ] {
            assert_eq!(
                disposition(&world, viewer, creature),
                Some(expected),
                "seed {seed}: {viewer:?}"
            );
        }

        // The seed and the command log replay the run.
        let (mut replay, ..) = passage(seed);
        for &action in world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "seed {seed}: {action:?}");
        }
        assert_eq!(replay, world, "seed {seed}");
    }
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

        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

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
