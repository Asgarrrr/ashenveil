//! A message from the server, read one at a time, for the tests that check
//! what the server sends. A test that mounts it mounts `connection.rs` too.

use ash_protocol::message::ServerMessage;
use tungstenite::Message;

use crate::connection::Socket;

/// The next message from the server; `None` when the connection ended, the
/// read timed out, or the bytes do not decode.
pub fn receive(socket: &mut Socket) -> Option<ServerMessage> {
    loop {
        match socket.read() {
            Ok(Message::Binary(bytes)) => return ServerMessage::decode(&bytes).ok(),
            Ok(Message::Ping(_) | Message::Pong(_) | Message::Frame(_)) => {}
            Ok(Message::Text(_) | Message::Close(_)) | Err(_) => return None,
        }
    }
}
