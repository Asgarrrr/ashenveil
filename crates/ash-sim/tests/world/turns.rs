//! Waiting for the turn of one entity, for the tests that make one entity
//! act while every other waits (H8, R8).

use ash_core::entity::EntityId;
use ash_sim::action::Action;
use ash_sim::world::World;

/// Turns after which a test that waits, for the turn of one entity or for an
/// end of its play, fails instead of hanging.
pub const MOST_TURNS: usize = 400;

/// H8: every entity waits until the turn of `actor`; the time that turn
/// opens at. The bound fails by assertion instead of hanging when a death
/// leaves no turn of `actor` to come (B22, D1).
#[track_caller]
pub fn next_turn_of(world: &mut World, actor: EntityId) -> u64 {
    for _ in 0..MOST_TURNS {
        if world.awaited() == actor {
            return world.clock().units();
        }
        assert_eq!(world.submit(Action::Wait), Ok(()));
    }
    panic!("{MOST_TURNS} turns bring no turn of {actor:?}")
}

/// `actor` takes `action` at its next turn, every other entity waiting until
/// then. The time it acted at.
#[track_caller]
pub fn act_as(world: &mut World, actor: EntityId, action: Action) -> u64 {
    let time = next_turn_of(world, actor);
    assert_eq!(world.submit(action), Ok(()), "{action:?}");
    time
}
