//! Acceptance of spec 0005, slice S7: a pursuit with no attack for the
//! give-up time of the creature is fruitless; the creature then ignores its
//! target until it no longer senses it within the exit value of its alert
//! distance, or the target strikes it. An entity senses the entity that
//! struck or bumped it since its last turn (C14, C31 to C34, C39), with
//! amendment 15 of its entry "S7 — 2026-12-04".
//!
//! The fixed map, with x to the east and y to the south
//! (`crates/ash-sim/tests/fixed_map.rs`). The hall spans x 9 to 28 and y 1
//! to 7; its rows 5 to 7 hold no wall, so there the moves between two tiles
//! are the larger difference of their coordinates. The corridor at y 18 is
//! one tile wide, from x 9 to x 28. At x 28 the column runs north from it,
//! and the walls of row 17 hide the column from the corridor.
//!
//! The character every world starts with watches from the start tile
//! (1, 1), out of the senses of every creature here, and waits.

use ash_core::draw::Purpose;
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, PerceivedChange, PerceivedHealth};
use ash_sim::regard::Regard;
use ash_sim::species::{Parameters, Species};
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
#[path = "perception/perceived.rs"]
mod perceived;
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
use perceived::perceived;
use perceived_disposition::disposition;
use seed::seed_where;
use strike::strikes;
use tile::at;

/// The seeds of a claim that holds on every seed: whatever the draws pick,
/// hit or miss, step or roam, the claim stands.
const ANY_SEEDS: core::ops::Range<u64> = 0..16;

/// The commands a run may take before it fails its test. The blockers of
/// `blocked` take commands of their own at each turn of the creature.
const COMMANDS: usize = 1_000;

/// The turns of the creature that the character follows it for, after the
/// give-up.
const FOLLOWED: usize = 20;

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

/// `character` takes `action`; every other character waits.
fn only(character: EntityId, action: Action) -> impl FnMut(&World, EntityId) -> Action {
    move |_, awaited| {
        if awaited == character {
            action
        } else {
            Action::Wait
        }
    }
}

/// Every character waits until `creature` has acted `turns` times.
fn wait_for_turns(world: &mut World, creature: EntityId, turns: usize) {
    play(
        world,
        |_, _| Action::Wait,
        |world| outcomes_of(world, creature).len() >= turns,
    );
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

/// The changes of disposition of a give-up at 900 of a pursuit that began
/// at 0.
fn gave_up_at_900(creature: EntityId, character: EntityId) -> [PerceivedChange; 2] {
    [
        turned(0, creature, character, Disposition::Hostile),
        turned(900, creature, character, Disposition::Neutral),
    ]
}

/// The moves between two tiles of rows 5 to 7 of the hall, or of the
/// corridor at y 18, which hold no wall between them.
fn moves_in_the_open(from: TilePosition, to: TilePosition) -> u32 {
    from.x.abs_diff(to.x).max(from.y.abs_diff(to.y))
}

/// One turn of a creature: its time, and where the character and the
/// creature stood when it chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Turn {
    time: u64,
    character: TilePosition,
    creature: TilePosition,
}

/// Every turn of `creature`, in order, read from the outcomes the
/// characters perceived and from the tiles where `character` and
/// `creature` started.
fn turns_of(
    world: &World,
    (character, mut character_tile): (EntityId, TilePosition),
    (creature, mut creature_tile): (EntityId, TilePosition),
) -> Vec<Turn> {
    let mut turns = Vec::new();
    for change in world.perceived_changes() {
        let ChangeKind::Act(outcome) = change.kind else {
            continue;
        };
        if change.entity == creature {
            turns.push(Turn {
                time: change.time.units(),
                character: character_tile,
                creature: creature_tile,
            });
        }
        if let Outcome::Stepped(direction) = outcome {
            if change.entity == character {
                character_tile = character_tile.step(direction);
            } else if change.entity == creature {
                creature_tile = creature_tile.step(direction);
            }
        }
    }
    turns
}

/// The watcher, a character with `speed` on `character`, and a creature
/// with `parameters` on `creature`, created in that order: all are due at
/// zero, in that order (R8).
fn one_character(
    seed: u64,
    (character, speed): (TilePosition, Speed),
    parameters: Parameters,
    creature: TilePosition,
) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let of_character = Species::Character.parameters().with_speed(speed);
    let character = world.create_entity(of_character, character, Controller::Player);
    let creature = world.create_entity(parameters, creature, Controller::Simulation);
    (world.start(), character, creature)
}

