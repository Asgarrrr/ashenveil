//! Acceptance of spec 0005, slice S1: keyed draws (ADR 0006).

use ash_core::draw::Purpose;
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::Direction;
use ash_sim::action::{Action, Refused};
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/is_attack.rs"]
mod is_attack;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use is_attack::is_attack;
use seed::seed_where;
use strike::strikes;
use tile::at;

/// Any seed: the claim of a refusal holds whatever the draws.
const SEED: u64 = 0;

/// The time units of the long run.
const RUN_UNITS: u64 = 5_000;

/// A character at (1, 1) at speed 2 and a being hostile by nature east of
/// it at speed 1 (C34): a strike costs 50 for the character and 100 for the
/// creature (R6, A5). The creature has one character to strike, so it draws
/// only for the purpose attack.
fn fight(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(2));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(2, 1),
        Controller::Simulation,
    );
    (world.start(), character, creature)
}

/// The entities of `crowd` created before the last one.
struct Earlier {
    first: EntityId,
    second: EntityId,
    hostile: EntityId,
    neutral: EntityId,
}

/// Two characters at (1, 1) and (3, 1), a hostile creature between them and
/// a neutral creature at (7, 4). The characters and the neutral creature act
/// at speed 2: a strike and a move cost 50, a wait 25. The hostile creature
/// is a being hostile by nature at speed 1: a strike and a move cost 100, a
/// wait 50 (R6, A5, C34). The hostile creature draws for the purposes
/// target and attack, the neutral one for the purpose roam. With `last`, a
/// second neutral creature, created last, stands at (1, 4).
fn crowd(seed: u64, last: bool) -> (World, Earlier, Option<EntityId>) {
    let mut world = Setup::new(seed, Speed::new(2));
    let first = world.awaited();
    let second = world.create_entity(
        Species::Character.parameters().with_speed(Speed::new(2)),
        at(3, 1),
        Controller::Player,
    );
    let hostile = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(2, 1),
        Controller::Simulation,
    );
    let neutral = world.create_entity(
        Species::NeutralCreature.parameters(),
        at(7, 4),
        Controller::Simulation,
    );
    let last = last.then(|| {
        world.create_entity(
            Species::NeutralCreature.parameters(),
            at(1, 4),
            Controller::Simulation,
        )
    });
    let earlier = Earlier {
        first,
        second,
        hostile,
        neutral,
    };
    (world.start(), earlier, last)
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

/// C42, ADR 0006: the creature created last draws for the purpose roam
/// between the turns of the others. Up to 100, the first character waits at
/// zero, then strikes the hostile creature, and the second waits. At zero
/// neither struck it, so it draws its target among the two (C27). It strikes
/// one of them on each of its turns: two hits at most, so no one dies. The
/// neutral creatures move twice at most, so neither comes near another
/// entity, and nothing else changes an offer an earlier entity chooses
/// among. Each earlier entity acts on the same draws in both worlds, and
/// consumes as many of each purpose.
#[test]
fn a_creature_created_last_changes_no_draw_of_the_earlier_entities() {
    for seed in 0..32 {
        let (mut alone, earlier, _) = crowd(seed, false);
        let (mut joined, .., last) = crowd(seed, true);
        let last = last.expect("the last creature");
        for world in [&mut alone, &mut joined] {
            while world.clock().units() < 100 {
                let action = if world.awaited() == earlier.first && world.clock().units() > 0 {
                    Action::attack(Direction::East)
                } else {
                    Action::Wait
                };
                assert_eq!(world.submit(action), Ok(()), "seed {seed}");
            }
        }

        let Earlier {
            first,
            second,
            hostile,
            neutral,
        } = earlier;
        for entity in [first, second, hostile, neutral] {
            let acts = acts_before(&alone, entity, 100);
            assert!(!acts.is_empty(), "seed {seed}, {entity:?}");
            assert_eq!(
                acts_before(&joined, entity, 100),
                acts,
                "seed {seed}, {entity:?}"
            );
            for purpose in Purpose::ALL {
                assert_eq!(
                    joined.draw_count(entity, purpose),
                    alone.draw_count(entity, purpose),
                    "seed {seed}, {entity:?}, {purpose:?}"
                );
            }
        }
        // Each purpose was drawn before 100, and the last creature drew
        // between the others.
        for (entity, purpose) in [
            (first, Purpose::Attack),
            (hostile, Purpose::Attack),
            (hostile, Purpose::Target),
            (neutral, Purpose::Roam),
            (last, Purpose::Roam),
        ] {
            assert!(
                joined.draw_count(entity, purpose) > 0,
                "seed {seed}: {entity:?} never drew for {purpose:?}"
            );
        }
        assert!(
            !acts_before(&joined, last, 100).is_empty(),
            "seed {seed}: the last creature never acted"
        );
    }
}

/// ADR 0006, clause 6: a refusal consumes no index.
#[test]
fn a_refused_move_or_attack_leaves_every_count_as_it_was() {
    let (mut world, character, creature) = fight(SEED);
    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
    assert_eq!(world.draw_count(character, Purpose::Attack), 1);
    assert_eq!(world.draw_count(creature, Purpose::Attack), 1);
    let before = world.clone();

    // North of (1, 1) is a wall: no move there, and no entity to strike.
    for refused in [
        Action::Move(Direction::North),
        Action::attack(Direction::North),
    ] {
        assert_eq!(world.submit(refused), Err(Refused), "{refused:?}");
        assert_eq!(world, before, "{refused:?}");
    }
}

