//! A world of the character, the hostile creature and the neutral one at
//! their start tiles of the old room, for the tests where the character
//! hunts the creatures. A test that mounts it mounts `tile.rs` too.

use ash_core::entity::{EntityId, Speed};
use ash_sim::controller::Controller;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

use crate::tile::at;

/// The speed of the hunting character.
const CHARACTER_SPEED: u64 = 2;

/// The character, created first, then a hostile creature at (7, 4) and a
/// neutral one at (1, 4), with the parameters of their species. The
/// hostile creature acts at speed 1 and the neutral one at speed 2 (R6,
/// C34). The hostile creature strikes the character (A13, C25).
pub fn world_with_creatures(seed: u64) -> (World, EntityId, [EntityId; 2]) {
    let (setup, character, creatures) = setup_with_creatures(seed);
    (setup.start(), character, creatures)
}

/// The setup of `world_with_creatures`, before its first turn, for a test
/// that creates one more entity.
pub fn setup_with_creatures(seed: u64) -> (Setup, EntityId, [EntityId; 2]) {
    let mut setup = Setup::new(seed, Speed::new(CHARACTER_SPEED));
    let character = setup.awaited();
    let creatures = [
        (Species::BeingHostileByNature, at(7, 4)),
        (Species::NeutralCreature, at(1, 4)),
    ]
    .map(|(species, start)| {
        setup.create_entity(species.parameters(), start, Controller::Simulation)
    });
    (setup, character, creatures)
}
