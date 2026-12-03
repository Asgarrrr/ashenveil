//! Properties that hold on any run of any world the public API can build
//! (ADR 0001, points 2 to 5; ADR 0006, clauses 3, 4 and 6; R10, R14).
//!
//! Each case builds a world from a case number: a seed, a few entities of
//! any species with authored speeds and regards, on free floor tiles. A
//! driver then plays every awaited character: mostly an offer, sometimes
//! any action, offered or not. Some cases create an entity during play.
//! Every input is recorded, so a second world replays the case.
//!
//! No claim reads a pinned outcome: each holds whatever the draws.

use core::num::NonZeroU64;
use std::panic::{self, AssertUnwindSafe};

use ash_core::draw::{self, Purpose};
use ash_core::entity::{EntityId, Speed};
use ash_core::rng::Rng;
use ash_core::tile::{Direction, Terrain, TilePosition};
use ash_core::time::Time;
use ash_sim::action::{Action, Refused};
use ash_sim::controller::Controller;
use ash_sim::perception::{self, ChangeKind, Outcome, PerceivedHealth};
use ash_sim::regard::Regard;
use ash_sim::species::{Parameters, Species};
use ash_sim::world::World;

/// The cases of each property.
const CASES: u64 = 300;

/// The commands of one case.
const COMMANDS: usize = 120;

/// A6: an attack hits when its draw, mapped to one of 100 values, leaves
/// less than 70.
const PERCENT: NonZeroU64 = NonZeroU64::new(100).expect("100 is not zero");
const HIT_CHANCE: u64 = 70;

const SPECIES: [Species; 3] = [
    Species::Character,
    Species::BeingHostileByNature,
    Species::NeutralCreature,
];

/// One input of a world after `World::new`, in the order it was given.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Input {
    /// A creation, at the start or during play (issue #40).
    Create(Parameters, TilePosition, Controller),
    /// A command of the awaited character, accepted or refused.
    Command(Action),
}

/// A case: the inputs of its world, and the world after them.
struct Case {
    seed: u64,
    speed: Speed,
    inputs: Vec<Input>,
    world: World,
}

/// One of `n` values, from 0.
fn below(rng: &mut Rng, n: usize) -> usize {
    let n = u64::try_from(n).expect("a count fits 64 bits");
    usize::try_from(rng.next_u64() % n).expect("a remainder below a count fits")
}

fn one_in(rng: &mut Rng, n: usize) -> bool {
    below(rng, n) == 0
}

/// Every action, offered or not.
fn every_action() -> Vec<Action> {
    core::iter::once(Action::Wait)
        .chain(Direction::ALL.map(Action::Move))
        .chain(Direction::ALL.map(Action::Attack))
        .collect()
}

/// The floor tiles of `world` that no entity holds, as a character
/// perceives them (R16).
fn free_floor(world: &World) -> Vec<TilePosition> {
    let snapshot = perception::snapshot(world, world.awaited());
    let held: Vec<TilePosition> = snapshot.entities.iter().map(|e| e.position).collect();
    let width = usize::try_from(snapshot.width).expect("a width fits");
    snapshot
        .terrain
        .iter()
        .enumerate()
        .filter(|&(_, &terrain)| terrain == Terrain::Floor)
        .map(|(index, _)| TilePosition {
            x: u32::try_from(index % width).expect("a column fits"),
            y: u32::try_from(index / width).expect("a row fits"),
            z: 0,
        })
        .filter(|tile| !held.contains(tile))
        .collect()
}

/// An entity of any species, at speed 1 or 2, with any base regards, on a
/// free floor tile. A character is driven by a player or by the simulation;
/// a creature by the simulation.
fn any_creation(rng: &mut Rng, world: &World) -> Input {
    let species = SPECIES[below(rng, SPECIES.len())];
    let mut parameters = species
        .parameters()
        .with_speed(Speed::new(if one_in(rng, 2) { 1 } else { 2 }));
    for toward in SPECIES {
        if one_in(rng, 3) {
            let regard = if one_in(rng, 2) {
                Regard::Threat
            } else {
                Regard::Indifferent
            };
            parameters = parameters.with_regard(toward, regard);
        }
    }
    let controller = if species == Species::Character && one_in(rng, 2) {
        Controller::Player
    } else {
        Controller::Simulation
    };
    let free = free_floor(world);
    // Half of the creations stand close to the start tile, so that entities
    // meet within the commands of a case.
    let near: Vec<TilePosition> = free
        .iter()
        .copied()
        .filter(|tile| tile.x <= 7 && tile.y <= 4)
        .collect();
    let tiles = if one_in(rng, 2) && !near.is_empty() {
        &near
    } else {
        &free
    };
    Input::Create(parameters, tiles[below(rng, tiles.len())], controller)
}

