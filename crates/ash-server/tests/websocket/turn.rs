//! The perceived changes the server sends in a row, for the tests that read
//! them apart from the message that follows them. A test that mounts it
//! mounts `connection.rs` and `message.rs` too.

use ash_protocol::message::{PerceivedChange, ServerMessage};

use crate::connection::Socket;
use crate::message::receive;

/// The perceived changes the server sends in a row, then the message after
/// them.
pub fn receive_turn(socket: &mut Socket) -> (Vec<PerceivedChange>, Option<ServerMessage>) {
    let mut changes = Vec::new();
    loop {
        match receive(socket) {
            Some(ServerMessage::Perceived(change)) => changes.push(change),
            other => return (changes, other),
        }
    }
}
