//! The authoritative server: it hosts the worlds and speaks `ash-protocol`
//! over WebSocket to their controllers.
//!
//! Synchronous: one thread per connection, no async runtime. A world turns
//! only when its controller sends a command.

mod action;
mod connection;
mod perception;
mod quarantine;
mod registry;

use std::net::TcpListener;
use std::sync::Arc;
use std::thread;

use ash_protocol::message::ResumeToken;

pub use registry::world_seed;

use registry::Registry;

/// Serves every connection `listener` accepts, each on its own thread.
/// Each world starts from a seed that no controller can derive. Never
/// returns.
pub fn serve(listener: TcpListener) {
    serve_registry(listener, Registry::default());
}

/// `serve`, except that the world of each token starts from
/// `world_seed(token)`, so a test finds its token by a predicate on the
/// draws of its world. Every test entry `serve_with_*` seeds its worlds so.
///
/// It cannot reach production, like `serve_with_fault`: `serve` never sets
/// it, and no message can.
#[doc(hidden)]
pub fn serve_with_token_seeds(listener: TcpListener) {
    serve_registry(listener, Registry::with_token_seeds());
}

/// `serve`, except that the world of `token` violates an invariant once it
/// accepts its first command. Tests use it to prove the quarantine.
///
/// The fault cannot reach production. `serve` never sets it, and no message
/// can. `#[cfg(test)]` would hide this function from the integration tests.
/// A Cargo feature would need a self dev-dependency to reach them, and the
/// dependency matrix, part of the constitution, allows no such edge.
#[doc(hidden)]
pub fn serve_with_fault(listener: TcpListener, token: ResumeToken) {
    serve_registry(listener, Registry::with_fault(token));
}

/// `serve`, except that the world of `token` holds two characters side by
/// side and no creature. The client drives the first. Whenever the world
/// awaits the second, or each stranger that follows it (D6), the server
/// makes it attack toward the start tile of the first, or wait when that
/// attack is not offered. Tests use it to strike the character of a
/// client.
///
/// It cannot reach production, like `serve_with_fault`: `serve` never sets
/// it, and no message can.
#[doc(hidden)]
pub fn serve_with_struck_character(listener: TcpListener, token: ResumeToken) {
    serve_registry(listener, Registry::with_struck_character(token));
}

/// `serve`, except that the creatures of the world of `token` start near
/// the character: the hostile creature at (7, 1), in its sight, the neutral
/// one at (1, 4), its tile before the map of spec 0005, S2. The web
/// fixtures record it, so a few commands bring a creature next to the
/// character.
///
/// It cannot reach production, like `serve_with_fault`: `serve` never sets
/// it, and no message can.
#[doc(hidden)]
pub fn serve_with_near_creatures(listener: TcpListener, token: ResumeToken) {
    serve_registry(listener, Registry::with_near_creatures(token));
}

fn serve_registry(listener: TcpListener, registry: Registry) {
    let registry = Arc::new(registry);
    for stream in listener.incoming() {
        // A failed accept concerns that one connection only.
        let Ok(stream) = stream else { continue };
        let registry = Arc::clone(&registry);
        thread::spawn(move || connection::run(stream, &registry));
    }
}
