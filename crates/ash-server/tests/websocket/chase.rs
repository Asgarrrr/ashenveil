//! The chase of a target on the simulation, for the tests that plan a
//! session where the character walks to a creature.

use ash_core::tile::TilePosition;
use ash_sim::action::Action as SimAction;
use ash_sim::world::World;

/// The move `world` offers that brings `from` closest to `target`: the move
/// onto its tile once adjacent. A wait when no move is offered.
pub fn chase(world: &World, from: TilePosition, target: TilePosition) -> SimAction {
    let distance = |position: TilePosition| {
        position
            .x
            .abs_diff(target.x)
            .max(position.y.abs_diff(target.y))
    };
    world
        .offers()
        .into_iter()
        .filter_map(|offer| match offer.action {
            SimAction::Move(direction) => Some(direction),
            SimAction::Wait | SimAction::Attack(_) => None,
        })
        .min_by_key(|&direction| distance(from.step(direction)))
        .map_or(SimAction::Wait, SimAction::Move)
}
