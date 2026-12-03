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
use ash_sim::controller::Controller;
use ash_sim::death::Died;
use ash_sim::perception::{
    self, ChangeKind, Disposition, Outcome, PerceivedChange, PerceivedCorpse, PerceivedEntity,
    PerceivedHealth,
};
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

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
        // Its first attack hits, its second misses (A6).
        let (_, creature) = next_to_the_character(0);
        let seed = seed_where(|seed| strikes(seed, creature, 0) && !strikes(seed, creature, 1));
        let (mut world, creature) = next_to_the_character(seed);
        let character = world.awaited();

        for _ in 0..2 {
            assert_eq!(world.submit(Action::Wait), Ok(()));
        }

        // A6: the hit removes 3 of 10 hit points; the miss changes nothing
        // else. The creature acts at zero, then once its cost has passed. C6:
        // it turns hostile at its first turn, right before its strike.
        assert_eq!(
            world.perceived_changes(),
            [
                act(0, character, Outcome::Waited),
                turned_hostile(0, creature, character),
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
        let mut world = Setup::new(seed, Speed::new(1));
        let creature = world.create_entity(
            Species::BeingHostileByNature.parameters(),
            at(2, 1),
            Controller::Simulation,
        );
        (world.start(), creature)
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
/// draw for the target designates it and whose attack hits (A6, C27), with
/// its rank among the characters. Both stand one move from the creature;
/// the west one, created first, is the first of the two.
fn seeds_of_each_pick() -> [(u64, usize); 2] {
    let (_, _, creature) = two_characters_around_a_creature(0);
    [0, 1].map(|character| {
        let rank = u64::try_from(character).expect("a rank");
        let seed = seed_where(|seed| {
            first_pick_of_two(seed, creature) == rank && strikes(seed, creature, 0)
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
            world.perceived_changes(),
            [
                act(0, west, Outcome::Waited),
                act(0, east, Outcome::Waited),
                turned_hostile(0, creature, struck),
                act(0, creature, Outcome::Hit(struck)),
                hit_points(0, struck, 7),
                condition(0, struck, Condition::Wounded),
            ],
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
            matches!(outcomes[..], [_, Outcome::Hit(second) | Outcome::Missed(second)] if second == struck),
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
    let seed =
        seed_where(|seed| first_pick_of_two(seed, creature) == 0 && strikes(seed, creature, 0));
    let (mut world, east, north, creature) = cast(seed);
    let watcher = world.awaited();

    for _ in 0..3 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    assert_eq!(
        world.perceived_changes(),
        [
            act(0, watcher, Outcome::Waited),
            act(0, east, Outcome::Waited),
            act(0, north, Outcome::Waited),
            turned_hostile(0, creature, east),
            act(0, creature, Outcome::Hit(east)),
            hit_points(0, east, 7),
            condition(0, east, Condition::Wounded),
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
        let waits = [act(0, west, Outcome::Waited), act(0, east, Outcome::Waited)];
        let strike = act(0, creature, Outcome::Hit(struck));

        // A10: the witness perceives the condition, and no hit points. C5: it
        // perceives no change of disposition toward the struck one.
        let mut witnessed = waits.to_vec();
        witnessed.extend([strike, condition(0, struck, Condition::Wounded)]);
        assert_eq!(
            world.perceived_changes_of(witness).collect::<Vec<_>>(),
            witnessed,
            "seed {seed}"
        );
        // A9: the struck character perceives its hit points, and no
        // condition.
        let mut felt = waits.to_vec();
        felt.extend([
            turned_hostile(0, creature, struck),
            strike,
            hit_points(0, struck, 7),
        ]);
        assert_eq!(
            world.perceived_changes_of(struck).collect::<Vec<_>>(),
            felt,
            "seed {seed}"
        );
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
    // Round the walls, the character on the start tile stands as many moves
    // away as the cornered one: the draw for the target designates the
    // cornered one, the second created (C27).
    let cast = |seed| {
        let mut world = Setup::new(seed, Speed::new(1));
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
        (world.start(), cornered, creature)
    };
    let (.., creature) = cast(0);
    let seed =
        seed_where(|seed| first_pick_of_two(seed, creature) == 1 && strikes(seed, creature, 0));
    let (mut world, cornered, creature) = cast(seed);
    let first = world.awaited();

    for _ in 0..2 {
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }

    assert_eq!(
        world.perceived_changes(),
        [
            act(0, first, Outcome::Waited),
            act(0, cornered, Outcome::Waited),
            turned_hostile(0, creature, cornered),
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
    // C38: the being hostile by nature starts at (27, 2) (`fixed_map`).
    // Neutral until it forms an intention (C5), it is found by its tile.
    let creature = perception::snapshot(&world, character)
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

    // A precondition, not the claim: at the arrival it stands more than 6
    // tiles from the stranger, so beyond its critical zone (C25). Its
    // disposition toward the stranger is neutral by C5: a disposition is
    // toward one character. The end of its intention is proved in
    // `pursuit.rs::the_death_of_its_target_ends_the_intention_at_its_next_turn_where_it_chooses_again`.
    // H4: during the ellipsis it healed the hit points the character's hit
    // took.
    let (from, to_stranger) = (world.position(creature), world.position(stranger));
    assert!(
        from.x
            .abs_diff(to_stranger.x)
            .max(from.y.abs_diff(to_stranger.y))
            > 6
    );
    assert_eq!(
        perceived(&world, stranger, creature),
        PerceivedEntity {
            entity: creature,
            position: world.position(creature),
            disposition: Some(Disposition::Neutral),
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
    // it off the start tile and its neighbours at the arrival, so beyond
    // its critical zone of 1 (C25, C34).
    let (_, character, creature) = provoked_neighbour(0);
    let seed = seed_where(|seed| {
        strikes(seed, character, 0) && (0..6).all(|index| strikes(seed, creature, index)) && {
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
    // The character dies at 150. The stranger arrives on the start tile,
    // 10 000 after it (D18), and walks after the creature. D12: the creature
    // holds the harm against the stranger. Next to it, it turns hostile
    // (C6) and strikes it twice, 50 apart, each hit giving the stranger its
    // hit points (A9, C25).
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
                    || matches!(
                        change.kind,
                        ChangeKind::HitPoints { .. } | ChangeKind::Disposition { .. }
                    )
            })
            .collect()
    };
    for _ in 0..MOST_TURNS {
        if struck_and_felt(&world).len() >= 5 {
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
            turned_hostile(first, creature, stranger),
            act(first, creature, Outcome::Hit(stranger)),
            hit_points(first, stranger, 7),
            act(first + 50, creature, Outcome::Hit(stranger)),
            hit_points(first + 50, stranger, 4),
        ]
    );
}
