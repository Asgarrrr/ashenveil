//! The chase of a target tile by the awaited character, for the tests
//! that walk a character to a creature across the map.

use ash_core::tile::TilePosition;
use ash_sim::action::Action;
use ash_sim::world::World;

/// The offered move that brings the awaited character closest to `target`:
/// the move onto its tile once adjacent. A wait when no move is offered.
pub fn chase(world: &World, target: TilePosition) -> Action {
    let from = world.position(world.awaited());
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
            Action::Move(direction) => Some(direction),
            Action::Wait | Action::Attack(_) => None,
        })
        .min_by_key(|&direction| distance(from.step(direction)))
        .map_or(Action::Wait, Action::Move)
}
