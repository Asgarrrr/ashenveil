//! Acceptance of spec 0005, slice S6: a creature warns a threat in its band,
//! between its alert distance and its critical distance (C5, C24, C25, C29,
//! C30, C32, C34, C35, C37).
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). Rows 5 to 7 of the hall hold no
//! wall from x 9 to 28; the wall at x 8 and the wall of row 8 close its
//! south-west corner, so the tile (9, 7) has three floor tiles next to it:
//! (9, 6), (10, 6) and (10, 7). In the old room, the wall at (5, 2) stands
//! at the corner of the tiles (5, 1), (6, 1), (5, 2) and (6, 2).
//!
//! The character every world starts with watches from the start tile
//! (1, 1), out of the band of every creature here, and waits.

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::{Action, Offer, Refused};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, PerceivedChange};
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

use ash_core::time::ActionCost;

#[path = "perception/attacks.rs"]
mod attacks;
#[path = "perception/change.rs"]
mod change;
#[path = "perception/perceived_by.rs"]
mod perceived_by;
#[path = "draw/seed.rs"]
mod seed;
#[path = "world/tile.rs"]
mod tile;

use attacks::attacks;
use change::change;
use perceived_by::perceived_by;
use seed::seed_where;
use tile::at;

/// The seeds of a claim that holds on every seed: whatever the draws pick,
/// hit or miss, roam or bump, the claim stands.
const ANY_SEEDS: core::ops::Range<u64> = 0..16;

/// The commands a run may take before it fails its test.
const COMMANDS: usize = 400;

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

/// `character` takes the move of `script` whose time is the clock, and
/// waits at every other turn; every other entity waits.
fn scripted(
    character: EntityId,
    script: &[(u64, Direction)],
) -> impl FnMut(&World, EntityId) -> Action + '_ {
    move |world, awaited| {
        let now = world.clock().units();
        match script.iter().find(|&&(time, _)| time == now) {
            Some(&(_, direction)) if awaited == character => Action::Move(direction),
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

/// The changes of `entity` that `character` perceived, in order.
fn changes_of(world: &World, character: EntityId, entity: EntityId) -> Vec<PerceivedChange> {
    perceived_by(world, character)
        .into_iter()
        .filter(|change| change.entity == entity)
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

/// The act of `entity` at `time`.
fn act(time: u64, entity: EntityId, outcome: Outcome) -> PerceivedChange {
    change(time, entity, ChangeKind::Act(outcome))
}

/// Whether an offer of `offers` is a warn.
fn offers_a_warn(offers: &[Offer]) -> bool {
    offers
        .iter()
        .any(|offer| matches!(offer.action, Action::Warn(_)))
}

/// The world where the character at (20, 6) strikes the neutral creature
/// east of it at zero, after the watcher waits. The creature acts at speed
/// 2. The strike provokes it: it regards the characters as a threat (C11,
/// C12).
fn provoked(seed: u64) -> (World, EntityId, EntityId) {
    provoked_at(seed, at(20, 6), at(21, 6), Direction::East)
}

/// The world where the character at `character` strikes the neutral
/// creature at `creature`, toward `toward`, at zero, after the watcher
/// waits.
fn provoked_at(
    seed: u64,
    character: TilePosition,
    creature: TilePosition,
    toward: Direction,
) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let parameters = Species::Character.parameters();
    let character = setup.create_entity(parameters, character, Controller::Player);
    let neutral = Species::NeutralCreature.parameters();
    let creature = setup.create_entity(neutral, creature, Controller::Simulation);
    let mut world = setup.start();
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.submit(Action::Attack(toward)), Ok(()));
    (world, character, creature)
}

/// The changes of `creature` that `character` perceives from the strike at
/// zero to the step back at 100: the change of condition of a hit, then at
/// the creature's turns at zero and 50 its change to hostile and its two
/// strikes.
fn struck_back(world: &World, character: EntityId, creature: EntityId) -> Vec<PerceivedChange> {
    let acts = acts_of(world, creature);
    let mut expected = Vec::new();
    if matches!(acts_of(world, character)[0].1, Outcome::Hit(_)) {
        expected.push(change(
            0,
            creature,
            ChangeKind::Condition(Condition::Wounded),
        ));
    }
    expected.extend([
        turned(0, creature, character, Disposition::Hostile),
        act(0, creature, acts[0].1),
        act(50, creature, acts[1].1),
    ]);
    expected
}

#[test]
fn a_provoked_neutral_creature_warns_a_character_3_moves_away_at_each_of_its_turns_and_does_not_move()
 {
    // The character steps back west at 100 and 200, to 3 moves, then waits
    // to 600. At speed 2 a warn costs 25: the creature warns at each 25.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = provoked(seed);
        let script = [(100, Direction::West), (200, Direction::West)];
        play(&mut world, scripted(character, &script), |world| {
            world.clock().units() >= 600
        });

        let expected: Vec<PerceivedChange> = (200..600)
            .step_by(25)
            .map(|time| act(time, creature, Outcome::Warned(character)))
            .collect();
        let at_3_moves: Vec<PerceivedChange> = changes_of(&world, character, creature)
            .into_iter()
            .filter(|change| change.time.units() >= 200)
            .collect();
        assert_eq!(at_3_moves, expected, "seed {seed}");
        assert_eq!(world.position(character), at(18, 6), "seed {seed}");
        assert_eq!(world.position(creature), at(21, 6), "seed {seed}");
    }
}

