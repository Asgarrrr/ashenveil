//! Acceptance of spec 0005, slice S4: a creature holds an intention toward
//! one target, and pursues it in its critical zone (C4 to C7, C24 to C28,
//! C31, C32, C34, C36).
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). The old room spans x 1 to 7, and
//! the wall at x 8 has a door at (8, 4). The hall spans x 9 to 28 and y 1
//! to 7; its rows 5 to 7 hold no wall, so there the moves between two tiles
//! are the larger difference of their coordinates. The corridor at y 9 is
//! one tile wide, with a door north at (15, 8).
//!
//! The character every world starts with watches from the start tile
//! (1, 1), out of the critical zone of every creature here, and waits.

use core::num::NonZeroU64;

use ash_core::draw::{self, Purpose};
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::{Action, Refused};
use ash_sim::body::mark::BloodMark;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, OwnHealth, PerceivedChange};
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "draw/aimed.rs"]
mod aimed;
#[path = "perception/attacks.rs"]
mod attacks;
#[path = "perception/change.rs"]
mod change;
#[path = "draw/location.rs"]
mod location;
#[path = "perception/outcomes.rs"]
mod outcomes;
#[path = "perception/perceived_by.rs"]
mod perceived_by;
#[path = "perception/perceived_disposition.rs"]
mod perceived_disposition;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use aimed::aims_at;
use attacks::attacks;
use change::change;
use location::lands_on;
use outcomes::outcomes_of;
use perceived_by::perceived_by;
use perceived_disposition::disposition;
use seed::{seed_where, seeds_where};
use strike::strikes;
use tile::at;

/// The seeds of a claim that holds on every seed: whatever the draws pick,
/// hit or miss, step or roam, the claim stands.
const ANY_SEEDS: core::ops::Range<u64> = 0..16;

/// The strikes a provoked creature gives the character that struck it in
/// the scripts below, at zero and at 50.
const BLOWS: u64 = 2;

/// B12 to B17: whether the first hit of `striker` misses the quadruped it
/// strikes or lands on its torso. The torso carries live and retain alone,
/// so it is the one part of that plan whose wound changes neither a cost nor
/// a sense of the creature: a hit on its jaws doubles what its attack costs,
/// one on its head raises every cost by half, one on a leg slows its steps,
/// and one on its eyes leaves it sensing by contact alone.
fn the_creature_is_unchanged(seed: u64, striker: EntityId) -> bool {
    !strikes(seed, striker, 0) || lands_on(seed, striker, 0, BodyPlan::Quadruped) == Part::Torso
}

/// B12 to B17: whether the first `BLOWS` strikes of `creature` leave every
/// cost and every sense of the biped character they strike unchanged, and
/// leave it alive. The head of a biped carries think and live, its legs carry
/// walk, which prices its moves, and its eyes hold 2 points, which one hit
/// takes whole. Its torso and its arms price nothing the struck character
/// does here: it strikes once, first, then moves and waits.
///
/// Only a hit draws a location, so the hits that come before a blow give the
/// index of its own draw (`draw/location.rs`).
fn the_character_is_unchanged(seed: u64, creature: EntityId) -> bool {
    let mut hits = 0;
    for index in 0..BLOWS {
        if !strikes(seed, creature, index) {
            continue;
        }
        let part = lands_on(seed, creature, hits, BodyPlan::Biped);
        hits += 1;
        if !matches!(part, Part::Torso | Part::RightArm | Part::LeftArm) {
            return false;
        }
    }
    true
}

/// The first `N` seeds that serve a script where the character `striker`
/// strikes `creature` once and takes its blows: the blows they trade leave
/// the cost of every action of both as it was. The scripts read turns at
/// fixed times, and an answer to a target that stepped out of reach (C14,
/// C32, R6).
#[track_caller]
fn unchanged_seeds<const N: usize>(striker: EntityId, creature: EntityId) -> [u64; N] {
    seeds_where(|seed| {
        the_creature_is_unchanged(seed, striker) && the_character_is_unchanged(seed, creature)
    })
}

