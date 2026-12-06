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
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, PerceivedChange};
use ash_sim::regard::Regard;
use ash_sim::species::{Parameters, Species};
use ash_sim::world::{Setup, World};

use ash_core::time::ActionCost;

#[path = "perception/attacks.rs"]
mod attacks;
#[path = "perception/change.rs"]
mod change;
#[path = "draw/location.rs"]
mod location;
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

use attacks::attacks;
use change::change;
use location::lands_on;
use perceived_by::perceived_by;
use perceived_disposition::disposition;
use seed::{seed_where, seeds_where};
use strike::strikes;
use tile::at;

/// The seeds of a claim that holds on every seed: whatever the draws pick,
/// hit or miss, roam or bump, the claim stands.
const ANY_SEEDS: core::ops::Range<u64> = 0..16;

/// The commands a run may take before it fails its test.
const COMMANDS: usize = 400;

/// B8, B13, B37: the hits on one torso that kill a character. Three of them
/// take the 8 points of a biped torso, and a body whose torso holds nothing
/// has lost live.
const HITS: u64 = 3;

/// B6, B27, R6: the parts of the biped plan, in plan order, each with the
/// cost of an aimed attack at it at the speed 2 of a creature: the 100 of the
/// attack and the extra of the weight of the part, halved and rounded up once.
const BIPED_AIMS: [(Part, u64); 7] = [
    (Part::Head, 150),
    (Part::Eyes, 175),
    (Part::Torso, 125),
    (Part::RightArm, 150),
    (Part::LeftArm, 150),
    (Part::RightLeg, 125),
    (Part::LeftLeg, 125),
];

/// Whether the first `HITS` strikes of `killer` all hit, each on the torso
/// of the biped it strikes. The location of a hit is drawn (B25), so a seed
/// that leaves it free leaves the time of the death free as well.
fn kills_with_torso_hits(seed: u64, killer: EntityId) -> bool {
    (0..HITS).all(|index| {
        strikes(seed, killer, index)
            && lands_on(seed, killer, index, BodyPlan::Biped) == Part::Torso
    })
}

/// The strikes of the creature of `provoked` that its target takes before it
/// steps out of reach: one at zero and one at 50.
const BLOWS: u64 = 2;

/// B12 to B17: whether the blow of `character` leaves every cost and every
/// sense of the quadruped creature it strikes unchanged. The torso of a
/// quadruped carries live and retain alone: a hit on its head or its jaws
/// would price its warns and its strikes anew, one on a leg its moves, and
/// one on its eyes, which hold 1 point, would leave it sensing by contact
/// alone (C14).
fn the_creature_is_unchanged(seed: u64, character: EntityId) -> bool {
    !strikes(seed, character, 0) || lands_on(seed, character, 0, BodyPlan::Quadruped) == Part::Torso
}

/// B12 to B17: whether the first `BLOWS` strikes of `creature` leave every
/// cost and every sense of the biped character they strike unchanged. The
/// head of a biped carries think, which prices every one of its actions, its
/// legs carry walk, which prices its moves, and its eyes hold 2 points, which
/// one hit takes whole. Its torso and its arms price nothing a scripted
/// character does here: it moves and waits, and never strikes twice.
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
    assert_eq!(world.submit(Action::attack(toward)), Ok(()));
    (world, character, creature)
}

/// The first `N` seeds that serve a script of `provoked` or `provoked_at`:
/// the blows the character and the creature trade leave the cost of every
/// action of both as it was, so each acts at the fixed times the script reads
/// (R6). The ids are the same whatever the seed and whatever the tiles
/// (`draw/seed.rs`).
#[track_caller]
fn scripted_seeds<const N: usize>() -> [u64; N] {
    let (_, character, creature) = provoked(0);
    seeds_where(|seed| {
        the_creature_is_unchanged(seed, character) && the_character_is_unchanged(seed, creature)
    })
}

/// `changes` without the state of the part a hit named and without the sign
/// of a body that starts or stops bleeding. `ANY_SEEDS` leaves the location of
/// a hit open (B25), and a single hit leaves every part of a quadruped hurt or
/// out of use (B9), so the state that follows a hit here names a part no claim
/// of this target picks. Those states are the claim of `body.rs`, the bleeding
/// and the times it stops at the claim of `bleeding.rs` (B20); the condition
/// stays, since a whole body shows one condition whatever the part (B35).
fn without_the_body_signs(changes: &[PerceivedChange]) -> Vec<PerceivedChange> {
    changes
        .iter()
        .filter(|change| {
            !matches!(
                change.kind,
                ChangeKind::PartState { .. } | ChangeKind::Bleeds(_)
            )
        })
        .copied()
        .collect()
}

