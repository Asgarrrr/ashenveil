use ash_core::tile::TilePosition;

use super::*;
use crate::controller::Choice;
use crate::controller::Controller;
use crate::species::Species;

#[test]
#[should_panic(expected = "invariant violated")]
fn an_entity_out_of_its_turn_crashes() {
    let mut world = World::new(0, Speed::new(1));
    let other = world.create_entity(
        Species::Character.parameters(),
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Player,
    );
    let perception = Perception::whole_map(&world, other);
    let _ = resolve(
        &world,
        &perception,
        other,
        Choice {
            action: Action::Wait,
            intention: None,
        },
        world.draws_of(other),
    );
}