/// B14, B17, B43, B44: the first `N` seeds whose first attack of
/// `creature` names the torso of the biped it strikes, or misses. A hit on
/// the torso spares the head and the legs. Walk prices a move and think
/// prices every action, so a wound on them raises what each move of the
/// character costs: a creature of its own speed, which it outruns whole,
/// catches it (C36, R6).
#[track_caller]
fn fleeing_seeds<const N: usize>(creature: EntityId) -> [u64; N] {
    seeds_where(|seed| aims_at(seed, creature, 0) == Part::Torso || !strikes(seed, creature, 0))
}

/// The commands a run may take before it fails its test.
const COMMANDS: usize = 200;

/// The moves between two tiles of rows 5 to 7 of the hall, which hold no
/// wall.
fn moves_in_the_open(from: TilePosition, to: TilePosition) -> u32 {
    from.x.abs_diff(to.x).max(from.y.abs_diff(to.y))
}

/// `changes` without the two a hit makes to a body that `ANY_SEEDS` leaves
/// open: the numbers, which no test builds and which reach the struck
/// character alone (B33, R18), and the state of the part, which depends on
/// the location its draw named (B36). The condition stays: a whole body
/// shows one condition whatever the part (B35).
fn without_the_body(changes: &[PerceivedChange]) -> Vec<PerceivedChange> {
    changes
        .iter()
        .filter(|change| {
            !matches!(
                change.kind,
                ChangeKind::Health(_) | ChangeKind::PartState { .. }
            )
        })
        .copied()
        .collect()
}

/// B33, B20: the time each change of numbers of `entity` in `changes` left it
/// with other parts. A body that bleeds gives its numbers again at each loss
/// of blood, with the same parts; `bleeding.rs` pins those times, so here a
/// run of equal parts counts once, at the time it first appeared.
fn times_of_the_parts(changes: &[PerceivedChange], entity: EntityId) -> Vec<u64> {
    let mut numbers: Vec<(u64, OwnHealth)> = changes
        .iter()
        .filter(|change| change.entity == entity)
        .filter_map(|change| match change.kind {
            ChangeKind::Health(own) => Some((change.time.units(), own)),
            _ => None,
        })
        .collect();
    numbers.dedup_by(|next, last| next.1.body == last.1.body);
    numbers.into_iter().map(|(time, _)| time).collect()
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

/// `character` moves east; every other character waits.
fn flees_east(character: EntityId) -> impl FnMut(&World, EntityId) -> Action {
    move |_, awaited| {
        if awaited == character {
            Action::Move(Direction::East)
        } else {
            Action::Wait
        }
    }
}

/// The watcher, a character at `character` with `speed`, and a creature of
/// `species` at `creature`, created in that order: all are due at zero, in
/// that order (R8).
fn one_character(
    seed: u64,
    character: (TilePosition, Speed),
    species: Species,
    creature: TilePosition,
) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let (position, speed) = character;
    let parameters = Species::Character.parameters().with_speed(speed);
    let character = world.create_entity(parameters, position, Controller::Player);
    let creature = world.create_entity(species.parameters(), creature, Controller::Simulation);
    (world.start(), character, creature)
}

#[test]
fn the_being_hostile_by_nature_turns_hostile_when_the_character_steps_from_7_moves_to_6() {
    let setup = |seed| {
        one_character(
            seed,
            (at(10, 6), Speed::new(1)),
            Species::BeingHostileByNature,
            at(17, 6),
        )
    };
    // A precondition, not the claim: the creature waits at its first turn,
    // so it stands 7 moves from the character when it chooses.
    // The watcher, then the character, wait at zero.
    let first_turn = |world: &mut World| {
        for _ in 0..2 {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
    };
    let seed = seed_where(|seed| {
        let (mut world, _, creature) = setup(seed);
        first_turn(&mut world);
        outcomes_of(&world, creature).first() == Some(&Outcome::Waited)
    });
    let (mut world, character, creature) = setup(seed);
    first_turn(&mut world);
    assert_eq!(
        moves_in_the_open(world.position(character), world.position(creature)),
        7
    );
    assert_eq!(
        disposition(&world, character, creature),
        Some(Disposition::Neutral)
    );
    assert_eq!(dispositions_perceived(&world, character), []);

    // The watcher waits at 50, then the character steps to 6 moves.
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.awaited(), character);
    let seen = perceived_by(&world, character).len();
    assert_eq!(world.submit(Action::Move(Direction::East)), Ok(()));

    // C6: the change comes at the creature's turn, right before its step.
    let step = match outcomes_of(&world, creature).last() {
        Some(&Outcome::Stepped(direction)) => direction,
        other => panic!("the creature does not step: {other:?}"),
    };
    assert_eq!(
        perceived_by(&world, character)[seen..],
        [
            change(
                50,
                character,
                ChangeKind::Act(Outcome::Stepped(Direction::East))
            ),
            turned(50, creature, character, Disposition::Hostile),
            change(50, creature, ChangeKind::Act(Outcome::Stepped(step))),
        ]
    );
    assert_eq!(
        disposition(&world, character, creature),
        Some(Disposition::Hostile)
    );
}

