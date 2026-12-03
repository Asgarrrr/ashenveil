//! The chase that plans the sessions of the tests passes the walls of the
//! fixed map (#92). From the start tile (1, 1), the being hostile by nature
//! lies beyond the door at (8, 4), the neutral creature beyond the gap at
//! (15, 8) (C38). On every skeleton world, the chase brings the character
//! next to each of them. A test that searches a token for a run of the
//! chase then tries tokens for their draws, not for a roam that brings the
//! creature to the character.

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_sim::world::World;

#[path = "websocket/chase.rs"]
mod chase;

use chase::chase;

/// The skeleton worlds each test plays, from seed 0.
const WORLDS: u64 = 20;
/// The commands after which a chase that has not reached its creature
/// fails.
const MOST_COMMANDS: usize = 60;

/// The commands the character of the skeleton world of `seed` takes to
/// stand next to `creature`, chasing it from the start tile. `None` when it
/// does not within `MOST_COMMANDS`, or dies first.
fn commands_to_reach(seed: u64, creature: EntityId) -> Option<usize> {
    let mut world = World::skeleton(seed);
    let character = world.awaited();
    for commands in 0..MOST_COMMANDS {
        if !world.is_embodied(character) {
            return None;
        }
        let (from, to): (TilePosition, TilePosition) =
            (world.position(character), world.position(creature));
        if from.x.abs_diff(to.x).max(from.y.abs_diff(to.y)) == 1 {
            return Some(commands);
        }
        let action = chase(&world, from, to);
        assert_eq!(world.submit(action), Ok(()), "{action:?}");
    }
    None
}

/// The seeds below `WORLDS` where the chase of `creature` fails.
fn stalled(creature: EntityId) -> Vec<u64> {
    (0..WORLDS)
        .filter(|&seed| commands_to_reach(seed, creature).is_none())
        .collect()
}

#[test]
fn on_every_skeleton_world_the_chase_reaches_the_being_hostile_by_nature() {
    // F2: created after the character.
    assert_eq!(stalled(EntityId::new(1)), []);
}

#[test]
fn on_every_skeleton_world_the_chase_reaches_the_neutral_creature() {
    // F2: created last.
    assert_eq!(stalled(EntityId::new(2)), []);
}
