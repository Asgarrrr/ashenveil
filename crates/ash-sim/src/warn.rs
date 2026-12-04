//! Warn: the action that tells a threat it stands too close to the warner
//! (C29), and the rule that offers it (C30).

use alloc::vec::Vec;

use ash_core::entity::EntityId;

use crate::perception::Perception;
use crate::world::Store;

/// C30, ADR 0007, clause 4: every entity that the rules let `warner` warn,
/// in creation order.
pub(crate) fn offered(
    store: &Store,
    perception: &Perception<'_>,
    warner: EntityId,
) -> Vec<EntityId> {
    let _ = (store, perception, warner);
    Vec::new()
}