#[test]
fn its_steps_follow_a_shortest_path_around_a_wall() {
    // In the inner room, the creature at (22, 11) sees the character at
    // (16, 13), 6 moves away, past the pillar of walls at x 18 and 19, rows
    // 13 and 14 (C14, spec 0005, S5). The shortest way keeps north of the
    // pillar, by row 12: 5 steps reach a tile next to the character, and
    // the creature strikes at its 6th turn. A pursuer that took the move
    // nearest to the character in a straight line would step to (20, 13),
    // against the pillar, and need a 6th step.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = one_character(
            seed,
            (at(16, 13), Speed::new(1)),
            Species::BeingHostileByNature,
            at(22, 11),
        );

        play(
            &mut world,
            |_, _| Action::Wait,
            |world| outcomes_of(world, creature).len() >= 6,
        );

        let outcomes = outcomes_of(&world, creature);
        assert!(
            outcomes[..5]
                .iter()
                .all(|outcome| matches!(outcome, Outcome::Stepped(_))),
            "seed {seed}: {outcomes:?}"
        );
        assert!(attacks(outcomes[5], character), "seed {seed}: {outcomes:?}");
    }
}

#[test]
fn adjacent_it_attacks_and_a_character_that_flees_in_a_straight_line_at_speed_1_is_never_struck() {
    // C36: both act at speed 1. The character waits once, so the creature
    // strikes it at 0, then flees east along row 6 from 50. An aim at the
    // torso costs 250 and an aim at the head 300 (B27), so the creature steps
    // from 250 or 300 on, one or two moves behind where a plain strike would
    // have left it. It ends the flight 2 or 3 moves from the character. The
    // flight ends at its 6th step, before the give-up at 800 (C33).
    let flight = |seed| {
        one_character(
            seed,
            (at(10, 6), Speed::new(1)),
            Species::BeingHostileByNature,
            at(9, 6),
        )
    };
    let (_, _, creature_of) = flight(0);
    for seed in fleeing_seeds::<16>(creature_of) {
        let (mut world, character, creature) = flight(seed);
        play(
            &mut world,
            |_, _| Action::Wait,
            |world| !outcomes_of(world, creature).is_empty(),
        );
        let struck = perceived_by(&world, character);

        play(&mut world, flees_east(character), |world| {
            outcomes_of(world, creature).len() >= 7
        });

        let outcomes = outcomes_of(&world, creature);
        assert!(attacks(outcomes[0], character), "seed {seed}: {outcomes:?}");
        assert!(
            outcomes[1..]
                .iter()
                .all(|outcome| matches!(outcome, Outcome::Stepped(_))),
            "seed {seed}: {outcomes:?}"
        );
        let distance = match aims_at(seed, creature_of, 0) {
            Part::Head => 3,
            _ => 2,
        };
        assert_eq!(
            moves_in_the_open(world.position(character), world.position(creature)),
            distance,
            "seed {seed}"
        );
        // B33: the flight took no further hit, so no later change of the
        // character's numbers left it with other parts.
        assert_eq!(
            times_of_the_parts(&perceived_by(&world, character), character),
            times_of_the_parts(&struck, character),
            "seed {seed}"
        );
    }
}

/// The world of `outrun`: the watcher, a character at speed 2 on (10, 6),
/// and a being hostile by nature on (9, 6). The creature sees farther than
/// its species, 20 tiles, so the character stays in its sight beyond its
/// exit value of 8 moves (C2, C14, spec 0005, S5).
fn outrun_world(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let fast = Species::Character.parameters().with_speed(Speed::new(2));
    let character = world.create_entity(fast, at(10, 6), Controller::Player);
    let far_sighted = Species::BeingHostileByNature
        .parameters()
        .with_sight_reach(20);
    let creature = world.create_entity(far_sighted, at(9, 6), Controller::Simulation);
    (world.start(), character, creature)
}

