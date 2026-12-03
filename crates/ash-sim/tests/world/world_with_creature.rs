//! A world of the character and one neutral creature, for the tests of the
//! creature alone.

use ash_core::entity::{EntityId, Speed};
use ash_core::tile::TilePosition;
use ash_sim::controller::Controller;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

/// The character, created first, and a neutral creature of speed 2 (R6)
/// at `start`.
pub fn world_with_creature(seed: u64, start: TilePosition) -> (World, EntityId, EntityId) {
    let mut world = Setup::new(seed, Speed::new(1));
    let character = world.awaited();
    let creature = world.create_entity(
        Species::NeutralCreature.parameters(),
        start,
        Controller::Simulation,
    );
    (world.start(), character, creature)
}
