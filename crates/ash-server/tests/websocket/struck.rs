//! The test entry `ash_server::serve_with_struck_character`: its server,
//! for the tests where a second character strikes the client's.

use std::net::{SocketAddr, TcpListener};
use std::thread;

use ash_protocol::message::ResumeToken;

/// A server whose world of `token` is that of the test entry: a second
/// character, east of the client's, strikes it.
pub fn start_struck_server(token: ResumeToken) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve_with_struck_character(listener, token));
    address
}
