//! Acceptance of spec 0002, slice S3: the creature dies.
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

use ash_core::draw::{self, Purpose};
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_core::time::Time;
use ash_sim::action::Action;
use ash_sim::body::PartState;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Disposition, Outcome, PerceivedChange};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "chase/chase.rs"]
mod chase;
#[path = "perception/deaths.rs"]
mod deaths;
#[path = "draw/location.rs"]
mod location;
#[path = "draw/seed.rs"]
mod seed;
#[path = "perception/standing.rs"]
mod standing;
#[path = "draw/strike.rs"]
mod strike;
#[path = "chase/strike_or_chase.rs"]
mod strike_or_chase;
#[path = "world/tile.rs"]
mod tile;
#[path = "world/world_with_creatures.rs"]
mod world_with_creatures;

use deaths::deaths;
use location::lands_on;
use seed::{seed_where, seeds_where};
use standing::standing;
use strike::strikes;
use strike_or_chase::strike_or_chase;
use tile::at;
use world_with_creatures::{setup_with_creatures, world_with_creatures};

/// Character turns after which a hunt that has not killed its target fails.
const HUNT_TURNS: usize = 2_000;

/// The entities the awaited character perceives, in the order of the
/// snapshot.
fn embodied(world: &World) -> Vec<EntityId> {
    world
        .snapshot(world.awaited())
        .entities
        .iter()
        .map(|perceived| perceived.entity)
        .collect()
}

/// True when `change` names `entity`, as the one that acts, is acted on,
/// dies, or changes condition. The patterns name every field, so a new one
/// fails to compile here.
fn names(change: PerceivedChange, entity: EntityId) -> bool {
    let PerceivedChange {
        time: _,
        entity: named,
        kind,
    } = change;
    named == entity
        || match kind {
            ChangeKind::Act(Outcome::Stepped(_) | Outcome::Waited)
            | ChangeKind::Death
            | ChangeKind::Condition(_)
            | ChangeKind::Disposition { .. }
            | ChangeKind::Arrival(_)
            | ChangeKind::PartState { .. }
            | ChangeKind::Bleeds(_)
            | ChangeKind::Strikes(_)
            | ChangeKind::BloodMark(_)
            | ChangeKind::Health(_) => false,
            ChangeKind::Act(
                Outcome::Bumped(target)
                | Outcome::Hit { target, .. }
                | Outcome::Missed(target)
                | Outcome::Warned(target),
            ) => target == entity,
        }
}

/// B35, B38: the change of condition the first hit on `entity` makes at
/// time zero: its body is no longer whole, so it comes from unhurt to
/// wounded.
fn wounded(entity: EntityId) -> PerceivedChange {
    PerceivedChange {
        time: Time::ZERO,
        entity,
        kind: ChangeKind::Condition(Condition::Wounded),
    }
}

/// B20, B34: the sign the first hit on `entity` shows at time zero: the
/// wound it opened bleeds.
fn bleeds(entity: EntityId) -> PerceivedChange {
    PerceivedChange {
        time: Time::ZERO,
        entity,
        kind: ChangeKind::Bleeds(true),
    }
}

