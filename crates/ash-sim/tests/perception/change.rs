//! A perceived change built from its parts, for the tests that write the
//! changes they expect.

use ash_core::entity::EntityId;
use ash_core::time::Time;
use ash_sim::perception::{ChangeKind, PerceivedChange};

pub fn change(time: u64, entity: EntityId, kind: ChangeKind) -> PerceivedChange {
    PerceivedChange {
        time: Time::new(time),
        entity,
        kind,
    }
}
