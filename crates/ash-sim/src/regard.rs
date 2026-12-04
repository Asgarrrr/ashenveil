//! Regard: how an entity stands toward a species (C9), and the memory of a
//! harm that makes a species a threat (C10 to C12).

use ash_core::time::Time;

use crate::species::Species;

/// C9: how an entity stands toward a species. Indifferent is the default.
/// Prey and rival wait for the drive that reads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Regard {
    /// The entity does not react.
    Indifferent,
    /// A species the entity fights.
    Threat,
}

/// C11: what an entity keeps of an attack on it, hit or miss. It holds at
/// most one per species, and recognizes no individual. It lasts for the
/// duration of the species of its holder (C13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct MemoryOfAHarm {
    /// The species of the attacker.
    pub(crate) species: Species,
    /// The time of the last harm by that species.
    pub(crate) time: Time,
}

/// C13: how long a memory of a harm lasts, which the species of its holder
/// sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Duration {
    /// A count of time units.
    TimeUnits(u64),
    /// The memory lasts for good.
    NeverFades,
}

/// C12, C13: the regard toward a species at `now`, from the base regard
/// toward it and the memory of a harm by it: while the memory lasts for
/// `duration`, the species is a threat. Spec 0005, S8, amendment 4: derived
/// at each read by subtraction, so no effect and no scheduled entry fades a
/// memory. It fades when more than `duration` has passed since the harm.
pub(crate) fn regard(
    base: Regard,
    memory: Option<MemoryOfAHarm>,
    duration: Duration,
    now: Time,
) -> Regard {
    let lasts = memory.is_some_and(|memory| match duration {
        Duration::NeverFades => true,
        // A harm is written at the time of its turn and read later, so the
        // subtraction cannot fail; were it to, the harm is not old.
        Duration::TimeUnits(units) => now
            .units()
            .checked_sub(memory.time.units())
            .is_none_or(|age| age <= units),
    });
    if lasts { Regard::Threat } else { base }
}

#[cfg(test)]
mod tests;
