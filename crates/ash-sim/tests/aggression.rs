//! Acceptance of spec 0003, slice S6: a hostile creature strikes (A13, A14).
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
use ash_sim::action::Action;
use ash_sim::body::PartState;
use ash_sim::body::plan::{BodyPlan, Part};
use ash_sim::combat::Condition;
use ash_sim::controller::Controller;
use ash_sim::death::Died;
use ash_sim::perception::{
    ChangeKind, Disposition, Outcome, OwnHealth, PerceivedChange, PerceivedCorpse, PerceivedHealth,
};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

#[path = "perception/act.rs"]
mod act;
#[path = "draw/aimed.rs"]
mod aimed;
#[path = "perception/attacks.rs"]
mod attacks;
#[path = "perception/change.rs"]
mod change;
#[path = "chase/chase.rs"]
mod chase;
#[path = "perception/is_attack.rs"]
mod is_attack;
#[path = "draw/location.rs"]
mod location;
#[path = "chase/move_toward.rs"]
mod move_toward;
#[path = "perception/outcomes.rs"]
mod outcomes;
#[path = "perception/perceived.rs"]
mod perceived;
#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;
#[path = "world/tile.rs"]
mod tile;

use act::act;
use aimed::aims_at;
use attacks::attacks;
use change::change;
use is_attack::is_attack;
use location::lands_on;
use move_toward::{direction_to, move_toward};
use outcomes::outcomes_of;
use perceived::perceived;
use seed::seed_where;
use strike::strikes;
use tile::at;

/// Turns after which a fight that has not ended fails.
const MOST_TURNS: usize = 2_000;

/// B6, B33: the points of the torso of `own` and its maximum. Every hit of
/// this target lands on a torso, pinned by its seed: a torso of 8 points
/// stays unhurt under one hit (B9), so a list of changes holds the condition
/// alone and no state of a part.
fn torso(own: OwnHealth) -> (u32, u32) {
    let points = own.body.part(Part::Torso).expect("a plan with a torso");
    (points.current, points.max)
}

/// B33: the time and the torso of each change of numbers of `changes`. No
/// test builds an `OwnHealth`: the perception alone fills it, for the
/// character it belongs to (R18), so a test reads the numbers here and
/// leaves the change out of the list it expects.
fn torso_numbers(changes: &[PerceivedChange]) -> Vec<(u64, u32, u32)> {
    let mut numbers: Vec<(u64, u32, u32)> = changes
        .iter()
        .filter_map(|change| match change.kind {
            ChangeKind::Health(own) => {
                let (current, max) = torso(own);
                Some((change.time.units(), current, max))
            }
            _ => None,
        })
        .collect();
    // B20: a body that bleeds gives its numbers again at each loss of blood,
    // with the same torso. `bleeding.rs` pins those times; here one entry per
    // change of the torso keeps the time of the hit that caused it.
    numbers.dedup_by(|next, last| (next.1, next.2) == (last.1, last.2));
    numbers
}

/// `changes` without the changes of numbers that `torso_numbers` reads.
fn signs(changes: &[PerceivedChange]) -> Vec<PerceivedChange> {
    changes
        .iter()
        .filter(|change| !matches!(change.kind, ChangeKind::Health(_)))
        .copied()
        .collect()
}

/// B33: the torso of `character` as its own controller reads it (R18).
fn torso_of(world: &World, character: EntityId) -> (u32, u32) {
    match perceived(world, character, character).health {
        PerceivedHealth::Own(own) => torso(own),
        PerceivedHealth::Sensed(_) => panic!("{character:?} reads no numbers of its own"),
    }
}

fn condition(time: u64, entity: EntityId, condition: Condition) -> PerceivedChange {
    change(time, entity, ChangeKind::Condition(condition))
}

/// B20, B34: the sign a body that starts or stops bleeding shows.
fn bleeds(time: u64, entity: EntityId, bleeds: bool) -> PerceivedChange {
    change(time, entity, ChangeKind::Bleeds(bleeds))
}

/// B36: the state `part` of `entity` reached, which every other character
/// perceives.
fn part_state(time: u64, entity: EntityId, part: Part, state: PartState) -> PerceivedChange {
    change(time, entity, ChangeKind::PartState { part, state })
}

