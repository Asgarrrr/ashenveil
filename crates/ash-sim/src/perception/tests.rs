use ash_core::entity::Speed;

use super::*;
use crate::controller::Controller;
use crate::world::World;

/// Spec 0005, S5: no choice reads the true position of an entity it does
/// not sense. The being hostile by nature in the hall, 19 tiles from the
/// watcher at (1, 1), beyond its sight reach of 8, does not sense it; a
/// read of where the watcher stands crashes.
#[test]
#[should_panic(expected = "invariant violated")]
fn a_read_of_the_position_of_an_entity_the_viewer_does_not_sense_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let watcher = world.awaited();
    let creature = world.create_entity(
        Species::BeingHostileByNature.parameters(),
        TilePosition { x: 20, y: 6, z: 0 },
        Controller::Simulation,
    );
    let perception = Perception::of(world.store(), creature);
    assert!(!perception.perceives(watcher));

    perception.position(watcher);
}
