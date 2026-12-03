//! The hunt of a target on the simulation, for the tests that plan a
//! session where the character strikes a creature. A test that mounts it
//! mounts `chase.rs` too.

use ash_core::tile::TilePosition;
use ash_sim::action::Action as SimAction;
use ash_sim::world::World;

use crate::chase::chase;

/// The attack `world` offers toward `target`, if any; otherwise `chase`.
pub fn strike_or_chase(world: &World, from: TilePosition, target: TilePosition) -> SimAction {
    world
        .offers()
        .into_iter()
        .map(|offer| offer.action)
        .find(|&action| {
            matches!(action, SimAction::Attack(direction) if from.step(direction) == target)
        })
        .unwrap_or_else(|| chase(world, from, target))
}