/// B25, B36: the hit of `attacker` on the torso of `target`, the location
/// every seed of this target pins.
fn hit_the_torso(time: u64, attacker: EntityId, target: EntityId) -> PerceivedChange {
    act(
        time,
        attacker,
        Outcome::Hit {
            target,
            part: Part::Torso,
        },
    )
}

/// B25: whether the hit number `index` of `attacker` lands on the torso of
/// `plan`. Only a hit draws a location, so `index` counts the hits.
fn on_the_torso(seed: u64, attacker: EntityId, index: u64, plan: BodyPlan) -> bool {
    lands_on(seed, attacker, index, plan) == Part::Torso
}

/// C6: `creature` turns hostile toward `character` at its turn at `time`.
fn turned_hostile(time: u64, creature: EntityId, character: EntityId) -> PerceivedChange {
    change(
        time,
        creature,
        ChangeKind::Disposition {
            toward: character,
            disposition: Disposition::Hostile,
        },
    )
}

/// C27: the rank, among two nearest threats, that the first draw of `seed`
/// for the target of `creature` designates (ADR 0006: a remainder).
fn first_pick_of_two(seed: u64, creature: EntityId) -> u64 {
    draw::draw(seed, Purpose::Target, creature, 0) % 2
}

/// The character on the start tile and a neutral creature east of it, at
/// speed 2.
fn provoked_neighbour(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        at(2, 1),
        Controller::Simulation,
    );
    (world.start(), character, creature)
}

/// The awaited character waits until the world awaits `character`.
fn to(world: &mut World, character: EntityId) {
    for _ in 0..MOST_TURNS {
        if world.awaited() == character {
            return;
        }
        world.submit(Action::Wait).expect("a wait is never refused");
    }
    panic!("{character:?} had no turn in {MOST_TURNS} turns");
}

#[test]
fn a_hostile_creature_next_to_the_character_strikes_on_each_of_its_turns() {
    // A5, A14, B27: an attack at the torso of a biped costs 100 plus 150,
    // divided by the speed of the creature. The character waits for 50 each
    // time.
    for (speed, cost) in [(2, 125), (1, 250)] {
        let next_to_the_character = |seed| {
            let mut world = Setup::new(seed, Speed::new(1));
            let creature = world.create_entity(
                Species::BeingHostileByNature
                    .parameters()
                    .with_speed(Speed::new(speed)),
                at(2, 1),
                Controller::Simulation,
            );
            (world.start(), creature)
        };
        // Its first attack hits and names the torso (B43, B44), which sets
        // when it acts again. Its second misses (A6): the time of that miss
        // does not depend on its aim.
        let (_, creature) = next_to_the_character(0);
        let seed = seed_where(|seed| {
            strikes(seed, creature, 0)
                && !strikes(seed, creature, 1)
                && aims_at(seed, creature, 0) == Part::Torso
        });
        let (mut world, creature) = next_to_the_character(seed);
        let character = world.awaited();

        // The character waits until the creature acts again. Its entry
        // became due before the one of the character, so it acts first at
        // an equal time (R8).
        for _ in 0..MOST_TURNS {
            if outcomes_of(&world, creature).len() == 2 {
                break;
            }
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        let waits = (50..cost)
            .step_by(50)
            .map(|time| act(time, character, Outcome::Waited));

        // B8, B37: the hit removes 3 of the 8 points of the torso; the miss
        // changes nothing else. B35: the body is no longer whole, so the
        // condition becomes wounded. The creature acts at zero, then once its
        // cost has passed. C6: it turns hostile at its first turn, right
        // before its strike.
        let mut expected = vec![
            act(0, character, Outcome::Waited),
            turned_hostile(0, creature, character),
            hit_the_torso(0, creature, character),
            bleeds(0, character, true),
            condition(0, character, Condition::Wounded),
        ];
        expected.extend(waits);
        expected.push(act(cost, creature, Outcome::Missed(character)));
        assert_eq!(signs(world.perceived_changes()), expected, "speed {speed}");
        assert_eq!(
            torso_numbers(world.perceived_changes()),
            [(0, 5, 8)],
            "speed {speed}"
        );
        assert_eq!(torso_of(&world, character), (5, 8), "speed {speed}");

        // The miss costs as much as the hit: the next act of the creature
        // comes `cost` after it.
        for _ in 0..MOST_TURNS {
            if outcomes_of(&world, creature).len() == 3 {
                break;
            }
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        assert_eq!(
            times_of_the_acts_of(&world, creature),
            [0, cost, 2 * cost],
            "speed {speed}"
        );
    }
}

/// The time of each act of `entity`, in order.
fn times_of_the_acts_of(world: &World, entity: EntityId) -> Vec<u64> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.entity == entity && matches!(change.kind, ChangeKind::Act(_)))
        .map(|change| change.time.units())
        .collect()
}

