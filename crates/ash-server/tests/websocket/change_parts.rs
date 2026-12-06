//! What a perceived change from the server says, for the tests that compare
//! the changes of two clients or of two runs apart from their times.

use ash_core::entity::EntityId;
use ash_protocol::message::{ChangeKind, Outcome, PerceivedChange};

/// A12, R18: everything a change says besides its time: the entity it
/// names and, for an act, the outcome. The patterns name every field, so a
/// new one, such as odds, fails to compile here.
pub fn change_parts(change: &PerceivedChange) -> (EntityId, Option<Outcome>) {
    let PerceivedChange {
        time: _,
        entity,
        kind,
    } = *change;
    let outcome = match kind {
        ChangeKind::Act(outcome) => Some(outcome),
        ChangeKind::Death => None,
        // A condition is a kind, never a number (A10).
        ChangeKind::Condition(_) => None,
        // A disposition is a kind, never a number (A4).
        ChangeKind::Disposition(_) => None,
        ChangeKind::Arrival(_) => None,
        // B33: the numbers of a body reach their own character alone.
        ChangeKind::Health(_) => None,
        // The state of a part is a kind, never a number (B9, R18).
        ChangeKind::PartState { .. } => None,
        // Whether a body bleeds is a sign, never a number (B34, R18).
        ChangeKind::Bleeds(_) => None,
        ChangeKind::Strikes(_) => None,
        // A blood mark is a tile, and names no one (B24).
        ChangeKind::BloodMark(_) => None,
    };
    (entity, outcome)
}
