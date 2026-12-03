//! The walk of the awaited character to a target tile, which stops next
//! to it. A test that mounts it mounts `chase.rs` too.

use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::world::World;

use crate::chase::chase;

/// The direction from the awaited character to `target` when it stands
/// next to it.
pub fn direction_to(world: &World, target: TilePosition) -> Option<Direction> {
    let from = world.position(world.awaited());
    Direction::ALL
        .into_iter()
        .find(|&direction| from.step(direction) == target)
}

/// `chase` of `target`, which waits once the awaited character stands next
/// to it.
pub fn move_toward(world: &World, target: TilePosition) -> Action {
    if direction_to(world, target).is_some() {
        return Action::Wait;
    }
    chase(world, target)
}
