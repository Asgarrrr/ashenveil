//! Where an entity stands, for the tests that follow an entity until it
//! dies.

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_sim::perception;
use ash_sim::world::World;

/// Where the awaited character perceives `entity`; `None` once it died and
/// left the world (A8).
pub fn standing(world: &World, entity: EntityId) -> Option<TilePosition> {
    perception::snapshot(world, world.awaited())
        .entities
        .iter()
        .find(|perceived| perceived.entity == entity)
        .map(|perceived| perceived.position)
}
