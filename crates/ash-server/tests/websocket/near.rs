//! The test entry `ash_server::serve_with_near_creatures`: its server, and
//! its world on the simulation, for the tests that plan or replay a session
//! with it.

use std::net::{SocketAddr, TcpListener};
use std::thread;

use ash_core::entity::Speed;
use ash_core::tile::TilePosition;
use ash_protocol::message::ResumeToken;
use ash_sim::controller::Controller;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

/// A server whose world of `token` is that of the near entry: its creatures
/// start near the character (`world`).
pub fn start_near_server(token: ResumeToken) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("a free local port");
    let address = listener.local_addr().expect("a bound address");
    thread::spawn(move || ash_server::serve_with_near_creatures(listener, token));
    address
}

/// The skeleton world of `seed`, except that the hostile creature stands at
/// (7, 1), in sight of the start tile, and the neutral one at (1, 4), its
/// start tile before the map of spec 0005, S2.
pub fn world(seed: u64) -> World {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = Setup::new(seed, Speed::new(1));
    world.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(7, 1),
        Controller::Simulation,
    );
    world.create_entity(
        Species::NeutralCreature.parameters(),
        at(1, 4),
        Controller::Simulation,
    );
    world.start()
}
