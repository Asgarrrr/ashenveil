//! Acceptance of spec 0005, slice S8: a memory of a harm lasts for the
//! duration of the species of its holder, 20 000 for the neutral creature;
//! then the regard returns to the base regard, and an intention toward that
//! species ends (C11 to C13, C31, C34, D12), with amendment 10 of its entry
//! "S8 — 2026-12-04, before the slice".
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). Rows 5 to 7 of the hall hold no
//! wall from x 9 to 28, so there the moves between two tiles are the larger
//! difference of their coordinates. In the old room, the wall at (5, 2)
//! stands at the corner of the tiles (5, 1), (6, 1), (5, 2) and (6, 2).
//!
//! But in the test of the stranger, the character every world starts with
//! watches from the start tile (1, 1), out of the band of the creature, and
//! waits.

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, PerceivedChange};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/act.rs"]
mod act;
#[path = "perception/attacks.rs"]
mod attacks;
#[path = "perception/change.rs"]
mod change;
#[path = "chase/chase.rs"]
mod chase;
#[path = "perception/is_attack.rs"]
mod is_attack;
#[path = "chase/move_toward.rs"]
mod move_toward;
#[path = "perception/perceived_by.rs"]
mod perceived_by;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use act::act;
use attacks::attacks;
use change::change;
use is_attack::is_attack;
use move_toward::move_toward;
use perceived_by::perceived_by;
use seed::seed_where;
use strike::strikes;
use tile::at;

/// The seed of a claim that reads no draw: whatever a strike draws, hit or
/// miss, the claim stands (amendment 14).
const ONE_SEED: u64 = 0;

/// The commands a run may take before it fails its test. Two characters
/// waiting to 35 025 take 702.
const COMMANDS: usize = 2_000;

/// The duration of the memory of a harm of the neutral creature (C34).
const DURATION: u64 = 20_000;

/// The awaited character takes the action `act` gives it, until `done`.
/// A run that `done` does not end within `COMMANDS` fails the test.
fn play(
    world: &mut World,
    mut act: impl FnMut(&World, EntityId) -> Action,
    mut done: impl FnMut(&World) -> bool,
) {
    for _ in 0..COMMANDS {
        if done(world) {
            return;
        }
        let awaited = world.awaited();
        let action = act(world, awaited);
        assert_eq!(world.submit(action), Ok(()), "{awaited:?}: {action:?}");
    }
    assert!(
        done(world),
        "the run does not end within {COMMANDS} commands"
    );
}

/// `character` takes the action of `script` whose time is the clock, and
/// waits at every other turn; every other character waits.
fn scripted(
    character: EntityId,
    script: &[(u64, Action)],
) -> impl FnMut(&World, EntityId) -> Action + '_ {
    move |world, awaited| {
        let now = world.clock().units();
        match script.iter().find(|&&(time, _)| time == now) {
            Some(&(_, action)) if awaited == character => action,
            _ => Action::Wait,
        }
    }
}

/// The acts of `entity`, in order, with their times.
fn acts_of(world: &World, entity: EntityId) -> Vec<(u64, Outcome)> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity)
        .filter_map(|change| match change.kind {
            ChangeKind::Act(outcome) => Some((change.time.units(), outcome)),
            _ => None,
        })
        .collect()
}

/// Whether `entity` has acted at `time` or later.
fn acted_from(world: &World, entity: EntityId, time: u64) -> bool {
    acts_of(world, entity)
        .last()
        .is_some_and(|&(last, _)| last >= time)
}

/// The changes of `entity` that `character` perceived from `time` on, in
/// order.
fn changes_from(
    world: &World,
    character: EntityId,
    entity: EntityId,
    time: u64,
) -> Vec<PerceivedChange> {
    perceived_by(world, character)
        .into_iter()
        .filter(|change| change.entity == entity && change.time.units() >= time)
        .collect()
}