/// The run of `seed` in which a character at speed 2 flees east along row
/// 6 from a being hostile by nature at speed 1, until the creature's turn
/// at 800.
///
/// The character moves first, at zero. From then on, at the creature's
/// turn at `100 k`, the character stands `k + 1` moves away: it gained two
/// moves, and the creature one, since the last turn. So the creature
/// chooses at 7 moves at 600, at 8 at 700 and at 9 at 800.
fn outrun(seed: u64) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = outrun_world(seed);
    play(&mut world, flees_east(character), |world| {
        outcomes_of(world, creature).len() >= 9
    });
    (world, character, creature)
}

#[test]
fn a_character_at_speed_2_outruns_it_beyond_8_moves_it_turns_neutral_and_roams_at_7_it_stays_hostile()
 {
    for seed in ANY_SEEDS {
        let (world, character, creature) = outrun(seed);

        // C24: hostile from zero, still hostile at 7 and 8 moves, neutral
        // beyond 8.
        assert_eq!(
            dispositions_perceived(&world, character),
            [
                turned(0, creature, character, Disposition::Hostile),
                turned(800, creature, character, Disposition::Neutral),
            ],
            "seed {seed}"
        );
        // C32: at the turn its intention ends, it roams.
        assert_eq!(world.draw_count(creature, Purpose::Roam), 1, "seed {seed}");
        assert_eq!(
            disposition(&world, character, creature),
            Some(Disposition::Neutral),
            "seed {seed}"
        );
    }
}

/// The watcher, a character at (3, 1) and a neutral creature east of it,
/// created in that order. The creature acts at speed 2.
fn provoked(seed: u64) -> (World, EntityId, EntityId, EntityId) {
    let (world, character, creature) = one_character(
        seed,
        (at(3, 1), Speed::new(1)),
        Species::NeutralCreature,
        at(4, 1),
    );
    let watcher = world.awaited();
    (world, watcher, character, creature)
}

#[test]
fn a_struck_neutral_creature_turns_hostile_and_strikes_at_its_next_turn_and_warning_when_the_character_steps_back()
 {
    let (_, _, striker_of, creature_of) = provoked(0);
    for seed in unchanged_seeds::<16>(striker_of, creature_of) {
        let (mut world, watcher, character, creature) = provoked(seed);

        // At zero the watcher waits and the character strikes. The creature
        // acts at zero and 50; the character steps back west at 100, then
        // the watcher waits and the creature acts at 100. A warn at 100 lets
        // it act again at 125, which the claim does not read.
        assert_eq!(world.submit(Action::Wait), Ok(()));
        let seen = without_the_body(&perceived_by(&world, character)).len();
        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert_eq!(world.awaited(), character);
        assert_eq!(world.submit(Action::Move(Direction::West)), Ok(()));
        assert_eq!(world.submit(Action::Wait), Ok(()));

        let outcomes = outcomes_of(&world, creature);
        assert!(outcomes.len() >= 3, "seed {seed}: {outcomes:?}");
        let (first, second, warn) = (outcomes[0], outcomes[1], outcomes[2]);
        let own = outcomes_of(&world, character)[0];
        assert!(attacks(own, creature), "seed {seed}: {own:?}");
        assert!(attacks(first, character), "seed {seed}: {first:?}");
        assert!(attacks(second, character), "seed {seed}: {second:?}");
        let hit = |outcome| matches!(outcome, Outcome::Hit { .. });

        // C7: no change at the attack. C6: the change comes at the
        // creature's next turn, right before its strike. C32: it turns
        // warning at the turn the character leaves into its band, and warns.
        let mut expected = vec![change(0, character, ChangeKind::Act(own))];
        if hit(own) {
            // B22: the wound makes it bleed, and its sign comes before the
            // condition.
            expected.push(change(0, creature, ChangeKind::Bleeds(true)));
            expected.push(change(
                0,
                creature,
                ChangeKind::Condition(ash_sim::combat::Condition::Wounded),
            ));
        }
        expected.push(turned(0, creature, character, Disposition::Hostile));
        expected.push(change(0, creature, ChangeKind::Act(first)));
        expected.push(change(50, watcher, ChangeKind::Act(Outcome::Waited)));
        expected.push(change(50, creature, ChangeKind::Act(second)));
        expected.push(change(
            100,
            character,
            ChangeKind::Act(Outcome::Stepped(Direction::West)),
        ));
        if hit(first) || hit(second) {
            // B24: a hit left the character bleeding, so its step leaves blood
            // on the tile it left.
            let mark = BloodMark { position: at(3, 1) };
            expected.push(change(100, character, ChangeKind::BloodMark(mark)));
        }
        expected.extend([
            change(100, watcher, ChangeKind::Act(Outcome::Waited)),
            turned(100, creature, character, Disposition::Warning),
            change(100, creature, ChangeKind::Act(warn)),
        ]);
        let perceived = perceived_by(&world, character);
        let changes = without_the_body(&perceived);
        assert_eq!(
            changes[seen..changes.len().min(seen + expected.len())],
            expected,
            "seed {seed}"
        );
        // B33: each hit of the creature gave the character the numbers of its
        // body, at the time of that hit.
        assert_eq!(
            times_of_the_parts(&perceived, character),
            [(0, first), (50, second)]
                .into_iter()
                .filter(|&(_, outcome)| hit(outcome))
                .map(|(time, _)| time)
                .collect::<Vec<_>>(),
            "seed {seed}"
        );
        // Spec 0005, S6: each of its later turns warns: none roams or steps.
        assert!(
            outcomes[2..]
                .iter()
                .all(|&outcome| outcome == Outcome::Warned(character)),
            "seed {seed}: {outcomes:?}"
        );
        assert_eq!(world.draw_count(creature, Purpose::Roam), 0, "seed {seed}");
        assert_eq!(world.draw_count(creature, Purpose::Step), 0, "seed {seed}");
    }
}