/// The changes of `creature` that `character` perceives from the strike at
/// zero to the step back at 100: the change of condition of a hit, then at
/// the creature's turns at zero and 50 its change to hostile and its two
/// strikes.
fn struck_back(world: &World, character: EntityId, creature: EntityId) -> Vec<PerceivedChange> {
    let acts = acts_of(world, creature);
    let mut expected = Vec::new();
    if matches!(acts_of(world, character)[0].1, Outcome::Hit { .. }) {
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
    for seed in scripted_seeds::<16>() {
        let (mut world, character, creature) = provoked(seed);
        let script = [(100, Direction::West), (200, Direction::West)];
        play(&mut world, scripted(character, &script), |world| {
            world.clock().units() >= 600
        });

        let expected: Vec<PerceivedChange> = (200..600)
            .step_by(25)
            .map(|time| act(time, creature, Outcome::Warned(character)))
            .collect();
        let at_3_moves: Vec<PerceivedChange> =
            without_the_body_signs(&changes_of(&world, character, creature))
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
    for seed in scripted_seeds::<16>() {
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
            without_the_body_signs(&changes_of(&world, character, creature)),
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
    for seed in scripted_seeds::<16>() {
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
/// as a threat, as a provoked one does (C2, C12), and a character for each
/// of `characters`, with its parameters and its tile. Three entities stand
/// on the floor tiles next to the creature, so no move takes it off its
/// tile: each is a bump (R13). They are neutral creatures under a player
/// connection, which waits: the creature regards their species as
/// indifferent (C9). The watcher, the characters and those three wait
/// before the creature at zero (R8).
fn hemmed_in_with<const N: usize>(
    seed: u64,
    characters: [(Parameters, TilePosition); N],
) -> (World, [EntityId; N], EntityId) {
    let mut setup = Setup::new(seed, Speed::new(1));
    let characters = characters
        .map(|(parameters, tile)| setup.create_entity(parameters, tile, Controller::Player));
    let neutral = Species::NeutralCreature.parameters();
    for tile in [at(9, 6), at(10, 6), at(10, 7)] {
        setup.create_entity(neutral, tile, Controller::Player);
    }
    let wary = neutral.with_regard(Species::Character, Regard::Threat);
    let creature = setup.create_entity(wary, at(9, 7), Controller::Simulation);
    (setup.start(), characters, creature)
}

/// The world of `hemmed_in_with`, with one character on `character`.
fn hemmed_in(seed: u64, character: TilePosition) -> (World, EntityId, EntityId) {
    let parameters = Species::Character.parameters();
    let (world, [character], creature) = hemmed_in_with(seed, [(parameters, character)]);
    (world, character, creature)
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
fn a_warn_costs_25_at_speed_2_and_a_warning_creature_regains_no_point() {
    // H1, C29, H6: the hit at zero takes 3 points from one part of the
    // creature. It warns from 100 to 600: as many waits, one point per 20
    // time units of waiting, would fill that part again and turn the body
    // unhurt. A warn is no wait, so the body stays wounded.
    let seed = seed_where(|seed| {
        let (world, character, _) = provoked(seed);
        matches!(acts_of(&world, character)[0].1, Outcome::Hit { .. })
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
    for seed in scripted_seeds::<16>() {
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
            without_the_body_signs(&changes_of(&world, character, creature)),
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
    for seed in scripted_seeds::<16>() {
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

#[test]
fn the_being_hostile_by_nature_is_offered_a_warn_at_7_and_8_moves_not_at_9() {
    // C24, C30, C34: the alert distance of the being hostile by nature is
    // 6 / 8, so a warn is offered at a threat 8 moves away or less. It
    // regards the characters as a threat (C9). It stands on (19, 6) and sees
    // 20 tiles far, so the character east of it along row 6 stays in its
    // sight at 9 moves.
    for (moves, offered) in [(7, true), (8, true), (9, false)] {
        let mut setup = Setup::new(0, Speed::new(1));
        let character = Species::Character.parameters();
        let character = setup.create_entity(character, at(19 + moves, 6), Controller::Player);
        let far_sighted = Species::BeingHostileByNature
            .parameters()
            .with_sight_reach(20);
        let creature = setup.create_entity(far_sighted, at(19, 6), Controller::Simulation);
        let world = setup.start();

        let warns: Vec<Action> = world
            .offers_of(creature)
            .into_iter()
            .map(|offer| offer.action)
            .filter(|action| matches!(action, Action::Warn(_)))
            .collect();
        let expected = if offered {
            vec![Action::Warn(character)]
        } else {
            Vec::new()
        };
        assert_eq!(warns, expected, "{moves} moves");
    }
}

#[test]
fn a_kept_warn_keeps_its_target_when_another_character_steps_nearer_in_the_band() {
    // C27, C28: `target` on (12, 7) stands 3 moves from the creature, and
    // `other` on (13, 4) 4 moves away: the creature warns `target`. `other`
    // steps south-west at 100, to 3 moves, and at 200, to (11, 6), 2 moves
    // away, nearer than `target` and still in the band. The creature keeps
    // warning `target`; `other` perceives no change of disposition.
    let character = Species::Character.parameters();
    for seed in ANY_SEEDS {
        let (mut world, [target, other], creature) =
            hemmed_in_with(seed, [(character, at(12, 7)), (character, at(13, 4))]);
        let script = [(100, Direction::SouthWest), (200, Direction::SouthWest)];
        play(&mut world, scripted(other, &script), |world| {
            acts_of(world, creature)
                .last()
                .is_some_and(|&(time, _)| time >= 300)
        });

        assert_eq!(world.position(other), at(11, 6), "seed {seed}");
        let acts = acts_of(&world, creature);
        assert!(
            acts.iter()
                .all(|&(_, outcome)| outcome == Outcome::Warned(target)),
            "seed {seed}: {acts:?}"
        );
        assert_eq!(dispositions_perceived(&world, other), [], "seed {seed}");
        assert_eq!(
            dispositions_perceived(&world, target),
            [turned(0, creature, target, Disposition::Warning)],
            "seed {seed}"
        );
    }
}

#[test]
fn of_two_characters_in_its_band_it_warns_the_nearest_alone_and_every_character_perceives_its_warns()
 {
    // C5, C27, C29: `far` on (12, 6), 3 moves from the creature, is created
    // first, then `near` on (11, 7), 2 moves away. Both stand at the enter
    // value of its alert distance or less, so the nearest is its target. A
    // warn at each is offered, first at `far`, in the creation order of the
    // targets (C30). The creature warns `near` at each of its turns, 0 to
    // 75. `far` perceives each warn, perceives the creature neutral, and no
    // change of disposition.
    let character = Species::Character.parameters();
    for seed in ANY_SEEDS {
        let (mut world, [far, near], creature) =
            hemmed_in_with(seed, [(character, at(12, 6)), (character, at(11, 7))]);
        play(
            &mut world,
            |_, _| Action::Wait,
            |world| acts_of(world, creature).len() >= 4,
        );

        let offered: Vec<Action> = world
            .offers_of(creature)
            .into_iter()
            .map(|offer| offer.action)
            .filter(|action| matches!(action, Action::Warn(_)))
            .collect();
        assert_eq!(
            offered,
            [Action::Warn(far), Action::Warn(near)],
            "seed {seed}"
        );

        let warns: Vec<PerceivedChange> = (0..100)
            .step_by(25)
            .map(|time| act(time, creature, Outcome::Warned(near)))
            .collect();
        assert_eq!(changes_of(&world, far, creature), warns, "seed {seed}");
        let mut expected = vec![turned(0, creature, near, Disposition::Warning)];
        expected.extend(warns);
        assert_eq!(changes_of(&world, near, creature), expected, "seed {seed}");
        assert_eq!(dispositions_perceived(&world, far), [], "seed {seed}");
        assert_eq!(
            disposition(&world, near, creature),
            Some(Disposition::Warning),
            "seed {seed}"
        );
        assert_eq!(
            disposition(&world, far, creature),
            Some(Disposition::Neutral),
            "seed {seed}"
        );
    }
}

#[test]
fn a_creature_that_attacks_holds_the_offer_of_a_warn_at_its_target_last_among_its_offers() {
    // C30, R14: the offer reads the senses and the parameters, never the
    // intention. After its strike at zero, the provoked creature holds its
    // intention to attack the character next to it, to the west. Its offers:
    // the wait, the moves clockwise from the north, the attack, the aimed
    // attacks at the parts of the character, then the warn, which costs 25 at
    // speed 2.
    //
    // B31, B15, B14: the strike of the character wounds one part of the
    // creature, which the seed draws (B25). Every cost of this list is the
    // cost of a whole body, so the seeds are the ones whose strike misses or
    // lands on the torso.
    let striker = EntityId::new(1);
    let unhurt: [u64; 16] = seeds_where(|seed| the_creature_is_unchanged(seed, striker));
    for seed in unhurt {
        let (mut world, character, creature) = provoked(seed);
        play(
            &mut world,
            |_, _| Action::Wait,
            |world| !acts_of(world, creature).is_empty(),
        );
        assert!(
            attacks(acts_of(&world, creature)[0].1, character),
            "seed {seed}"
        );

        let offer = |action, cost| Offer {
            action,
            cost: ActionCost::new(cost),
        };
        let mut expected = vec![offer(Action::Wait, 25)];
        expected.extend(Direction::ALL.map(|direction| offer(Action::Move(direction), 50)));
        expected.push(offer(Action::attack(Direction::West), 50));
        expected.extend(BIPED_AIMS.map(|(part, cost)| {
            offer(
                Action::Attack {
                    direction: Direction::West,
                    aim: Some(part),
                },
                cost,
            )
        }));
        expected.push(offer(Action::Warn(character), 25));

        assert_eq!(world.offers_of(creature), expected, "seed {seed}");
    }
}

#[test]
fn a_warn_is_allowed_only_at_an_entity_that_the_rules_offer_it_at() {
    // C30, R14: a wary neutral creature on (9, 7) acts under a player
    // connection. It is offered a warn at the character on (12, 7), 3 moves
    // away, alone. The neutral creature next to it on (10, 7) is no threat
    // to it. The character on (8, 4), 4 moves away, at the exit value of its
    // alert distance, stands out of its sight: the wall of column 8 cuts
    // the line. The character on (14, 7), in its sight, stands 5 moves away,
    // past the exit value. No warn at the watcher on (1, 1) is offered
    // either.
    let mut setup = Setup::new(0, Speed::new(1));
    let parameters = Species::Character.parameters();
    let character = setup.create_entity(parameters, at(12, 7), Controller::Player);
    let hidden = setup.create_entity(parameters, at(8, 4), Controller::Player);
    let far = setup.create_entity(parameters, at(14, 7), Controller::Player);
    let neutral = Species::NeutralCreature.parameters();
    let neighbour = setup.create_entity(neutral, at(10, 7), Controller::Player);
    let wary = neutral.with_regard(Species::Character, Regard::Threat);
    let creature = setup.create_entity(wary, at(9, 7), Controller::Player);
    let mut world = setup.start();
    assert!(!world.in_sight(at(9, 7), at(8, 4)));
    assert!(world.in_sight(at(9, 7), at(14, 7)));
    play(
        &mut world,
        |_, _| Action::Wait,
        |world| world.awaited() == creature,
    );
    let warns: Vec<Action> = world
        .offers()
        .into_iter()
        .map(|offer| offer.action)
        .filter(|action| matches!(action, Action::Warn(_)))
        .collect();
    assert_eq!(warns, [Action::Warn(character)]);

    for target in [neighbour, hidden, far] {
        let before = world.clone();
        assert_eq!(
            world.submit(Action::Warn(target)),
            Err(Refused),
            "{target:?}"
        );
        assert_eq!(world, before, "{target:?}");
    }
    assert_eq!(world.submit(Action::Warn(character)), Ok(()));
    assert_eq!(acts_of(&world, creature), [(0, Outcome::Warned(character))]);
}

#[test]
fn a_move_into_a_warning_creature_is_a_bump() {
    // A1, A2, C5: only a move into a creature perceived as hostile is an
    // attack. The wary creature on (20, 6) acts at speed 1: it warns at zero,
    // and its next turn comes at 50. The character, at speed 5, steps west
    // from (23, 6) at zero, to 2 moves away, and at 20, next to it, then
    // moves into it at 40, while it is still warning.
    for seed in ANY_SEEDS {
        let mut setup = Setup::new(seed, Speed::new(1));
        let fast = Species::Character.parameters().with_speed(Speed::new(5));
        let character = setup.create_entity(fast, at(23, 6), Controller::Player);
        let wary = Species::NeutralCreature
            .parameters()
            .with_regard(Species::Character, Regard::Threat)
            .with_speed(Speed::new(1));
        let creature = setup.create_entity(wary, at(20, 6), Controller::Simulation);
        let mut world = setup.start();
        let script = [
            (0, Direction::West),
            (20, Direction::West),
            (40, Direction::West),
        ];
        play(&mut world, scripted(character, &script), |world| {
            acts_of(world, character).len() >= 3
        });

        assert_eq!(
            acts_of(&world, character)[2],
            (40, Outcome::Bumped(creature)),
            "seed {seed}"
        );
        assert_eq!(
            changes_of(&world, character, creature),
            [
                turned(0, creature, character, Disposition::Warning),
                act(0, creature, Outcome::Warned(character)),
            ],
            "seed {seed}"
        );
    }
}

#[test]
fn a_warned_creature_remembers_no_harm_so_it_is_offered_no_warn_back() {
    // C10, C29: a warn has no other effect. The creature on (20, 6) regards
    // the neutral creatures as a threat, and warns the neutral creature on
    // (23, 6) at zero. That one acts under a player connection and waits.
    // It still regards its own species as indifferent: no warn at the
    // warner, 3 moves away, is offered to it.
    for seed in ANY_SEEDS {
        let mut setup = Setup::new(seed, Speed::new(1));
        let neutral = Species::NeutralCreature.parameters();
        let warned = setup.create_entity(neutral, at(23, 6), Controller::Player);
        let wary = neutral.with_regard(Species::NeutralCreature, Regard::Threat);
        let warner = setup.create_entity(wary, at(20, 6), Controller::Simulation);
        let mut world = setup.start();
        play(
            &mut world,
            |_, _| Action::Wait,
            |world| !acts_of(world, warner).is_empty(),
        );

        assert_eq!(
            acts_of(&world, warner),
            [(0, Outcome::Warned(warned))],
            "seed {seed}"
        );
        assert!(!offers_a_warn(&world.offers_of(warned)), "seed {seed}");
    }
}

#[test]
fn a_creature_whose_warned_target_dies_within_its_senses_chooses_again_at_its_next_turn() {
    // C31, C32: the victim on (12, 7) stands 3 moves from the creature of
    // `hemmed_in_with`, which warns it. The killer on (13, 7), at speed 2, 4
    // moves away, strikes it from zero, on seeds where its first `HITS`
    // attacks all hit one torso: the victim dies at 100, in the sight of the
    // creature. The killer then steps west, 3 moves away. The creature warns
    // it at its first turn after the step, not once its belief of the victim
    // is older than its patience.
    let character = Species::Character.parameters();
    let characters = [
        (character, at(12, 7)),
        (character.with_speed(Speed::new(2)), at(13, 7)),
    ];
    let (_, [_, killer], _) = hemmed_in_with(0, characters);
    let seeds: [u64; 4] = seeds_where(|seed| kills_with_torso_hits(seed, killer));
    for seed in seeds {
        let (mut world, [victim, killer], creature) = hemmed_in_with(seed, characters);
        let stepped = |world: &World| {
            acts_of(world, killer)
                .into_iter()
                .find(|&(_, outcome)| matches!(outcome, Outcome::Stepped(_)))
                .map(|(time, _)| time)
        };
        play(
            &mut world,
            |world, awaited| match awaited {
                awaited if awaited != killer => Action::Wait,
                _ if world.is_embodied(victim) => Action::attack(Direction::West),
                _ if world.position(killer) == at(13, 7) => Action::Move(Direction::West),
                _ => Action::Wait,
            },
            |world| {
                stepped(world).is_some_and(|step| {
                    acts_of(world, creature)
                        .iter()
                        .any(|&(time, _)| time >= step)
                })
            },
        );

        let died: Vec<u64> = world
            .perceived_changes()
            .iter()
            .filter(|change| change.kind == ChangeKind::Death)
            .map(|change| change.time.units())
            .collect();
        assert_eq!(died, [100], "seed {seed}");
        let step = stepped(&world).expect("a step");
        let acts = acts_of(&world, creature);
        let &(back, outcome) = acts
            .iter()
            .find(|&&(time, _)| time >= step)
            .expect("an act after the step");
        assert_eq!(outcome, Outcome::Warned(killer), "seed {seed}: {acts:?}");
        assert_eq!(
            dispositions_perceived(&world, killer),
            [turned(back, creature, killer, Disposition::Warning)],
            "seed {seed}"
        );
    }
}