/// Where the character and the being hostile by nature start the flight
/// along row 6. The character steps east first, so it stands 6 moves away
/// when the creature first chooses. The flight ends at the east wall of the
/// hall, far from the door at (15, 8): from the flight that ended at x 24,
/// a roam into that door after the give-up hid the character that walked
/// back to the creature, and that ends the ignoring (C33). On every seed of
/// `ANY_SEEDS`, `kept_in_sight` holds after this flight.
const FLIGHT: (TilePosition, TilePosition) = (
    TilePosition { x: 18, y: 6, z: 0 },
    TilePosition { x: 13, y: 6, z: 0 },
);

/// The world of the flight along row 6, before any command.
fn flight(seed: u64) -> (World, EntityId, EntityId) {
    let (character, creature) = FLIGHT;
    one_character(
        seed,
        (character, Speed::new(1)),
        Species::BeingHostileByNature.parameters(),
        creature,
    )
}

/// The character flees east along row 6 at speed 1, 6 moves ahead of the
/// being hostile by nature, until the turn of the creature at 900. Each
/// moves once per 100, the character first, so the creature chooses with
/// the character 6 moves away and never strikes.
fn fled(seed: u64) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = flight(seed);
    play(
        &mut world,
        only(character, Action::Move(Direction::East)),
        |world| outcomes_of(world, creature).len() >= 10,
    );
    (world, character, creature)
}

/// The direction of the offered move of the awaited character that runs
/// into `creature`: it stands on a tile adjacent to it (R11, #37).
fn next_to(world: &World, creature: EntityId) -> Option<Direction> {
    let from = world.position(world.awaited());
    let to = world.position(creature);
    world.offers().iter().find_map(|offer| match offer.action {
        Action::Move(direction) if from.step(direction) == to => Some(direction),
        _ => None,
    })
}

/// `character` keeps next to `creature`: it waits on a tile adjacent to
/// it, else it takes the offered step that ends nearest to it, never onto
/// it. Every other character waits.
fn beside(character: EntityId, creature: EntityId) -> impl FnMut(&World, EntityId) -> Action {
    move |world, awaited| {
        if awaited != character || next_to(world, creature).is_some() {
            return Action::Wait;
        }
        let (from, to) = (world.position(character), world.position(creature));
        world
            .offers()
            .iter()
            .filter_map(|offer| match offer.action {
                Action::Move(direction) if from.step(direction) != to => {
                    Some((offer.action, moves_in_the_open(from.step(direction), to)))
                }
                _ => None,
            })
            .min_by_key(|&(_, moves)| moves)
            .map_or(Action::Wait, |(action, _)| action)
    }
}

/// `character` steps next to `creature`, until it awaits a command there.
fn step_next_to(world: &mut World, character: EntityId, creature: EntityId) -> Direction {
    play(world, beside(character, creature), |world| {
        world.awaited() == character && next_to(world, creature).is_some()
    });
    next_to(world, creature).expect("the character stands next to the creature")
}

/// The time of each act of `entity`, in order.
fn act_times(world: &World, entity: EntityId) -> Vec<u64> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity && matches!(change.kind, ChangeKind::Act(_)))
        .map(|change| change.time.units())
        .collect()
}

/// The set-up of a claim on an ignoring creature: at each of `turns` the
/// character stood in the sight of the creature, 8 tiles away or fewer, so
/// no end of the ignoring applies (C33). A roam can carry the creature out
/// of sight of the character, and then the ignoring ends by the rule: that
/// fails the set-up, not the claim.
fn kept_in_sight(world: &World, turns: &[Turn], seed: u64) {
    for turn in turns {
        assert!(
            world.in_sight(turn.creature, turn.character)
                && moves_in_the_open(turn.character, turn.creature) <= 8,
            "seed {seed}: the set-up fails at {turn:?}"
        );
    }
}

/// The turns of `creature` in the world of `fled`, after its 10 turns of
/// the flight.
fn turns_after_the_flight(world: &World, character: EntityId, creature: EntityId) -> Vec<Turn> {
    let (character_start, creature_start) = FLIGHT;
    turns_of(
        world,
        (character, character_start),
        (creature, creature_start),
    )
    .split_off(10)
}

