//! Healing: an entity regaining hit points, today only by waiting (H1 to
//! H5). Each entity holds its healing time, a parameter of its species
//! (C34), and its waiting time, saved world state (F6).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::time::ActionCost;

use crate::combat::{self, Health};
use crate::effect::Effect;
use crate::world::Store;

/// H3 to H6: what the wait of `entity`, which costs `cost`, heals, in
/// order. The wait adds its cost to the waiting time. Each time the waiting
/// time reaches the healing time, the entity regains one hit point, up to
/// the maximum, and the waiting time keeps the remainder: it stays below
/// the healing time. Then a character perceives its new hit points, and
/// the others its new condition, as after a hit. At the maximum, nothing
/// changes.
pub(crate) fn waited(store: &Store, entity: EntityId, cost: ActionCost) -> Vec<Effect> {
    let before = store.health(entity);
    let lacking = before.max.saturating_sub(before.current);
    if lacking == 0 {
        return Vec::new();
    }
    let healing_time = store.healing_time(entity);
    let Some(waited) = store.waiting_time(entity).checked_add(cost.units()) else {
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
        effects.extend(combat::perceived_health(store, entity, before, health));
    }
    effects
}

/// H10: the time units of waiting that bring `entity` to its maximum hit
/// points: the hit points it lacks times its healing time, less its waiting
/// time. Zero at the maximum.
pub(crate) fn time_to_full_hit_points(store: &Store, entity: EntityId) -> u64 {
    let Health { current, max } = store.health(entity);
    let lacking = u64::from(max.saturating_sub(current));
    if lacking == 0 {
        return 0;
    }
    let full = lacking.checked_mul(store.healing_time(entity).get());
    let Some(time) = full.and_then(|full| full.checked_sub(store.waiting_time(entity))) else {
        ash_core::invariant!("the time to full hit points of {entity:?} is out of range")
    };
    time
}
