//! The perceived changes of a character on the simulation, as the server
//! must send them, for the tests that replay a session on the simulation.
//! A test that mounts it mounts `change.rs` too.

use ash_core::entity::EntityId;
use ash_protocol::message::PerceivedChange;
use ash_sim::world::World;

use crate::change;

/// The changes `character` perceived on `world` after the first `seen`, as
/// the server must send them to its controller (D11).
pub fn changes_since(world: &World, character: EntityId, seen: usize) -> Vec<PerceivedChange> {
    world
        .perceived_changes_of(character)
        .skip(seen)
        .map(change::to_wire)
        .collect()
}
