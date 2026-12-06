//! The hunt of a target by the awaited character: strike it when it stands
//! next to it, chase it otherwise. A test that mounts it mounts `chase.rs`
//! too.

use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::world::World;

use crate::chase::chase;

/// The attack toward `target` once it stands next to the awaited character
/// and that attack is offered (A3, R9); otherwise `chase`. A diagonal across
/// a wall corner is adjacent and still refused (R11), so the offers decide,
/// never the adjacency alone.
pub fn strike_or_chase(world: &World, target: TilePosition) -> Action {
    let from = world.position(world.awaited());
    let offered: Vec<Action> = world
        .offers()
        .into_iter()
        .map(|offer| offer.action)
        .collect();
    Direction::ALL
        .into_iter()
        .filter(|&direction| from.step(direction) == target)
        .map(Action::attack)
        .find(|attack| offered.contains(attack))
        .unwrap_or_else(|| chase(world, target))
}
