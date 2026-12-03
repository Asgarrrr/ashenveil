use ash_core::entity::Speed;

use super::*;
use crate::controller::Controller;
use crate::world::World;

/// D8: a creature holds its tile as a character does.
#[test]
fn the_stranger_arrives_on_no_tile_a_creature_holds() {
    let tile = |x, y| TilePosition { x, y, z: 0 };
    // The first character holds the start tile. Of the tiles one move
    // from it, the creature holds the first in row order.
    let mut world = World::new(0, Speed::new(1));
    let creature = Species::NeutralCreature.parameters();
    world.create_entity(creature, tile(2, 1), Controller::Simulation);
    let victim = world.create_entity(
        Species::Character.parameters(),
        tile(4, 4),
        Controller::Player,
    );

    let arrivals: Vec<TilePosition> = arrival(world.store(), victim)
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::CreateStranger { position, .. } => Some(position),
            _ => None,
        })
        .collect();
    assert_eq!(arrivals, [tile(1, 2)]);
}
