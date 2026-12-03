//! The disposition a viewer perceives of a creature, for the tests where
//! the viewer may not perceive it. `perceived_disposition.rs` holds the
//! one that requires it.

use ash_core::entity::EntityId;
use ash_sim::perception::{self, Disposition};
use ash_sim::world::World;

/// The disposition `viewer` perceives of `creature` (A4); `None` too when
/// it does not perceive it.
pub fn disposition(world: &World, viewer: EntityId, creature: EntityId) -> Option<Disposition> {
    perception::snapshot(world, viewer)
        .entities
        .iter()
        .find(|perceived| perceived.entity == creature)
        .and_then(|perceived| perceived.disposition)
}