#[test]
fn a_target_across_a_wall_corner_cannot_be_attacked() {
    // The walls at (5, 2) and (6, 3) meet between the character at (5, 3)
    // and the neutral creature at (6, 2): no move joins the two tiles, so
    // they are not adjacent and no attack joins them either (A3, R11, #37).
    for seed in ANY_SEEDS {
        let (mut world, character, _) = one_character(
            seed,
            (at(5, 3), Speed::new(1)),
            Species::NeutralCreature,
            at(6, 2),
        );
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert_eq!(world.awaited(), character);
        let before = world.clone();
        let across = Action::attack(Direction::NorthEast);

        assert!(
            world.offers().iter().all(|offer| offer.action != across),
            "seed {seed}"
        );
        assert_eq!(world.submit(across), Err(Refused), "seed {seed}");
        assert_eq!(world, before, "seed {seed}");
    }
}

#[test]
fn of_two_characters_the_one_that_is_not_the_target_perceives_the_creature_neutral_and_no_change() {
    for seed in ANY_SEEDS {
        let mut world = Setup::new(seed, Speed::new(1));
        let watcher = world.awaited();
        let character = Species::Character.parameters();
        let near = world.create_entity(character, at(12, 6), Controller::Player);
        let far = world.create_entity(character, at(20, 6), Controller::Player);
        let hostile = Species::BeingHostileByNature.parameters();
        let creature = world.create_entity(hostile, at(15, 6), Controller::Simulation);
        let mut world = world.start();

        // C27: the creature targets the nearest, 3 moves away; the other
        // stands 5 moves away, in the critical zone too.
        play(
            &mut world,
            |_, _| Action::Wait,
            |world| !outcomes_of(world, creature).is_empty(),
        );

        assert_eq!(
            dispositions_perceived(&world, near),
            [turned(0, creature, near, Disposition::Hostile)],
            "seed {seed}"
        );
        assert_eq!(dispositions_perceived(&world, far), [], "seed {seed}");
        assert_eq!(dispositions_perceived(&world, watcher), [], "seed {seed}");
        for (viewer, expected) in [
            (near, Disposition::Hostile),
            (far, Disposition::Neutral),
            (watcher, Disposition::Neutral),
        ] {
            assert_eq!(
                disposition(&world, viewer, creature),
                Some(expected),
                "seed {seed}, {viewer:?}"
            );
        }
    }
}

