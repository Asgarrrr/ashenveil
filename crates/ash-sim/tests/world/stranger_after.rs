//! The stranger that follows a dead character, for the tests of a death
//! and its ellipsis.

use ash_core::entity::EntityId;
use ash_sim::world::World;

/// D6: the stranger that follows the dead character `dead`.
pub fn stranger_after(world: &World, dead: EntityId) -> EntityId {
    let stranger = world.stranger_of(dead);
    assert_ne!(stranger, None, "no stranger follows {dead:?}");
    stranger.expect("asserted above")
}
