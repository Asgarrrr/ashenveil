//! The deaths the characters perceived.

use ash_core::entity::EntityId;
use ash_sim::perception::ChangeKind;
use ash_sim::world::World;

/// The entities whose death the characters perceived, in order.
pub fn deaths(world: &World) -> Vec<EntityId> {
    world
        .perceived_changes()
        .iter()
        .filter(|change| change.kind == ChangeKind::Death)
        .map(|change| change.entity)
        .collect()
}
