//! A world outlives the connections of its controller (R19); their sockets
//! must not. Each connection that ends closes its socket on the server,
//! even while its world stays hosted. Otherwise each world a token ever
//! started holds one file descriptor, and every accept fails once the
//! process reaches its descriptor limit.

use std::fs;
use std::thread;
use std::time::{Duration, Instant};

use ash_protocol::message::ResumeToken;

use connection::connect;
use message::receive;
use server::start_server;

#[path = "websocket/connection.rs"]
mod connection;
#[path = "websocket/message.rs"]
mod message;
#[path = "websocket/server.rs"]
mod server;

/// One world per token, each left by its only connection.
const TOKENS: u128 = 32;

/// The open file descriptors of this process, the server's included: the
/// server runs on threads of the test. `/dev/fd` lists them on Linux and
/// macOS; the read itself holds one more, the same in every count.
fn open_descriptors() -> usize {
    fs::read_dir("/dev/fd")
        .expect("a listing of the open descriptors")
        .count()
}

#[test]
fn a_hosted_world_keeps_no_socket_of_a_connection_that_ended() {
    let address = start_server();
    let before = open_descriptors();
    for token in 0..TOKENS {
        let mut socket = connect(address, ResumeToken(token), 0);
        // The greeting comes after the connection took the controller.
        assert!(receive(&mut socket).is_some(), "no greeting for {token}");
    }
    // Every client socket is closed by now. The server ends each connection
    // on its own thread, so its sockets close a little later.
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut open = open_descriptors();
    while open > before {
        assert!(
            Instant::now() < deadline,
            "{} sockets of the {TOKENS} ended connections stay open",
            open - before
        );
        thread::sleep(Duration::from_millis(10));
        open = open_descriptors();
    }
    // Nothing else in this process opens or closes a descriptor meanwhile.
    assert_eq!(open, before, "a descriptor open before the test closed");
}
