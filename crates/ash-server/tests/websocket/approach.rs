//! The walk of a character to the hostile creature, for the tests that
//! keep a character next to it until it dies.

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_protocol::message::Action;
use ash_sim::action::Action as SimAction;
use ash_sim::world::World;

/// The offered move that brings `driven` closest to `hostile`; a wait once
/// it stands next to it, or when no move is offered.
pub fn toward_the_hostile(world: &World, driven: EntityId, hostile: EntityId) -> Action {
    let from = world.position(driven);
    let target = world.position(hostile);
    let distance = |position: TilePosition| {
        position
            .x
            .abs_diff(target.x)
            .max(position.y.abs_diff(target.y))
    };
    if distance(from) == 1 {
        return Action::Wait;
    }
    world
        .offers()
        .into_iter()
        .filter_map(|offer| match offer.action {
            SimAction::Move(direction) => Some(direction),
            SimAction::Wait | SimAction::Attack(_) => None,
        })
        .min_by_key(|&direction| distance(from.step(direction)))
        .map_or(Action::Wait, Action::Move)
}
