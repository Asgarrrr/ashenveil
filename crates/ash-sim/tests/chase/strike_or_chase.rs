//! The hunt of a target by the awaited character: strike it when it stands
//! next to it, chase it otherwise.

use ash_core::tile::{Direction, TilePosition};
use ash_sim::action::Action;
use ash_sim::world::World;

/// The attack toward `target` once it stands next to the awaited character
/// (A3); before that, the offered move that brings the character closest. A
/// wait when no move is offered.
pub fn strike_or_chase(world: &World, target: TilePosition) -> Action {
    let from = world.position(world.awaited());
    let distance = |position: TilePosition| {
        position
            .x
            .abs_diff(target.x)
            .max(position.y.abs_diff(target.y))
    };
    if let Some(toward) = Direction::ALL
        .into_iter()
        .find(|&direction| from.step(direction) == target)
    {
        return Action::Attack(toward);
    }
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
