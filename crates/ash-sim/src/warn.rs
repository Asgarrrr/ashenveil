//! Warn: the action that tells a threat it stands too close to the warner
//! (C29), and the rule that offers it (C30).

use alloc::vec::Vec;

use ash_core::entity::EntityId;

use crate::intention;
use crate::perception::Perception;
use crate::world::Store;

/// C30, ADR 0007, clause 4: every entity that the rules let `warner` warn,
/// in creation order. `warner` senses it, regards its species as a threat,
/// and it stands at the exit value of the alert distance of `warner` or
/// less. The offer reads the senses and the parameters of `warner`, never
/// its intention. An entity with no alert distance, a character, warns no
/// one (C37).
pub(crate) fn offered(
    store: &Store,
    perception: &Perception<'_>,
    warner: EntityId,
) -> Vec<EntityId> {
    let own_state = store.own_state(warner);
    let Some(alert) = own_state.alert_distance() else {
        return Vec::new();
    };
    intention::threats_within(perception, &own_state, alert.exit())
        .into_iter()
        .map(|(entity, _)| entity)
        .collect()
}
