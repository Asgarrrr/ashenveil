//! Whether an outcome is an attack, on any target.

use ash_sim::perception::Outcome;

/// A11: an attack is perceived as a hit or a miss.
pub fn is_attack(outcome: Outcome) -> bool {
    matches!(outcome, Outcome::Hit { .. } | Outcome::Missed(_))
}
