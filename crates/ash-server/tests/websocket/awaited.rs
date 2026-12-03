//! The turn of the awaited character as the server sends it, checked
//! against a replay on the simulation. A test that mounts it mounts
//! `action.rs` too.

use ash_core::entity::EntityId;
use ash_protocol::message::{Action, ServerMessage};
use ash_sim::world::World;

use crate::action;

/// `message` must be the turn of `character` at the time of `replay`,
/// offering what the simulation offers (R9, R14).
pub fn turn_of(message: &Option<ServerMessage>, replay: &World, character: EntityId) {
    let Some(ServerMessage::Awaited {
        time,
        entity,
        offers,
        ..
    }) = message
    else {
        panic!("expected the character's turn, got {message:?}");
    };
    assert_eq!((*time, *entity), (replay.clock(), character));
    let parts: Vec<(Action, u64)> = offers
        .iter()
        .map(|offer| (offer.action, offer.cost.units()))
        .collect();
    let expected: Vec<(Action, u64)> = replay
        .offers()
        .into_iter()
        .map(|offer| (action::to_wire(offer.action), offer.cost.units()))
        .collect();
    assert_eq!(parts, expected);
}
