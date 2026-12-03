//! The message that carries a perceived change of the simulation, as the
//! server must send it. A test that mounts it mounts `change.rs` too.

use ash_protocol::message::ServerMessage;
use ash_sim::perception::PerceivedChange;

use crate::change;

pub fn perceived(change: PerceivedChange) -> ServerMessage {
    ServerMessage::Perceived(change::to_wire(change))
}
