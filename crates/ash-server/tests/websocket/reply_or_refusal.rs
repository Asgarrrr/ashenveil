//! One reply of the server, read whole, for the tests where a reply can
//! also end with a refusal. A test that mounts it mounts `connection.rs`
//! and `message.rs` too.

use ash_protocol::message::ServerMessage;

use crate::connection::Socket;
use crate::message::receive;

/// Every message of one greeting or one reply: up to the turn of the
/// client's character or a refusal, both included. An ended connection or
/// bytes that do not decode end it early.
pub fn reply(socket: &mut Socket) -> Vec<ServerMessage> {
    let mut messages = Vec::new();
    loop {
        match receive(socket) {
            Some(message @ (ServerMessage::Awaited { .. } | ServerMessage::Refused)) => {
                messages.push(message);
                return messages;
            }
            Some(message) => messages.push(message),
            None => return messages,
        }
    }
}