#[test]
fn the_being_hostile_by_nature_turns_neutral_at_its_turn_at_900_and_stays_neutral_next_to_the_character()
 {
    // C33, amendment 9: the intention began at 0 and the creature made no
    // attack, so its pursuit is fruitless at its first turn after 800.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = fled(seed);
        let gave_up = gave_up_at_900(creature, character);
        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up,
            "seed {seed}"
        );
        let acted = outcomes_of(&world, creature).len();

        play(&mut world, beside(character, creature), |world| {
            outcomes_of(world, creature).len() >= acted + FOLLOWED
        });

        // The character stood next to the creature at one of its turns at
        // least, was never struck, and perceived no other disposition.
        let turns = turns_after_the_flight(&world, character, creature);
        kept_in_sight(&world, &turns, seed);
        assert!(
            turns
                .iter()
                .any(|turn| moves_in_the_open(turn.character, turn.creature) == 1),
            "seed {seed}: {turns:?}"
        );
        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up,
            "seed {seed}"
        );
        let outcomes = outcomes_of(&world, creature);
        assert!(
            !outcomes[acted..]
                .iter()
                .any(|&outcome| attacks(outcome, character)),
            "seed {seed}: {outcomes:?}"
        );
    }
}

/// The character of `flight`: ids do not depend on the seed.
fn flier() -> EntityId {
    flight(0).1
}

/// The character steps east along row 6 at 0, 100, 200, 300 and 400, from
/// x 18 to x 23, then waits, until the turn of the being hostile by nature
/// at 900. The creature gains one move at each of its turns from 500 and
/// steps next to the character at its turn at 800. With `strike`, the
/// character attacks it at its own turn at 850.
fn cornered(seed: u64, strike: bool) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = flight(seed);
    play(
        &mut world,
        |world, awaited| {
            if awaited != character {
                Action::Wait
            } else if outcomes_of(world, character).len() < 5 {
                Action::Move(Direction::East)
            } else if strike && world.clock().units() == 850 {
                Action::attack(next_to(world, creature).expect("the creature stands next to it"))
            } else {
                Action::Wait
            }
        },
        |world| outcomes_of(world, creature).len() >= 10,
    );
    (world, character, creature)
}

#[test]
fn a_target_the_creature_could_strike_at_its_turn_at_900_does_not_save_the_fruitless_pursuit() {
    // Amendment 10: the give-up comes before the attack. The creature makes
    // no attack before 900, so its pursuit is fruitless then, next to the
    // character.
    let (character_start, creature_start) = FLIGHT;
    for seed in ANY_SEEDS {
        let (world, character, creature) = cornered(seed, false);

        let turns = turns_of(
            &world,
            (character, character_start),
            (creature, creature_start),
        );
        let gaps: Vec<u32> = turns
            .iter()
            .map(|turn| moves_in_the_open(turn.character, turn.creature))
            .collect();
        assert!(
            gaps[..9].iter().all(|&gap| gap > 1),
            "seed {seed}: {gaps:?}"
        );
        assert_eq!((turns[9].time, gaps[9]), (900, 1), "seed {seed}: {turns:?}");
        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up_at_900(creature, character),
            "seed {seed}"
        );
        let outcomes = outcomes_of(&world, creature);
        assert!(
            !outcomes.iter().any(|&outcome| attacks(outcome, character)),
            "seed {seed}: {outcomes:?}"
        );
    }
}

#[test]
fn a_strike_on_the_creature_before_its_give_up_leaves_it_hostile_and_it_attacks() {
    // C33: a strike since its last turn ends the ignoring, so the creature
    // ignores nothing at its fruitless turn at 900. It chooses again at that
    // turn (C32): the same target, so no change of disposition.
    // B25: the hit of the character lands on the torso of the quadruped, so
    // the outcome it perceives names one part.
    let hit = seed_where(|seed| {
        strikes(seed, flier(), 0) && lands_on(seed, flier(), 0, BodyPlan::Quadruped) == Part::Torso
    });
    let miss = seed_where(|seed| !strikes(seed, flier(), 0));
    for (seed, struck) in [(hit, true), (miss, false)] {
        let (world, character, creature) = cornered(seed, true);

        let expected = if struck {
            Outcome::Hit {
                target: creature,
                part: Part::Torso,
            }
        } else {
            Outcome::Missed(creature)
        };
        assert_eq!(
            outcomes_of(&world, character).last(),
            Some(&expected),
            "seed {seed}"
        );
        assert_eq!(
            act_times(&world, character).last(),
            Some(&850),
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, character),
            [turned(0, creature, character, Disposition::Hostile)],
            "seed {seed}"
        );
        assert_eq!(
            act_times(&world, creature).get(9),
            Some(&900),
            "seed {seed}"
        );
        let outcomes = outcomes_of(&world, creature);
        assert!(attacks(outcomes[9], character), "seed {seed}: {outcomes:?}");
    }
}

/// The character at (15, 6) and the being hostile by nature at (9, 6),
/// before any command.
fn struck_setup(seed: u64) -> (World, EntityId, EntityId) {
    one_character(
        seed,
        (at(15, 6), Speed::new(1)),
        Species::BeingHostileByNature.parameters(),
        at(9, 6),
    )
}

