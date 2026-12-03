//! What a viewer perceives of an entity it must perceive.

use ash_core::entity::EntityId;
use ash_sim::perception::PerceivedEntity;
use ash_sim::world::World;

/// What `viewer` perceives of `entity`, which is in the world.
pub fn perceived(world: &World, viewer: EntityId, entity: EntityId) -> PerceivedEntity {
    world
        .snapshot(viewer)
        .entities
        .into_iter()
        .find(|perceived| perceived.entity == entity)
        .unwrap_or_else(|| panic!("{viewer:?} does not perceive {entity:?}"))
}
