//! The walk of the awaited character to a target tile, which stops next
//! to it.

use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::world::World;

/// The direction from the awaited character to `target` when it stands
/// next to it.
pub fn direction_to(world: &World, target: TilePosition) -> Option<Direction> {
    let from = world.position(world.awaited());
    Direction::ALL
        .into_iter()
        .find(|&direction| from.step(direction) == target)
}

/// The offered move that brings the awaited character closest to `target`.
/// A wait when no move is offered, or when it stands next to `target`.
pub fn move_toward(world: &World, target: TilePosition) -> Action {
    let from = world.position(world.awaited());
    if direction_to(world, target).is_some() {
        return Action::Wait;
    }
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