/// The character waits until the creature strikes it, then flees east
/// along row 6 until the turn of the creature at 1350. The creature forms
/// its intention at 0, 6 moves away, steps next to the character in 5
/// turns, from 0 to 400, and strikes at its 6th turn, at 500. On the seeds
/// of this target that strike names the torso, so it costs 250 (B27, B43)
/// and the creature acts again at 750, then every 100. From then the
/// character moves first at each time, so the creature chooses with the
/// character 2 moves away and never strikes again.
fn struck_then_fled(seed: u64) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = struck_setup(seed);
    play(
        &mut world,
        |_, _| Action::Wait,
        |world| {
            outcomes_of(world, creature)
                .iter()
                .any(|&outcome| attacks(outcome, character))
        },
    );
    play(
        &mut world,
        only(character, Action::Move(Direction::East)),
        |world| outcomes_of(world, creature).len() >= 15,
    );
    (world, character, creature)
}

/// The being hostile by nature of `struck_setup`: ids do not depend on the
/// seed.
fn striker() -> EntityId {
    struck_setup(0).2
}

/// B43, B44: whether the first strike of the creature of `struck_setup`
/// names the torso of the character it pursues, a biped.
fn aims_at_the_torso(seed: u64) -> bool {
    aims_at(seed, striker(), 0) == Part::Torso
}

/// A6, B43: whether the first strike of the creature of `struck_setup` hits
/// the torso of the character it pursues.
fn hits_the_torso_of_the_character(seed: u64) -> bool {
    strikes(seed, striker(), 0) && aims_at_the_torso(seed)
}

#[test]
fn a_strike_by_the_creature_hit_or_miss_starts_the_count_again() {
    // C33, amendment 8: the count runs from the later of the start of the
    // intention, at 0, and the last attack, at 500. The pursuit is
    // fruitless at the first turn after 1300, not after 800.
    // B43: the strike of the creature names the torso of the character, hit
    // or miss, so its turns fall at the same times on both seeds, and the
    // outcome of the hit names one part.
    let hit = seed_where(hits_the_torso_of_the_character);
    let miss = seed_where(|seed| !strikes(seed, striker(), 0) && aims_at_the_torso(seed));
    for (seed, struck) in [(hit, true), (miss, false)] {
        let (world, character, creature) = struck_then_fled(seed);

        let expected = if struck {
            Outcome::Hit {
                target: character,
                part: Part::Torso,
            }
        } else {
            Outcome::Missed(character)
        };
        assert_eq!(
            outcomes_of(&world, creature).get(5),
            Some(&expected),
            "seed {seed}"
        );
        assert_eq!(
            act_times(&world, creature).get(5),
            Some(&500),
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, character),
            [
                turned(0, creature, character, Disposition::Hostile),
                turned(1350, creature, character, Disposition::Neutral),
            ],
            "seed {seed}"
        );
    }
}

#[test]
fn after_the_give_up_the_wounded_characters_offers_hold_an_attack_on_the_creature_perceived_neutral()
 {
    // H10, issue #76: a creature that gave up stops no rest, even next to
    // the wounded character.
    let seed = seed_where(hits_the_torso_of_the_character);
    let (mut world, character, creature) = struck_then_fled(seed);
    assert_eq!(
        dispositions_perceived(&world, character).last(),
        Some(&turned(1350, creature, character, Disposition::Neutral))
    );

    let toward = step_next_to(&mut world, character, creature);

    assert!(
        world
            .offers()
            .iter()
            .any(|offer| offer.action == Action::attack(toward)),
        "{:?}",
        world.offers()
    );
    assert_eq!(
        disposition(&world, character, creature),
        Some(Disposition::Neutral)
    );
    // B8, B33: the strike took 3 of the 8 points of its torso, and the
    // character alone reads that number (R18).
    let PerceivedHealth::Own(own) = perceived(&world, character, character).health else {
        panic!("{character:?} reads no numbers of its own")
    };
    let torso = own.body.part(Part::Torso).expect("a biped has a torso");
    assert_eq!((torso.current, torso.max), (5, 8));
}

