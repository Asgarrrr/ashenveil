//! The draw handle (ADR 0006, clause 5). A child of the world: its
//! constructor is visible to the world alone, so no rule and no controller
//! builds a handle, with counts of its choice or with the true ones.

use core::ops::Range;

use ash_core::draw::{Purpose, draw};
use ash_core::entity::EntityId;

/// The draws of one subject, in index order for each purpose, from its saved
/// counts (ADR 0006, clause 5). The effects of a turn carry the handle, and
/// `apply` installs the counts it consumed: no rule writes an index.
///
/// No `Clone`: a controller could draw on a copy, read the value, and then
/// choose whether to draw it on its own handle. No `PartialEq`: an equality
/// would compare the seed, and no rule reads the seed.
pub(crate) struct Draws {
    seed: u64,
    subject: EntityId,
    /// Each purpose with the indices this handle consumed for it: from its
    /// saved count to its count after the draws of this handle.
    consumed: [(Purpose, Range<u64>); Purpose::ALL.len()],
}

impl Draws {
    /// The handle of `subject`, whose saved count for each purpose is
    /// `saved(purpose)`. Only the world calls it, from its own seed and
    /// counts (`World::draws_of`).
    pub(super) fn new(seed: u64, subject: EntityId, saved: impl Fn(Purpose) -> u64) -> Self {
        Self {
            seed,
            subject,
            consumed: Purpose::ALL.map(|purpose| {
                let count = saved(purpose);
                (purpose, count..count)
            }),
        }
    }

    /// A handle from a test seed, for the unit tests of a rule. Absent from
    /// every build but the unit tests of this crate.
    #[cfg(test)]
    pub(crate) fn of_unit_test(seed: u64, subject: EntityId) -> Self {
        Self::new(seed, subject, |_| 0)
    }

    /// The subject every draw of this handle belongs to.
    pub(crate) fn subject(&self) -> EntityId {
        self.subject
    }

    /// The next draw of `purpose`. Its index is consumed.
    pub(crate) fn next(&mut self, purpose: Purpose) -> u64 {
        let Some((_, consumed)) = self.consumed.iter_mut().find(|(of, _)| *of == purpose) else {
            ash_core::invariant!("{purpose:?} is missing from `Purpose::ALL`")
        };
        let value = draw(self.seed, purpose, self.subject, consumed.end);
        match consumed.end.checked_add(1) {
            Some(next) => consumed.end = next,
            None => ash_core::invariant!("{:?} drew every index of {purpose:?}", self.subject),
        }
        value
    }

    /// The indices this handle consumed for each purpose, from its saved
    /// count to its count after.
    pub(crate) fn consumed(&self) -> impl Iterator<Item = (Purpose, Range<u64>)> + '_ {
        self.consumed.iter().cloned()
    }
}

/// Every field but the seed: a rule that prints its handle must not read
/// the seed through it (ADR 0006, clause 5).
impl core::fmt::Debug for Draws {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Draws")
            .field("subject", &self.subject)
            .field("consumed", &self.consumed)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests;
