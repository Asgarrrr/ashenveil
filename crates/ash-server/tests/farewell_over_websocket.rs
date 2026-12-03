//! A farewell and the close frame after it reach their client, even when
//! the client sent bytes that the server never read. Closing a socket with
//! unread received bytes resets the connection (Linux: RFC 2525, section
//! 2.17), and the reset discards what the server has not sent yet. The
//! client must still read the farewell, `Quarantined` at the end of a
//! faulty world or `ControllerTaken` at a takeover (R20), then the close
//! frame.

use std::io::Write;
use std::net::{SocketAddr, TcpListener};
use std::thread;

use ash_core::entity::EntityId;
use ash_protocol::message::{Action, ClientMessage, ResumeToken, ServerMessage};
use tungstenite::Message;

use connection::{Socket, connect};
use message::receive;
use server::start_server;

#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/server.rs"]
mod server;

/// Its world faults at its first accepted command, whatever its seed.
const FAULTY: ResumeToken = ResumeToken(2);

/// More bytes than the server reads at once, so some stay unread when it
/// ends the connection.
const UNREAD: usize = 8 << 20;

/// The header of a masked binary frame that announces `length` payload
/// bytes, as a client writes it. Its zero mask leaves the payload as is.
fn header(length: usize) -> Vec<u8> {
    let length = u64::try_from(length).expect("a frame length");
    let mut header = vec![0x82, 0x80 | 127];
    header.extend(length.to_be_bytes());
    header.extend([0; 4]);
    header
}

/// A frame that announces one byte more than it carries: the server never
/// completes it.
fn unfinished_frame() -> Vec<u8> {
    let mut bytes = header(UNREAD + 1);
    bytes.resize(bytes.len() + UNREAD, 0);
    bytes
}

/// Writes `bytes` to the stream of `socket` on a thread of its own, which
/// the test never joins: a server that stops reading blocks it for good.
fn write_behind(socket: &Socket, bytes: Vec<u8>) {
    let mut stream = socket.get_ref().try_clone().expect("a clone of the stream");
    thread::spawn(move || {
        // The server may reset the connection before the last byte.
        let _ = stream.write_all(&bytes);
    });
}

/// Reads the greeting up to the pending turn; returns the awaited entity.
fn awaited(socket: &mut Socket) -> EntityId {
    loop {
        match receive(socket) {
            Some(ServerMessage::Awaited { entity, .. }) => return entity,
            Some(_) => {}
            None => panic!("the greeting ended before the pending turn"),
        }
    }
}

/// The next message is `farewell`, and the close frame follows it.
fn assert_farewell(socket: &mut Socket, farewell: &ServerMessage) {
    assert_eq!(receive(socket).as_ref(), Some(farewell));
    match socket.read() {
        Ok(Message::Close(_)) => {}
        other => panic!("expected the close frame after {farewell:?}, got {other:?}"),
    }
}

fn start_faulty_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve_with_fault(listener, FAULTY));
    address
}

#[test]
fn a_quarantined_client_reads_its_farewell_past_the_bytes_the_server_left_unread() {
    let address = start_faulty_server();
    let mut socket = connect(address, FAULTY, 0);
    let entity = awaited(&mut socket);
    // The command that faults the world, then a frame the server never
    // reads, in one write: their bytes are on their way before the server
    // ends the connection.
    let command = ClientMessage::Command {
        entity,
        action: Action::Wait,
    }
    .encode();
    let length = u8::try_from(command.len()).expect("a short command");
    assert!(length < 126, "the command needs a longer length field");
    let mut bytes = vec![0x82, 0x80 | length, 0, 0, 0, 0];
    bytes.extend(command);
    bytes.extend(unfinished_frame());
    write_behind(&socket, bytes);
    assert_farewell(&mut socket, &ServerMessage::Quarantined);
}

#[test]
fn an_older_connection_reads_its_farewell_past_the_bytes_the_server_left_unread() {
    let address = start_server();
    let token = ResumeToken(5);
    let mut older = connect(address, token, 0);
    awaited(&mut older);
    let mut newer = connect(address, token, 0);
    awaited(&mut newer);
    // The takeover has shut down the read of the older connection: the
    // server reads none of these bytes, whether they arrive before or after
    // it ends that connection.
    write_behind(&older, unfinished_frame());
    assert_farewell(&mut older, &ServerMessage::ControllerTaken);
}
