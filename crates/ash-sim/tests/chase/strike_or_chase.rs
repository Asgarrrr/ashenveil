//! The hunt of a target by the awaited character: strike it when it stands
//! next to it, chase it otherwise. A test that mounts it mounts `chase.rs`
//! too.

use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::world::World;

use crate::chase::chase;

/// The attack toward `target` once it stands next to the awaited character
/// (A3); before that, `chase`.
pub fn strike_or_chase(world: &World, target: TilePosition) -> Action {
    let from = world.position(world.awaited());
    Direction::ALL
        .into_iter()
        .find(|&direction| from.step(direction) == target)
        .map_or_else(|| chase(world, target), Action::Attack)
}
