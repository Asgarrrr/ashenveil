//! A server of the test entry `ash_server::serve_with_token_seeds` on a free
//! local port, for the tests that need no other test entry. Its worlds
//! start from `world_seed(token)`, as the tokens of `token_where` need.

use std::net::{SocketAddr, TcpListener};
use std::thread;

pub fn start_server() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve_with_token_seeds(listener));
    address
}
