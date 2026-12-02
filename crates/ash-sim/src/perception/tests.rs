use ash_core::entity::Speed;

use super::*;
use crate::action::Action;
use crate::controller::Controller;

#[test]
fn the_turn_of_another_entity_is_hidden_from_this_character() {
    let mut world = World::new(0, Speed::new(1));
    let character = world.awaited();
    let other = world.create_entity(
        Species::Character.parameters().with_speed(Speed::new(2)),
        TilePosition { x: 3, y: 1, z: 0 },
        Controller::Player,
    );
    assert_eq!(world.submit(Action::Wait), Ok(()));
    assert_eq!(world.awaited(), other);

    assert_eq!(turn(&world, character), None);
    assert_eq!(
        turn(&world, other).map(|turn| turn.offers),
        Some(world.offers())
    );
}

/// F3: a snapshot for an id the world never issued crashes as such. It
/// never comes back whole, with hit points for no entity.
#[test]
#[should_panic(expected = "this world never issued")]
fn a_snapshot_for_an_id_the_world_never_issued_crashes_as_never_issued() {
    // The world issued one id, the character's: the next one is the
    // nearest id it never issued.
    let world = World::new(0, Speed::new(1));
    let _ = snapshot(&world, EntityId::new(1));
}
