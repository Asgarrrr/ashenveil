//! A duel of two entities side by side, for the tests that strike one body
//! and read what it shows. A test that mounts it mounts
//! `perception/perceived.rs` too.

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::TilePosition;
use ash_sim::controller::Controller;
use ash_sim::perception::{OwnHealth, PerceivedHealth};
use ash_sim::species::{Parameters, Species};
use ash_sim::world::{Setup, World};

use crate::perceived::perceived;

/// The tile east of the start tile, where the target of every duel stands.
pub const TARGET_TILE: TilePosition = TilePosition { x: 2, y: 1, z: 0 };

/// R6: the speed of an attacker that strikes ten times faster than its
/// target acts, so several wounds open and the target heals nothing between
/// two blows.
pub const STRIKER_SPEED: u64 = 10;

/// Two entities side by side, both under a player's controller so that
/// neither acts on its own: the attacker on the start tile of every world,
/// and a target of `species` east of it. The test drives every turn.
pub fn duel(
    seed: u64,
    attacker_speed: u64,
    species: Species,
    target_speed: u64,
) -> (World, EntityId, EntityId) {
    duel_with(
        seed,
        attacker_speed,
        species.parameters().with_speed(Speed::new(target_speed)),
    )
}

/// The same duel, its target created from `parameters`: a test that needs a
/// body plan or a healing time no species pairs with its speed authors them
/// (C2).
pub fn duel_with(
    seed: u64,
    attacker_speed: u64,
    parameters: Parameters,
) -> (World, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(attacker_speed));
    let attacker = setup.awaited();
    let target = setup.create_entity(parameters, TARGET_TILE, Controller::Player);
    (setup.start(), attacker, target)
}

/// The attacker of every duel. Ids do not depend on the seed, so a predicate
/// on the draws of the attacker reads it before its world exists.
pub fn attacker_of_a_duel() -> EntityId {
    let (_, attacker, _) = duel(0, 1, Species::Character, 1);
    attacker
}

/// B33: the numbers of the body of `entity`, which only its own controller
/// receives (R18). Test evidence, as the offers of a creature are.
pub fn own(world: &World, entity: EntityId) -> OwnHealth {
    match perceived(world, entity, entity).health {
        PerceivedHealth::Own(own) => own,
        PerceivedHealth::Sensed(_) => panic!("{entity:?} reads no numbers of its own"),
    }
}
