//! One reply of the server, read whole, for the tests where every reply
//! ends with the turn of the client's character. A test that mounts it
//! mounts `connection.rs` and `message.rs` too.

use ash_protocol::message::ServerMessage;

use crate::connection::Socket;
use crate::message::receive;

/// Every message of one greeting or one reply: up to the turn of the
/// client's character, included.
pub fn reply(socket: &mut Socket) -> Vec<ServerMessage> {
    let mut messages = Vec::new();
    loop {
        match receive(socket) {
            Some(message @ ServerMessage::Awaited { .. }) => {
                messages.push(message);
                return messages;
            }
            Some(message) => messages.push(message),
            None => panic!("the server sent {messages:?}, then nothing"),
        }
    }
}