/// The world where the being hostile by nature on `creature`, in the
/// corridor at y 18, stands between two blockers, and a character with
/// `speed` stands on `character`, east of them. The blockers are neutral
/// creatures under a player's controller, and wait: the creature regards
/// them as indifferent (C9). Each step of its pursuit runs into the east
/// blocker, a bump, so it makes no attack, and its roam keeps it on its
/// tile.
fn blocked(
    (character, speed): (TilePosition, Speed),
    parameters: Parameters,
    creature: TilePosition,
) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(0, Speed::new(1));
    let of_character = Species::Character.parameters().with_speed(speed);
    let character = world.create_entity(of_character, character, Controller::Player);
    for side in [Direction::West, Direction::East] {
        world.create_entity(
            Species::NeutralCreature.parameters(),
            creature.step(side),
            Controller::Player,
        );
    }
    let creature = world.create_entity(parameters, creature, Controller::Simulation);
    (world.start(), character, creature)
}

/// `character` walks to `tile` along a row, then along a column, and
/// waits on it, until `done`. Every other character waits.
fn walk_to(
    world: &mut World,
    character: EntityId,
    tile: TilePosition,
    done: impl FnMut(&World) -> bool,
) {
    let act = |world: &World, awaited: EntityId| {
        let from = world.position(awaited);
        if awaited != character || from == tile {
            Action::Wait
        } else if from.x < tile.x {
            Action::Move(Direction::East)
        } else if from.x > tile.x {
            Action::Move(Direction::West)
        } else if from.y < tile.y {
            Action::Move(Direction::South)
        } else {
            Action::Move(Direction::North)
        }
    };
    play(world, act, done);
}

/// The count of the turns of `creature`, after its first `from` turns, at
/// which `character` stood on `tile`. Both started on `starts`.
fn turns_on(
    world: &World,
    (character, creature): (EntityId, EntityId),
    starts: (TilePosition, TilePosition),
    tile: TilePosition,
    from: usize,
) -> usize {
    turns_of(world, (character, starts.0), (creature, starts.1))[from..]
        .iter()
        .filter(|turn| turn.character == tile)
        .count()
}

#[test]
fn after_one_turn_out_of_its_sight_the_creature_turns_hostile_again_when_it_senses_the_character() {
    // C33: the character at (28, 18) stands 6 moves from the creature at
    // (22, 18). After the give-up, at speed 2, it steps north into the
    // column, out of the sight of the creature for one turn of it, then
    // back.
    let starts = (at(28, 18), at(22, 18));
    let (mut world, character, creature) = blocked(
        (starts.0, Speed::new(2)),
        Species::BeingHostileByNature.parameters(),
        starts.1,
    );
    let ids = (character, creature);
    wait_for_turns(&mut world, creature, 10);
    assert_eq!(
        dispositions_perceived(&world, character),
        gave_up_at_900(creature, character)
    );

    // 7 moves away: the wall of row 17 hides it, not the distance.
    let hidden = at(28, 17);
    assert!(!world.in_sight(starts.1, hidden));
    let acted = outcomes_of(&world, creature).len();
    walk_to(&mut world, character, hidden, |world| {
        turns_on(world, ids, starts, hidden, acted) >= 1
    });
    walk_to(&mut world, character, starts.0, |world| {
        dispositions_perceived(world, character).len() > 2
    });

    let turns = turns_of(&world, (character, starts.0), (creature, starts.1));
    assert_eq!(turns_on(&world, ids, starts, hidden, 0), 1, "{turns:?}");
    assert!(turns.iter().all(|turn| turn.creature == starts.1));
    let back = turns[acted..]
        .iter()
        .find(|turn| turn.character == starts.0)
        .expect("the character came back in sight");
    assert_eq!(
        dispositions_perceived(&world, character)[2..],
        [turned(back.time, creature, character, Disposition::Hostile)]
    );
}

