//! A character a hostile creature stands beside, with a striker that wounds
//! the character, for the tests that read what a wounded character can still
//! do against a creature that attacks it (C25, C27). A test that mounts it
//! mounts `world/duel.rs` and `world/tile.rs` too.

use ash_core::entity::{EntityId, Speed};
use ash_sim::controller::Controller;
use ash_sim::species::Species;
use ash_sim::world::{Setup, World};

use crate::duel::STRIKER_SPEED;
use crate::tile::at;

/// A character on (12, 6), a being hostile by nature east of it on (13, 6)
/// under the simulation (C1), and a striker two moves from the creature, on
/// (11, 6), under a player's controller. The character the world starts with
/// watches from (1, 1), far from the creature, and waits. The character of
/// (12, 6) is the nearest to the creature, so the creature targets it at its
/// first turn and holds an intention toward it: the character perceives it
/// hostile from then on (C5, C25, C27). Both characters act ten times faster
/// than the creature (C34), so each takes several turns between two of its
/// turns. The character, the creature and the striker.
pub fn ambush(seed: u64) -> (World, EntityId, EntityId, EntityId) {
    let mut setup = Setup::new(seed, Speed::new(STRIKER_SPEED));
    let fast = Species::Character
        .parameters()
        .with_speed(Speed::new(STRIKER_SPEED));
    let character = setup.create_entity(fast, at(12, 6), Controller::Player);
    let hostile = setup.create_entity(
        Species::BeingHostileByNature.parameters(),
        at(13, 6),
        Controller::Simulation,
    );
    let striker = setup.create_entity(fast, at(11, 6), Controller::Player);
    (setup.start(), character, hostile, striker)
}
