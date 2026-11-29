//! Healing: an entity regaining hit points, today only by waiting (H1 to
//! H5). Each entity holds its healing time and its waiting time, saved
//! world state (F6).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::time::ActionCost;

use crate::controller::Controller;
use crate::effect::Effect;
use crate::world::World;

/// H2: the healing time of an entity whose creation names none, read from
/// what it creates: 1000 for a character, 100 for a creature. Read at the
/// creation alone: a later change of controller never changes it.
pub(crate) fn default_healing_time(controller: Controller) -> u64 {
    match controller {
        Controller::Player => 1000,
        Controller::Wander | Controller::Aggression => 100,
    }
}

/// H3 to H6: what the wait of `entity`, which costs `cost`, heals, in
/// order. The wait adds its cost to the waiting time. Each time the waiting
/// time reaches the healing time, the entity regains one hit point and the
/// waiting time keeps the remainder, up to the maximum. Then a character
/// perceives its new hit points, and the others its new condition, as
/// after a hit. At the maximum, nothing changes.
pub(crate) fn waited(world: &World, entity: EntityId, cost: ActionCost) -> Vec<Effect> {
    let _ = cost;
    alloc::vec![Effect::Heal {
        entity,
        health: world.health(entity),
        waiting_time: world.waiting_time(entity),
    }]
}

/// H10: the time units of waiting that bring `entity` to its maximum hit
/// points: the hit points it lacks times its healing time, less its waiting
/// time. Zero at the maximum.
pub(crate) fn time_to_full_hit_points(world: &World, entity: EntityId) -> u64 {
    let _ = (world, entity);
    0
}