/// The character strikes `target` until it leaves the world.
fn hunt(world: &mut World, target: EntityId) {
    for _ in 0..HUNT_TURNS {
        let Some(position) = standing(world, target) else {
            return;
        };
        let action = strike_or_chase(world, position);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    panic!("{target:?} is still in the world after {HUNT_TURNS} turns");
}

/// Whether `character` kills each of `prey`, in order, while it lives: the
/// hunts of `hunt`, with no failure. A predicate on the run.
fn outlives_its_hunts(mut world: World, character: EntityId, prey: &[EntityId]) -> bool {
    for &target in prey {
        for _ in 0..HUNT_TURNS {
            if !world.is_embodied(character) {
                return false;
            }
            let Some(position) = standing(&world, target) else {
                break;
            };
            let action = strike_or_chase(&world, position);
            assert_eq!(world.submit(action), Ok(()), "{action:?}");
        }
        if world.is_embodied(target) {
            return false;
        }
    }
    world.is_embodied(character)
}

/// The first `N` seeds where the character of `world_with_creatures` kills
/// `prey` while it lives, each in its own world.
fn seeds_of_hunts<const N: usize>(prey: &[usize]) -> [u64; N] {
    seeds_where(|seed| {
        prey.iter().all(|&prey| {
            let (world, character, creatures) = world_with_creatures(seed);
            outlives_its_hunts(world, character, &[creatures[prey]])
        })
    })
}

/// The first `N` seeds where the first strike of `first` and of `second`
/// both hit the same carrier of live of a quadruped, so the second takes it
/// out of use and the creature dies (B13). Its head holds 4 points and its
/// torso 6, so two hits empty either.
fn seeds_of_two_hits<const N: usize>(first: EntityId, second: EntityId) -> [u64; N] {
    seeds_where(|seed| {
        let part = lands_on(seed, first, 0, BodyPlan::Quadruped);
        strikes(seed, first, 0)
            && strikes(seed, second, 0)
            && matches!(part, Part::Head | Part::Torso)
            && lands_on(seed, second, 0, BodyPlan::Quadruped) == part
    })
}

/// The first `N` seeds of `ambush` whose two strikes hit: the creature dies
/// at time zero. Ids do not depend on the seed.
fn ambush_seeds<const N: usize>() -> [u64; N] {
    let (_, cast) = ambush(0, Action::Wait, true);
    seeds_of_two_hits(cast.first, cast.second)
}

/// Every count of draws of `entity` is zero (ADR 0006, clause 3).
fn never_drew(world: &World, entity: EntityId) -> bool {
    Purpose::ALL
        .into_iter()
        .all(|purpose| world.draw_count(entity, purpose) == 0)
}

/// Two characters stand west and east of a hostile creature; a third
/// character, when asked, stands further east. All are due at time zero in
/// creation order (R8): the two characters, the creature, then the third.
struct Ambush {
    first: EntityId,
    second: EntityId,
    creature: EntityId,
    third: Option<EntityId>,
}

/// The two characters strike the creature before its first turn: the first
/// by an attack (A3), the second by `lethal`. On a seed of two hits, it dies
/// at time zero.
fn ambush(seed: u64, lethal: Action, with_third: bool) -> (World, Ambush) {
    let (mut world, cast) = ambush_cast(seed, with_third);
    strike_twice(&mut world, &cast, lethal);
    (world, cast)
}

/// The world of `ambush`, before any turn.
fn ambush_cast(seed: u64, with_third: bool) -> (World, Ambush) {
    let mut world = Setup::new(seed, Speed::new(1));
    let cast = Ambush {
        first: world.awaited(),
        second: world.create_entity(
            Species::Character.parameters(),
            at(3, 1),
            Controller::Player,
        ),
        creature: world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(2, 1),
            Controller::Simulation,
        ),
        third: with_third.then(|| {
            world.create_entity(
                Species::Character.parameters(),
                at(4, 1),
                Controller::Player,
            )
        }),
    };
    (world.start(), cast)
}

/// The first character of `cast` strikes the creature east of it, then the
/// second takes `lethal`.
fn strike_twice(world: &mut World, cast: &Ambush, lethal: Action) {
    assert_eq!(world.awaited(), cast.first);
    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
    assert_eq!(world.awaited(), cast.second);
    assert_eq!(world.submit(lethal), Ok(()));
}

/// The speed at which an attack costs 10 time units: the target waits in
/// steps far below its healing time of 200, so it regains no point between
/// the blows (R6, B38).
const STRIKER_SPEED: u64 = 10;