#[test]
fn with_a_sight_reach_of_20_a_character_8_moves_away_is_still_ignored_and_9_moves_away_no_more() {
    // C33, amendment 12: in the corridor with a sight reach of 20, only
    // the exit value 8 of the alert distance ends the ignoring. The
    // character at (18, 18) stands 6 moves from the creature at (12, 18).
    let starts = (at(18, 18), at(12, 18));
    let (mut world, character, creature) = blocked(
        (starts.0, Speed::new(1)),
        Species::BeingHostileByNature
            .parameters()
            .with_sight_reach(20),
        starts.1,
    );
    let ids = (character, creature);
    wait_for_turns(&mut world, creature, 10);
    let gave_up = gave_up_at_900(creature, character);
    assert_eq!(dispositions_perceived(&world, character), gave_up);
    let (six, eight, nine) = (at(18, 18), at(20, 18), at(21, 18));
    for (tile, moves) in [(six, 6), (eight, 8), (nine, 9)] {
        assert_eq!(moves_in_the_open(starts.1, tile), moves);
        assert!(world.in_sight(starts.1, tile));
    }

    // 8 moves away for one turn of the creature, then 6 moves away for
    // two: still ignored.
    let acted = outcomes_of(&world, creature).len();
    walk_to(&mut world, character, eight, |world| {
        turns_on(world, ids, starts, eight, acted) >= 1
    });
    let acted = outcomes_of(&world, creature).len();
    walk_to(&mut world, character, six, |world| {
        turns_on(world, ids, starts, six, acted) >= 2
    });
    assert_eq!(dispositions_perceived(&world, character), gave_up);

    // 9 moves away for one turn: ignored no more. Within 6 moves again, it
    // turns hostile.
    let acted = outcomes_of(&world, creature).len();
    walk_to(&mut world, character, nine, |world| {
        turns_on(world, ids, starts, nine, acted) >= 1
    });
    let acted = outcomes_of(&world, creature).len();
    walk_to(&mut world, character, six, |world| {
        dispositions_perceived(world, character).len() > 2
    });

    let turns = turns_of(&world, (character, starts.0), (creature, starts.1));
    assert!(turns.iter().all(|turn| turn.creature == starts.1));
    let near = turns[acted..]
        .iter()
        .find(|turn| moves_in_the_open(turn.character, turn.creature) <= 6)
        .expect("the character came within 6 moves");
    assert_eq!(
        dispositions_perceived(&world, character)[2..],
        [turned(near.time, creature, character, Disposition::Hostile)]
    );
}

#[test]
fn a_bump_leaves_the_ignoring_creature_neutral_and_a_strike_ends_the_ignoring() {
    // C33: a bump is no strike. A strike ends the ignoring at the next
    // turn of the creature: it turns hostile and strikes back.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = fled(seed);
        let gave_up = gave_up_at_900(creature, character);
        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up,
            "seed {seed}"
        );

        let toward = step_next_to(&mut world, character, creature);
        let acted = outcomes_of(&world, creature).len();
        assert_eq!(world.submit(Action::Move(toward)), Ok(()), "seed {seed}");
        wait_for_turns(&mut world, creature, acted + 1);
        kept_in_sight(
            &world,
            &turns_after_the_flight(&world, character, creature),
            seed,
        );
        assert_eq!(
            outcomes_of(&world, character).last(),
            Some(&Outcome::Bumped(creature)),
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up,
            "seed {seed}"
        );

        let toward = step_next_to(&mut world, character, creature);
        let acted = outcomes_of(&world, creature).len();
        assert_eq!(world.submit(Action::attack(toward)), Ok(()), "seed {seed}");
        wait_for_turns(&mut world, creature, acted + 1);
        kept_in_sight(
            &world,
            &turns_after_the_flight(&world, character, creature),
            seed,
        );
        let time = act_times(&world, creature)[acted];
        assert_eq!(
            dispositions_perceived(&world, character)[2..],
            [turned(time, creature, character, Disposition::Hostile)],
            "seed {seed}"
        );
        assert!(
            attacks(outcomes_of(&world, creature)[acted], character),
            "seed {seed}"
        );
    }
}

#[test]
fn an_ignoring_creature_holds_the_offer_of_a_warn_at_the_entity_it_ignores() {
    // C30, amendment 13: no offer reads the ignored entities.
    for seed in ANY_SEEDS {
        let (world, character, creature) = fled(seed);
        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up_at_900(creature, character),
            "seed {seed}"
        );

        assert!(
            world
                .offers_of(creature)
                .iter()
                .any(|offer| offer.action == Action::Warn(character)),
            "seed {seed}: {:?}",
            world.offers_of(creature)
        );
    }
}

/// The watcher, a character at speed 2 on (14, 6), and a creature with
/// `parameters` and a sight reach of 0 on (12, 6), 2 moves away: it senses
/// the character only by contact.
fn out_of_sight(seed: u64, parameters: Parameters) -> (World, EntityId, EntityId) {
    one_character(
        seed,
        (at(14, 6), Speed::new(2)),
        parameters.with_sight_reach(0),
        at(12, 6),
    )
}

/// At 0 every character waits, and the creature, which senses nothing,
/// roams. On a seed where its roam steps east, next to the character, the
/// character takes `touch` at 25 and steps east, 2 moves away, before the
/// next turn of the creature, at 100.
fn touched_and_left(
    seed: u64,
    parameters: Parameters,
    touch: Action,
) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = out_of_sight(seed, parameters);
    wait_for_turns(&mut world, creature, 1);
    assert_eq!(world.awaited(), character);
    assert_eq!(world.submit(touch), Ok(()), "{touch:?}");
    play(
        &mut world,
        only(character, Action::Move(Direction::East)),
        |world| world.position(character) == at(15, 6),
    );
    wait_for_turns(&mut world, creature, 2);
    (world, character, creature)
}

