//! A perceived act built from its parts, for the tests that write the
//! changes they expect. A test that mounts it mounts `change.rs` too.

use ash_core::entity::EntityId;
use ash_sim::perception::{ChangeKind, Outcome, PerceivedChange};

use crate::change::change;

pub fn act(time: u64, entity: EntityId, outcome: Outcome) -> PerceivedChange {
    change(time, entity, ChangeKind::Act(outcome))
}
