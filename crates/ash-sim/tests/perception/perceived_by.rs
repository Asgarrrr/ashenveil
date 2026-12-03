//! The changes one character perceived.

use ash_core::entity::EntityId;
use ash_sim::perception::PerceivedChange;
use ash_sim::world::World;

/// The changes `character` perceived, in order (D5).
pub fn perceived_by(world: &World, character: EntityId) -> Vec<PerceivedChange> {
    world.perceived_changes_of(character).collect()
}