/// Whether the first roam of the creature of `out_of_sight` steps east,
/// next to the character.
fn roams_next_to_it(seed: u64, parameters: Parameters) -> bool {
    let (mut world, _, creature) = out_of_sight(seed, parameters);
    wait_for_turns(&mut world, creature, 1);
    outcomes_of(&world, creature) == [Outcome::Stepped(Direction::East)]
}

#[test]
fn a_being_hostile_by_nature_with_a_sight_reach_of_0_senses_by_the_bump_a_character_that_steps_away()
 {
    // C14, amendments 3 and 6: at 100 the character stands 2 moves away,
    // out of the sight of the creature. The bump gives the tile it bumped
    // from.
    let parameters = Species::BeingHostileByNature.parameters();
    let seed = seed_where(|seed| roams_next_to_it(seed, parameters));
    let left = (at(14, 6), at(12, 6));

    let (world, character, creature) =
        touched_and_left(seed, parameters, Action::Move(Direction::West));

    assert_eq!(
        outcomes_of(&world, character).get(1),
        Some(&Outcome::Bumped(creature))
    );
    let turn = turns_of(&world, (character, left.0), (creature, left.1))[1];
    assert_eq!(moves_in_the_open(turn.character, turn.creature), 2);
    assert_eq!(
        dispositions_perceived(&world, character),
        [turned(100, creature, character, Disposition::Hostile)]
    );

    // Without the bump, the creature senses nothing at 100.
    let (world, character, _) = touched_and_left(seed, parameters, Action::Wait);
    assert_eq!(dispositions_perceived(&world, character), []);
}

#[test]
fn a_neutral_creature_with_a_sight_reach_of_0_senses_by_the_strike_a_character_that_steps_away() {
    // C14, amendments 3 and 6: the strike leaves a memory of a harm (C11)
    // and a contact. At 100 the character stands 2 moves away, out of the
    // sight of the creature; the strike gives the tile it struck from.
    let parameters = Species::NeutralCreature
        .parameters()
        .with_speed(Speed::new(1));
    let seed = seed_where(|seed| roams_next_to_it(seed, parameters));
    let left = (at(14, 6), at(12, 6));

    let (world, character, creature) =
        touched_and_left(seed, parameters, Action::attack(Direction::West));

    assert!(
        outcomes_of(&world, character)
            .get(1)
            .is_some_and(|&outcome| attacks(outcome, creature))
    );
    let turn = turns_of(&world, (character, left.0), (creature, left.1))[1];
    assert_eq!(moves_in_the_open(turn.character, turn.creature), 2);
    assert_eq!(
        dispositions_perceived(&world, character),
        [turned(100, creature, character, Disposition::Hostile)]
    );
}

#[test]
fn a_creature_that_warns_past_its_give_up_time_keeps_warning() {
    // C31: only a pursuit is fruitless. The neutral creature regards the
    // characters as a threat and has a give-up time of 100, deviations the
    // test authors (C2). The character waits 3 moves away, in its band: at
    // speed 2 it warns at each 25, from 0 to past 400.
    let parameters = Species::NeutralCreature
        .parameters()
        .with_regard(Species::Character, Regard::Threat)
        .with_give_up_time(100);
    for seed in ANY_SEEDS {
        let (mut world, character, creature) =
            one_character(seed, (at(17, 6), Speed::new(1)), parameters, at(20, 6));

        play(
            &mut world,
            |_, _| Action::Wait,
            |world| world.clock().units() > 400,
        );

        let outcomes = outcomes_of(&world, creature);
        assert!(outcomes.len() > 16, "seed {seed}: {outcomes:?}");
        assert!(
            outcomes
                .iter()
                .all(|&outcome| outcome == Outcome::Warned(character)),
            "seed {seed}: {outcomes:?}"
        );
        assert_eq!(
            dispositions_perceived(&world, character),
            [turned(0, creature, character, Disposition::Warning)],
            "seed {seed}"
        );
    }
}

/// A being hostile by nature with a give-up time of 50, less than one of
/// its turns at speed 1, a deviation the test authors (C2): a pursuit that
/// began at its turn at 0 with no attack is fruitless at its turn at 100.
fn impatient() -> Parameters {
    Species::BeingHostileByNature
        .parameters()
        .with_give_up_time(50)
}

/// The changes of disposition of a give-up at 100 of a pursuit that began
/// at 0.
fn gave_up_at_100(creature: EntityId, character: EntityId) -> [PerceivedChange; 2] {
    [
        turned(0, creature, character, Disposition::Hostile),
        turned(100, creature, character, Disposition::Neutral),
    ]
}