#[test]
fn it_keeps_its_target_when_another_character_stands_nearer() {
    // C28: in the corridor, the creature follows a character that flees
    // east, 2 moves ahead at each of its turns. At its turn on (15, 9), a
    // second character in the door at (15, 8) stands next to it.
    for seed in ANY_SEEDS {
        let mut world = Setup::new(seed, Speed::new(1));
        let character = Species::Character.parameters();
        let fleeing = world.create_entity(character, at(10, 9), Controller::Player);
        let second = world.create_entity(character, at(15, 8), Controller::Player);
        let hostile = Species::BeingHostileByNature.parameters();
        let creature = world.create_entity(hostile, at(9, 9), Controller::Simulation);
        let mut world = world.start();

        play(&mut world, flees_east(fleeing), |world| {
            outcomes_of(world, creature).len() >= 9
        });

        assert_eq!(
            outcomes_of(&world, creature),
            [Outcome::Stepped(Direction::East); 9],
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, fleeing),
            [turned(0, creature, fleeing, Disposition::Hostile)],
            "seed {seed}"
        );
        assert_eq!(dispositions_perceived(&world, second), [], "seed {seed}");
    }
}

#[test]
fn its_move_into_a_creature_hostile_to_it_is_a_bump() {
    // A13: only a character's move into a creature it perceives as hostile
    // is an attack. In the corridor, the pursuer at (15, 9) targets the
    // character at (10, 9). The other creature, created before it, targets
    // the pursuer alone (C9) and steps to (14, 9) at zero. The only step of
    // the pursuer toward its target, at zero too, goes into that tile.
    for seed in ANY_SEEDS {
        let mut world = Setup::new(seed, Speed::new(1));
        let character = Species::Character.parameters();
        let target = world.create_entity(character, at(10, 9), Controller::Player);
        let hostile = Species::BeingHostileByNature
            .parameters()
            .with_regard(Species::Character, Regard::Indifferent)
            .with_regard(Species::BeingHostileByNature, Regard::Threat);
        let blocker = world.create_entity(hostile, at(13, 9), Controller::Simulation);
        let pursuer = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(15, 9),
            Controller::Simulation,
        );
        let mut world = world.start();

        play(
            &mut world,
            |_, _| Action::Wait,
            |world| !outcomes_of(world, pursuer).is_empty(),
        );

        // Preconditions, not the claim: each creature holds its intention,
        // and the pursuer perceives the blocker as hostile.
        assert_eq!(
            outcomes_of(&world, blocker),
            [Outcome::Stepped(Direction::East)],
            "seed {seed}"
        );
        assert_eq!(
            disposition(&world, pursuer, blocker),
            Some(Disposition::Hostile),
            "seed {seed}"
        );
        assert_eq!(
            disposition(&world, target, pursuer),
            Some(Disposition::Hostile),
            "seed {seed}"
        );
        assert_eq!(
            outcomes_of(&world, pursuer),
            [Outcome::Bumped(blocker)],
            "seed {seed}"
        );
    }
}

#[test]
fn the_death_of_its_target_ends_the_intention_at_its_next_turn_where_it_chooses_again() {
    // C31, C32: in the hall, the creature strikes the character next to it,
    // its nearest threat, until it dies, of a strike or of its blood. The
    // other character waits 4 moves away. At the creature's next turn, its
    // intention ends and it targets the other character at once: no roam.
    for seed in ANY_SEEDS {
        let mut world = Setup::new(seed, Speed::new(1));
        let character = Species::Character.parameters();
        let target = world.create_entity(character, at(13, 6), Controller::Player);
        let other = world.create_entity(character, at(18, 6), Controller::Player);
        let hostile = Species::BeingHostileByNature.parameters();
        let creature = world.create_entity(hostile, at(14, 6), Controller::Simulation);
        let mut world = world.start();

        play(
            &mut world,
            |_, _| Action::Wait,
            |world| !world.is_embodied(target),
        );
        let (seen, acted) = (
            perceived_by(&world, other).len(),
            outcomes_of(&world, creature).len(),
        );
        // B23: the target can bleed out between two turns, so its death does
        // not always fall on a turn of the creature. The creature's next turn
        // comes one cost after its last one either way: each of its acts is
        // an attack on its target, whose aim names the head at 300 or the
        // torso at 250 (A5, B27, B43). Every attack draws its aim (B13).
        let last = u64::try_from(acted - 1).expect("a count of acts");
        let cost = match aims_at(seed, creature, last) {
            Part::Head => 300,
            _ => 250,
        };
        let turn = perceived_by(&world, other)
            .iter()
            .filter(|change| change.entity == creature && matches!(change.kind, ChangeKind::Act(_)))
            .map(|change| change.time.units())
            .next_back()
            .expect("the other character perceived the acts of the creature")
            + cost;
        play(
            &mut world,
            |_, _| Action::Wait,
            |world| outcomes_of(world, creature).len() > acted,
        );

        let step = match outcomes_of(&world, creature)[acted] {
            Outcome::Stepped(direction) => direction,
            other => panic!("seed {seed}: the creature does not step: {other:?}"),
        };
        let of_the_creature: Vec<PerceivedChange> = perceived_by(&world, other)[seen..]
            .iter()
            .filter(|change| change.entity == creature)
            .copied()
            .collect();
        assert_eq!(
            of_the_creature,
            [
                turned(turn, creature, other, Disposition::Hostile),
                change(turn, creature, ChangeKind::Act(Outcome::Stepped(step))),
            ],
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, other),
            [turned(turn, creature, other, Disposition::Hostile)],
            "seed {seed}"
        );
        assert_eq!(world.draw_count(creature, Purpose::Roam), 0, "seed {seed}");
    }
}

