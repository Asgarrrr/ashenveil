//! Belief: where a creature holds the target of its intention to be (C18
//! to C20), and the rules that write it (C39).

use alloc::vec::Vec;

use ash_core::entity::EntityId;
use ash_core::tile::TilePosition;
use ash_core::time::Time;

use crate::effect::Effect;
use crate::intention::Intention;
use crate::perception::Perception;
use crate::sense;
use crate::world::Store;

/// C18: the tile where a creature last sensed the target of its intention,
/// and the time of that turn. A rule writes it, never the choice (C39).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Belief {
    pub(crate) tile: TilePosition,
    pub(crate) time: Time,
    /// C31, spec 0005, S5, amendment 3: the target died within the senses
    /// of the creature. Its intention ends at its next turn.
    pub(crate) target_died: bool,
}

impl Belief {
    /// C20: whether this belief is older than `patience` at `now`.
    pub(crate) fn is_older_than(self, patience: u64, now: Time) -> bool {
        now.units()
            .checked_sub(self.time.units())
            .is_some_and(|age| age > patience)
    }
}

/// C18, C39: the write of the belief of `entity` at its turn, after the
/// writes of its choice. When it senses the target of `chosen`: its tile
/// and the time of the turn, and whether `in_order`, the effects of the turn
/// so far, kill it. With no intention: no belief. Nothing when it holds an
/// intention and does not sense its target: the belief stays.
pub(crate) fn written(
    store: &Store,
    perception: &Perception<'_>,
    entity: EntityId,
    chosen: Option<Intention>,
    in_order: &[Effect],
) -> Option<Effect> {
    let Some(Intention { target, .. }) = chosen else {
        let held = store.own_state(entity).belief();
        return held.map(|_| Effect::Believe {
            entity,
            belief: None,
        });
    };
    if !perception.perceives(target) {
        return None;
    }
    let target_died = in_order
        .iter()
        .any(|effect| matches!(effect, Effect::Remove { entity } if *entity == target));
    Some(Effect::Believe {
        entity,
        belief: Some(Belief {
            tile: perception.position(target),
            time: perception.time(),
            target_died,
        }),
    })
}

/// C15, C31, spec 0005, S5, amendment 3: at the death of `dead`, the mark on
/// the belief of each other entity whose intention targets it and that
/// senses it at that time (ADR 0007, clause 5).
pub(crate) fn died(store: &Store, dead: EntityId) -> Vec<Effect> {
    store
        .entities()
        .filter(|&entity| entity != dead)
        .filter(|&entity| {
            store
                .own_state(entity)
                .intention()
                .is_some_and(|intention| intention.target == dead)
                && sense::senses(store, entity, dead)
        })
        .map(|entity| {
            let Some(belief) = store.own_state(entity).belief() else {
                ash_core::invariant!("{entity:?} holds an intention with no belief")
            };
            Effect::Believe {
                entity,
                belief: Some(Belief {
                    target_died: true,
                    ..belief
                }),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