/// C22, C25, C27: a pick among one attack draws nothing. The attack takes
/// the first draw of the creature for its purpose, and its aim the first for
/// the purpose aim: an aimed hit draws no hit location (B43, B46).
#[test]
fn next_to_one_character_a_turn_of_the_creature_draws_the_attack_and_its_location() {
    let next_to_the_character = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(2, 1),
            Controller::Simulation,
        );
        (world.start(), creature)
    };
    // Its first draw for the purpose attack hits, its second misses (A6).
    // B43, B44: its first draw for the purpose aim names the torso.
    let (_, creature) = next_to_the_character(0);
    let seed = seed_where(|seed| {
        strikes(seed, creature, 0)
            && !strikes(seed, creature, 1)
            && aims_at(seed, creature, 0) == Part::Torso
    });
    let (mut world, creature) = next_to_the_character(seed);
    let character = world.awaited();

    assert_eq!(world.submit(Action::Wait), Ok(()));

    assert_eq!(
        outcomes_of(&world, creature),
        [Outcome::Hit {
            target: character,
            part: Part::Torso
        }]
    );
    assert_eq!(world.draw_count(creature, Purpose::Target), 0);
    assert_eq!(world.draw_count(creature, Purpose::Attack), 1);
    assert_eq!(world.draw_count(creature, Purpose::Aim), 1);
    assert_eq!(world.draw_count(creature, Purpose::HitLocation), 0);
}

/// Two characters stand west and east of a hostile creature.
fn two_characters_around_a_creature(seed: u64) -> (World, [EntityId; 2], EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let west = world.awaited();
    let east = world.create_entity(
        Species::Character.parameters(),
        at(3, 1),
        Controller::Player,
    );
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(2, 1),
        Controller::Simulation,
    );
    (world.start(), [west, east], creature)
}

/// For each character of `two_characters_around_a_creature`, a seed whose
/// draw for the target designates it and whose attack hits a torso (A6,
/// B25, C27), with its rank among the characters. Both stand one move from
/// the creature; the west one, created first, is the first of the two.
fn seeds_of_each_pick() -> [(u64, usize); 2] {
    let (_, _, creature) = two_characters_around_a_creature(0);
    [0, 1].map(|character| {
        let rank = u64::try_from(character).expect("a rank");
        let seed = seed_where(|seed| {
            first_pick_of_two(seed, creature) == rank
                && strikes(seed, creature, 0)
                && on_the_torso(seed, creature, 0, BodyPlan::Biped)
        });
        (seed, character)
    })
}

/// `two_characters_around_a_creature` once both characters waited: the
/// creature acts after both (R8).
fn between_two_characters(seed: u64) -> (World, [EntityId; 2], EntityId) {
    let (mut world, [west, east], creature) = two_characters_around_a_creature(seed);
    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    (world, [west, east], creature)
}