fn give(world: &mut World, input: Input) -> Result<(), Refused> {
    match input {
        Input::Create(parameters, position, controller) => {
            world.create_entity(parameters, position, controller);
            Ok(())
        }
        Input::Command(action) => world.submit(action),
    }
}

/// The case `number`, with `check` called before and after each input.
fn play(number: u64, mut check: impl FnMut(&World, Input, &World, Result<(), Refused>)) -> Case {
    let mut rng = Rng::new(number);
    let seed = rng.next_u64();
    let speed = Speed::new(if one_in(&mut rng, 2) { 1 } else { 2 });
    let mut world = World::new(seed, speed);
    let mut inputs = Vec::new();
    for _ in 0..below(&mut rng, 6) {
        let creation = any_creation(&mut rng, &world);
        give(&mut world, creation).expect("a creation is never refused");
        inputs.push(creation);
    }
    let created_during_play = one_in(&mut rng, 3);
    let actions = every_action();
    for _ in 0..COMMANDS {
        let input = if created_during_play && one_in(&mut rng, 20) {
            any_creation(&mut rng, &world)
        } else if one_in(&mut rng, 6) {
            Input::Command(actions[below(&mut rng, actions.len())])
        } else {
            let offers = world.offers();
            Input::Command(offers[below(&mut rng, offers.len())].action)
        };
        let before = world.clone();
        let result = give(&mut world, input);
        check(&before, input, &world, result);
        inputs.push(input);
    }
    Case {
        seed,
        speed,
        inputs,
        world,
    }
}

/// Runs `property` on every case, and fails with every case that panicked:
/// a violated invariant of the world, or a failed assertion.
fn on_every_case(property: impl Fn(u64)) {
    let failed: Vec<(u64, String)> = (0..CASES)
        .filter_map(|number| {
            panic::catch_unwind(AssertUnwindSafe(|| property(number)))
                .err()
                .map(|panic| {
                    let message = panic
                        .downcast_ref::<String>()
                        .cloned()
                        .or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_owned()))
                        .unwrap_or_default();
                    (number, message)
                })
        })
        .collect();
    assert!(
        failed.is_empty(),
        "{} of {CASES} cases fail: {failed:#?}",
        failed.len()
    );
}

/// The attacks of `world`, in order: the attacker, and whether it hit.
fn attacks(world: &World) -> Vec<(EntityId, bool)> {
    world
        .perceived_changes()
        .iter()
        .filter_map(|change| match change.kind {
            ChangeKind::Act(Outcome::Hit(_)) => Some((change.entity, true)),
            ChangeKind::Act(Outcome::Missed(_)) => Some((change.entity, false)),
            _ => None,
        })
        .collect()
}

/// ADR 0001, point 4: the seed and the inputs of a world give its state.
/// A second world given the same inputs, the refused commands included, is
/// equal to the first, with its perceived changes and its command log.
#[test]
fn the_same_seed_and_inputs_give_the_same_world() {
    on_every_case(|number| {
        let case = play(number, |_, _, _, _| {});
        let mut replay = World::new(case.seed, case.speed);
        for &input in &case.inputs {
            // A refusal replays as a refusal: only the end state is compared.
            let _ = give(&mut replay, input);
        }
        assert_eq!(replay, case.world);
    });
}

/// R10, ADR 0006, clause 6: a refused command changes nothing: no state, no
/// clock, no perceived change, no draw count.
#[test]
fn a_refused_command_changes_nothing() {
    on_every_case(|number| {
        play(number, |before, input, after, result| {
            if result == Err(Refused) {
                assert_eq!(before, after, "{input:?}");
            }
        });
    });
}

