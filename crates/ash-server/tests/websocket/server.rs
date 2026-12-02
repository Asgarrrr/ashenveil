//! A server of the entry `ash_server::serve` on a free local port, for the
//! tests that need none of the test entries `ash_server::serve_with_*`.

use std::net::{SocketAddr, TcpListener};
use std::thread;

pub fn start_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve(listener));
    address
}
