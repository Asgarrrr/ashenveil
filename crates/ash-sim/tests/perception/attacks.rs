//! Whether an outcome is an attack on one target.

use ash_core::entity::EntityId;
use ash_sim::perception::Outcome;

/// Whether `outcome` is an attack on `target`, a hit or a miss.
pub fn attacks(outcome: Outcome, target: EntityId) -> bool {
    matches!(outcome, Outcome::Hit { target: struck, .. } | Outcome::Missed(struck) if struck == target)
}