#[test]
fn the_run_replays_identically() {
    for seed in ANY_SEEDS {
        let (world, character, creature) = outrun(seed);
        assert_eq!(
            dispositions_perceived(&world, character),
            [
                turned(0, creature, character, Disposition::Hostile),
                turned(800, creature, character, Disposition::Neutral),
            ],
            "seed {seed}"
        );

        let (mut replay, ..) = outrun_world(seed);
        for &action in world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "seed {seed}: {action:?}");
        }
        assert_eq!(replay, world, "seed {seed}");
    }
}

#[test]
fn among_several_steps_of_a_shortest_path_the_draw_for_the_step_picks_one() {
    // C25, C42: in rows 5 to 7 of the hall, the character stands 5 moves
    // west of the creature. The steps south-west, west and north-west each
    // leave 4 moves: that is their order among the offers, clockwise from
    // the north (R14). For each rank, a seed whose first draw of the
    // creature for the step designates it.
    let setup = |seed| {
        one_character(
            seed,
            (at(12, 6), Speed::new(1)),
            Species::BeingHostileByNature,
            at(17, 6),
        )
    };
    let (_, _, creature) = setup(0);
    let shortest = [Direction::SouthWest, Direction::West, Direction::NorthWest];
    let three = NonZeroU64::new(3).expect("3 is not zero");
    for (rank, direction) in (0..).zip(shortest) {
        let seed = seed_where(|seed| {
            draw::below(draw::draw(seed, Purpose::Step, creature, 0), three) == rank
        });
        let (mut world, _, creature) = setup(seed);

        // The watcher, then the character, wait at zero. The creature acts
        // once before the watcher's next turn at 50.
        for _ in 0..2 {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }

        assert_eq!(
            outcomes_of(&world, creature),
            [Outcome::Stepped(direction)],
            "seed {seed}"
        );
        assert_eq!(world.draw_count(creature, Purpose::Step), 1, "seed {seed}");
    }
}