/// The changes of disposition `character` perceived, in order.
fn dispositions_perceived(world: &World, character: EntityId) -> Vec<PerceivedChange> {
    world
        .perceived_changes_of(character)
        .filter(|change| matches!(change.kind, ChangeKind::Disposition { .. }))
        .collect()
}

/// The change of disposition of `creature` toward `toward`, at `time`.
fn turned(
    time: u64,
    creature: EntityId,
    toward: EntityId,
    disposition: Disposition,
) -> PerceivedChange {
    change(
        time,
        creature,
        ChangeKind::Disposition {
            toward,
            disposition,
        },
    )
}

/// The warns of `creature` at `character`, 25 apart at speed 2, from `from`
/// to `to`, both included.
fn warns(creature: EntityId, character: EntityId, from: u64, to: u64) -> Vec<PerceivedChange> {
    (from..=to)
        .step_by(25)
        .map(|time| act(time, creature, Outcome::Warned(character)))
        .collect()
}

/// Whether `change` is a warn, an attack or a change of disposition.
fn is_a_reaction(change: &PerceivedChange) -> bool {
    match change.kind {
        ChangeKind::Act(outcome) => matches!(outcome, Outcome::Warned(_)) || is_attack(outcome),
        ChangeKind::Disposition { .. } => true,
        _ => false,
    }
}

/// Whether `creature` holds the offer of a warn at `entity` (C30).
fn offers_a_warn_at(world: &World, creature: EntityId, entity: EntityId) -> bool {
    world
        .offers_of(creature)
        .iter()
        .any(|offer| offer.action == Action::Warn(entity))
}

/// Whether the two tiles stand next to each other.
fn next_to(one: TilePosition, other: TilePosition) -> bool {
    one != other && one.x.abs_diff(other.x).max(one.y.abs_diff(other.y)) <= 1
}

/// The world where the watcher, a character on `character` and a neutral
/// creature on `creature` stand, before any turn, with the character and
/// the creature.
fn setup(
    seed: u64,
    character: TilePosition,
    creature: TilePosition,
) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let parameters = Species::Character.parameters();
    let character = setup.create_entity(parameters, character, Controller::Player);
    let neutral = Species::NeutralCreature.parameters();
    let creature = setup.create_entity(neutral, creature, Controller::Simulation);
    (setup.start(), character, creature)
}

/// The world of `setup` where the watcher waits, then the character
/// strikes the creature toward `toward` at zero. The creature acts at speed
/// 2. The strike provokes it: it remembers a harm by the species of the
/// characters at zero (C11, C12).
fn provoked_at(
    seed: u64,
    character: TilePosition,
    creature: TilePosition,
    toward: Direction,
) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = setup(seed, character, creature);
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.submit(Action::Attack(toward)), Ok(()));
    (world, character, creature)
}

/// The world where the character on (20, 6) strikes the neutral creature
/// on (21, 6), in the hall, at zero.
fn provoked(seed: u64) -> (World, EntityId, EntityId) {
    provoked_at(seed, at(20, 6), at(21, 6), Direction::East)
}

/// The steps of the character west at 100 and 200, from (20, 6) to (18, 6),
/// 3 moves from the creature on (21, 6): its band (C25, C34).
const STEP_BACK: [(u64, Action); 2] = [
    (100, Action::Move(Direction::West)),
    (200, Action::Move(Direction::West)),
];

/// The character steps back to 3 moves and waits until the creature has
/// acted at `time` or later.
fn stepped_back_until(seed: u64, time: u64) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = provoked(seed);
    play(&mut world, scripted(character, &STEP_BACK), |world| {
        acted_from(world, creature, time)
    });
    (world, character, creature)
}