/// The first `N` seeds whose `hits` first hits of the first character of
/// `strike_a_character` all land on the torso of the second (B25). Ids do
/// not depend on the seed.
fn seeds_of_hits_on_a_torso<const N: usize>(hits: u64) -> [u64; N] {
    let attacker = strike_a_character(0, 0).0.awaited();
    seeds_where(|seed| {
        (0..hits).all(|index| lands_on(seed, attacker, index, BodyPlan::Biped) == Part::Torso)
    })
}

/// The first character strikes the second, which stands east of it and
/// waits, until `hits` strikes have hit.
fn strike_a_character(seed: u64, hits: usize) -> (World, EntityId) {
    let mut world = Setup::new(seed, Speed::new(STRIKER_SPEED));
    let attacker = world.awaited();
    let target = world.create_entity(
        Species::Character
            .parameters()
            .with_speed(Speed::new(STRIKER_SPEED)),
        at(2, 1),
        Controller::Player,
    );
    let mut world = world.start();
    let landed = |world: &World| {
        world
            .perceived_changes()
            .iter()
            .filter(|change| {
                change.entity == attacker
                    && matches!(
                        change.kind,
                        ChangeKind::Act(Outcome::Hit { target: struck, .. }) if struck == target
                    )
            })
            .count()
    };
    let mut turns = 0;
    while landed(&world) < hits {
        assert!(
            turns < HUNT_TURNS,
            "fewer than {hits} hits on {target:?} in {HUNT_TURNS} turns"
        );
        turns += 1;
        let action = if world.awaited() == attacker {
            Action::attack(Direction::East)
        } else {
            Action::Wait
        };
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    (world, target)
}

#[test]
fn a_creature_dies_when_live_or_its_blood_is_nothing_and_its_death_is_perceived() {
    let mut misses_per_hunt = Vec::new();
    let (mut killed_by_a_hit, mut bled_out) = (0, 0);
    for seed in seeds_of_hunts::<24>(&[0, 1]) {
        // The hostile creature, then the neutral one: an attack strikes
        // either (A3), and both follow the quadruped plan (B6).
        for prey in 0..2 {
            let (mut world, character, creatures) = world_with_creatures(seed);
            let target = creatures[prey];
            let survivor = creatures[1 - prey];

            hunt(&mut world, target);

            let changes = world.perceived_changes();
            let strike = |wanted: &dyn Fn(Outcome) -> bool| {
                changes
                    .iter()
                    .enumerate()
                    .filter(|(_, change)| {
                        change.entity == character
                            && matches!(change.kind, ChangeKind::Act(outcome) if wanted(outcome))
                    })
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>()
            };
            // B5, B13: no single hit kills a whole body, and the creature
            // dies only once a carrier of live is out of use, so more than
            // one hit lands. A miss removes nothing.
            let hits = strike(
                &|outcome| matches!(outcome, Outcome::Hit { target: struck, .. } if struck == target),
            );
            assert!(hits.len() > 1, "seed {seed}, prey {prey}: {changes:?}");
            misses_per_hunt.push(strike(&|outcome| outcome == Outcome::Missed(target)).len());

            // D1, B13, B22, B36: the only death of the run is the target's.
            // A hit that empties a carrier of live kills at once, so the
            // death is the change right after it, at its time; blood that
            // the wounds drained kills between two turns, later than the
            // last hit.
            let lethal = *hits.last().expect("a lethal hit");
            let time = changes[lethal].time;
            let deaths: Vec<(usize, PerceivedChange)> = changes
                .iter()
                .copied()
                .enumerate()
                .filter(|(_, change)| change.kind == ChangeKind::Death)
                .collect();
            let [(index, death)] = deaths[..] else {
                panic!("seed {seed}, prey {prey}: {deaths:?}")
            };
            assert_eq!(
                (death.entity, death.kind),
                (target, ChangeKind::Death),
                "seed {seed}, prey {prey}"
            );
            // The time tells the two apart, never the place in the list: a
            // creature can bleed out with no change of another entity
            // perceived between its last hit and its death.
            if death.time == time {
                assert_eq!(index, lethal + 1, "seed {seed}, prey {prey}");
                killed_by_a_hit += 1;
            } else {
                assert!(death.time > time, "seed {seed}, prey {prey}");
                assert!(index > lethal, "seed {seed}, prey {prey}");
                bled_out += 1;
            }
            // The earlier hits left the creature in the world: the lethal
            // one comes last.
            assert!(hits[0] < lethal);

            // A8: it left the world. The others are perceived as before.
            assert_eq!(
                embodied(&world),
                [character, survivor],
                "seed {seed}, prey {prey}"
            );
        }
    }
    // The hunts differ: a creature dies with no miss, and after misses.
    assert!(misses_per_hunt.contains(&0), "{misses_per_hunt:?}");
    assert!(
        misses_per_hunt.iter().any(|&misses| misses > 1),
        "{misses_per_hunt:?}"
    );
    // Both deaths happen among these hunts, so both branches above ran.
    assert!(killed_by_a_hit > 0);
    assert!(bled_out > 0);
}

#[test]
fn each_kill_in_one_world_removes_the_creature_it_names_and_is_perceived() {
    let cast = |seed| {
        let (mut setup, character, [hostile, neutral]) = setup_with_creatures(seed);
        let third = setup.create_entity(
            Species::NeutralCreature.parameters(),
            at(7, 1),
            Controller::Simulation,
        );
        (setup.start(), character, [hostile, neutral, third])
    };
    // A seed where the character kills the three creatures before one of
    // them kills it (A13).
    let seed = seed_where(|seed| {
        let (world, character, prey) = cast(seed);
        outlives_its_hunts(world, character, &prey)
    });
    let (mut world, character, [hostile, neutral, third]) = cast(seed);
    // In creation order: after the first death, the id of a creature is
    // no longer its rank among the entities.
    let prey = [hostile, neutral, third];
    for (killed, &target) in prey.iter().enumerate() {
        hunt(&mut world, target);

        // A11: one death for each kill, in order.
        assert_eq!(deaths(&world), prey[..=killed], "kill {killed}");
        // A8: the snapshot holds the character, then the survivors.
        let mut living = vec![character];
        living.extend(&prey[killed + 1..]);
        assert_eq!(embodied(&world), living, "kill {killed}");
    }
}

#[test]
fn the_world_runs_on_past_the_scheduler_entry_of_the_dead_creature() {
    for seed in seeds_of_hunts::<8>(&[0]) {
        let (mut world, character, [hostile, neutral]) = world_with_creatures(seed);
        hunt(&mut world, hostile);
        let seen = world.perceived_changes().len();
        let died_at = world.clock();

        // The creature, at speed 1, acted for 300 at most, an aim at a head
        // (R6, B27): its entry is due before the character has waited twelve
        // times, for 25 each, or 38 with a hurt head (R6, B17).
        let mut paid = 0;
        for _ in 0..80 {
            paid += world
                .offers_of(character)
                .iter()
                .find(|offer| offer.action == Action::Wait)
                .map(|offer| offer.cost.units())
                .expect("a wait is always offered");
            assert_eq!(world.submit(Action::Wait), Ok(()));
            // The world never awaits the dead creature.
            assert_eq!(world.awaited(), character, "seed {seed}");
        }

        // R7: the clock ran at the character's cost alone.
        assert_eq!(world.clock().units() - died_at.units(), paid, "seed {seed}");
        let after = &world.perceived_changes()[seen..];
        // The dead creature acts nothing and is never named again.
        assert!(
            after.iter().all(|&change| !names(change, hostile)),
            "seed {seed}: {after:?}"
        );
        // R6: the other creature keeps its turns: it moves for 50 and
        // waits for 25, from one of its acts to the next.
        let turns: Vec<(Time, Outcome)> = after
            .iter()
            .filter(|change| change.entity == neutral)
            .filter_map(|change| match change.kind {
                ChangeKind::Act(outcome) => Some((change.time, outcome)),
                ChangeKind::Death
                | ChangeKind::Condition(_)
                | ChangeKind::Disposition { .. }
                | ChangeKind::Arrival(_)
                | ChangeKind::PartState { .. }
                | ChangeKind::Bleeds(_)
                | ChangeKind::Strikes(_)
                | ChangeKind::BloodMark(_)
                | ChangeKind::Health(_) => None,
            })
            .collect();
        assert!(turns.len() > 30, "seed {seed}: {} turns", turns.len());
        for pair in turns.windows(2) {
            let cost = if pair[0].1 == Outcome::Waited { 25 } else { 50 };
            assert_eq!(
                pair[1].0.units() - pair[0].0.units(),
                cost,
                "seed {seed}: after {:?}",
                pair[0]
            );
        }
    }
}

#[test]
fn at_a_tie_the_entry_of_the_dead_creature_acts_nothing_and_draws_nothing() {
    let mut first_and_second_strikes = Vec::new();
    for seed in ambush_seeds::<64>() {
        let (mut world, cast) = ambush(seed, Action::attack(Direction::West), true);
        let third = cast.third.expect("the ambush has a third character");

        // B13, B36: both strikes hit one carrier of live at time zero. The
        // first leaves it hurt and the body short of whole, the second takes
        // it out of use.
        let part = lands_on(seed, cast.first, 0, BodyPlan::Quadruped);
        let hit_by = |entity| PerceivedChange {
            time: Time::ZERO,
            entity,
            kind: ChangeKind::Act(Outcome::Hit {
                target: cast.creature,
                part,
            }),
        };
        let killed = [
            hit_by(cast.first),
            PerceivedChange {
                time: Time::ZERO,
                entity: cast.creature,
                kind: ChangeKind::PartState {
                    part,
                    state: PartState::Hurt,
                },
            },
            bleeds(cast.creature),
            wounded(cast.creature),
            hit_by(cast.second),
            PerceivedChange {
                time: Time::ZERO,
                entity: cast.creature,
                kind: ChangeKind::Death,
            },
        ];
        assert_eq!(world.perceived_changes(), killed, "seed {seed}");

        // R8: the entry of the creature is due at zero, before the entry of
        // the third character. The world passes it: nothing acts, and the
        // clock stays.
        assert_eq!(
            (world.awaited(), world.clock()),
            (third, Time::ZERO),
            "seed {seed}"
        );

        // Nothing drew either: the creature consumed no index, and the
        // strike of the third character, on the second, takes its first
        // index. A hit gives the second character its own numbers (B33) and
        // leaves it wounded (B35); which part it lands on is the business of
        // `body.rs`.
        assert!(never_drew(&world, cast.creature), "seed {seed}");
        assert_eq!(world.submit(Action::attack(Direction::West)), Ok(()));
        let (first_strike, second_strike) = (strikes(seed, third, 0), strikes(seed, third, 1));
        // B23: an event of a body comes before the turns of its time, so the
        // time holds out the loss of blood of a later one, which the window
        // after the strike would otherwise carry.
        let strike: Vec<PerceivedChange> = world.perceived_changes()[killed.len()..]
            .iter()
            .filter(|change| change.time == Time::ZERO)
            .copied()
            .collect();
        if first_strike {
            assert!(
                matches!(
                    strike[0].kind,
                    ChangeKind::Act(Outcome::Hit { target, .. }) if target == cast.second
                ) && (strike[0].time, strike[0].entity) == (Time::ZERO, third),
                "seed {seed}: {strike:?}"
            );
            assert!(
                matches!(strike[1].kind, ChangeKind::Health(_)) && strike[1].entity == cast.second,
                "seed {seed}: {strike:?}"
            );
            // B20, B34, B35: the wound it opened bleeds, and the body it
            // left short of whole is wounded. The state of the part comes
            // before them when the hit left it hurt, which part being the
            // business of `body.rs`.
            assert_eq!(
                strike[strike.len() - 2..],
                [bleeds(cast.second), wounded(cast.second)],
                "seed {seed}"
            );
        } else {
            assert_eq!(
                strike,
                [PerceivedChange {
                    time: Time::ZERO,
                    entity: third,
                    kind: ChangeKind::Act(Outcome::Missed(cast.second)),
                }],
                "seed {seed}"
            );
        }
        first_and_second_strikes.push((first_strike, second_strike));
    }
    // The seeds tell the first index of the third character from its
    // second, both ways.
    for hits in [true, false] {
        assert!(
            first_and_second_strikes.contains(&(hits, !hits)),
            "{first_and_second_strikes:?}"
        );
    }
}

#[test]
fn at_a_tie_with_a_living_creature_the_entry_of_the_dead_creature_draws_nothing() {
    let mut first_and_second_strikes = Vec::new();
    // Due at time zero in creation order (R8): two characters, the creature
    // they kill, a second creature, then a third character.
    let cast = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let first = world.awaited();
        let second = world.create_entity(
            Species::Character.parameters(),
            at(3, 1),
            Controller::Player,
        );
        let dead = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(2, 1),
            Controller::Simulation,
        );
        let living = world.create_entity(
            Species::NeutralCreature.parameters(),
            at(7, 4),
            Controller::Simulation,
        );
        let third = world.create_entity(
            Species::Character.parameters(),
            at(4, 1),
            Controller::Player,
        );
        (world.start(), [first, second, dead, living, third])
    };
    let (_, [first, second, ..]) = cast(0);
    for seed in seeds_of_two_hits::<64>(first, second) {
        let (mut world, [_, second, dead, living, third]) = cast(seed);
        assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
        assert_eq!(world.submit(Action::attack(Direction::West)), Ok(()));
        assert_eq!(deaths(&world), [dead], "seed {seed}");

        // The world passed the entry of the dead creature, then the living
        // creature took its turn: the roam drew once. Six changes come
        // before its act: the two hits, the state of the part, the bleeding
        // and the change of condition after the first (B20, B34 to B36), and
        // the death.
        assert_eq!(
            (world.awaited(), world.clock()),
            (third, Time::ZERO),
            "seed {seed}"
        );
        let changes = world.perceived_changes();
        assert!(
            matches!(
                changes[6..],
                [PerceivedChange { entity, kind: ChangeKind::Act(_), .. }] if entity == living
            ),
            "seed {seed}: {changes:?}"
        );

        assert_eq!(world.draw_count(living, Purpose::Roam), 1, "seed {seed}");

        // The entry drew nothing: the dead creature consumed no index, and
        // the strike of the third character, on the second, takes its first
        // index.
        assert!(never_drew(&world, dead), "seed {seed}");
        assert_eq!(world.submit(Action::attack(Direction::West)), Ok(()));
        let (first_strike, second_strike) = (strikes(seed, third, 0), strikes(seed, third, 1));
        let acted = world.perceived_changes()[7];
        assert_eq!(
            (acted.time, acted.entity),
            (Time::ZERO, third),
            "seed {seed}"
        );
        if first_strike {
            assert!(
                matches!(
                    acted.kind,
                    ChangeKind::Act(Outcome::Hit { target, .. }) if target == second
                ),
                "seed {seed}: {acted:?}"
            );
        } else {
            assert_eq!(
                acted.kind,
                ChangeKind::Act(Outcome::Missed(second)),
                "seed {seed}"
            );
        }
        first_and_second_strikes.push((first_strike, second_strike));
    }
    // The seeds tell the first index of the third character from its
    // second, both ways.
    for hits in [true, false] {
        assert!(
            first_and_second_strikes.contains(&(hits, !hits)),
            "{first_and_second_strikes:?}"
        );
    }
}