#[test]
fn adjacent_it_strikes_and_when_the_character_steps_back_one_tile_it_warns_and_does_not_follow() {
    // C26: its critical distance is 1 / 1, so it holds its place. C32: at
    // its turn at 100 the character stands 2 moves away: the intention to
    // attack ends, and the creature chooses again by the enter values.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = provoked(seed);
        let script = [(100, Direction::West)];
        play(&mut world, scripted(character, &script), |world| {
            world.clock().units() >= 200 && world.awaited() == character
        });

        let acts = acts_of(&world, creature);
        assert!(attacks(acts[0].1, character), "seed {seed}: {acts:?}");
        assert!(attacks(acts[1].1, character), "seed {seed}: {acts:?}");
        let mut expected = struck_back(&world, character, creature);
        expected.extend([
            turned(100, creature, character, Disposition::Warning),
            act(100, creature, Outcome::Warned(character)),
            act(125, creature, Outcome::Warned(character)),
            act(150, creature, Outcome::Warned(character)),
            act(175, creature, Outcome::Warned(character)),
        ]);
        assert_eq!(
            changes_of(&world, character, creature),
            expected,
            "seed {seed}"
        );
        assert_eq!(world.position(creature), at(21, 6), "seed {seed}");

        // C37: the character remembers the strikes, so it regards the
        // creature as a threat, and still no warn is offered to it.
        assert_eq!(world.awaited(), character, "seed {seed}");
        assert!(!offers_a_warn(&world.offers()), "seed {seed}");
        let before = world.clone();
        assert_eq!(world.submit(Action::Warn(creature)), Err(Refused));
        assert_eq!(world, before, "seed {seed}");
    }
}

#[test]
fn a_warned_character_that_steps_next_to_it_is_struck_with_the_change_to_hostile_right_before() {
    // C25: the target of the warn enters the critical zone at 200. The
    // intention to warn ends and an intention to attack begins: one change
    // of disposition, right before the strike.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = provoked(seed);
        let script = [(100, Direction::West), (200, Direction::East)];
        play(&mut world, scripted(character, &script), |world| {
            acts_of(world, creature).len() >= 7
        });

        let acts = acts_of(&world, creature);
        let (time, strike) = acts[6];
        assert_eq!(time, 200, "seed {seed}: {acts:?}");
        assert!(attacks(strike, character), "seed {seed}: {acts:?}");
        let from_the_warn: Vec<PerceivedChange> = changes_of(&world, character, creature)
            .into_iter()
            .filter(|change| change.time.units() >= 100)
            .take(7)
            .collect();
        assert_eq!(
            from_the_warn,
            [
                turned(100, creature, character, Disposition::Warning),
                act(100, creature, Outcome::Warned(character)),
                act(125, creature, Outcome::Warned(character)),
                act(150, creature, Outcome::Warned(character)),
                act(175, creature, Outcome::Warned(character)),
                turned(200, creature, character, Disposition::Hostile),
                act(200, creature, strike),
            ],
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, character),
            [
                turned(0, creature, character, Disposition::Hostile),
                turned(100, creature, character, Disposition::Warning),
                turned(200, creature, character, Disposition::Hostile),
            ],
            "seed {seed}"
        );
    }
}

