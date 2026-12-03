//! Throwaway experiment: one random run of a world, reduced to a 64-bit
//! digest. `cargo run --release` prints the digests of the native build;
//! `digest.mjs` prints those of the wasm32 build. Equal digests on a 64-bit
//! and a 32-bit target say that no rule depends on the width of `usize`.
//!
//! The generator is the one of `crates/ash-sim/tests/any_run.rs`, shortened.

use ash_core::entity::Speed;
use ash_core::rng::Rng;
use ash_core::tile::{Direction, Terrain, TilePosition};
use ash_sim::action::Action;
use ash_sim::controller::Controller;
use ash_sim::perception;
use ash_sim::regard::Regard;
use ash_sim::species::Species;
use ash_sim::world::World;

const COMMANDS: usize = 120;

const SPECIES: [Species; 3] = [
    Species::Character,
    Species::BeingHostileByNature,
    Species::NeutralCreature,
];

fn below(rng: &mut Rng, n: usize) -> usize {
    (rng.next_u64() % n as u64) as usize
}

fn one_in(rng: &mut Rng, n: usize) -> bool {
    below(rng, n) == 0
}

fn free_floor(world: &World) -> Vec<TilePosition> {
    let snapshot = perception::snapshot(world, world.awaited());
    let held: Vec<TilePosition> = snapshot.entities.iter().map(|e| e.position).collect();
    let width = snapshot.width as usize;
    snapshot
        .terrain
        .iter()
        .enumerate()
        .filter(|&(_, &terrain)| terrain == Terrain::Floor)
        .map(|(index, _)| TilePosition {
            x: (index % width) as u32,
            y: (index / width) as u32,
            z: 0,
        })
        .filter(|tile| !held.contains(tile))
        .collect()
}

fn create(rng: &mut Rng, world: &mut World) {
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
    world.create_entity(parameters, tiles[below(rng, tiles.len())], controller);
}

/// The world of the case `number` after its run.
pub fn run(number: u64) -> World {
    let mut rng = Rng::new(number);
    let seed = rng.next_u64();
    let speed = Speed::new(if one_in(&mut rng, 2) { 1 } else { 2 });
    let mut world = World::new(seed, speed);
    for _ in 0..below(&mut rng, 6) {
        create(&mut rng, &mut world);
    }
    let created_during_play = one_in(&mut rng, 3);
    let actions: Vec<Action> = core::iter::once(Action::Wait)
        .chain(Direction::ALL.map(Action::Move))
        .chain(Direction::ALL.map(Action::Attack))
        .collect();
    for _ in 0..COMMANDS {
        if created_during_play && one_in(&mut rng, 20) {
            create(&mut rng, &mut world);
        } else if one_in(&mut rng, 6) {
            let _ = world.submit(actions[below(&mut rng, actions.len())]);
        } else {
            let offers = world.offers();
            let _ = world.submit(offers[below(&mut rng, offers.len())].action);
        }
    }
    world
}

/// FNV-1a over the debug form of the world: every field, the perceived
/// changes and the command log included.
pub fn digest_of(number: u64) -> u64 {
    let text = format!("{:?}", run(number));
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The export the wasm32 build offers to `digest.mjs`.
#[unsafe(no_mangle)]
pub extern "C" fn digest(number: u64) -> u64 {
    digest_of(number)
}
