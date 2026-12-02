//! The world of the test entry `ash_server::serve_with_near_creatures`, on
//! the simulation, for the tests that plan or replay a session with it.

use ash_core::entity::Speed;
use ash_core::tile::TilePosition;
use ash_sim::controller::Controller;
use ash_sim::world::World;

/// The skeleton world of `seed`, except that the hostile creature stands at
/// (7, 4) and the neutral one at (1, 4), their start tiles before the map
/// of spec 0005, S2.
pub fn world(seed: u64) -> World {
    let at = |x, y| TilePosition { x, y, z: 0 };
    let mut world = World::new(seed, Speed::new(1));
    world.create_entity(Speed::new(2), at(7, 4), Controller::Aggression);
    world.create_entity(Speed::new(2), at(1, 4), Controller::Wander);
    world
}
