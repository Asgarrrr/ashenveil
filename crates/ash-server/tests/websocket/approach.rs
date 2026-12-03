//! The walk of a character to the hostile creature, for the tests that
//! keep a character next to it until it dies. A test that mounts it mounts
//! `action.rs` and `chase.rs` too.

use ash_core::entity::EntityId;
use ash_protocol::message::Action;
use ash_sim::world::World;

use crate::action::to_wire;
use crate::chase::chase;

/// `chase` of `hostile` by `driven`, the awaited character; a wait once it
/// stands next to it.
pub fn toward_the_hostile(world: &World, driven: EntityId, hostile: EntityId) -> Action {
    let from = world.position(driven);
    let target = world.position(hostile);
    if from.x.abs_diff(target.x).max(from.y.abs_diff(target.y)) == 1 {
        return Action::Wait;
    }
    to_wire(chase(world, from, target))
}
