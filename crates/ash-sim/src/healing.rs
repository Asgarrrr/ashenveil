//! Healing: an entity regaining hit points, today only by waiting (H1 to
//! H5). Each entity holds its healing time and its waiting time, saved
//! world state (F6).

use alloc::vec::Vec;
use core::num::NonZeroU64;

use ash_core::entity::EntityId;
use ash_core::time::ActionCost;

use crate::combat::{self, Health};
use crate::controller::Controller;
use crate::effect::Effect;
use crate::world::World;

/// H2: the healing time of an entity whose creation names none, read from
/// what it creates: 1000 for a character, 100 for a creature. Read at the
/// creation alone: a later change of controller never changes it.
pub(crate) fn default_healing_time(controller: Controller) -> NonZeroU64 {
    match controller {
        Controller::Player => CHARACTER_HEALING_TIME,
        Controller::Wander | Controller::Aggression => CREATURE_HEALING_TIME,
    }
}

const CHARACTER_HEALING_TIME: NonZeroU64 = NonZeroU64::new(1000).expect("not zero");
const CREATURE_HEALING_TIME: NonZeroU64 = NonZeroU64::new(100).expect("not zero");

/// H3 to H6: what the wait of `entity`, which costs `cost`, heals, in
/// order. The wait adds its cost to the waiting time. Each time the waiting
/// time reaches the healing time, the entity regains one hit point, up to
/// the maximum, and the waiting time keeps the remainder: it stays below
/// the healing time. Then a character perceives its new hit points, and
/// the others its new condition, as after a hit. At the maximum, nothing
/// changes.
pub(crate) fn waited(world: &World, entity: EntityId, cost: ActionCost) -> Vec<Effect> {
    let before = world.health(entity);
    let lacking = before.max.saturating_sub(before.current);
    if lacking == 0 {
        return Vec::new();
    }
    let healing_time = world.healing_time(entity);
    let Some(waited) = world.waiting_time(entity).checked_add(cost.units()) else {
        ash_core::invariant!("the waiting time of {entity:?} overflows")
    };
    let reached = waited / healing_time;
    let regained = u32::try_from(reached).map_or(lacking, |reached| reached.min(lacking));
    let health = Health {
        current: before.current.saturating_add(regained),
        max: before.max,
    };
    let mut effects = alloc::vec![Effect::Wait {
        entity,
        health,
        waiting_time: waited % healing_time,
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
    if lacking == 0 {
        return 0;
    }
    let full = lacking.checked_mul(world.healing_time(entity).get());
    let Some(time) = full.and_then(|full| full.checked_sub(world.waiting_time(entity))) else {
        ash_core::invariant!("the time to full hit points of {entity:?} is out of range")
    };
    time
}
