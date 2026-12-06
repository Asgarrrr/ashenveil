//! Healing: an entity regaining points, today only by waiting (H1 to H5,
//! B38 to B40). Each entity holds its healing time, a parameter of its
//! species (C34), and its waiting time, saved world state (F6).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::time::ActionCost;

use crate::body::bleeding::Drain;
use crate::body::plan::BodyPlan;
use crate::body::{self, Body};
use crate::combat;
use crate::effect::Effect;
use crate::world::Store;

/// H3 to H6, B38 to B40: what the wait of `entity`, which costs `cost`,
/// heals, in order. The wait adds its cost to the waiting time. Each time
/// the waiting time reaches the healing time, the entity regains one point,
/// and the waiting time keeps the remainder: it stays below the healing
/// time. One wait can give several points. The point goes to the blood
/// first, then to the part that misses the most (B39). Then a character
/// perceives its new numbers, and the others the new state of a part and
/// the new condition, as after a hit. A whole body adds up no waiting time
/// at all, so nothing changes (H5, B40).
pub(crate) fn waited(store: &Store, entity: EntityId, cost: ActionCost) -> Vec<Effect> {
    let plan = store.body_plan(entity);
    let before = store.body(entity);
    if before.is_whole(plan) {
        return Vec::new();
    }
    let at = store.clock();
    let healing_time = store.healing_time(entity);
    let Some(waited) = store.waiting_time(entity).checked_add(cost.units()) else {
        ash_core::invariant!("the waiting time of {entity:?} overflows")
    };
    let Some(reached) = waited.checked_div(healing_time.get()) else {
        ash_core::invariant!("{entity:?} has no healing time")
    };
    let mut body = before;
    // B39: one point at a time, so each goes where the body stands then. A
    // whole body takes none, so the loop cannot overshoot.
    for _ in 0..reached {
        if body.is_whole(plan) {
            break;
        }
        body = body.healed(plan);
    }
    let Some(kept) = waited.checked_rem(healing_time.get()) else {
        ash_core::invariant!("{entity:?} has no healing time")
    };
    // B21, reading 9: a wait that heals the torso changes the value of
    // retain, so the loss up to this turn is counted before it.
    let counted = body::counted(store, entity, at);
    let wounds = store.wounds(entity);
    let during = Drain::of(plan, before, wounds.iter().copied(), counted, at);
    let drain = Drain::of(plan, body, wounds.iter().copied(), counted, at);
    let mut effects = alloc::vec![
        Effect::Wait {
            entity,
            body,
            remainder: counted,
            waiting_time: kept,
        },
        body::rescheduled(plan, entity, body, wounds, counted),
    ];
    effects.extend(combat::perceived_health(
        store,
        entity,
        at,
        (before, during),
        (body, drain),
    ));
    effects
}

/// B41, H10: the time units of waiting that bring `entity` to a whole body:
/// the points its blood and its parts miss, times its healing time, less its
/// waiting time. Zero for a whole body. The count of the missing points is
/// computed and dropped here: no total of points exists (B8).
pub(crate) fn time_to_a_whole_body(store: &Store, entity: EntityId) -> u64 {
    let (plan, body) = (store.body_plan(entity), store.body(entity));
    let missing = missing_points(plan, body);
    if missing == 0 {
        return 0;
    }
    let whole = missing.checked_mul(store.healing_time(entity).get());
    let Some(time) = whole.and_then(|whole| whole.checked_sub(store.waiting_time(entity))) else {
        ash_core::invariant!("the time to a whole body of {entity:?} is out of range")
    };
    time
}

/// B38: the points `body` misses to be whole: its blood, then every part of
/// `plan`.
fn missing_points(plan: BodyPlan, body: Body) -> u64 {
    let blood = body.blood();
    plan.parts().iter().fold(
        u64::from(blood.max.saturating_sub(blood.current)),
        |sum, planned| {
            let part = planned.part();
            let missing = planned.maximum().saturating_sub(body.points(plan, part));
            match sum.checked_add(u64::from(missing)) {
                Some(sum) => sum,
                None => ash_core::invariant!("the points {plan:?} misses outnumber a count"),
            }
        },
    )
}
