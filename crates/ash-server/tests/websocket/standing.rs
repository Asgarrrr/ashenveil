//! Where an entity stands on the simulation, for the tests that plan a
//! session by following an entity until it dies.

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_sim::world::World;

/// Where the characters of `world` perceive `entity`; `None` once it died
/// and left the world (A8).
pub fn standing(world: &World, entity: EntityId) -> Option<TilePosition> {
    ash_sim::perception::snapshot(world, world.awaited())
        .entities
        .iter()
        .find(|perceived| perceived.entity == entity)
        .map(|perceived| perceived.position)
}