#[test]
fn a_target_out_of_the_senses_at_the_turn_of_the_give_up_is_given_up_but_not_ignored() {
    // C33, amendment 10: the check of a fruitless pursuit comes before the
    // senses. In the corridor at y 18, the character on (28, 18) waits at
    // 0, 6 moves from the creature on (22, 18), which targets it and steps
    // east. At 50 the character steps north to (28, 17), out of the sight
    // of the creature, before its turn at 100. Its belief, 100 old, is
    // within its patience of 600: only the give-up ends the intention at
    // 100. The creature does not sense its target then, an end of the
    // ignoring, so it ignores nothing (C32, C33). At 150 the character steps
    // back to (28, 18), 6 moves or fewer from the creature, whatever its
    // roam: at its next turn the creature turns hostile again.
    let step = |world: &mut World, character, direction| {
        play(
            world,
            |_, _| Action::Wait,
            |world| world.awaited() == character,
        );
        assert_eq!(world.submit(Action::Move(direction)), Ok(()));
    };
    for seed in ANY_SEEDS {
        let (mut world, character, creature) =
            one_character(seed, (at(28, 18), Speed::new(1)), impatient(), at(22, 18));
        wait_for_turns(&mut world, creature, 1);
        step(&mut world, character, Direction::North);
        assert!(!world.in_sight(world.position(creature), at(28, 17)));
        wait_for_turns(&mut world, creature, 2);
        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up_at_100(creature, character),
            "seed {seed}"
        );

        step(&mut world, character, Direction::South);
        wait_for_turns(&mut world, creature, 3);

        let [hostile, neutral] = gave_up_at_100(creature, character);
        let next = act_times(&world, creature)[2];
        assert_eq!(
            dispositions_perceived(&world, character),
            [
                hostile,
                neutral,
                turned(next, creature, character, Disposition::Hostile)
            ],
            "seed {seed}"
        );
    }
}

#[test]
fn at_the_turn_of_its_give_up_the_creature_targets_another_threat_at_once() {
    // C32, amendment 9: the creature chooses again at the turn of the
    // give-up, without the entity it ignores. The character on (15, 6),
    // 2 moves from the creature on (13, 6), is the nearest at 0; the other
    // character, on (13, 3), stands 3 moves away. At 100 the creature gives
    // up the first and targets the other, 4 moves away or fewer.
    for seed in ANY_SEEDS {
        let mut world = Setup::new(seed, Speed::new(1));
        let of_character = Species::Character.parameters();
        let character = world.create_entity(of_character, at(15, 6), Controller::Player);
        let other = world.create_entity(of_character, at(13, 3), Controller::Player);
        let creature = world.create_entity(impatient(), at(13, 6), Controller::Simulation);
        let mut world = world.start();

        wait_for_turns(&mut world, creature, 2);

        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up_at_100(creature, character),
            "seed {seed}"
        );
        assert_eq!(
            dispositions_perceived(&world, other),
            [turned(100, creature, other, Disposition::Hostile)],
            "seed {seed}"
        );
    }
}

#[test]
fn at_the_turn_of_its_give_up_the_creature_draws_nothing_for_the_pursuit() {
    // Amendment 10: the check of a fruitless pursuit comes before any draw.
    // The character waits on (19, 6), 6 moves from the creature on (13, 6).
    // At 0 the creature targets it and draws one of three steps east. At
    // 100 the character stands 5 moves away, where a pursuit would draw a
    // step again; the give-up draws none.
    for seed in ANY_SEEDS {
        let (mut world, character, creature) =
            one_character(seed, (at(19, 6), Speed::new(1)), impatient(), at(13, 6));
        wait_for_turns(&mut world, creature, 1);
        assert_eq!(world.draw_count(creature, Purpose::Step), 1, "seed {seed}");

        wait_for_turns(&mut world, creature, 2);

        assert_eq!(
            dispositions_perceived(&world, character),
            gave_up_at_100(creature, character),
            "seed {seed}"
        );
        assert_eq!(world.draw_count(creature, Purpose::Step), 1, "seed {seed}");
    }
}

#[test]
fn the_run_replays_identically() {
    for seed in ANY_SEEDS {
        let (mut world, character, creature) = fled(seed);
        play(&mut world, beside(character, creature), |world| {
            outcomes_of(world, creature).len() >= 10 + FOLLOWED
        });
        let (mut replay, ..) = flight(seed);
        for &action in world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "seed {seed}: {action:?}");
        }
        assert_eq!(replay, world, "seed {seed}");
    }
}