/// The world of a neutral creature on (9, 7) that regards the characters
/// as a threat, as a provoked one does (C2, C12), and the character on
/// `character`. Three entities stand on the floor tiles next to the
/// creature, so no move takes it off its tile: each is a bump (R13). They
/// are neutral creatures under a player connection, which waits: the
/// creature regards their species as indifferent (C9). The watcher, the
/// character and those three wait before the creature at zero (R8).
fn hemmed_in(seed: u64, character: TilePosition) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let parameters = Species::Character.parameters();
    let character = setup.create_entity(parameters, character, Controller::Player);
    let neutral = Species::NeutralCreature.parameters();
    for tile in [at(9, 6), at(10, 6), at(10, 7)] {
        setup.create_entity(neutral, tile, Controller::Player);
    }
    let wary = neutral.with_regard(Species::Character, Regard::Threat);
    let creature = setup.create_entity(wary, at(9, 7), Controller::Simulation);
    (setup.start(), character, creature)
}

#[test]
fn at_4_moves_it_still_warns_at_5_it_roams_and_coming_back_the_character_is_warned_at_3_not_at_4() {
    // C24: the alert distance of the neutral creature is 3 / 4. Along row
    // 7, the character stands 3 moves away on (12, 7), 4 from 50 on, 5 from
    // 150 on, 4 again from 250 on and 3 from 350 on. At each time it moves
    // before the creature (R8).
    let script = [
        (50, Direction::East),
        (150, Direction::East),
        (250, Direction::West),
        (350, Direction::West),
    ];
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = hemmed_in(seed, at(12, 7));
        play(&mut world, scripted(character, &script), |world| {
            world.clock().units() >= 400
        });

        let acts = acts_of(&world, creature);
        let (back, _) = *acts
            .iter()
            .find(|&&(time, _)| time >= 350)
            .unwrap_or_else(|| panic!("seed {seed}: no act from 350: {acts:?}"));
        assert!(back < 400, "seed {seed}: {acts:?}");
        assert_eq!(
            dispositions_perceived(&world, character),
            [
                turned(0, creature, character, Disposition::Warning),
                turned(150, creature, character, Disposition::Neutral),
                turned(back, creature, character, Disposition::Warning),
            ],
            "seed {seed}"
        );
        for &(time, outcome) in &acts {
            let warns = outcome == Outcome::Warned(character);
            assert_eq!(
                warns,
                !(150..back).contains(&time),
                "seed {seed}: at {time}: {acts:?}"
            );
        }
        assert_eq!(world.position(creature), at(9, 7), "seed {seed}");
    }
}

#[test]
fn a_roaming_creature_holds_the_offer_of_a_warn_that_it_does_not_take() {
    // C30: the character stands 4 moves away from the start, at the exit
    // value of the alert distance and beyond its enter value. The creature
    // roams, and its offers hold a warn at the character, which costs 25.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = hemmed_in(seed, at(13, 7));
        play(
            &mut world,
            |_, _| Action::Wait,
            |world| acts_of(world, creature).len() >= 8,
        );

        let acts = acts_of(&world, creature);
        assert!(
            acts.iter()
                .all(|&(_, outcome)| !matches!(outcome, Outcome::Warned(_))),
            "seed {seed}: {acts:?}"
        );
        assert_eq!(dispositions_perceived(&world, character), [], "seed {seed}");
        let warn = Offer {
            action: Action::Warn(character),
            cost: ActionCost::new(25),
        };
        assert!(
            world.offers_of(creature).contains(&warn),
            "seed {seed}: {:?}",
            world.offers_of(creature)
        );
    }
}

#[test]
fn a_warn_costs_25_at_speed_2_and_a_warning_creature_regains_no_hit_point() {
    // H1, C29: the hit at zero leaves the creature 3 of 6 hit points. It
    // warns from 100 to 600: as many waits would give it 3 hit points, and
    // the change to unhurt.
    let seed = seed_where(|seed| {
        let (world, character, _) = provoked(seed);
        matches!(acts_of(&world, character)[0].1, Outcome::Hit(_))
    });
    let (mut world, character, creature) = provoked(seed);
    let script = [(100, Direction::West)];
    play(&mut world, scripted(character, &script), |world| {
        world.clock().units() >= 600
    });

    let warns: Vec<u64> = acts_of(&world, creature)
        .into_iter()
        .filter(|&(_, outcome)| outcome == Outcome::Warned(character))
        .map(|(time, _)| time)
        .collect();
    assert_eq!(warns, (100..600).step_by(25).collect::<Vec<u64>>());
    let not_acts: Vec<PerceivedChange> = changes_of(&world, character, creature)
        .into_iter()
        .filter(|change| matches!(change.kind, ChangeKind::Condition(_)))
        .collect();
    assert_eq!(
        not_acts,
        [change(
            0,
            creature,
            ChangeKind::Condition(Condition::Wounded)
        )]
    );
    let warn = Offer {
        action: Action::Warn(character),
        cost: ActionCost::new(25),
    };
    assert!(world.offers_of(creature).contains(&warn));
}

