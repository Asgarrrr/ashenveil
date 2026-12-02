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
use ash_core::tile::{Direction, TilePosition};
use ash_core::time::Time;
use ash_sim::action::Action;
use ash_sim::combat::Condition;
use ash_sim::controller::{Controller, Disposition};
use ash_sim::death::Died;
use ash_sim::perception::{
    self, ChangeKind, Outcome, PerceivedChange, PerceivedCorpse, PerceivedEntity, PerceivedHealth,
};
use ash_sim::species::Species;
use ash_sim::world::World;

#[path = "draw/seed.rs"]
mod seed;
#[path = "draw/strike.rs"]
mod strike;

use seed::seed_where;
use strike::strikes;

/// Turns after which a fight that has not ended fails.
const MOST_TURNS: usize = 2_000;

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

fn change(time: u64, entity: EntityId, kind: ChangeKind) -> PerceivedChange {
    PerceivedChange {
        time: Time::new(time),
        entity,
        kind,
    }
}

fn act(time: u64, entity: EntityId, outcome: Outcome) -> PerceivedChange {
    change(time, entity, ChangeKind::Act(outcome))
}

fn hit_points(time: u64, character: EntityId, current: u32) -> PerceivedChange {
    change(time, character, ChangeKind::HitPoints { current, max: 10 })
}

fn condition(time: u64, entity: EntityId, condition: Condition) -> PerceivedChange {
    change(time, entity, ChangeKind::Condition(condition))
}

/// A13: the attack, of two in the order of the offers, that the first draw
/// of `seed` for the pick of `creature` designates.
fn first_pick_of_two(seed: u64, creature: EntityId) -> u64 {
    draw::draw(seed, Purpose::Target, creature, 0) % 2
}

/// The character on the start tile and a neutral creature east of it, at
/// speed 2.
fn provoked_neighbour(seed: u64) -> (World, EntityId, EntityId) {
    let mut world = World::new(seed, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        at(2, 1),
        Controller::Simulation,
    );
    (world, character, creature)
}

/// What `viewer` perceives of `entity`, which is in the world.
fn perceived(world: &World, viewer: EntityId, entity: EntityId) -> PerceivedEntity {
    perception::snapshot(world, viewer)
        .entities
        .into_iter()
        .find(|perceived| perceived.entity == entity)
        .unwrap_or_else(|| panic!("{viewer:?} does not perceive {entity:?}"))
}

/// The direction from the awaited character to `target` when it stands
/// next to it.
fn direction_to(world: &World, target: TilePosition) -> Option<Direction> {
    let from = world.position(world.awaited());
    Direction::ALL
        .into_iter()
        .find(|&direction| from.step(direction) == target)
}