#[test]
fn a_provoked_neutral_creature_warns_at_each_of_its_turns_up_to_20_000_and_at_20_025_turns_neutral_then_does_not_warn()
 {
    let (world, character, creature) = stepped_back_until(ONE_SEED, DURATION + 25);

    // The scenario: the creature on (21, 6) sees the character on (18, 6),
    // 3 moves away. A warn does not move it.
    assert_eq!(world.position(character), at(18, 6));
    assert!(world.in_sight(at(21, 6), at(18, 6)));

    let changes = changes_from(&world, character, creature, 200);
    let mut expected = warns(creature, character, 200, DURATION);
    expected.push(turned(
        DURATION + 25,
        creature,
        character,
        Disposition::Neutral,
    ));
    assert_eq!(changes[..expected.len()], expected[..]);
    let (time, last) = acts_of(&world, creature)
        .last()
        .copied()
        .expect("the creature acted");
    assert_eq!(time, DURATION + 25);
    assert!(!matches!(last, Outcome::Warned(_)), "{last:?}");
}

#[test]
fn after_it_forgets_it_holds_no_offer_of_a_warn_and_a_character_that_walks_to_it_up_to_21_000_perceives_no_warn_no_attack_and_no_change_of_disposition()
 {
    for seed in 0..4 {
        let (mut world, character, creature) = stepped_back_until(seed, DURATION + 25);
        assert!(
            !offers_a_warn_at(&world, creature, character),
            "seed {seed}"
        );

        // The character walks to the creature and waits next to it. At each
        // of its turns in the sight of the creature and next to it, a
        // creature that still remembered would hold the offer of a warn at
        // it (C30).
        let mut next_to_it = 0;
        play(
            &mut world,
            |world, awaited| {
                if awaited != character {
                    return Action::Wait;
                }
                let (from, to) = (world.position(creature), world.position(character));
                if next_to(from, to) && world.in_sight(from, to) {
                    next_to_it += 1;
                }
                assert!(
                    !offers_a_warn_at(world, creature, character),
                    "seed {seed} at {}",
                    world.clock().units()
                );
                move_toward(world, from)
            },
            |world| world.clock().units() >= 21_000,
        );
        assert!(
            next_to_it > 0,
            "seed {seed}: the character never stood next to the creature in its sight"
        );

        let reactions: Vec<PerceivedChange> =
            changes_from(&world, character, creature, DURATION + 50)
                .into_iter()
                .filter(is_a_reaction)
                .collect();
        assert_eq!(reactions, [], "seed {seed}");
    }
}

#[test]
fn a_character_next_to_the_warning_creature_from_19_900_is_struck_at_19_900_19_950_and_20_000_and_at_20_050_the_creature_turns_neutral_and_does_not_strike()
 {
    let (mut world, character, creature) = provoked(ONE_SEED);
    let east = Action::Move(Direction::East);
    let script = [STEP_BACK[0], STEP_BACK[1], (19_800, east), (19_900, east)];
    play(&mut world, scripted(character, &script), |world| {
        acted_from(world, creature, DURATION + 50)
    });

    // The scenario: the character stands next to the creature on (21, 6)
    // from 19 900, and lives. The creature roams from 20 050.
    assert_eq!(world.position(character), at(20, 6));
    assert!(world.is_embodied(character));

    let changes = changes_from(&world, character, creature, 19_900);
    assert_eq!(changes.len(), 6, "{changes:?}");
    assert_eq!(
        changes[0],
        turned(19_900, creature, character, Disposition::Hostile)
    );
    for (change, time) in changes[1..4].iter().zip([19_900, 19_950, 20_000]) {
        assert_eq!(change.time.units(), time, "{changes:?}");
        assert!(
            matches!(change.kind, ChangeKind::Act(outcome) if attacks(outcome, character)),
            "{changes:?}"
        );
    }
    assert_eq!(
        changes[4],
        turned(20_050, creature, character, Disposition::Neutral)
    );
    assert_eq!(changes[5].time.units(), 20_050);
    assert!(
        matches!(changes[5].kind, ChangeKind::Act(outcome) if !is_attack(outcome)),
        "{changes:?}"
    );
}

