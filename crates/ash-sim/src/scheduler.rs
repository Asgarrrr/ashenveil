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
    /// The next event of the body of this entity: a wound that stops or a
    /// whole blood point that leaves (B23). It is never awaited.
    Body(EntityId),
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

    /// B23, reading 8: makes the event of the body of `entity` due at `due`,
    /// in place of the entry its body holds now; `None` leaves it no entry.
    /// A body event comes before every turn and every arrival of its time,
    /// and the body events of one time come in the creation order of their
    /// entities, whatever order their entries were scheduled in.
    pub fn reschedule_body(&mut self, entity: EntityId, due: Option<Time>) {
        self.entries
            .retain(|&(_, entry)| entry != Entry::Body(entity));
        let Some(due) = due else {
            return;
        };
        // The entries due at `due` form one run, from which `pop` takes the
        // last. This one goes after every turn and every arrival of that run,
        // and after every body that comes later than it.
        let first = self.entries.partition_point(|&(time, _)| time > due);
        let after = self.entries[first..]
            .iter()
            .take_while(|&&(time, _)| time == due)
            .take_while(|&&(_, entry)| !comes_before(entry, entity))
            .count();
        let Some(at) = first.checked_add(after) else {
            ash_core::invariant!("the entries of this scheduler outnumber a position")
        };
        self.entries.insert(at, (due, Entry::Body(entity)));
    }

    /// The entry that comes next, with its due time.
    pub fn head(&self) -> Option<(Time, Entry)> {
        self.entries.last().copied()
    }

    /// Removes and returns the entry that comes next, with its due time.
    pub fn pop(&mut self) -> Option<(Time, Entry)> {
        self.entries.pop()
    }

    /// Whether an arrival is pending (D7).
    pub fn has_pending_arrival(&self) -> bool {
        self.entries
            .iter()
            .any(|&(_, entry)| matches!(entry, Entry::Arrival { .. }))
    }
}

/// B23: whether `entry` comes before the event of the body of `entity` at
/// the time both are due: the event of a body created earlier does, and a
/// turn or an arrival never does.
fn comes_before(entry: Entry, entity: EntityId) -> bool {
    matches!(entry, Entry::Body(other) if other.get() < entity.get())
}