/// The offered move that brings the awaited character closest to `target`.
/// A wait when no move is offered, or when it stands next to `target`.
fn move_toward(world: &World, target: TilePosition) -> Action {
    let from = world.position(world.awaited());
    if direction_to(world, target).is_some() {
        return Action::Wait;
    }
    let distance = |position: TilePosition| {
        position
            .x
            .abs_diff(target.x)
            .max(position.y.abs_diff(target.y))
    };
    world
        .offers()
        .into_iter()
        .filter_map(|offer| match offer.action {
            Action::Move(direction) => Some(direction),
            Action::Wait | Action::Attack(_) => None,
        })
        .min_by_key(|&direction| distance(from.step(direction)))
        .map_or(Action::Wait, Action::Move)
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

fn is_attack(outcome: Outcome) -> bool {
    matches!(outcome, Outcome::Hit(_) | Outcome::Missed(_))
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
    // A5, A14: 100 divided by the speed of the creature. The character
    // waits for 50 each time.
    for (speed, cost) in [(2, 50), (1, 100)] {
        let next_to_the_character = |seed| {
            let mut world = World::new(seed, Speed::new(1));
            let creature = world.create_entity(
                Species::BeingHostileByNature
                    .parameters()
                    .with_speed(Speed::new(speed)),
                at(2, 1),
                Controller::Simulation,
            );
            (world, creature)
        };
        // Its first attack hits, its second misses (A6).
        let (_, creature) = next_to_the_character(0);
        let seed = seed_where(|seed| strikes(seed, creature, 0) && !strikes(seed, creature, 1));
        let (mut world, creature) = next_to_the_character(seed);
        let character = world.awaited();

        for _ in 0..2 {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }

        // A6: the hit removes 3 of 10 hit points; the miss changes nothing
        // else. The creature acts at zero, then once its cost has passed.
        assert_eq!(
            world.perceived_changes(),
            [
                act(0, character, Outcome::Waited),
                act(0, creature, Outcome::Hit(character)),
                hit_points(0, character, 7),
                condition(0, character, Condition::Wounded),
                act(50, character, Outcome::Waited),
                act(cost, creature, Outcome::Missed(character)),
            ],
            "speed {speed}"
        );
        assert_eq!(
            perceived(&world, character, character).health,
            PerceivedHealth::HitPoints {
                current: 7,
                max: 10
            }
        );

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
/// the first draw of the creature for its purpose.
#[test]
fn next_to_one_character_a_turn_of_the_creature_draws_the_attack_alone() {
    let next_to_the_character = |seed| {
        let mut world = World::new(seed, Speed::new(1));
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(2, 1),
            Controller::Simulation,
        );
        (world, creature)
    };
    // Its first draw for the purpose attack hits, its second misses (A6).
    let (_, creature) = next_to_the_character(0);
    let seed = seed_where(|seed| strikes(seed, creature, 0) && !strikes(seed, creature, 1));
    let (mut world, creature) = next_to_the_character(seed);
    let character = world.awaited();

    assert_eq!(world.submit(Action::Wait), Ok(()));

    assert_eq!(outcomes_of(&world, creature), [Outcome::Hit(character)]);
    assert_eq!(world.draw_count(creature, Purpose::Target), 0);
    assert_eq!(world.draw_count(creature, Purpose::Attack), 1);
}

/// Two characters stand west and east of a hostile creature.
fn two_characters_around_a_creature(seed: u64) -> (World, [EntityId; 2], EntityId) {
    let mut world = World::new(seed, Speed::new(1));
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
    (world, [west, east], creature)
}

/// For each character of `two_characters_around_a_creature`, a seed whose
/// pick designates it and whose attack hits (A6, A13), with its rank among
/// the characters. The attack on the east one comes first in the offers.
fn seeds_of_each_pick() -> [(u64, usize); 2] {
    let (_, _, creature) = two_characters_around_a_creature(0);
    [(0, 1), (1, 0)].map(|(attack, character)| {
        let seed = seed_where(|seed| {
            first_pick_of_two(seed, creature) == attack && strikes(seed, creature, 0)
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
fn next_to_two_characters_it_strikes_the_one_its_draw_designates() {
    // A13: the attacks clockwise from the north: east, then west. The draw
    // for the pick designates one, the draw for the attack hits.
    for (seed, pick) in seeds_of_each_pick() {
        let (world, characters, creature) = between_two_characters(seed);
        let struck = characters[pick];
        let [west, east] = characters;

        assert_eq!(
            world.perceived_changes(),
            [
                act(0, west, Outcome::Waited),
                act(0, east, Outcome::Waited),
                act(0, creature, Outcome::Hit(struck)),
                hit_points(0, struck, 7),
                condition(0, struck, Condition::Wounded),
            ],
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
fn its_pick_counts_the_attacks_clockwise_from_the_north() {
    // A13: north, then east. The draw for the pick designates the first of
    // the two attacks, the draw for the attack hits.
    let cast = |seed| {
        let mut world = World::new(seed, Speed::new(1));
        let north = world.create_entity(
            Species::Character.parameters(),
            at(3, 2),
            Controller::Player,
        );
        let east = world.create_entity(
            Species::Character.parameters(),
            at(4, 3),
            Controller::Player,
        );
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(3, 3),
            Controller::Simulation,
        );
        (world, north, east, creature)
    };
    let (.., creature) = cast(0);
    let seed =
        seed_where(|seed| first_pick_of_two(seed, creature) == 0 && strikes(seed, creature, 0));
    let (mut world, north, east, creature) = cast(seed);
    let first = world.awaited();

    for _ in 0..3 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    assert_eq!(
        world.perceived_changes(),
        [
            act(0, first, Outcome::Waited),
            act(0, north, Outcome::Waited),
            act(0, east, Outcome::Waited),
            act(0, creature, Outcome::Hit(north)),
            hit_points(0, north, 7),
            condition(0, north, Condition::Wounded),
        ]
    );
}

#[test]
fn the_character_it_does_not_strike_perceives_the_condition_and_the_struck_one_its_hit_points() {
    // Each seed strikes the other character: each one is a witness once.
    for (seed, pick) in seeds_of_each_pick() {
        let (world, characters, creature) = between_two_characters(seed);
        let [west, east] = characters;
        let (struck, witness) = (characters[pick], characters[1 - pick]);
        let before = [
            act(0, west, Outcome::Waited),
            act(0, east, Outcome::Waited),
            act(0, creature, Outcome::Hit(struck)),
        ];

        // A10: the witness perceives the condition, and no hit points.
        let mut witnessed = before.to_vec();
        witnessed.push(condition(0, struck, Condition::Wounded));
        assert_eq!(
            world.perceived_changes_of(witness).collect::<Vec<_>>(),
            witnessed,
            "seed {seed}"
        );
        // A9: the struck character perceives its hit points, and no
        // condition.
        let mut felt = before.to_vec();
        felt.push(hit_points(0, struck, 7));
        assert_eq!(
            world.perceived_changes_of(struck).collect::<Vec<_>>(),
            felt,
            "seed {seed}"
        );
    }
}

#[test]
fn with_no_character_adjacent_a_hostile_creature_next_to_a_neutral_one_chooses_as_the_wander() {
    let mut bumps = 0;
    for seed in 0..32 {
        // Far from the character, the first creature stands west of a
        // neutral creature. Its twin world puts a neutral one in its place.
        let world_with = |species: Species| {
            let mut world = World::new(seed, Speed::new(1));
            let first = world.create_entity(species.parameters(), at(6, 4), Controller::Simulation);
            let neutral = world.create_entity(
                Species::NeutralCreature.parameters(),
                at(7, 4),
                Controller::Simulation,
            );
            assert_eq!(world.submit(Action::Wait), Ok(()));
            (world, first, neutral)
        };
        let (hostile_world, hostile, neutral) = world_with(Species::BeingHostileByNature);
        let (wander_world, ..) = world_with(Species::NeutralCreature);
        let counts =
            |world: &World, entity| Purpose::ALL.map(|purpose| world.draw_count(entity, purpose));

        // A13: the same actions, from the same draws.
        assert_eq!(
            hostile_world.perceived_changes(),
            wander_world.perceived_changes(),
            "seed {seed}"
        );
        for entity in [hostile, neutral] {
            assert_eq!(
                counts(&hostile_world, entity),
                counts(&wander_world, entity),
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
        let mut world = World::new(seed, Speed::new(1));
        let creature = world.create_entity(
            Species::NeutralCreature.parameters(),
            at(2, 1),
            Controller::Simulation,
        );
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
    // (A6).
    let (_, character, creature) = provoked_neighbour(0);
    let seed = seed_where(|seed| {
        strikes(seed, character, 0) && strikes(seed, creature, 0) && strikes(seed, creature, 1)
    });
    let (mut world, character, creature) = provoked_neighbour(seed);

    assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));

    assert_eq!(
        world.perceived_changes(),
        [
            act(0, character, Outcome::Hit(creature)),
            condition(0, creature, Condition::Wounded),
            change(
                0,
                creature,
                ChangeKind::Disposition {
                    toward: character,
                    disposition: Disposition::Hostile,
                },
            ),
            act(0, creature, Outcome::Hit(character)),
            hit_points(0, character, 7),
            condition(0, character, Condition::Wounded),
            act(50, creature, Outcome::Hit(character)),
            hit_points(50, character, 4),
            condition(50, character, Condition::BadlyWounded),
        ]
    );
}

#[test]
fn a_hostile_creature_strikes_on_the_diagonal_across_a_wall_corner() {
    // A3: (5, 2) and (6, 3) are walls. No move passes between them (R11),
    // and the attack still strikes across. Its first attack hits (A6).
    let cast = |seed| {
        let mut world = World::new(seed, Speed::new(1));
        let cornered = world.create_entity(
            Species::Character.parameters(),
            at(5, 3),
            Controller::Player,
        );
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(6, 2),
            Controller::Simulation,
        );
        (world, cornered, creature)
    };
    let (.., creature) = cast(0);
    let (mut world, cornered, creature) = cast(seed_where(|seed| strikes(seed, creature, 0)));
    let first = world.awaited();

    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    assert_eq!(
        world.perceived_changes(),
        [
            act(0, first, Outcome::Waited),
            act(0, cornered, Outcome::Waited),
            act(0, creature, Outcome::Hit(cornered)),
            hit_points(0, cornered, 7),
            condition(0, cornered, Condition::Wounded),
        ]
    );
}

/// The awaited character waits next to `creature`, walking to it first,
/// until `creature` strikes it.
fn wait_for_a_strike(world: &mut World, creature: EntityId) {
    let character = world.awaited();
    let struck = |world: &World| {
        outcomes_of(world, creature).iter().any(|&outcome| {
            outcome == Outcome::Hit(character) || outcome == Outcome::Missed(character)
        })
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
    let creature = perception::snapshot(&world, character)
        .entities
        .iter()
        .find(|perceived| perceived.disposition == Some(Disposition::Hostile))
        .map(|perceived| perceived.entity)
        .expect("the skeleton world holds a hostile creature");
    let mut hit = false;
    let mut died_on = None;
    for _ in 0..MOST_TURNS {
        let creature_at = world.position(creature);
        let action = match direction_to(&world, creature_at) {
            Some(direction) if !hit => Action::Attack(direction),
            _ => move_toward(&world, creature_at),
        };
        let from = world.position(character);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
        let outcomes = outcomes_of(&world, character);
        hit |= outcomes.contains(&Outcome::Hit(creature));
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
    // character. Its corpse lies on its tile.
    let lived: Vec<PerceivedChange> = world.perceived_changes_of(character).collect();
    let time = lived.last().expect("the character lived").time.units();
    assert_eq!(
        lived[lived.len() - 2..],
        [
            act(time, creature, Outcome::Hit(character)),
            change(time, character, ChangeKind::Death),
        ]
    );
    assert_eq!(
        perception::snapshot(&world, stranger).corpses,
        died_on
            .map(|position| PerceivedCorpse {
                position,
                died: Died::Character,
                entity: None,
            })
            .into_iter()
            .collect::<Vec<_>>()
    );

    // D12: the creature keeps its disposition. H4: during the ellipsis it
    // healed the hit points the character's hit took.
    assert_eq!(
        perceived(&world, stranger, creature),
        PerceivedEntity {
            entity: creature,
            position: world.position(creature),
            disposition: Some(Disposition::Hostile),
            health: PerceivedHealth::Condition(Condition::Unhurt),
        }
    );

    // A13: it strikes the stranger too.
    to(&mut world, stranger);
    wait_for_a_strike(&mut world, creature);

    // D12, A6, A8: of its 6 hit points, the stranger's first hit leaves 3,
    // and its second kills it.
    for _ in 0..MOST_TURNS {
        if !world.is_embodied(creature) {
            break;
        }
        let creature_at = world.position(creature);
        let action = direction_to(&world, creature_at)
            .map_or_else(|| move_toward(&world, creature_at), Action::Attack);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    let seen: Vec<PerceivedChange> = world.perceived_changes_of(stranger).collect();
    let hits: Vec<usize> = seen
        .iter()
        .enumerate()
        .filter(|(_, change)| change.kind == ChangeKind::Act(Outcome::Hit(creature)))
        .map(|(index, _)| index)
        .collect();
    let [first_hit, second_hit] = hits[..] else {
        panic!(
            "the stranger hit the creature {} times: {seen:?}",
            hits.len()
        );
    };
    assert_eq!(
        [seen.get(first_hit + 1), seen.get(second_hit + 1)],
        [
            Some(&condition(
                seen[first_hit].time.units(),
                creature,
                Condition::Wounded
            )),
            Some(&change(
                seen[second_hit].time.units(),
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
    assert_eq!(world.submit(Action::Attack(Direction::East)), Ok(()));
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
    // The strike of the character hits. The first four strikes of the
    // creature hit and kill it; its fifth and sixth hit the stranger (A6).
    // The creature roams through the ellipsis: a predicate on the run keeps
    // it off the start tile at the arrival.
    let (_, character, creature) = provoked_neighbour(0);
    let seed = seed_where(|seed| {
        strikes(seed, character, 0) && (0..6).all(|index| strikes(seed, creature, index)) && {
            let (world, _, creature) = provoked_until_the_arrival(seed);
            world.is_embodied(creature) && world.position(creature) != at(1, 1)
        }
    });
    let (mut world, character, creature) = provoked_until_the_arrival(seed);
    let stranger = world.stranger_of(character);
    assert!(
        stranger.is_some(),
        "the provoked creature never killed the character"
    );
    let stranger = stranger.expect("asserted above");

    // D12: the stranger perceives the creature as hostile.
    assert_eq!(
        perceived(&world, stranger, creature).disposition,
        Some(Disposition::Hostile)
    );
    // The character dies at 150. The stranger arrives on the start tile,
    // 10 000 after it (D18), and walks after the creature. Next to it, the
    // creature strikes it twice, 50 apart, each hit giving the stranger its
    // hit points (A9, A13).
    let (died, arrived) = (150, 10_150);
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
                    || matches!(change.kind, ChangeKind::HitPoints { .. })
            })
            .collect()
    };
    for _ in 0..MOST_TURNS {
        if struck_and_felt(&world).len() >= 4 {
            break;
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    let seen: Vec<PerceivedChange> = world.perceived_changes_of(stranger).collect();
    assert_eq!(
        seen.first(),
        Some(&change(arrived, stranger, ChangeKind::Arrival(at(1, 1))))
    );
    let felt = struck_and_felt(&world);
    let first = felt
        .first()
        .expect("the creature struck the stranger")
        .time
        .units();
    assert_eq!(
        felt[..],
        [
            act(first, creature, Outcome::Hit(stranger)),
            hit_points(first, stranger, 7),
            act(first + 50, creature, Outcome::Hit(stranger)),
            hit_points(first + 50, stranger, 4),
        ]
    );
}
