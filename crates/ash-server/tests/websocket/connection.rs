//! The client's side of a player connection, for every test that speaks
//! `ash-protocol` to a server over WebSocket. One copy, so that a change
//! of the handshake or of the read timeout reaches every test.

use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use ash_protocol::message::{ClientMessage, ResumeToken};
use tungstenite::{Message, WebSocket};

pub type Socket = WebSocket<TcpStream>;

/// Connects with `token`, having received `received` perceived changes of
/// its world.
pub fn connect(address: SocketAddr, token: ResumeToken, received: u64) -> Socket {
    let stream = TcpStream::connect(address).expect("the server accepts");
    // A missing reply fails the test instead of hanging it.
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .expect("a read timeout");
    let (mut socket, _) =
        tungstenite::client(format!("ws://{address}/"), stream).expect("a WebSocket handshake");
    send(&mut socket, ClientMessage::Hello { token, received });
    socket
}

pub fn send(socket: &mut Socket, message: ClientMessage) {
    socket
        .send(Message::binary(message.encode()))
        .expect("the server reads");
}
