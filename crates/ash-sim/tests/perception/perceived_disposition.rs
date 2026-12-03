//! The disposition a viewer perceives of an entity it must perceive.
//! `disposition.rs` holds the one that allows it not to.

use ash_core::entity::EntityId;
use ash_sim::perception::{self, Disposition};
use ash_sim::world::World;

/// The disposition that `viewer` perceives of `entity`.
pub fn disposition(world: &World, viewer: EntityId, entity: EntityId) -> Option<Disposition> {
    perception::snapshot(world, viewer)
        .entities
        .into_iter()
        .find(|perceived| perceived.entity == entity)
        .unwrap_or_else(|| panic!("{viewer:?} does not perceive {entity:?}"))
        .disposition
}