#[test]
fn a_creature_that_waits_for_a_character_out_of_its_sight_turns_neutral_at_20_025_before_its_patience_ends_at_20_100()
 {
    // In the old room: the character on (6, 1) strikes the creature on
    // (6, 2), steps west to (5, 1) at 100, 2 moves away across the wall
    // corner, and is warned; at 19 900 it steps west to (4, 1), 3 moves
    // away, out of the sight of the creature: the wall on (5, 2) cuts the
    // line. Its belief dates from 19 875, so its patience of 200 would end
    // the intention at its turn at 20 100.
    let (mut world, character, creature) =
        provoked_at(ONE_SEED, at(6, 1), at(6, 2), Direction::South);
    let west = Action::Move(Direction::West);
    let script = [(100, west), (19_900, west)];
    play(&mut world, scripted(character, &script), |world| {
        acted_from(world, creature, DURATION + 25)
    });

    assert_eq!(world.position(character), at(4, 1));
    assert!(world.in_sight(at(6, 2), at(5, 1)));
    assert!(!world.in_sight(at(6, 2), at(4, 1)));

    let acts = acts_of(&world, creature);
    let waits: Vec<(u64, Outcome)> = (19_900..=DURATION)
        .step_by(25)
        .map(|time| (time, Outcome::Waited))
        .collect();
    let from_19_900: Vec<(u64, Outcome)> = acts
        .iter()
        .copied()
        .filter(|&(time, _)| (19_900..=DURATION).contains(&time))
        .collect();
    assert_eq!(from_19_900, waits);
    assert_eq!(
        dispositions_perceived(&world, character),
        [
            turned(0, creature, character, Disposition::Hostile),
            turned(100, creature, character, Disposition::Warning),
            turned(DURATION + 25, creature, character, Disposition::Neutral),
        ]
    );
}

/// The script of a second strike: from (18, 6) the character steps next to
/// the creature on (21, 6) by 14 900, strikes it at 15 000, and steps back
/// to (18, 6) by 15 200. The creature strikes it at 14 900, 14 950, 15 000
/// and 15 050.
fn second_strike() -> [(u64, Action); 7] {
    let (east, west) = (Action::Move(Direction::East), Action::Move(Direction::West));
    [
        STEP_BACK[0],
        STEP_BACK[1],
        (14_800, east),
        (14_900, east),
        (15_000, Action::Attack(Direction::East)),
        (15_100, west),
        (15_200, west),
    ]
}

#[test]
fn a_second_strike_at_15_000_keeps_it_warning_at_20_025_and_35_000_and_it_turns_neutral_at_35_025()
{
    // C11: the second harm sets the time of the memory again. B13, B37:
    // hits on one carrier of live kill a character, so the seed leaves it
    // alive by making every strike of the creature miss: its two at zero and
    // the four around 15 000.
    let (_, _, creature) = provoked(0);
    let seed = seed_where(|seed| (0..6).all(|index| !strikes(seed, creature, index)));
    let (mut world, character, creature) = provoked(seed);
    let script = second_strike();
    let last = 15_000 + DURATION;
    play(&mut world, scripted(character, &script), |world| {
        acted_from(world, creature, last + 25)
    });

    assert!(world.is_embodied(character));
    assert_eq!(world.position(character), at(18, 6));
    let struck = acts_of(&world, character)
        .into_iter()
        .any(|(time, outcome)| time == 15_000 && attacks(outcome, creature));
    assert!(struck, "the character did not strike at 15 000");

    let changes = changes_from(&world, character, creature, 15_200);
    let mut expected = warns(creature, character, 15_200, last);
    // B21, B23: the wound of the strike at 15 000 bleeds for 300 time units,
    // and the body event that ends its bleeding runs before the turns of
    // 15 300.
    let stops = expected
        .iter()
        .position(|change| change.time.units() == 15_300)
        .expect("the creature warns at 15 300");
    expected.insert(stops, change(15_300, creature, ChangeKind::Bleeds(false)));
    expected.push(turned(last + 25, creature, character, Disposition::Neutral));
    assert_eq!(changes[..expected.len()], expected[..]);
    assert_eq!(
        dispositions_perceived(&world, character),
        [
            turned(0, creature, character, Disposition::Hostile),
            turned(100, creature, character, Disposition::Warning),
            turned(14_900, creature, character, Disposition::Hostile),
            turned(15_100, creature, character, Disposition::Warning),
            turned(last + 25, creature, character, Disposition::Neutral),
        ]
    );
    let (time, outcome) = acts_of(&world, creature)
        .last()
        .copied()
        .expect("the creature acted");
    assert_eq!(time, last + 25);
    assert!(!matches!(outcome, Outcome::Warned(_)), "{outcome:?}");
}