#[test]
fn among_two_nearest_characters_the_draw_for_the_target_designates_the_one_it_strikes_and_keeps() {
    // C27: both characters stand one move away. The draw for the target
    // designates one, the draw for the attack hits. C28: at its next turn
    // it strikes the same one, with no second draw for the target.
    for (seed, pick) in seeds_of_each_pick() {
        let (mut world, characters, creature) = between_two_characters(seed);
        let struck = characters[pick];
        let [west, east] = characters;

        assert_eq!(
            signs(world.perceived_changes()),
            [
                act(0, west, Outcome::Waited),
                act(0, east, Outcome::Waited),
                turned_hostile(0, creature, struck),
                hit_the_torso(0, creature, struck),
                bleeds(0, struck, true),
                condition(0, struck, Condition::Wounded),
            ],
            "seed {seed}"
        );
        assert_eq!(
            torso_numbers(world.perceived_changes()),
            [(0, 5, 8)],
            "seed {seed}"
        );

        for _ in 0..MOST_TURNS {
            if outcomes_of(&world, creature).len() == 2 {
                break;
            }
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }
        let outcomes = outcomes_of(&world, creature);
        assert!(
            matches!(outcomes[..], [_, Outcome::Hit { target: second, .. } | Outcome::Missed(second)] if second == struck),
            "seed {seed}: {outcomes:?}"
        );
        assert_eq!(
            world.draw_count(creature, Purpose::Target),
            1,
            "seed {seed}"
        );

        // The seed and the command log replay the pick.
        let (mut replay, ..) = two_characters_around_a_creature(seed);
        for &action in world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "{action:?}");
        }
        assert_eq!(replay, world, "seed {seed}");
    }
}

#[test]
fn its_target_pick_ranks_the_nearest_threats_in_creation_order() {
    // C27 sets no order on the candidates; the code ranks them as the
    // world created them. The east character is created before the north
    // one: a rank clockwise from the north, or by row, would put the north
    // one first. The draw for the target designates the first rank, the
    // draw for the attack hits. The watcher stands 2 moves away.
    let cast = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
        let east = world.create_entity(
            Species::Character.parameters(),
            at(4, 3),
            Controller::Player,
        );
        let north = world.create_entity(
            Species::Character.parameters(),
            at(3, 2),
            Controller::Player,
        );
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(3, 3),
            Controller::Simulation,
        );
        (world.start(), east, north, creature)
    };
    let (.., creature) = cast(0);
    let seed = seed_where(|seed| {
        first_pick_of_two(seed, creature) == 0
            && strikes(seed, creature, 0)
            && on_the_torso(seed, creature, 0, BodyPlan::Biped)
    });
    let (mut world, east, north, creature) = cast(seed);
    let watcher = world.awaited();

    for _ in 0..3 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    assert_eq!(
        signs(world.perceived_changes()),
        [
            act(0, watcher, Outcome::Waited),
            act(0, east, Outcome::Waited),
            act(0, north, Outcome::Waited),
            turned_hostile(0, creature, east),
            hit_the_torso(0, creature, east),
            bleeds(0, east, true),
            condition(0, east, Condition::Wounded),
        ]
    );
    assert_eq!(torso_numbers(world.perceived_changes()), [(0, 5, 8)]);
}

#[test]
fn the_character_it_does_not_strike_perceives_the_condition_and_the_struck_one_its_numbers() {
    // Each seed strikes the other character: each one is a witness once.
    for (seed, pick) in seeds_of_each_pick() {
        let (world, characters, creature) = between_two_characters(seed);
        let [west, east] = characters;
        let (struck, witness) = (characters[pick], characters[1 - pick]);
        let waits = [act(0, west, Outcome::Waited), act(0, east, Outcome::Waited)];
        let strike = hit_the_torso(0, creature, struck);

        // A10, B34: the witness perceives the condition, and no number. C5:
        // it perceives no change of disposition toward the struck one.
        let witnessed: Vec<PerceivedChange> = world.perceived_changes_of(witness).collect();
        let mut expected = waits.to_vec();
        expected.extend([
            strike,
            bleeds(0, struck, true),
            condition(0, struck, Condition::Wounded),
        ]);
        assert_eq!(witnessed, expected, "seed {seed}");
        // A9, B33: the struck character perceives its numbers, and no
        // condition.
        let felt: Vec<PerceivedChange> = world.perceived_changes_of(struck).collect();
        let mut expected = waits.to_vec();
        expected.extend([turned_hostile(0, creature, struck), strike]);
        assert_eq!(signs(&felt), expected, "seed {seed}");
        assert_eq!(torso_numbers(&felt), [(0, 5, 8)], "seed {seed}");
    }
}