#[test]
fn a_character_across_a_wall_corner_is_two_moves_away_so_it_is_warned_not_struck() {
    // #37, A3, C25: the character strikes the creature south of it from
    // (6, 1), then steps west at 100 to (5, 1). The wall at (5, 2) stands at
    // the corner between (5, 1) and the creature on (6, 2): no move joins
    // them, so they are 2 moves apart and no attack joins them. The line of
    // sight passes the corner between a wall and a floor tile: the creature
    // sees the character (C14).
    for seed in ANY_SEEDS {
        let (mut world, character, creature) =
            provoked_at(seed, at(6, 1), at(6, 2), Direction::South);
        let script = [(100, Direction::West)];
        play(&mut world, scripted(character, &script), |world| {
            world.clock().units() >= 200
        });

        let mut expected = struck_back(&world, character, creature);
        expected.extend([
            turned(100, creature, character, Disposition::Warning),
            act(100, creature, Outcome::Warned(character)),
            act(125, creature, Outcome::Warned(character)),
            act(150, creature, Outcome::Warned(character)),
            act(175, creature, Outcome::Warned(character)),
        ]);
        assert_eq!(
            changes_of(&world, character, creature),
            expected,
            "seed {seed}"
        );
    }
}

#[test]
fn a_creature_in_the_band_that_does_not_sense_its_target_waits_until_its_patience_passes() {
    // C30, C20: the character steps west again at 200, to (4, 1), 3 moves
    // from the creature on (6, 2) and out of its sight: the wall at (5, 2)
    // cuts the line. The creature last sensed it at 175. It waits, and
    // stays warning, until its belief is older than its patience of 200:
    // at 400 its intention ends, and it roams.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) =
            provoked_at(seed, at(6, 1), at(6, 2), Direction::South);
        let script = [(100, Direction::West), (200, Direction::West)];
        play(&mut world, scripted(character, &script), |world| {
            acts_of(world, creature).len() >= 15
        });

        // Two strikes at 0 and 50, four warns from 100, then the waits.
        let acts = acts_of(&world, creature);
        let waits: Vec<(u64, Outcome)> = (200..400)
            .step_by(25)
            .map(|time| (time, Outcome::Waited))
            .collect();
        assert_eq!(acts[6..14], waits, "seed {seed}: {acts:?}");
        assert_eq!(acts[14].0, 400, "seed {seed}: {acts:?}");
        assert_eq!(
            dispositions_perceived(&world, character),
            [
                turned(0, creature, character, Disposition::Hostile),
                turned(100, creature, character, Disposition::Warning),
                turned(400, creature, character, Disposition::Neutral),
            ],
            "seed {seed}"
        );
    }
}

#[test]
fn the_being_hostile_by_nature_never_warns() {
    // C35: its alert distance equals its critical distance, 6 / 8: it has
    // no band. A character at speed 2 flees east along row 6 from zero, out
    // of its exit value at 800 (`pursuit`), then comes back west through
    // 8 and 7 moves until the creature turns hostile again. The creature
    // sees 20 tiles far, so the character never leaves its sight.
    for seed in ANY_SEEDS {
        let mut setup = Setup::new(seed, Speed::new(1));
        let fast = Species::Character.parameters().with_speed(Speed::new(2));
        let character = setup.create_entity(fast, at(10, 6), Controller::Player);
        let far_sighted = Species::BeingHostileByNature
            .parameters()
            .with_sight_reach(20);
        let creature = setup.create_entity(far_sighted, at(9, 6), Controller::Simulation);
        let mut world = setup.start();
        let turned_back = |world: &World| dispositions_perceived(world, character).len() >= 3;
        play(
            &mut world,
            |world, awaited| match awaited {
                awaited if awaited != character => Action::Wait,
                _ if world.clock().units() < 800 => Action::Move(Direction::East),
                _ => Action::Move(Direction::West),
            },
            turned_back,
        );

        let acts = acts_of(&world, creature);
        assert!(
            acts.iter()
                .all(|&(_, outcome)| !matches!(outcome, Outcome::Warned(_))),
            "seed {seed}: {acts:?}"
        );
        let dispositions: Vec<Disposition> = dispositions_perceived(&world, character)
            .into_iter()
            .map(|change| match change.kind {
                ChangeKind::Disposition { disposition, .. } => disposition,
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            dispositions,
            [
                Disposition::Hostile,
                Disposition::Neutral,
                Disposition::Hostile
            ],
            "seed {seed}"
        );
    }
}