/// The world where the character on the start tile (1, 1) strikes the
/// neutral creature on (2, 1) at zero, steps south to (1, 3), 2 moves away
/// and in its sight, by 200, waits there, warned, steps north next to it at
/// 10 000 and waits there until it dies. Its stranger arrives on the start
/// tile, or next to it.
fn died_after_10_000(seed: u64) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let character = setup.awaited();
    let neutral = Species::NeutralCreature.parameters();
    let creature = setup.create_entity(neutral, at(2, 1), Controller::Simulation);
    let mut world = setup.start();
    assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
    let (south, north) = (
        Action::Move(Direction::South),
        Action::Move(Direction::North),
    );
    let script = [(100, south), (200, south), (10_000, north)];
    play(&mut world, scripted(character, &script), |world| {
        world.stranger_of(character).is_some()
    });
    (world, character, creature)
}

#[test]
fn the_stranger_of_a_character_that_died_after_10_000_arrives_after_20_000_and_the_creature_neither_warns_nor_strikes_it()
 {
    // D12, D18: the creature forgets during the ellipsis as in play. The
    // seed leaves the character alive through the first four strikes of the
    // creature, before it stands 2 moves away at 200.
    let (_, _, creature) = died_after_10_000(0);
    let seed = seed_where(|seed| !(0..4).all(|index| strikes(seed, creature, index)));
    let (mut world, character, creature) = died_after_10_000(seed);
    let stranger = world.stranger_of(character).expect("the character died");

    // The scenario: the character dies next to the creature after 10 000,
    // and its stranger arrives after 20 000.
    let death = perceived_by(&world, character)
        .last()
        .copied()
        .expect("the character perceived its death");
    assert_eq!(death.kind, ChangeKind::Death);
    assert!(death.time.units() > 10_000, "{death:?}");
    let arrival = perceived_by(&world, stranger)
        .first()
        .copied()
        .expect("the stranger perceived its arrival");
    assert!(
        matches!(arrival.kind, ChangeKind::Arrival(_)),
        "{arrival:?}"
    );
    assert!(arrival.time.units() > DURATION, "{arrival:?}");

    // The stranger walks to the creature, then waits next to it in its
    // sight for five of its turns.
    let mut next_to_it = 0;
    for _ in 0..COMMANDS {
        if next_to_it >= 5 {
            break;
        }
        let (from, to) = (world.position(creature), world.position(stranger));
        if next_to(from, to) && world.in_sight(from, to) {
            next_to_it += 1;
            assert!(
                !offers_a_warn_at(&world, creature, stranger),
                "at {}",
                world.clock().units()
            );
        }
        let action = move_toward(&world, from);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    assert!(
        next_to_it >= 5,
        "the stranger stood next to the creature in its sight at {next_to_it} turns"
    );

    let reactions: Vec<PerceivedChange> = changes_from(&world, stranger, creature, 0)
        .into_iter()
        .filter(is_a_reaction)
        .collect();
    assert_eq!(reactions, []);
}

#[test]
fn the_run_replays_identically() {
    let (_, _, creature) = provoked(0);
    let seed = seed_where(|seed| !(2..6).all(|index| strikes(seed, creature, index)));
    let (mut world, character, creature) = provoked(seed);
    let script = second_strike();
    play(&mut world, scripted(character, &script), |world| {
        acted_from(world, creature, 15_000 + DURATION + 25)
    });

    let (mut replay, ..) = setup(seed, at(20, 6), at(21, 6));
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay, world);
}