#[test]
fn with_no_character_in_its_critical_zone_a_hostile_creature_next_to_a_neutral_one_roams() {
    let mut bumps = 0;
    for seed in 0..32 {
        // In the hall, beyond the critical zone of the character (C25), the
        // first creature stands west of a neutral creature. Its twin world
        // puts a neutral one in its place. Both first creatures act at speed
        // 2, so the two worlds keep one timing.
        let world_with = |species: Species| {
            let mut world = Setup::new(seed, Speed::new(1));
            let first = world.create_entity(
                species.parameters().with_speed(Speed::new(2)),
                at(20, 6),
                Controller::Simulation,
            );
            let neutral = world.create_entity(
                Species::NeutralCreature.parameters(),
                at(21, 6),
                Controller::Simulation,
            );
            let mut world = world.start();
            assert_eq!(world.submit(Action::Wait), Ok(()));
            (world, first, neutral)
        };
        let (hostile_world, hostile, neutral) = world_with(Species::BeingHostileByNature);
        let (neutral_world, ..) = world_with(Species::NeutralCreature);
        let counts =
            |world: &World, entity| Purpose::ALL.map(|purpose| world.draw_count(entity, purpose));

        // C22, C25: the same actions, from the same draws.
        assert_eq!(
            hostile_world.perceived_changes(),
            neutral_world.perceived_changes(),
            "seed {seed}"
        );
        for entity in [hostile, neutral] {
            assert_eq!(
                counts(&hostile_world, entity),
                counts(&neutral_world, entity),
                "seed {seed}, {entity:?}"
            );
        }
        let outcomes = outcomes_of(&hostile_world, hostile);
        assert!(
            !outcomes.iter().copied().any(is_attack),
            "seed {seed}: {outcomes:?}"
        );
        bumps += usize::from(outcomes.contains(&Outcome::Bumped(neutral)));
    }
    assert!(
        bumps > 0,
        "no seed moves the hostile creature into the other"
    );
}

#[test]
fn a_neutral_creature_next_to_a_character_never_attacks_until_provoked() {
    for seed in 0..32 {
        let mut world = Setup::new(seed, Speed::new(1));
        let creature = world.create_entity(
            Species::NeutralCreature.parameters(),
            at(2, 1),
            Controller::Simulation,
        );
        let mut world = world.start();
        assert_eq!(world.submit(Action::Wait), Ok(()));
        let outcomes = outcomes_of(&world, creature);
        assert!(
            !outcomes.iter().copied().any(is_attack),
            "seed {seed}: {outcomes:?}"
        );
    }

    // A4: the character's hit provokes the creature. A13: on each of its
    // turns, at 0 and 50, before the character's next turn at 100, it picks
    // the character and strikes it.
    // The strike of the character hits, then the first two of the creature
    // (A6). B25: each of the three lands on a torso.
    let (_, character, creature) = provoked_neighbour(0);
    let seed = seed_where(|seed| {
        strikes(seed, character, 0)
            && on_the_torso(seed, character, 0, BodyPlan::Quadruped)
            && (0..2).all(|index| {
                strikes(seed, creature, index)
                    && on_the_torso(seed, creature, index, BodyPlan::Biped)
            })
    });
    let (mut world, character, creature) = provoked_neighbour(seed);

    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));

    // B9, B37: the torso of the quadruped holds 6 points, so the hit of the
    // character leaves it hurt; the torso of the biped holds 8, so the first
    // hit of the creature leaves it unhurt and the second hurt.
    assert_eq!(
        signs(world.perceived_changes()),
        [
            act(
                0,
                character,
                Outcome::Hit {
                    target: creature,
                    part: Part::Torso
                }
            ),
            part_state(0, creature, Part::Torso, PartState::Hurt),
            bleeds(0, creature, true),
            condition(0, creature, Condition::Wounded),
            change(
                0,
                creature,
                ChangeKind::Disposition {
                    toward: character,
                    disposition: Disposition::Hostile,
                },
            ),
            hit_the_torso(0, creature, character),
            bleeds(0, character, true),
            condition(0, character, Condition::Wounded),
            hit_the_torso(50, creature, character),
            part_state(50, character, Part::Torso, PartState::Hurt),
        ]
    );
    assert_eq!(
        torso_numbers(world.perceived_changes()),
        [(0, 5, 8), (50, 2, 8)]
    );
}

