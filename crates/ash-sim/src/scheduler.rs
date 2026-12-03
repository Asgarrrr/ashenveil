//! Orders entities and pending arrivals by the time they are due (R8, D9).
//! It holds ids, not entities: the entry of an entity that left the world
//! stays until it is the next to act, and the world drops it then.

use alloc::vec::Vec;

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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scheduler {
    /// Sorted from the last to come to the next to come, so `pop` takes the
    /// end.
    entries: Vec<(Time, Entry)>,
}

impl Scheduler {
    /// Makes `entry` due at `due`, after every entry already due then.
    pub fn schedule(&mut self, entry: Entry, due: Time) {
        // Before the entries with the same due time: they became due first.
        let position = self.entries.partition_point(|&(time, _)| time > due);
        self.entries.insert(position, (due, entry));
    }

    /// The entry that comes next, with its due time.
    pub fn head(&self) -> Option<(Time, Entry)> {
        self.entries.last().copied()
    }

    /// Removes and returns the entry that comes next, with its due time.
    pub fn pop(&mut self) -> Option<(Time, Entry)> {
        self.entries.pop()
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
            .iter()
            .any(|&(_, entry)| matches!(entry, Entry::Arrival { .. }))
    }
}
