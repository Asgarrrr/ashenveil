//! Throwaway experiment: pillar 2 says that an event resolved far from the
//! player keeps the odds it has under their eyes. This program resolves a
//! duel twice on the same seed:
//!
//! - fine: the full simulation, on the map, through `World::submit`;
//! - coarse: a loop over two fighters with no map, no perception and no
//!   scheduler, which reads the same keyed draws (ADR 0006).
//!
//! Part 1 compares the two blow by blow when the fighters start adjacent.
//! Part 2 measures what the coarse loop cannot know: who strikes first when
//! the creature has to approach.
//!
//! The coarse loop copies three numbers of `ash_sim::combat` and
//! `ash_sim::action`, which are private there: hit chance 70, damage 3,
//! base cost 100.

use core::num::NonZeroU64;

use ash_core::draw::{self, Purpose};
use ash_core::entity::{EntityId, Speed};
use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::perception::{ChangeKind, Outcome};
use ash_sim::species::Species;
use ash_sim::world::World;

const SEEDS: u64 = 1000;
const HIT_CHANCE: u64 = 70;
const DAMAGE: u32 = 3;
const ATTACK_COST: u64 = 100;
const PERCENT: NonZeroU64 = NonZeroU64::new(100).unwrap();

/// One blow: when, by whom, and whether it hit.
type Blow = (u64, EntityId, bool);

/// One fighter of the coarse loop: no position, no perception.
#[derive(Clone, Copy)]
struct Fighter {
    id: EntityId,
    hit_points: u32,
    speed: u64,
    /// When it strikes next, and its rank among the fighters due then.
    due: (u64, u64),
    /// Its next index for the purpose attack.
    attacks: u64,
}

/// The duel of two fighters that only strike each other, until one dies:
/// its blows, and the fighter that died.
fn coarse(seed: u64, mut fighters: [Fighter; 2]) -> (Vec<Blow>, EntityId) {
    let mut blows = Vec::new();
    let mut rank = 2;
    loop {
        let striker = if fighters[0].due <= fighters[1].due {
            0
        } else {
            1
        };
        let target = 1 - striker;
        let Fighter {
            id, due, attacks, ..
        } = fighters[striker];
        let drawn = draw::draw(seed, Purpose::Attack, id, attacks);
        let hit = draw::below(drawn, PERCENT) < HIT_CHANCE;
        blows.push((due.0, id, hit));
        fighters[striker].attacks += 1;
        if hit {
            fighters[target].hit_points = fighters[target].hit_points.saturating_sub(DAMAGE);
            if fighters[target].hit_points == 0 {
                return (blows, fighters[target].id);
            }
        }
        fighters[striker].due = (due.0 + ATTACK_COST / fighters[striker].speed, rank);
        rank += 1;
    }
}

fn at(x: u32, y: u32) -> TilePosition {
    TilePosition { x, y, z: 0 }
}

/// The direction from `from` to the neighboring tile `to`, if it is one.
fn toward(from: TilePosition, to: TilePosition) -> Option<Direction> {
    Direction::ALL
        .into_iter()
        .find(|&direction| from.step(direction) == to)
}

/// The blows of `world` up to its first death, and the entity that died.
fn blows_of(world: &World) -> (Vec<Blow>, Option<EntityId>) {
    let mut blows = Vec::new();
    for change in world.perceived_changes() {
        match change.kind {
            ChangeKind::Act(Outcome::Hit(_)) => {
                blows.push((change.time.units(), change.entity, true));
            }
            ChangeKind::Act(Outcome::Missed(_)) => {
                blows.push((change.time.units(), change.entity, false));
            }
            ChangeKind::Death => return (blows, Some(change.entity)),
            _ => {}
        }
    }
    (blows, None)
}

/// The full simulation: a character at its start tile and a being hostile
/// by nature `distance` tiles east of it. The character strikes the
/// creature when it stands next to it, and waits otherwise.
fn fine(
    seed: u64,
    character_speed: u64,
    creature_speed: u64,
    distance: u32,
) -> (World, EntityId, EntityId) {
    let mut world = World::new(seed, Speed::new(character_speed));
    let character = world.awaited();
    let start = world.position(character);
    let creature = world.create_entity(
        Species::BeingHostileByNature
            .parameters()
            .with_speed(Speed::new(creature_speed)),
        at(start.x + distance, start.y),
        Controller::Simulation,
    );
    for _ in 0..10_000 {
        if !world.is_embodied(character) || !world.is_embodied(creature) {
            break;
        }
        let action = toward(world.position(character), world.position(creature))
            .map_or(Action::Wait, Action::Attack);
        world
            .submit(action)
            .expect("a wait or an attack on a neighbor");
    }
    (world, character, creature)
}

fn main() {
    println!("Part 1: adjacent fighters, coarse loop against full simulation");
    println!("speeds (character, creature) | seeds | same blows and same death");
    for (character_speed, creature_speed) in [(1, 1), (1, 2), (2, 1), (2, 2)] {
        let mut same = 0;
        for seed in 0..SEEDS {
            let (world, character, creature) = fine(seed, character_speed, creature_speed, 1);
            let (fine_blows, fine_dead) = blows_of(&world);
            let fighters = [
                Fighter {
                    id: character,
                    hit_points: 10,
                    speed: character_speed,
                    due: (0, 0),
                    attacks: 0,
                },
                Fighter {
                    id: creature,
                    hit_points: 6,
                    speed: creature_speed,
                    due: (0, 1),
                    attacks: 0,
                },
            ];
            let (coarse_blows, coarse_dead) = coarse(seed, fighters);
            if fine_blows == coarse_blows && fine_dead == Some(coarse_dead) {
                same += 1;
            }
        }
        println!("({character_speed}, {creature_speed}) | {SEEDS} | {same}");
    }

    println!();
    println!("Part 2: the creature approaches, both at speed 1");
    println!("start distance | character wins (fine) | first blow by the character (fine)");
    for distance in 1..=5 {
        let (mut wins, mut first) = (0, 0);
        for seed in 0..SEEDS {
            let (world, character, creature) = fine(seed, 1, 1, distance);
            let (blows, dead) = blows_of(&world);
            if dead == Some(creature) {
                wins += 1;
            }
            if blows
                .first()
                .is_some_and(|&(_, striker, _)| striker == character)
            {
                first += 1;
            }
        }
        println!("{distance} | {wins} of {SEEDS} | {first} of {SEEDS}");
    }
    println!("coarse loop, who is due first | character wins");
    for (label, character_rank, creature_rank) in [("the character", 0, 1), ("the creature", 1, 0)]
    {
        let mut wins = 0;
        for seed in 0..SEEDS {
            let fighters = [
                Fighter {
                    id: EntityId::new(0),
                    hit_points: 10,
                    speed: 1,
                    due: (0, character_rank),
                    attacks: 0,
                },
                Fighter {
                    id: EntityId::new(1),
                    hit_points: 6,
                    speed: 1,
                    due: (0, creature_rank),
                    attacks: 0,
                },
            ];
            let (_, dead) = coarse(seed, fighters);
            if dead == EntityId::new(1) {
                wins += 1;
            }
        }
        println!("{label} | {wins} of {SEEDS}");
    }
}