#[test]
fn a_hostile_creature_does_not_strike_on_the_diagonal_across_a_wall_corner() {
    // A3: (6, 3) is a wall and (7, 2) floor. No move passes between them
    // (R11), so (6, 2) and (7, 3) are not adjacent and no attack strikes
    // across: the creature steps round the wall toward its target (C25,
    // #37). The line between the two tiles passes the corner of one wall
    // alone, so the creature sees its target (C14, spec 0005, S5).
    let mut world = Setup::new(0, Speed::new(1));
    let cornered = world.create_entity(
        Species::Character.parameters(),
        at(7, 3),
        Controller::Player,
    );
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(6, 2),
        Controller::Simulation,
    );
    let mut world = world.start();
    let first = world.awaited();

    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    let changes = world.perceived_changes();
    assert_eq!(
        changes[..changes.len().min(4)],
        [
            act(0, first, Outcome::Waited),
            act(0, cornered, Outcome::Waited),
            turned_hostile(0, creature, cornered),
            act(0, creature, Outcome::Stepped(Direction::East)),
        ]
    );
}

/// The awaited character waits next to `creature`, walking to it first,
/// until `creature` strikes it.
fn wait_for_a_strike(world: &mut World, creature: EntityId) {
    let character = world.awaited();
    let struck = |world: &World| {
        outcomes_of(world, creature)
            .iter()
            .any(|&outcome| attacks(outcome, character))
    };
    for _ in 0..MOST_TURNS {
        if struck(world) {
            break;
        }
        let action = move_toward(world, world.position(creature));
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    assert!(
        struck(world),
        "{creature:?} never struck {character:?} in {MOST_TURNS} turns"
    );
}

#[test]
fn in_the_skeleton_world_the_creature_kills_the_character_and_strikes_the_stranger() {
    // The character walks to the hostile creature and strikes it until one
    // strike hits, then waits next to it until it dies. Its first strike
    // hits, so the hit comes before its death (A6).
    let character = World::skeleton(0).awaited();
    let seed = seed_where(|seed| strikes(seed, character, 0));
    let mut world = World::skeleton(seed);
    let character = world.awaited();
    // C38: the being hostile by nature starts at (27, 2) (`fixed_map`).
    // Neutral until it forms an intention (C5), it is found by its tile.
    let creature = world
        .snapshot(character)
        .entities
        .iter()
        .find(|perceived| perceived.position == at(27, 2))
        .map(|perceived| perceived.entity)
        .expect("the skeleton world holds a being hostile by nature");
    let mut hit = false;
    let mut died_on = None;
    for _ in 0..MOST_TURNS {
        let creature_at = world.position(creature);
        let action = match direction_to(&world, creature_at) {
            Some(direction) if !hit => Action::attack(direction),
            _ => move_toward(&world, creature_at),
        };
        let from = world.position(character);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
        let outcomes = outcomes_of(&world, character);
        hit |= outcomes
            .iter()
            .any(|&outcome| matches!(outcome, Outcome::Hit { target, .. } if target == creature));
        if world.stranger_of(character).is_some() {
            died_on = Some(match outcomes.last() {
                Some(&Outcome::Stepped(direction)) => from.step(direction),
                _ => from,
            });
            break;
        }
    }
    assert!(hit, "the character never hit the creature");
    let stranger = world.stranger_of(character);
    assert!(
        stranger.is_some(),
        "the character lives after {MOST_TURNS} turns"
    );
    let stranger = stranger.expect("asserted above");

    // A8, D2: the lethal hit, then the death, ends the changes of the
    // character. Its corpse lies on its tile. B36: the part of the lethal
    // hit is the one its location draw named, which this target does not
    // pin.
    let lived: Vec<PerceivedChange> = world.perceived_changes_of(character).collect();
    let last = lived.last().expect("the character lived");
    let time = last.time.units();
    let lethal = lived[lived.len() - 2];
    assert!(
        (lethal.time, lethal.entity) == (last.time, creature)
            && matches!(lethal.kind, ChangeKind::Act(Outcome::Hit { target, .. }) if target == character),
        "{lethal:?}"
    );
    assert_eq!(last, &change(time, character, ChangeKind::Death));
    assert_eq!(
        world.snapshot(stranger).corpses,
        died_on
            .map(|position| PerceivedCorpse {
                position,
                died: Died::Character,
                entity: None,
            })
            .into_iter()
            .collect::<Vec<_>>()
    );

    // A precondition, not the claim: at the arrival it stands more than 6
    // tiles from the stranger, so beyond its critical zone (C25). Its
    // disposition toward the stranger is neutral by C5: a disposition is
    // toward one character. The end of its intention is proved in
    // `pursuit.rs::the_death_of_its_target_ends_the_intention_at_its_next_turn_where_it_chooses_again`.
    // H4, B38: during the ellipsis it healed the points the character's hit
    // took, so its body is whole again and its condition unhurt.
    let (from, to_stranger) = (world.position(creature), world.position(stranger));
    assert!(
        from.x
            .abs_diff(to_stranger.x)
            .max(from.y.abs_diff(to_stranger.y))
            > 6
    );
    let seen = perceived(&world, stranger, creature);
    let PerceivedHealth::Sensed(sensed) = seen.health else {
        panic!("{stranger:?} reads the numbers of {creature:?}")
    };
    assert_eq!(
        (
            seen.entity,
            seen.position,
            seen.disposition,
            sensed.condition
        ),
        (
            creature,
            world.position(creature),
            Some(Disposition::Neutral),
            Condition::Unhurt
        )
    );

    // A13: it strikes the stranger too.
    to(&mut world, stranger);
    wait_for_a_strike(&mut world, creature);

    // D12, A8, B13: the stranger strikes the creature until a carrier of
    // live runs out of points. Its first hit wounds it, its last kills it.
    for _ in 0..MOST_TURNS {
        if !world.is_embodied(creature) {
            break;
        }
        let creature_at = world.position(creature);
        let action = direction_to(&world, creature_at)
            .map_or_else(|| move_toward(&world, creature_at), Action::attack);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    // B36: a single hit leaves every part of a quadruped hurt or out of use,
    // so each hit changes the state of the part its draw named. Those states
    // are the claim of `body.rs`, the bleeding sign of `bleeding.rs`; the
    // condition and the death are the claim here.
    let seen: Vec<PerceivedChange> = world
        .perceived_changes_of(stranger)
        .filter(|change| {
            !matches!(
                change.kind,
                ChangeKind::PartState { .. } | ChangeKind::Bleeds(_)
            )
        })
        .collect();
    let hits: Vec<usize> = seen
        .iter()
        .enumerate()
        .filter(|(_, change)| {
            matches!(change.kind, ChangeKind::Act(Outcome::Hit { target, .. }) if target == creature)
        })
        .map(|(index, _)| index)
        .collect();
    let (&first_hit, &lethal) = match (hits.first(), hits.last()) {
        (Some(first), Some(last)) if first < last => (first, last),
        _ => panic!(
            "the stranger hit the creature {} times: {seen:?}",
            hits.len()
        ),
    };
    assert_eq!(
        [seen.get(first_hit + 1), seen.get(lethal + 1)],
        [
            Some(&condition(
                seen[first_hit].time.units(),
                creature,
                Condition::Wounded
            )),
            Some(&change(
                seen[lethal].time.units(),
                creature,
                ChangeKind::Death
            )),
        ],
        "{seen:?}"
    );

    // The seed and the command log replay the run.
    let mut replay = World::skeleton(seed);
    for &action in world.command_log() {
        assert_eq!(replay.submit(action), Ok(()), "{action:?}");
    }
    assert_eq!(replay, world);
}

/// The character strikes its neutral neighbour, then waits until its
/// stranger arrives or `MOST_TURNS` have passed.
fn provoked_until_the_arrival(seed: u64) -> (World, EntityId, EntityId) {
    let (mut world, character, creature) = provoked_neighbour(seed);
    assert_eq!(world.submit(Action::attack(Direction::East)), Ok(()));
    for _ in 0..MOST_TURNS {
        if world.stranger_of(character).is_some() {
            break;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    (world, character, creature)
}

#[test]
fn a_neutral_creature_that_a_character_provoked_kills_it_and_strikes_its_stranger() {
    // The strike of the character hits. The first three strikes of the
    // creature hit the torso of the character and kill it (B13, B37); its
    // fourth and fifth hit the stranger, wherever their draws land (A6).
    // The creature roams through the ellipsis: a predicate on the run keeps
    // it off the start tile and its neighbours at the arrival, so beyond
    // its critical zone of 1 (C25, C34).
    let (_, character, creature) = provoked_neighbour(0);
    let seed = seed_where(|seed| {
        strikes(seed, character, 0)
            && (0..5).all(|index| strikes(seed, creature, index))
            && (0..3).all(|index| on_the_torso(seed, creature, index, BodyPlan::Biped))
            && {
                let (world, _, creature) = provoked_until_the_arrival(seed);
                world.is_embodied(creature) && {
                    let at = world.position(creature);
                    at.x.abs_diff(1).max(at.y.abs_diff(1)) > 1
                }
            }
    });
    let (mut world, character, creature) = provoked_until_the_arrival(seed);
    let stranger = world.stranger_of(character);
    assert!(
        stranger.is_some(),
        "the provoked creature never killed the character"
    );
    let stranger = stranger.expect("asserted above");

    // At the arrival its disposition toward the stranger is neutral by C5:
    // a disposition is toward one character. The end of its intention is
    // proved in
    // `pursuit.rs::the_death_of_its_target_ends_the_intention_at_its_next_turn_where_it_chooses_again`.
    assert_eq!(
        perceived(&world, stranger, creature).disposition,
        Some(Disposition::Neutral)
    );
    // The character dies at 100, at the third hit of the creature. The
    // stranger arrives on the start tile, 10 000 after it (D18), and walks
    // after the creature. D12: the creature holds the harm against the
    // stranger. Next to it, it turns hostile (C6) and strikes it twice, 50
    // apart, each hit giving the stranger the numbers of its body (A9, B33,
    // C25).
    let (died, arrived) = (100, 10_100);
    assert_eq!(
        world.perceived_changes_of(character).last(),
        Some(change(died, character, ChangeKind::Death))
    );
    assert_eq!(world.clock().units(), arrived);
    wait_for_a_strike(&mut world, creature);
    let struck_and_felt = |world: &World| -> Vec<PerceivedChange> {
        world
            .perceived_changes_of(stranger)
            .filter(|change| {
                (change.entity == creature
                    && matches!(change.kind, ChangeKind::Act(outcome) if is_attack(outcome)))
                    || matches!(
                        change.kind,
                        ChangeKind::Health(_) | ChangeKind::Disposition { .. }
                    )
            })
            .collect()
    };
    for _ in 0..MOST_TURNS {
        if struck_and_felt(&world).len() >= 6 {
            break;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let seen: Vec<PerceivedChange> = world.perceived_changes_of(stranger).collect();
    assert_eq!(
        seen.first(),
        Some(&change(arrived, stranger, ChangeKind::Arrival(at(1, 1))))
    );
    // C25, spec 0005, S6: in its band, before the stranger is next to it,
    // the creature turns warning.
    let felt = struck_and_felt(&world);
    let time_of = |rank: usize| {
        felt.get(rank)
            .expect("the creature struck the stranger")
            .time
            .units()
    };
    let (warned, first) = (time_of(0), time_of(1));
    let turned_warning = change(
        warned,
        creature,
        ChangeKind::Disposition {
            toward: stranger,
            disposition: Disposition::Warning,
        },
    );
    // B36: each hit names the part its location draw landed on, which this
    // target does not pin: `body.rs` holds the locations.
    let parts: Vec<Part> = felt
        .iter()
        .filter_map(|change| match change.kind {
            ChangeKind::Act(Outcome::Hit { part, .. }) => Some(part),
            _ => None,
        })
        .collect();
    let [one, two] = parts[..] else {
        panic!(
            "the creature hit the stranger {} times: {felt:?}",
            parts.len()
        )
    };
    assert_eq!(
        signs(&felt),
        [
            turned_warning,
            turned_hostile(first, creature, stranger),
            act(
                first,
                creature,
                Outcome::Hit {
                    target: stranger,
                    part: one
                }
            ),
            act(
                first + 50,
                creature,
                Outcome::Hit {
                    target: stranger,
                    part: two
                }
            ),
        ]
    );
    // B33: each hit gave the stranger the numbers of its body, right after
    // it.
    assert_eq!(
        torso_numbers(&felt)
            .iter()
            .map(|&(time, ..)| time)
            .collect::<Vec<_>>(),
        [first, first + 50]
    );
}