#[test]
fn a_struck_neutral_creature_shows_no_change_between_the_attack_and_its_next_turn() {
    // C7: the watcher, the striker at (3, 1), a second character at (1, 3),
    // then the neutral creature at (4, 1), all due at zero in that order
    // (R8). The watcher waits and the striker strikes. The world then
    // awaits the second character, before the creature's turn.
    for seed in ANY_SEEDS {
        let mut world = Setup::new(seed, Speed::new(1));
        let character = Species::Character.parameters();
        let striker = world.create_entity(character, at(3, 1), Controller::Player);
        let second = world.create_entity(character, at(1, 3), Controller::Player);
        let neutral = Species::NeutralCreature.parameters();
        let creature = world.create_entity(neutral, at(4, 1), Controller::Simulation);
        let mut world = world.start();
        assert_eq!(world.submit(Action::Wait), Ok(()));
        let seen = without_the_body(&perceived_by(&world, striker)).len();

        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

        assert_eq!(world.awaited(), second, "seed {seed}");
        let own = outcomes_of(&world, striker)[0];
        let mut expected = vec![change(0, striker, ChangeKind::Act(own))];
        if matches!(own, Outcome::Hit { .. }) {
            // B22: the wound makes it bleed, and its sign comes before the
            // condition.
            expected.push(change(0, creature, ChangeKind::Bleeds(true)));
            expected.push(change(
                0,
                creature,
                ChangeKind::Condition(ash_sim::combat::Condition::Wounded),
            ));
        }
        assert_eq!(
            without_the_body(&perceived_by(&world, striker))[seen..],
            expected,
            "seed {seed}"
        );
        assert_eq!(
            disposition(&world, striker, creature),
            Some(Disposition::Neutral),
            "seed {seed}"
        );

        // C6: the change comes at its turn, right after the wait of the
        // second character.
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert_eq!(
            dispositions_perceived(&world, striker),
            [turned(0, creature, striker, Disposition::Hostile)],
            "seed {seed}"
        );
    }
}

#[test]
fn when_its_target_leaves_as_another_character_comes_next_to_it_it_turns_neutral_toward_the_first_then_hostile_toward_the_other()
 {
    // C5, C6, C32: in the hall, the striker strikes the neutral creature
    // east of it at zero. The other character waits 2 moves east of it, out
    // of its critical zone of 1. The creature targets the striker at zero
    // and strikes it again at 50, after the other character steps next to
    // it. At 100 the striker steps back west, and the creature, at its turn
    // at 100, ends that intention and targets the other one at once.
    let cast = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let watcher = world.awaited();
        let character = Species::Character.parameters();
        let striker = world.create_entity(character, at(19, 6), Controller::Player);
        let other = world.create_entity(character, at(22, 6), Controller::Player);
        let neutral = Species::NeutralCreature.parameters();
        let creature = world.create_entity(neutral, at(20, 6), Controller::Simulation);
        (world.start(), watcher, striker, other, creature)
    };
    let (_, _, striker_of, _, creature_of) = cast(0);
    for seed in unchanged_seeds::<16>(striker_of, creature_of) {
        let (mut world, watcher, striker, other, creature) = cast(seed);
        for (awaited, action) in [
            (watcher, Action::Wait),
            (striker, Action::attack(Direction::East)),
            (other, Action::Wait),
            (watcher, Action::Wait),
            (other, Action::Move(Direction::West)),
            (striker, Action::Move(Direction::West)),
        ] {
            assert_eq!(world.awaited(), awaited, "seed {seed}: {action:?}");
            assert_eq!(world.submit(action), Ok(()), "seed {seed}: {action:?}");
        }
        assert_eq!(world.awaited(), watcher, "seed {seed}");
        let seen = world.perceived_changes().len();

        assert_eq!(world.submit(Action::Wait), Ok(()));

        let strike = *outcomes_of(&world, creature)
            .last()
            .expect("the creature acted");
        assert!(attacks(strike, other), "seed {seed}: {strike:?}");
        let mut expected = vec![
            change(100, watcher, ChangeKind::Act(Outcome::Waited)),
            turned(100, creature, striker, Disposition::Neutral),
            turned(100, creature, other, Disposition::Hostile),
            change(100, creature, ChangeKind::Act(strike)),
        ];
        if matches!(strike, Outcome::Hit { .. }) {
            // B22: the wound makes it bleed, and its sign comes before the
            // condition.
            expected.push(change(100, other, ChangeKind::Bleeds(true)));
            expected.push(change(
                100,
                other,
                ChangeKind::Condition(ash_sim::combat::Condition::Wounded),
            ));
        }
        assert_eq!(
            without_the_body(&world.perceived_changes()[seen..]),
            expected,
            "seed {seed}"
        );
        // B33: the hit gave the struck character the numbers of its body.
        assert_eq!(
            times_of_the_parts(&world.perceived_changes()[seen..], other),
            if matches!(strike, Outcome::Hit { .. }) {
                vec![100]
            } else {
                Vec::new()
            },
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, striker),
            [
                turned(0, creature, striker, Disposition::Hostile),
                turned(100, creature, striker, Disposition::Neutral),
            ],
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, other),
            [turned(100, creature, other, Disposition::Hostile)],
            "seed {seed}"
        );
    }
}
