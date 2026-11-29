//! Healing: an entity regaining hit points, today only by waiting (H1 to
//! H5). Each entity holds its healing time and its waiting time, saved
//! world state (F6).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::time::ActionCost;

use crate::combat::{self, Health};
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
    let before = world.health(entity);
    if before.current >= before.max {
        return Vec::new();
    }
    let healing_time = world.healing_time(entity);
    let Some(mut waiting_time) = world.waiting_time(entity).checked_add(cost.units()) else {
        ash_core::invariant!("the waiting time of {entity:?} overflows")
    };
    let mut health = before;
    // Each turn of the loop gains one hit point, so it ends at the maximum.
    while health.current < health.max && waiting_time >= healing_time {
        waiting_time = waiting_time.saturating_sub(healing_time);
        health.current = health.current.saturating_add(1);
    }
    let mut effects = alloc::vec![Effect::Heal {
        entity,
        health,
        waiting_time,
    }];
    if health != before {
        effects.extend(combat::perceived_health(world, entity, before, health));
    }
    effects
}

/// H10: the time units of waiting that bring `entity` to its maximum hit
/// points: the hit points it lacks times its healing time, less its waiting
/// time. Zero at the maximum.
pub(crate) fn time_to_full_hit_points(world: &World, entity: EntityId) -> u64 {
    let Health { current, max } = world.health(entity);
    let lacking = u64::from(max.saturating_sub(current));
    let Some(full) = lacking.checked_mul(world.healing_time(entity)) else {
        ash_core::invariant!("the time to full hit points of {entity:?} overflows")
    };
    // The remainder a wait keeps at the maximum can pass what a later hit
    // takes (H4, H5): the next wait then gives every hit point lacking.
    full.saturating_sub(world.waiting_time(entity))
}