#[test]
fn a_lethal_hit_made_by_a_move_kills_like_an_explicit_attack() {
    // The creature takes its first turn before the strikes. Both characters
    // stand one move from it: its draw for the target designates the
    // second, created after the first (C27), so the second perceives it
    // hostile (C5). Both strikes of the characters hit.
    let (_, cast) = ambush_cast(0, false);
    let seed = seed_where(|seed| {
        // B13: both hits land on one carrier of live, so the second kills.
        let part = lands_on(seed, cast.first, 0, BodyPlan::Quadruped);
        draw::draw(seed, Purpose::Target, cast.creature, 0) % 2 == 1
            && strikes(seed, cast.first, 0)
            && strikes(seed, cast.second, 0)
            && matches!(part, Part::Head | Part::Torso)
            && lands_on(seed, cast.second, 0, BodyPlan::Quadruped) == part
    });
    let after_the_first_turn = |lethal| {
        let (mut world, cast) = ambush_cast(seed, false);
        for _ in 0..2 {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        assert_eq!(
            world
                .snapshot(cast.second)
                .entities
                .iter()
                .find(|perceived| perceived.entity == cast.creature)
                .and_then(|perceived| perceived.disposition),
            Some(Disposition::Hostile)
        );
        strike_twice(&mut world, &cast, lethal);
        world
    };
    let by_attack = after_the_first_turn(Action::attack(Direction::West));
    // A1: the second character moves into the hostile creature instead.
    let by_move = after_the_first_turn(Action::Move(Direction::West));

    // A8, A11: the same hit, then the same death, at the same time.
    assert_eq!(deaths(&by_move), [cast.creature]);
    assert_eq!(by_move.perceived_changes(), by_attack.perceived_changes());
    assert_eq!(embodied(&by_move), [cast.first, cast.second]);
}

#[test]
fn the_tile_of_the_dead_creature_is_free() {
    let [seed] = ambush_seeds();
    let (mut world, cast) = ambush(seed, Action::attack(Direction::West), false);
    assert_eq!(embodied(&world), [cast.first, cast.second]);

    // A3: no entity stands east of the first character, so no attack is
    // offered there. Its move east is a step (R4), not a bump.
    assert_eq!(world.awaited(), cast.first);
    let offered: Vec<Action> = world
        .offers()
        .into_iter()
        .map(|offer| offer.action)
        .collect();
    assert!(
        !offered.contains(&Action::attack(Direction::East)),
        "{offered:?}"
    );
    let seen = world.perceived_changes().len();
    assert_eq!(world.submit(Action::Move(Direction::East)), Ok(()));

    assert_eq!(
        world.perceived_changes()[seen],
        PerceivedChange {
            time: Time::new(100),
            entity: cast.first,
            kind: ChangeKind::Act(Outcome::Stepped(Direction::East)),
        }
    );
    assert_eq!(world.position(cast.first), at(2, 1));
}

#[test]
fn an_entity_created_after_a_death_gets_an_id_never_issued_before() {
    let [seed] = ambush_seeds();
    // F2: the entity created after the death is the stranger of the first
    // character (D6), which the second kills after the creature. A count of
    // the entities at its arrival would give the id of the second
    // character, then, with the third, the id of the dead creature.
    for with_third in [false, true] {
        let (mut world, cast) = ambush(seed, Action::attack(Direction::West), with_third);
        let living: Vec<EntityId> = [cast.first, cast.second]
            .into_iter()
            .chain(cast.third)
            .collect();
        assert_eq!(embodied(&world), living);

        // The second character steps onto the tile of the dead creature,
        // then strikes the first until it dies; the others wait.
        let mut turns = 0;
        while world.stranger_of(cast.first).is_none() {
            assert!(
                turns < HUNT_TURNS,
                "third {with_third}: no stranger after {HUNT_TURNS} turns"
            );
            turns += 1;
            let action = match world.awaited() {
                second if second == cast.second && world.is_embodied(cast.first) => {
                    if world.position(second) == at(2, 1) {
                        Action::attack(Direction::West)
                    } else {
                        Action::Move(Direction::West)
                    }
                }
                _ => Action::Wait,
            };
            assert_eq!(world.submit(action), Ok(()), "{action:?}");
        }
        let stranger = world.stranger_of(cast.first).expect("the stranger arrived");

        let mut issued = living.clone();
        issued.extend([cast.creature, stranger]);
        for (index, id) in issued.iter().enumerate() {
            assert!(
                !issued[..index].contains(id),
                "third {with_third}: {id:?} is issued twice in {issued:?}"
            );
        }
        let mut perceived: Vec<EntityId> = [cast.second].into_iter().chain(cast.third).collect();
        perceived.push(stranger);
        assert_eq!(embodied(&world), perceived);

        // The stranger takes its turns: the world runs past the entry of
        // the dead creature, to it.
        while world.awaited() != stranger {
            assert!(
                turns < HUNT_TURNS,
                "third {with_third}: {stranger:?} never awaited"
            );
            turns += 1;
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
        assert!(
            world.perceived_changes().iter().any(|change| {
                change.entity == stranger && matches!(change.kind, ChangeKind::Act(_))
            }),
            "third {with_third}: {stranger:?} never acts"
        );
        // The dead creature is named by the two hits, the state of the part,
        // the bleeding and the change of condition after the first (B20,
        // B34 to B36), and the death, then never again.
        assert!(
            world.perceived_changes()[..6]
                .iter()
                .all(|&change| names(change, cast.creature))
        );
        assert!(
            world.perceived_changes()[6..]
                .iter()
                .all(|&change| !names(change, cast.creature))
        );
    }
}

#[test]
fn a_character_survives_two_hits_on_its_torso() {
    // B6, B8: the torso of a biped holds 8 points, less 3 at each hit, so
    // two hits leave it at 2 and in use.
    for seed in seeds_of_hits_on_a_torso::<4>(2) {
        let (world, target) = strike_a_character(seed, 2);
        assert_eq!(standing(&world, target), Some(at(2, 1)), "seed {seed}");
        assert_eq!(deaths(&world), [], "seed {seed}");
    }
}

#[test]
fn the_third_hit_on_the_torso_of_a_character_kills_it_and_a_stranger_follows_it() {
    // B6, B8, B13: three hits take a torso of 8 points out of use, and the
    // torso carries live. Spec 0003, S3: a character dies under the rule of
    // a creature (D1), and a stranger follows it (D6) at the end of the
    // ellipsis, which the attacker waits through (D7).
    for seed in seeds_of_hits_on_a_torso::<4>(3) {
        let (mut world, target) = strike_a_character(seed, 3);
        assert_eq!(deaths(&world), [target], "seed {seed}");
        assert_eq!(standing(&world, target), None, "seed {seed}");
        let died = world
            .perceived_changes()
            .iter()
            .find(|change| change.kind == ChangeKind::Death)
            .map(|change| change.time.units())
            .expect("the death");
        while world.stranger_of(target).is_none() {
            assert!(world.clock().units() < died + 10_000, "seed {seed}");
            assert_eq!(world.submit(Action::Wait), Ok(()), "seed {seed}");
        }
        assert_eq!(world.clock().units(), died + 10_000, "seed {seed}");
        let stranger = world.stranger_of(target);
        assert!(
            stranger.is_some_and(|stranger| stranger != target),
            "seed {seed}: {stranger:?}"
        );
    }
}

#[test]
fn the_run_replays_identically() {
    let run = |seed| {
        let (mut world, _, [hostile, _]) = world_with_creatures(seed);
        hunt(&mut world, hostile);
        for _ in 0..10 {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        world
    };
    // A seed where the character outlives its hunt: one death.
    let [seed] = seeds_of_hunts(&[0]);
    let first = run(seed);
    let deaths = first
        .perceived_changes()
        .iter()
        .filter(|change| change.kind == ChangeKind::Death)
        .count();
    assert_eq!(deaths, 1);

    let (mut replay, ..) = world_with_creatures(seed);
    for &action in first.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay.perceived_changes(), first.perceived_changes());
    assert_eq!(replay, first);
}