/// R14: the offers are the actions the rules accept, no more and no fewer.
/// An offered action is never refused; an action that is not offered is
/// refused.
#[test]
fn a_command_is_accepted_exactly_when_it_is_offered() {
    on_every_case(|number| {
        play(number, |before, input, _, result| {
            let Input::Command(action) = input else {
                return;
            };
            let offered = before.offers().iter().any(|offer| offer.action == action);
            assert_eq!(result.is_ok(), offered, "{action:?}");
        });
    });
}

/// R1, R17: the clock never runs back, and the perceived changes are
/// stamped in order, none after the clock.
#[test]
fn time_never_runs_back() {
    on_every_case(|number| {
        let case = play(number, |before, _, after, _| {
            assert!(before.clock() <= after.clock());
        });
        let times: Vec<Time> = case
            .world
            .perceived_changes()
            .iter()
            .map(|change| change.time)
            .collect();
        assert!(times.is_sorted());
        assert!(times.last().is_none_or(|&last| last <= case.world.clock()));
    });
}

/// R13, A7, A8: after every input, no two entities hold one tile, each
/// stands on a floor tile, and the awaited character has at least one hit
/// point and no more than its maximum.
#[test]
fn every_entity_stands_alone_on_floor_with_hit_points() {
    on_every_case(|number| {
        play(number, |_, _, world, _| {
            let awaited = world.awaited();
            let snapshot = perception::snapshot(world, awaited);
            let width = usize::try_from(snapshot.width).expect("a width fits");
            let mut tiles: Vec<(u32, u32)> = Vec::new();
            for entity in &snapshot.entities {
                let TilePosition { x, y, .. } = entity.position;
                let index = usize::try_from(y).expect("a row fits") * width
                    + usize::try_from(x).expect("a column fits");
                assert_eq!(snapshot.terrain[index], Terrain::Floor, "{entity:?}");
                assert!(!tiles.contains(&(x, y)), "two entities at ({x}, {y})");
                tiles.push((x, y));
                if entity.entity == awaited {
                    let PerceivedHealth::HitPoints { current, max } = entity.health else {
                        panic!("{awaited:?} does not perceive its own hit points");
                    };
                    assert!(1 <= current && current <= max);
                }
            }
        });
    });
}

/// ADR 0006, clauses 3 and 4: every hit and miss of a run is the keyed draw
/// of its attacker for the purpose attack, at the index that counts the
/// earlier attacks of that attacker, recomputed here from the seed alone.
/// The saved count of each attacker is the number of its attacks: no key is
/// consumed twice and none is skipped.
#[test]
fn every_attack_is_the_keyed_draw_of_its_attacker() {
    on_every_case(|number| {
        let case = play(number, |_, _, _, _| {});
        let mut counts: Vec<(EntityId, u64)> = Vec::new();
        for (attacker, hit) in attacks(&case.world) {
            let position = counts.iter().position(|&(entity, _)| entity == attacker);
            let position = position.unwrap_or_else(|| {
                counts.push((attacker, 0));
                counts.len() - 1
            });
            let index = counts[position].1;
            let drawn = draw::draw(case.seed, Purpose::Attack, attacker, index);
            assert_eq!(
                hit,
                draw::below(drawn, PERCENT) < HIT_CHANCE,
                "attack {index} of {attacker:?}"
            );
            counts[position].1 = index + 1;
        }
        for (attacker, count) in counts {
            assert_eq!(
                case.world.draw_count(attacker, Purpose::Attack),
                count,
                "{attacker:?}"
            );
        }
    });
}

/// ADR 0001, point 4: the accepted commands alone replay a world: a refused
/// command is no input. Holds when no entity is created during play; with
/// one, the command log misses an input (issue #40).
#[test]
fn the_command_log_replays_a_world_without_creations_during_play() {
    on_every_case(|number| {
        let case = play(number, |_, _, _, _| {});
        let start = case
            .inputs
            .iter()
            .take_while(|input| matches!(input, Input::Create(..)));
        let created_during_play = case
            .inputs
            .iter()
            .skip_while(|input| matches!(input, Input::Create(..)))
            .any(|input| matches!(input, Input::Create(..)));
        if created_during_play {
            return;
        }
        let mut replay = World::new(case.seed, case.speed);
        for &creation in start {
            give(&mut replay, creation).expect("a creation is never refused");
        }
        for &action in case.world.command_log() {
            assert_eq!(replay.submit(action), Ok(()), "{action:?}");
        }
        assert_eq!(replay, case.world);
    });
}