/// The skeleton world from `seed` for `RUN_UNITS`: the character strikes
/// whenever it may and waits otherwise. A death of the character ends the
/// run at the arrival of its stranger, 10 000 later.
fn long_run_of(seed: u64) -> World {
    let mut world = World::skeleton(seed);
    while world.clock().units() < RUN_UNITS {
        let attack = world
            .offers()
            .into_iter()
            .map(|offer| offer.action)
            .find(|action| matches!(action, Action::Attack { .. }));
        assert_eq!(world.submit(attack.unwrap_or(Action::Wait)), Ok(()));
    }
    world
}

/// The entities that attacked in `world`, in the order of their first act.
fn attackers(world: &World) -> Vec<EntityId> {
    let mut attackers: Vec<EntityId> = Vec::new();
    for change in world.perceived_changes() {
        if matches!(change.kind, ChangeKind::Act(outcome) if is_attack(outcome))
            && !attackers.contains(&change.entity)
        {
            attackers.push(change.entity);
        }
    }
    attackers
}

/// The seed of the long run, and the run. The creatures start far from the
/// character and must roam to it: the first seed where the character and a
/// creature attack is a predicate on the run.
fn long_run() -> (u64, World) {
    let seed = seed_where(|seed| attackers(&long_run_of(seed)).len() >= 2);
    (seed, long_run_of(seed))
}

/// ADR 0006, clause 4: a test build of the world crashes when a run consumes
/// one key twice. The run must draw for both purposes it uses. A handle that
/// drew and was never installed escapes that check, so the attacks of each
/// entity must also hit or miss, in order, as the draws of the purpose
/// attack at its indices 0, 1, 2 and on decide (A6, C42).
#[test]
fn over_5_000_time_units_of_the_skeleton_world_no_key_is_consumed_twice() {
    let (seed, world) = long_run();
    let start = World::skeleton(seed);
    let character = start.awaited();
    let entities: Vec<EntityId> = start
        .snapshot(character)
        .entities
        .into_iter()
        .map(|perceived| perceived.entity)
        .collect();

    let consumed = |purpose| -> u64 {
        entities
            .iter()
            .map(|&entity| world.draw_count(entity, purpose))
            .sum()
    };
    assert!(consumed(Purpose::Roam) > 0, "no roam was drawn");
    assert!(consumed(Purpose::Attack) > 0, "no attack was drawn");

    let mut actors: Vec<EntityId> = Vec::new();
    for change in world.perceived_changes() {
        if matches!(change.kind, ChangeKind::Act(_)) && !actors.contains(&change.entity) {
            actors.push(change.entity);
        }
    }
    let mut attackers = 0;
    for entity in actors {
        let hits: Vec<bool> = acts_before(&world, entity, u64::MAX)
            .into_iter()
            .filter(|&outcome| is_attack(outcome))
            .map(|outcome| matches!(outcome, Outcome::Hit { .. }))
            .collect();
        let decided: Vec<bool> = (0..)
            .zip(&hits)
            .map(|(index, _)| strikes(seed, entity, index))
            .collect();
        assert_eq!(hits, decided, "{entity:?}");
        attackers += usize::from(!hits.is_empty());
    }
    // A precondition, not a claim: the seed search already requires two
    // attackers. It keeps the comparison above from passing on no attack.
    assert!(attackers >= 2, "{attackers} entities attacked");
}

/// ADR 0006, clause 3: a count is the number of draws its subject consumed
/// for its purpose. Over the long run, each attack consumes one draw of its
/// attacker for the purpose attack, and each hit one more for the purpose
/// hit location (B25): a miss draws no location. Each other act of a
/// creature is a roam among the wait and at least one move: one draw for the
/// purpose roam. With one character, no creature picks among attacks, and
/// the character never roams. The character holds no aim, and a creature
/// that attacks here strikes plainly, so none draws for the purpose aim
/// (B43, B44).
#[test]
fn over_the_long_run_each_count_is_the_number_of_draws_of_its_purpose() {
    let (seed, world) = long_run();
    let start = World::skeleton(seed);
    let character = start.awaited();
    let creatures: Vec<EntityId> = start
        .snapshot(character)
        .entities
        .into_iter()
        .map(|perceived| perceived.entity)
        .filter(|&entity| entity != character)
        .collect();

    let counts = |entity| Purpose::ALL.map(|purpose| world.draw_count(entity, purpose));
    let acts_where = |entity, wanted: fn(Outcome) -> bool| -> u64 {
        let acts = acts_before(&world, entity, u64::MAX);
        u64::try_from(acts.into_iter().filter(|&outcome| wanted(outcome)).count())
            .expect("a count of acts")
    };
    let is_a_hit = |outcome| matches!(outcome, Outcome::Hit { .. });
    assert!(
        acts_where(character, is_attack) > 0,
        "the character never struck"
    );
    assert!(acts_where(character, is_a_hit) > 0, "no strike hit");
    assert_eq!(
        counts(character),
        [
            acts_where(character, is_attack),
            0,
            0,
            0,
            acts_where(character, is_a_hit),
            0
        ]
    );
    for creature in creatures {
        let roams = acts_where(creature, |outcome| !is_attack(outcome));
        assert!(roams > 0, "{creature:?} never roamed");
        assert_eq!(
            counts(creature),
            [
                acts_where(creature, is_attack),
                roams,
                0,
                0,
                acts_where(creature, is_a_hit),
                0
            ],
            "{creature:?}"
        );
    }
}

/// The seed and the command log replay the long run, its draw counts
/// included.
#[test]
fn the_long_run_replays_identically_from_its_seed_and_its_command_log() {
    let (seed, world) = long_run();
    let mut replay = World::skeleton(seed);
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay, world);
}
