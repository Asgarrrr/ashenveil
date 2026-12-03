//! Orders entities and pending arrivals by the time they are due (R8, D9).
//! It holds ids, not entities: the entry of an entity that left the world
//! stays until it is the next to act, and the world drops it then.

use alloc::collections::BTreeMap;

use ash_core::entity::EntityId;
use ash_core::time::Time;

/// What comes when an entry of the scheduler is due.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// The turn of this entity (R8).
    Turn(EntityId),
    /// The pending arrival of the stranger that follows the dead character
    /// `dead`, at the end of its ellipsis (D7, D9). It is never awaited.
    Arrival { dead: EntityId },
}

/// Throwaway prototype P3 of `docs/plans/0009-performance-analysis.md`: an
/// ordered map keyed by the due time, then by a sequence of the schedulings
/// (ADR 0001, point 6), in place of a sorted `Vec` whose insert moves every
/// later entry.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scheduler {
    entries: BTreeMap<(Time, u64), Entry>,
    /// The count of the schedulings so far: of two entries due at the same
    /// time, the one scheduled first has the lower count (R8).
    scheduled: u64,
}

impl Scheduler {
    /// Makes `entry` due at `due`, after every entry already due then.
    pub fn schedule(&mut self, entry: Entry, due: Time) {
        let sequence = self.scheduled;
        self.scheduled = match sequence.checked_add(1) {
            Some(next) => next,
            None => ash_core::invariant!("the scheduler ran out of sequence numbers"),
        };
        self.entries.insert((due, sequence), entry);
    }

    /// The entry that comes next, with its due time.
    pub fn head(&self) -> Option<(Time, Entry)> {
        self.entries
            .first_key_value()
            .map(|(&(due, _), &entry)| (due, entry))
    }

    /// Removes and returns the entry that comes next, with its due time.
    pub fn pop(&mut self) -> Option<(Time, Entry)> {
        self.entries
            .pop_first()
            .map(|((due, _), entry)| (due, entry))
    }

    /// Throwaway measurement entry of `docs/plans/0009-performance-analysis.md`:
    /// the number of entries.
    #[doc(hidden)]
    #[expect(clippy::len_without_is_empty, reason = "throwaway measurement entry")]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether an arrival is pending (D7).
    pub fn has_pending_arrival(&self) -> bool {
        self.entries
            .values()
            .any(|entry| matches!(entry, Entry::Arrival { .. }))
    }
}
